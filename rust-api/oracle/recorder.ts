// Records what the TypeScript API does while its own tests run, for the Rust port to replay. Loaded by vitest.config.ts in
// this directory, which routes `createApp` through `record` below. The API's source is not changed.
//
// One trace per app: a JSON line per HTTP request or direct call of an API function by a test, with everything a replay needs. Random bytes are replaced by a stream
// derived from the trace and step, so a correct replay gives the same bytes: the same tokens, IDs and audit hashes.
import crypto, { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { Cause, Effect } from "effect";
import { expect } from "vitest";

const OUT = process.env.ORACLE_OUT!;
mkdirSync(OUT, { recursive: true });

// ---- deterministic randomness: draw i of a step is SHA-256("<seed>:<i>:<block>") ----
// Outside a request (the tests' own keys and tokens) one stream runs on, so that nothing repeats.
let seed = "outside";
let draws = 0;
let outside = 0;
function bytes(n: number): Buffer {
  const i = draws++;
  const blocks = Array.from({ length: Math.ceil(n / 32) || 1 }, (_, b) => createHash("sha256").update(`${seed}:${i}:${b}`).digest());
  return Buffer.concat(blocks).subarray(0, n);
}
function enter(step: string): void {
  outside = draws;
  seed = step;
  draws = 0;
}
/** Number of draws the step made. */
function leave(): number {
  const n = draws;
  seed = "outside";
  draws = outside;
  return n;
}
const mutable = crypto as unknown as Record<string, unknown>;
mutable.randomBytes = (n: number) => bytes(n);
mutable.randomUUID = () => {
  const b = bytes(16);
  b[6] = (b[6]! & 0x0f) | 0x40;
  b[8] = (b[8]! & 0x3f) | 0x80;
  const h = b.toString("hex");
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
};
syncBuiltinESMExports();

// ---- state ----
type Row = Record<string, unknown>;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Any = any;

const plain = (v: unknown) => JSON.stringify(v, (_k, x) => (x instanceof Uint8Array ? { base64: Buffer.from(x).toString("base64") } : typeof x === "bigint" ? Number(x) : x));
const digest = (s: string) => createHash("sha256").update(s).digest("base64url").slice(0, 16);

function tables(db: Any): Record<string, string> {
  const out: Record<string, string> = {};
  for (const { name } of db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name").all() as Row[]) {
    out[name as string] = plain((db.prepare(`SELECT * FROM "${name}"`).all() as Row[]).map((r) => Object.values(r)));
  }
  return out;
}

const counters = new Map<string, number>();

/** Set by `record` for each app's `ctx`: how to record a direct call with it. */
const owners = new WeakMap<object, (name: string, fn: Any, self: unknown, args: unknown[]) => unknown>();
const OPAQUE = Symbol("not plain data");
/** Plain data as it is, maps and sets marked, anything else `OPAQUE`. */
function encode(v: unknown, depth = 0): unknown {
  if (v === undefined) return { $: "undefined" };
  if (v === null || typeof v === "string" || typeof v === "boolean") return v;
  if (typeof v === "number") return Number.isFinite(v) ? v : { $: "number", value: String(v) };
  if (typeof v !== "object" || depth > 40) return OPAQUE;
  const all = (xs: unknown[]) => { const out = xs.map((x) => encode(x, depth + 1)); return out.includes(OPAQUE) ? OPAQUE : out; };
  if (Array.isArray(v)) return all(v);
  if (v instanceof Date) return { $: "date", value: v.getTime() };
  if (v instanceof Map) { const e = all([...v].map(([k, x]) => [k, x])); return e === OPAQUE ? e : { $: "map", entries: e }; }
  if (v instanceof Set) { const e = all([...v]); return e === OPAQUE ? e : { $: "set", values: e }; }
  const proto = Object.getPrototypeOf(v);
  if (proto !== Object.prototype && proto !== null) return OPAQUE;
  const keys = Object.keys(v).filter((k) => (v as Row)[k] !== undefined);
  const values = all(keys.map((k) => (v as Row)[k]));
  return values === OPAQUE ? OPAQUE : Object.fromEntries(keys.map((k, i) => [k, (values as unknown[])[i]]));
}
/** Wraps an exported `fn(ctx, ...)` of the API. Calls the API makes itself are part of the step that made them. */
export function watch(name: string, fn: Any): Any {
  return Object.assign(function (this: unknown, ...args: unknown[]) {
    const owner = args[0] && typeof args[0] === "object" ? owners.get(args[0]) : undefined;
    return owner ? owner(name, fn, this, args) : fn.apply(this, args);
  }, fn);
}

/** Above this, `repo` is the real checkout: the trace names it instead of holding it. */
const BIG_REPO = 2_000;

export function record(deps: Any, create: (deps: Any) => Any): Any {
  const test = `${expect.getState().testPath?.split("/").pop()?.replace(".test.ts", "")} > ${expect.getState().currentTestName ?? "setup"}`;
  const n = (counters.get(test) ?? 0) + 1;
  counters.set(test, n);
  const id = digest(`${test}#${n}`);
  const lines: string[] = [];
  let calls: unknown[] = [];
  let randoms: number[] = [];
  let active = 0;
  let broken: string | null = null;

  const spy = (dep: string, target: Any): Any => target && new Proxy(target, {
    get(t, k) {
      const v = t[k];
      if (typeof v !== "function") return v;
      return (...args: unknown[]) => {
        const entry: Row = { dep, fn: String(k), args: args.filter((a) => !(a instanceof AbortSignal)) };
        calls.push(entry);
        const ok = (value: unknown) => ((entry.ok = value ?? null), value);
        const bad = (e: unknown) => { entry.err = { name: (e as Error)?.name, message: (e as Error)?.message, ...(e as object) }; throw e; };
        try {
          const r = v.apply(t, args);
          // An Effect is only a plan: record what it gives when it runs.
          if (Effect.isEffect(r)) {
            return (r as Effect.Effect<unknown, unknown>).pipe(
              Effect.tap((value) => Effect.sync(() => { entry.ok = value ?? null; })),
              Effect.tapCause((cause) => Effect.sync(() => { try { bad(Cause.squash(cause)); } catch { /* recorded */ } })),
            );
          }
          return r instanceof Promise ? r.then(ok, bad) : ok(r);
        } catch (e) {
          return bad(e);
        }
      };
    },
  });

  /** Outbound dependencies. A test may also set one on `ctx` later, so `ctx` gets an accessor that wraps whatever it is given. */
  const OUTBOUND = ["github", "issueFiler", "pullReader", "autoReview", "contentSync"] as const;
  const wrappedBy = new WeakMap<object, unknown>();
  const watched = (dep: string, target: Any): Any => {
    if (!target || wrappedBy.has(target)) return target;
    const s = spy(dep, target);
    wrappedBy.set(s, target);
    return s;
  };
  const random = deps.random ?? Math.random;
  const app = create({
    ...deps,
    ...Object.fromEntries(OUTBOUND.filter((k) => deps[k]).map((k) => [k, watched(k, deps[k])])),
    random: () => { const r = random(); randoms.push(r); return r; },
  });
  const { ctx } = app;
  for (const k of OUTBOUND) {
    let value = ctx[k];
    Object.defineProperty(ctx, k, { configurable: true, enumerable: value !== undefined, get: () => value, set: (v) => {
      value = watched(k, v);
      Object.defineProperty(ctx, k, { enumerable: v !== undefined });
    } });
  }
  /** Tables, indexes and triggers: a test may drop a table, or add a trigger that makes a write fail. */
  const schema = () => plain(["sqlite_master", "sqlite_temp_master"].flatMap((m) =>
    ctx.db.prepare(`SELECT type, name, tbl_name AS "table", sql, ${m === "sqlite_temp_master" ? 1 : 0} AS temp FROM ${m} WHERE sql IS NOT NULL ORDER BY name`).all()));
  const seen: Record<string, string> = { schema: schema() };
  let before: Record<string, string> = {};
  const save = () => writeFileSync(join(OUT, `${id}.jsonl.gz`), gzipSync(lines.join("\n")));

  const contextState = (): Row => ({
    config: ctx.config, secrets: ctx.secrets, policy: ctx.policy, governance: ctx.governance,
    repo: ctx.repo && (ctx.repo.tasks.length > BIG_REPO ? { real: true } : ctx.repo), repoRoot: ctx.repoRoot,
    flags: {
      autoReview: ctx.autoReview && { functionName: ctx.autoReview.functionName, model: ctx.autoReview.model, limits: ctx.autoReview.limits, maxInFlight: ctx.autoReview.maxInFlight },
      autoReviewGate: ctx.autoReviewGate, issueFilerAbsence: ctx.issueFilerAbsence, contentSync: Boolean(ctx.contentSync), pullReader: Boolean(ctx.pullReader),
      issueFiler: Boolean(ctx.issueFiler), startedAt: ctx.startedAt,
    },
  });

  /** Parts of the state that changed since the last step without a request (the test did it). */
  const changes = (): Row => {
    const out: Row = {};
    for (const [k, v] of Object.entries(contextState())) {
      const json = plain(v) ?? "null";
      if (seen[k] !== json) {
        seen[k] = json;
        out[k] = JSON.parse(json);
      }
    }
    const objects = schema();
    if (seen.schema !== objects) out.schema = JSON.parse(seen.schema = objects);
    const now = tables(ctx.db);
    const db: Row = {};
    for (const [t, rows] of Object.entries(now)) if (before[t] !== rows) db[t] = JSON.parse(rows);
    if (Object.keys(db).length) out.db = db;
    before = now;
    return out;
  };

  /** State changes of a call that was not recorded: the next step has to bring them. */
  let carried: Row = {};
  const begin = () => {
    const step = `${id}/${lines.length}`;
    const now = changes();
    const pre: Row = { ...carried, ...now };
    if (carried.db || now.db) pre.db = { ...(carried.db as Row), ...(now.db as Row) };
    carried = {};
    calls = [];
    randoms = [];
    const at = ctx.now().getTime();
    enter(step);
    return { test, step, at, pre };
  };
  const finish = (head: Row, drawn: number, what: Row) => {
    const after = tables(ctx.db);
    const post: Row = {};
    for (const [t, rows] of Object.entries(after)) if (before[t] !== rows) post[t] = JSON.parse(rows);
    before = after;
    // What an import read from disk: many tests import a directory that no longer exists afterwards.
    const loaded: Row = {};
    for (const [k, v] of Object.entries(contextState())) {
      const json = plain(v) ?? "null";
      if (seen[k] !== json) {
        seen[k] = json;
        loaded[k] = JSON.parse(json);
      }
    }
    lines.push(plain({ ...head, calls, randoms, drawn, ...what, ...(Object.keys(loaded).length ? { loaded } : {}), post }));
    save();
  };
  const text = (b: Buffer) => { const s = b.toString("utf8"); return Buffer.from(s, "utf8").equals(b) ? { text: s } : { base64: b.toString("base64") }; };

  const request = app.app.request.bind(app.app);
  const wrapped = async (input: Any, init?: RequestInit): Promise<Response> => {
    if (broken) return request(input, init);
    const req = input instanceof Request ? (init ? new Request(input, init) : input) : new Request(typeof input === "string" && input.startsWith("/") ? `http://localhost${input}` : input, { ...init, ...(init?.body instanceof ReadableStream ? { duplex: "half" } : {}) } as RequestInit);
    // Streams, aborts and overlapping requests are about the transport, which a replay one request at a time cannot show.
    if (active > 0 || init?.body instanceof ReadableStream || input instanceof Request && input.body && !init || (init?.signal ?? null)) {
      broken = active > 0 ? "overlapping requests" : "stream or signal";
      return request(input, init);
    }
    active++;
    try {
      const body = req.method === "GET" || req.method === "HEAD" ? null : Buffer.from(await req.clone().arrayBuffer());
      const head = begin();
      let res: Response, out: Buffer, drawn = 0;
      try {
        res = await request(req);
        out = Buffer.from(await res.clone().arrayBuffer());
      } finally {
        drawn = leave();
      }
      finish(head, drawn, {
        req: { method: req.method, path: req.url.replace("http://localhost", ""), headers: [...req.headers], body: body && text(body) },
        res: { status: res.status, headers: [...res.headers], body: text(out) },
      });
      return res;
    } finally {
      active--;
    }
  };

  /** A direct call `fn(ctx, ...args)` by the test. Recorded only if its arguments and result are plain data. */
  const direct = (name: string, fn: Any, self: unknown, args: unknown[]): unknown => {
    const given = args.slice(1).map((a) => (a && a === ctx.repo ? { $: "ctx.repo" } : encode(a)));
    if (broken || active > 0 || given.includes(OPAQUE)) return fn.apply(self, args);
    active++;
    const head = begin();
    const done = (what: Row | null) => {
      const drawn = leave();
      active--;
      // Unknown result: leave `before` as it is, and the next step records what changed as the test's own doing.
      if (what) finish(head, drawn, { call: { fn: name, args: given }, ...what });
      else carried = head.pre;
    };
    const ok = (value: unknown) => { const v = encode(value); done(v === OPAQUE ? null : { out: { ok: v } }); return value; };
    const bad = (e: unknown) => { done({ out: { err: { name: (e as Error)?.name, message: (e as Error)?.message, ...(e as object) } } }); throw e; };
    let r: unknown;
    try {
      r = fn.apply(self, args);
    } catch (e) {
      return bad(e);
    }
    return r instanceof Promise ? r.then(ok, bad) : ok(r);
  };
  owners.set(ctx, direct);
  app.app.request = wrapped;
  return app;
}
(globalThis as Any).__oracleRecord = record;
(globalThis as Any).__oracleWatch = watch;
