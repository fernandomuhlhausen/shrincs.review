// Task API (01 §6). createApp(deps) wires routes to the service modules.
import { Console, Deferred, Effect, Layer, Result } from "effect";
import { FindMyWay, HttpRouter, HttpServer, HttpServerRequest, HttpServerResponse } from "effect/http";
import { SqlClient } from "effect/sql";
import { HttpApiBuilder } from "effect/http-api";
import * as Accounts from "./http-accounts.ts";
import * as AdminWrites from "./http-admin-writes.ts";
import * as Catalog from "./http-catalog.ts";
import * as Community from "./http-community.ts";
import * as CommunityWrites from "./http-community-writes.ts";
import * as History from "./http-history.ts";
import * as Internal from "./http-internal.ts";
import * as Leases from "./http-leases.ts";
import * as LeaseWrites from "./http-lease-writes.ts";
import { misalignmentPublicReads, missionLayer } from "./http-graveyard-mission.ts";
import * as SessionWrites from "./http-session-writes.ts";
import { mutationLayer } from "./mutation-boundary.ts";
import { readPublicBoard } from "./board.ts";
import { runSqlRead, sqliteReadLayer } from "./sqlite-reads.ts";
import { BoardApi } from "./http-board.ts";
import { CurrentRequest, attemptSync, isLeaseDetailPath, readBody, requestPath, requiredPathParams, taskHandler, taskMiddleware, type TaskRequest } from "./http-boundary.ts";
import { authenticate, type Auth } from "./auth.ts";
import { makeCtx, type Ctx, type Deps } from "./context.ts";
import type { Db } from "./db.ts";
import { sweep, type LeaseRow } from "./leases.ts";
import { buildOpenTasksMap, checkTaskClaimability, searchOpenTasks, type SearchOpenTasksOptions } from "./issue-map.ts";
import { liveStatusBytes } from "./live-status.ts";
import { guardrailStats } from "./guardrail.ts";
import { queueView } from "./questions.ts";
import { personRow, syncException, throughput } from "./people.ts";
import { McpRuntime } from "./mcp/runtime.ts";
import { handleMcpEffect } from "./mcp/server.ts";
import { parseScope, watchItems, watchRss } from "./implementers.ts";
import { RateLimiter, WorkBudget } from "./ratelimit.ts";
import { INTAKE_CSP, readSnapshot, renderIntake } from "./snapshot.ts";
import { loadRepo } from "@shrincs/checker";
import { recordThroughputChanges } from "./people.ts";
import { ReadWorker, databaseFile } from "./read-workers.ts";
import { SNAPSHOT_TTL_MS, SnapshotService, acceptsGzip, type BuiltSnapshot } from "./snapshot-service.ts";
import { importRepo } from "./tasks.ts";
import { isSchnitzel } from "./throughput.ts";
import { ApiError, hmacHex, iso, notFound } from "./util.ts";

export { PUBLIC_BODY_LIMIT, INTERNAL_BODY_LIMIT } from "./http-boundary.ts";
/** `/healthz` probes one address may make: a health checker asks a few times a minute. */
const HEALTHZ_BURST = 20;
const HEALTHZ_PER_MINUTE = 60;
const CACHE_MS = 15_000;
const CACHE_MAX = 2_000;
export const CACHE_MAX_BYTES = 256 * 1024 * 1024;
/** Query parameters each cached public read uses; anything else is left out of the cache key (and ignored by handlers). */
const CACHE_PARAMS_BY_PATH = new Map<string, readonly string[]>([
  ["/api/v1/tasks", ["claimable", "kind", "state", "limit", "cursor"]],
  ["/api/v1/audit", ["after", "limit", "object", "op"]],
  ["/api/v1/misalignments", ["state"]],
  ["/api/v1/follow-ups", ["limit", "offset", "target"]],
  ["/api/v1/questions", ["target"]],
]);

/** Route path plus only the parameters this route reads, in a fixed order, so ignored query strings share one entry. */
const VALID_TASK_KINDS = new Set([
  "area-review", "finding-review", "object-review", "reproduce", "refute-attempt", "crosstest-vectors",
  "crosstest-adapter", "model-section", "proof-recheck", "proof-new", "statement-check", "lead-research",
  "explainer-module", "graph-curation", "triage", "baseline-update", "unsolicited-finding",
]);
const VALID_TASK_STATES = new Set([
  "proposed", "open", "backlog", "full", "awaiting-outcome", "done", "stale-baseline", "paused", "retired",
]);

export function cacheKey(path: string, query: URLSearchParams): string {
  const allowed = CACHE_PARAMS_BY_PATH.get(path);
  if (!allowed) return path;
  const parts: string[] = [];
  for (const p of allowed) {
    if (!query.has(p)) continue;
    let val = query.get(p) ?? "";
    if (path === "/api/v1/tasks") {
      if (p === "claimable") val = val === "true" || val === "1" ? "1" : "0";
      else if (p === "kind" && val && !VALID_TASK_KINDS.has(val)) val = "__none__";
      else if (p === "state" && val && !VALID_TASK_STATES.has(val)) val = "__none__";
    }
    parts.push(`${p}=${encodeURIComponent(val)}`);
  }
  return parts.length > 0 ? `${path}?${parts.join("&")}` : path;
}

interface SnapshotCacheEntry {
  readonly at: number;
  readonly bytes: number;
  readonly response: HttpServerResponse.HttpServerResponse;
}

/** Bounded LRU snapshot cache with entry count, byte budget, and expired-entry sweeping. */
export class SnapshotCache {
  private readonly entries = new Map<string, SnapshotCacheEntry>();
  private totalBytes = 0;
  private lastPruneAt = -Infinity;
  private readonly ttlMs: number;
  private readonly maxEntries: number;
  private readonly maxBytes: number;

  constructor(opts: { ttlMs?: number; maxEntries?: number; maxBytes?: number } = {}) {
    this.ttlMs = opts.ttlMs ?? CACHE_MS;
    this.maxEntries = opts.maxEntries ?? CACHE_MAX;
    this.maxBytes = opts.maxBytes ?? CACHE_MAX_BYTES;
  }

  keys() { return this.entries.keys(); }

  get size(): number {
    return this.entries.size;
  }

  get bytes(): number {
    return this.totalBytes;
  }

  private remove(key: string, entry: SnapshotCacheEntry): void {
    this.entries.delete(key);
    this.totalBytes -= entry.bytes;
  }

  pruneExpired(now: number): void {
    this.lastPruneAt = now;
    for (const [key, entry] of this.entries) {
      if (now - entry.at >= this.ttlMs) this.remove(key, entry);
    }
  }

  get(key: string, now: number): { response: HttpServerResponse.HttpServerResponse; remaining: number } | undefined {
    if (this.entries.size > 0 && Math.abs(now - this.lastPruneAt) >= 1_000) this.pruneExpired(now);
    const hit = this.entries.get(key);
    if (!hit) return undefined;
    this.remove(key, hit); // re-inserted below (fresh) or dropped (stale): Map order stays least-recently-used first
    const remaining = this.ttlMs - (now - hit.at);
    if (remaining <= 0) return undefined;
    this.entries.set(key, hit);
    this.totalBytes += hit.bytes;
    return { response: hit.response, remaining };
  }

  set(key: string, response: HttpServerResponse.HttpServerResponse, bytes: number, now: number): void {
    this.pruneExpired(now);
    const prev = this.entries.get(key);
    if (prev) this.remove(key, prev);
    if (this.maxEntries <= 0 || bytes > this.maxBytes) return;
    while (this.entries.size >= this.maxEntries || this.totalBytes + bytes > this.maxBytes) {
      const oldest = this.entries.entries().next().value;
      if (!oldest) break;
      this.remove(oldest[0], oldest[1]);
    }
    this.entries.set(key, { at: now, bytes, response });
    this.totalBytes += bytes;
  }
}

type SnapshotEntry = { at: number; response: HttpServerResponse.HttpServerResponse };

function snapshotBytes(key: string, { response: { body } }: SnapshotEntry): number {
  // Charge the whole backing buffer (even for a view) and two bytes per JS code unit.
  if (body._tag !== "Raw" || !(body.body instanceof Uint8Array)) return Infinity;
  return key.length * 2 + body.body.buffer.byteLength;
}

export function storeSnapshot(cache: SnapshotCache, key: string, entry: SnapshotEntry): void {
  cache.set(key, entry.response, snapshotBytes(key, entry), entry.at);
}

const SHARED_BODY_MIN_BYTES = 1 << 20;
const SHARED_BODY_CHUNK_BYTES = 256 << 10;

/**
 * `response` with a large buffered body sent as slices of that one buffer, read as the client accepts them. Bun copies
 * a buffer body for every response: 150 clients asking for the 131 MB snapshot at once needed 20 GB, and the API was
 * OOM-killed every 15 minutes (2026-12-15). Each call returns a new stream, so call it once per request.
 */
export function shareLargeBody(response: HttpServerResponse.HttpServerResponse): HttpServerResponse.HttpServerResponse {
  if (response.body._tag !== "Raw" || !(response.body.body instanceof Uint8Array)) return response;
  const bytes = response.body.body;
  if (bytes.byteLength < SHARED_BODY_MIN_BYTES) return response;
  let at = 0;
  const stream = new ReadableStream<Uint8Array>({
    pull(controller) {
      controller.enqueue(bytes.subarray(at, at + SHARED_BODY_CHUNK_BYTES));
      at += SHARED_BODY_CHUNK_BYTES;
      if (at >= bytes.byteLength) controller.close();
    },
  }, { highWaterMark: 1 });
  return HttpServerResponse.raw(stream, {
    status: response.status, headers: { ...response.headers, "content-length": String(bytes.byteLength) }, contentType: "application/json",
  });
}

function snapshotResponse(s: BuiltSnapshot, acceptEncoding: string | undefined, now: number): HttpServerResponse.HttpServerResponse {
  const gzip = acceptsGzip(acceptEncoding);
  const maxAge = Math.max(0, Math.floor((SNAPSHOT_TTL_MS - (now - s.builtAtMs)) / 1000));
  return shareLargeBody(HttpServerResponse.raw(gzip ? s.gzip : s.raw, {
    status: 200, contentType: "application/json",
    headers: { "cache-control": `public, max-age=${maxAge}`, vary: "Accept-Encoding", ...(gzip ? { "content-encoding": "gzip" } : {}) },
  }));
}

/** Bun otherwise adds a charset to the JSON content type. */
function jsonResponse(body: unknown, init: ResponseInit = {}): Response {
  const headers = new Headers(init.headers);
  headers.set("Content-Type", "application/json");
  return Response.json(body, { ...init, headers });
}

export interface App {
  app: {
    fetch: (request: Request) => Promise<Response>;
    request: (input: string | URL | Request, init?: RequestInit) => Promise<Response>;
    ready: () => Promise<void>;
    abortRequests: () => void;
    dispose: () => Promise<void>;
  };
  ctx: Ctx;
  limiter: RateLimiter;
  sweep: (now?: Date) => { expired: string[] };
  /**
   * Whether a `/healthz` probe from this address is within its rate. `/healthz` is answered before the app and reads
   * SQLite, so through the CDN it needs the per-address limit every other public path has. A probe with no
   * `X-Forwarded-For` did not come through the CDN (the host's own check) and is never limited.
   */
  healthzAllowed: (headers: Headers) => boolean;
}

/**
 * True when `bootSha` is an older commit that `content.sync` already moved past in this SQLite DB, so startup import
 * must not run `settleLedger` against the older snapshot and post false reversals before `contentSync` catches up.
 */
function isSupersededBootSha(db: Db, bootSha: string | null | undefined): boolean {
  if (!bootSha) return false;
  return runSqlRead(
    db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      const [latest] = yield* sql<{ object: string }>`
        SELECT object FROM audit WHERE op = 'content.sync' AND new_state = 'imported' ORDER BY seq DESC LIMIT 1
      `;
      if (!latest || latest.object === bootSha) return false;
      const [seen] = yield* sql<{ x: number }>`
        SELECT 1 AS x FROM audit WHERE op = 'content.sync' AND new_state = 'imported' AND (object = ${bootSha} OR prior_state = ${bootSha}) LIMIT 1
      `;
      return Boolean(seen);
    }),
  );
}

export function createApp(deps: Deps): App {
  const ctx = makeCtx(deps);
  if (deps.skipStartupImport && deps.repo) {
    ctx.repo = deps.repo;
  } else {
    importRepo(ctx, "startup", "system:import", deps.repo ?? loadRepo(ctx.repoRoot, undefined, deps.recordCache), {
      settle: !deps.contentSync && !isSupersededBootSha(ctx.db, deps.bootSha),
    });
  }
  const ipLimiter = new RateLimiter();
  const mcpWork = new WorkBudget();
  const limiter = new RateLimiter();
  const cache = new SnapshotCache();
  const getRates = () => ctx.policy.rates as unknown as Record<string, number>;

  const nowMs = () => ctx.now().getTime();
  /** Collapse IPv6 addresses to their /64 prefix so one host allocation cannot rotate host bits past per-address limits. */
  const normalizeAddr = (raw: string): string => {
    const clean = raw.replace(/^\[|\]$/g, "").split("%")[0] ?? raw;
    if (!clean.includes(":")) return clean;
    // An IPv4-mapped address keeps its own key; without this every one of them would share the all-zero /64.
    const mapped = /^(?:0{0,4}:){0,5}:?ffff:(\d{1,3}(?:\.\d{1,3}){3})$/i.exec(clean);
    if (mapped) return mapped[1] as string;
    const [head, tail] = clean.split("::");
    const left = head ? head.split(":").filter(Boolean) : [];
    const right = tail ? tail.split(":").filter(Boolean) : [];
    const missing = Math.max(0, 8 - left.length - right.length);
    const full = [...left, ...Array<string>(missing).fill("0"), ...right].slice(0, 4).map((g) => g.padStart(4, "0").toLowerCase());
    return `${full.join(":")}::/64`;
  };
  const addrKeyOf = (forwardedFor: string | undefined): string => {
    // Key on the LAST X-Forwarded-For hop: CloudFront appends the real viewer address to it, and every earlier hop is
    // viewer-controlled. Keying on the last XFF hop is defence in depth (IPv6 normalized to /64).
    const xff = (forwardedFor ?? "").split(",").map((x) => x.trim()).filter(Boolean);
    const raw = normalizeAddr(xff[xff.length - 1] || "unknown");
    return hmacHex(ctx.secrets.addressHashKey, raw).slice(0, 32); // keyed hash only (REQ-1318)
  };
  const addrKey = (c: Pick<TaskRequest, "headers">): string => addrKeyOf(c.headers["x-forwarded-for"]);

  function requireAuth(c: TaskRequest): Auth {
    const a = authenticate(ctx, c.headers.authorization, c.headers.cookie);
    if (!a) throw new ApiError("unauthenticated");
    // ADR 0019: an exception that expired (or was granted) since the last refresh takes effect on the next call.
    const p = personRow(ctx, a.person);
    if (p) syncException(ctx, p, "auth-sync");
    return a;
  }

  /** A per-person rate limit: the resolved tier and profile default, so T4/T5/M tier rates apply without a profile (ADR 0020). */
  function personLimit(person: number, key: "contributor_mutations_per_minute" | "next_task_min_interval_seconds", fallback: number): number {
    const p = personRow(ctx, person);
    const th = p ? throughput(ctx, p) : null;
    return th ? (th.limits[key] ?? fallback) : fallback;
  }

  function isSchnitzelBearer(authorization: string | undefined): boolean {
    if (!authorization) return false;
    const a = authenticate(ctx, authorization, undefined);
    return Boolean(a && a.session.role !== "orchestrator" && isSchnitzel(a.person, ctx));
  }

  function publicRead(c: Pick<TaskRequest, "headers">): void {
    if (isSchnitzelBearer(c.headers.authorization)) return;
    ipLimiter.take(`read:${addrKey(c)}`, getRates().public_burst ?? 30, (getRates().public_reads_per_minute ?? 120) / 60_000, nowMs(), "public-reads");
  }

  /** Unauthenticated routes outside publicRead (OAuth start, HMAC-gated internal calls): per-address bucket. */
  function unauthCall(c: TaskRequest, kind: string): void {
    const perMin = getRates()[`${kind}_per_minute_per_address`] ?? 60;
    ipLimiter.take(`${kind}:${addrKey(c)}`, perMin, perMin / 60_000, nowMs(), `${kind.replace(/_/g, "-")}-per-address`);
  }

  const dbPath = deps.readWorkers ? databaseFile(deps.db) : null;
  const startWorker = (name: string) => new ReadWorker(ctx, {
    dbPath: dbPath!, ...deps.readWorkers!,
    onFailure: (reason) => {
      try {
        (deps.console ?? console).log(`ALERT api-worker-failed ${JSON.stringify({ stage: `read-${name}`, error: reason })}`);
      } catch {
        // A broken console must not fail the request.
      }
    },
  }, (people) => {
    try {
      recordThroughputChanges(ctx, people);
    } catch {
      // The next read that sees the change reports it again.
    }
  });
  // Two, so that a snapshot build never delays an MCP search.
  const snapshotWorker = dbPath ? startWorker("snapshot") : null;
  const toolWorker = dbPath ? startWorker("mcp") : null;
  if (toolWorker) ctx.toolWorker = toolWorker;
  const snapshotService = snapshotWorker ? new SnapshotService((now) => snapshotWorker.snapshot(now), nowMs) : null;

  /** Public reads are served from a 15 s snapshot cache (REQ-604): bounded LRU, stale entries dropped on access. */
  const inFlightSnapshots = new Map<string, Deferred.Deferred<HttpServerResponse.HttpServerResponse, unknown>>();
  const snapshotCache = HttpRouter.middleware((next) => Effect.gen(function*() {
    const c = yield* HttpServerRequest.HttpServerRequest;
    const { pathname, searchParams: query } = new URL(c.originalUrl);
    const path = requestPath(pathname);
    if (path === "/api/v1/leases" && query.get("include_grace") === "1") return yield* next;
    publicRead(c);
    // A single-lease read always reflects the latest write; the list and every other public read stay cached (REQ-604).
    if (isLeaseDetailPath(path)) return yield* next;
    if (snapshotService && path === "/api/v1/snapshot") {
      const ready = yield* Effect.tryPromise(() => snapshotService.get()).pipe(Effect.option);
      if (ready._tag === "Some") return snapshotResponse(ready.value, c.headers["accept-encoding"], nowMs());
      // No worker and nothing to serve: build it here, as without workers.
    }
    const key = cacheKey(path, query);
    const hit = cache.get(key, nowMs());
    if (hit) return shareLargeBody(HttpServerResponse.setHeader(hit.response, "Cache-Control", `public, max-age=${Math.floor(hit.remaining / 1000)}`));
    const pending = inFlightSnapshots.get(key);
    if (pending) return shareLargeBody(yield* Deferred.await(pending));
    const deferred = yield* Deferred.make<HttpServerResponse.HttpServerResponse, unknown>();
    inFlightSnapshots.set(key, deferred);
    return yield* next.pipe(
      Effect.map((result) => {
        // Cache only the encoded JSON, never a one-shot stream or the per-request headers.
        if (result.body._tag !== "Uint8Array") return result;
        const response = HttpServerResponse.raw(result.body.body, { status: result.status, contentType: "application/json" });
        storeSnapshot(cache, key, { at: nowMs(), response });
        return HttpServerResponse.setHeader(response, "Cache-Control", "public, max-age=15");
      }),
      Effect.onExit((exit) => Effect.sync(() => { inFlightSnapshots.delete(key); }).pipe(
        Effect.andThen(Deferred.done(deferred, exit)),
      )),
      // Last: waiters share the buffered response, and each request sends its own stream over it.
      Effect.map(shareLargeBody),
    );
  })).layer;

  const shutdown = new AbortController();
  interface WebHandler {
    readonly handler: (request: Request) => Promise<Response>;
    readonly ready: () => Promise<void>;
    readonly dispose: () => Promise<void>;
  }
  let webHandler: WebHandler | undefined;

  function ensureWebHandler(): WebHandler {
    if (webHandler) return webHandler;
    const env = { ctx, limiter, getRates, nowMs, addrKey, unauthCall, requireAuth, personLimit };
    const writes = Layer.mergeAll(
      SessionWrites.layer(env), LeaseWrites.layer(env), CommunityWrites.layer(ctx), AdminWrites.layer(env), missionLayer(env),
    ).pipe(Layer.provide(mutationLayer(env)));

    // ---- public reads ----------------------------------------------------------------------------
    const board = HttpApiBuilder.layer(BoardApi).pipe(
      Layer.provide(HttpApiBuilder.group(BoardApi, "board", (handlers) => Effect.gen(function* () {
        const sql = yield* SqlClient.SqlClient;
        const read = readPublicBoard(ctx).pipe(Effect.provideService(SqlClient.SqlClient, sql), Effect.orDie);
        return handlers.handle("read", () => read);
      }))),
    );
    const snapshots = Layer.mergeAll(
      board,
      HttpApiBuilder.layer(Catalog.api).pipe(Layer.provide(Catalog.layer(ctx))),
      HttpApiBuilder.layer(Community.api).pipe(Layer.provide(Community.layer(ctx))),
      HttpApiBuilder.layer(History.api).pipe(Layer.provide(History.layer(ctx))),
      HttpApiBuilder.layer(Leases.api).pipe(Layer.provide(Leases.layer(ctx, (c) => unauthCall(c, "internal")))),
      HttpRouter.add("GET", "/api/v1/questions/queue", Effect.sync(() => HttpServerResponse.jsonUnsafe({ generated_at: iso(ctx.now()), ...queueView(ctx) }))),
      HttpRouter.add("GET", "/api/v1/guardrails", Effect.sync(() => HttpServerResponse.jsonUnsafe({ generated_at: iso(ctx.now()), ...guardrailStats(ctx) }))),
      misalignmentPublicReads(ctx),
      HttpRouter.use((router) => Effect.gen(function* () {
        const sql = yield* SqlClient.SqlClient;
        return yield* router.add("GET", "/api/v1/snapshot", readSnapshot(ctx).pipe(
          Effect.provideService(SqlClient.SqlClient, sql),
          Effect.orDie,
          Effect.map((snapshot) => HttpServerResponse.jsonUnsafe(snapshot)),
        ));
      })),
    ).pipe(Layer.provide((deps.sqliteReadLayer ?? sqliteReadLayer)(ctx.db)), Layer.provide(snapshotCache));
    const accounts = HttpApiBuilder.layer(Accounts.api).pipe(Layer.provide(Accounts.layer(ctx, requireAuth)));
    const watch = taskHandler((c) => {
      publicRead(c);
      const scope = parseScope(c.query.get("scope") ?? undefined);
      const items = watchItems(ctx, scope);
      if (c.query.get("format") === "rss") {
        return new Response(watchRss(ctx.config.siteOrigin, scope, items), { headers: { "Content-Type": "application/rss+xml; charset=utf-8", "Cache-Control": "public, max-age=60" } });
      }
      return jsonResponse({ generated_at: iso(ctx.now()), scope, items }, { headers: { "Cache-Control": "public, max-age=60" } });
    });

    // ---- MCP (ADRs 0029, 0041): public reads and bearer-only questions and bug filing ----------------
    function rpcError(status: number, code: number, message: string, retryAfter?: number) {
      const headers = new Headers({ "Cache-Control": "no-store" });
      if (retryAfter !== undefined) headers.set("Retry-After", String(retryAfter));
      if (status === 405) headers.set("Allow", "POST");
      const data = retryAfter === undefined ? undefined : { retry_after: retryAfter };
      return jsonResponse({ jsonrpc: "2.0", id: null, error: { code, message, data } }, { status, headers });
    }
    const mcp = Effect.gen(function* () {
      const c = yield* CurrentRequest;
      const body = yield* attemptSync(() => {
        // The shared public-read bucket and a dedicated per-address MCP bucket (policy/rates.yaml mcp_*).
        // Schnitzel's authenticated bearer bypasses both per-IP buckets for swarm throughput.
        if (!isSchnitzelBearer(c.headers.authorization)) {
          publicRead(c);
          const perMin = getRates().mcp_calls_per_minute_per_address ?? 60;
          ipLimiter.take(`mcp:${addrKey(c)}`, getRates().mcp_burst ?? 20, perMin / 60_000, nowMs(), "mcp-calls-per-address");
        }
      }).pipe(
        Effect.andThen(() => readBody(c, getRates().mcp_body_limit_bytes ?? 131_072)),
        Effect.result,
      );
      if (Result.isFailure(body)) {
        const e = body.failure;
        return rpcError(e.httpStatus, -32000, e.message, e.retryAfter);
      }
      let parsed: unknown;
      try {
        parsed = JSON.parse(body.success);
      } catch {
        return rpcError(400, -32700, "parse error: body must be JSON");
      }
      if (Array.isArray(parsed)) {
        return rpcError(400, -32600, "invalid request: JSON-RPC batch arrays are not supported");
      }
      // ask_question and report_bug write only with a bearer (agent session); cookies are not accepted here.
      const mcpAuth = authenticate(ctx, c.headers.authorization, undefined);
      // Calls without a session share one allowance of working time: a search works on the whole corpus, on
      // a thread every other call needs, and the per-address buckets do not bound many addresses together.
      const workBurst = getRates().mcp_anonymous_work_burst_ms ?? 10_000;
      const workShare = getRates().mcp_anonymous_work_share ?? 0.5;
      const started = performance.now();
      let notCharged = 0;
      if (!mcpAuth) {
        const wait = mcpWork.retryAfter(workBurst, workShare, started);
        if (wait > 0) return rpcError(429, -32000, "rate-limited: mcp-anonymous-work (sign in for your own allowance)", wait);
      }
      const res = yield* handleMcpEffect(ctx, c.request, parsed, {
        person: mcpAuth && mcpAuth.session.role !== "orchestrator" ? mcpAuth.person : null,
        requestId: c.requestId,
        // Waiting for a read worker keeps no thread busy: charge the work it did for this call instead.
        onWorker: (waited, worked) => { notCharged += Math.max(0, waited - worked); },
        takeWrite: () => {
          if (mcpAuth && !isSchnitzel(mcpAuth.person, ctx)) {
            const perMin = personLimit(mcpAuth.person, "contributor_mutations_per_minute", getRates().contributor_mutations_per_minute ?? 30);
            limiter.take(`mut:${mcpAuth.person}`, perMin, perMin / 60_000, nowMs(), "contributor-mutations");
          }
        },
      });
      if (!mcpAuth) {
        const ended = performance.now();
        mcpWork.charge(ended - started - notCharged, workBurst, workShare, ended);
      }
      const out = new Response(res.body, res);
      out.headers.set("Cache-Control", "no-store");
      return out;
    }).pipe(
      Effect.map((response) => HttpServerResponse.raw(response, { status: response.status })),
      Effect.provideService(McpRuntime.Service, McpRuntime.live),
      // Join a started report_bug through its last SQLite write, even after a disconnect.
      Effect.uninterruptible,
    );
    // Stateless server: no SSE stream (GET) and no sessions to delete (DELETE). 405 per the Streamable HTTP transport.
    const mcpMethodError = taskHandler(() => rpcError(405, -32000, "method not allowed: POST JSON-RPC messages to this endpoint"));

    // ---- intake HTML fallback (REQ-1211) ---------------------------------------------------------------
    // CloudFront's origin-group fallback forwards the URI its viewer function already rewrote for S3
    // (`/findings/<id>/index.html`), so the API accepts that form and the trailing-slash form too.
    const intake = taskHandler((c, { id }) => {
      publicRead(c);
      const r = renderIntake(ctx, id!);
      return new Response(r.html, { status: r.status, headers: {
        "Content-Type": "text/html; charset=UTF-8",
        "Content-Security-Policy": INTAKE_CSP,
        "X-Robots-Tag": "noindex, nofollow",
        "Strict-Transport-Security": "max-age=63072000; includeSubDomains",
        "Cache-Control": "public, max-age=60",
      } });
    });
    const liveStatus = taskHandler((c) => {
      publicRead(c);
      return new Response(liveStatusBytes(ctx), {
        headers: { "Content-Type": "application/json", "Cache-Control": "no-store" },
      });
    });
    const optionalPerson = (c: TaskRequest): number | null => {
      const a = authenticate(ctx, c.headers.authorization, c.headers.cookie);
      if (!a || a.session.role === "orchestrator") return null;
      const p = personRow(ctx, a.person);
      if (p) syncException(ctx, p, "auth-sync");
      return a.person;
    };
    const parseListParam = (q: URLSearchParams, name: string): string[] | null => {
      const all = q.getAll(name).flatMap((v) => v.split(",")).map((s) => s.trim()).filter(Boolean);
      return all.length > 0 ? all : null;
    };
    const tasksMapRoute = taskHandler((c) => {
      publicRead(c);
      const personId = optionalPerson(c);
      const body = buildOpenTasksMap(ctx, {
        personId,
        model: c.query.get("model"),
        tools: parseListParam(c.query, "tools") ?? parseListParam(c.query, "tool"),
        tracks: parseListParam(c.query, "tracks") ?? parseListParam(c.query, "track"),
        viewerSeed: personId !== null ? `u${personId}` : addrKey(c),
      });
      return jsonResponse(body, { headers: { "Cache-Control": "no-store", Vary: "Authorization, Cookie" } });
    });
    const tasksSearchRoute = taskHandler((c) => {
      publicRead(c);
      const personId = optionalPerson(c);
      const rawStatus = c.query.get("status");
      const allowedStatuses = new Set(["available", "reserved", "leased", "queue-window", "all"]);
      if (rawStatus && !allowedStatuses.has(rawStatus)) {
        throw new ApiError("invalid-input", "status: must be available | reserved | leased | queue-window | all");
      }
      const rawLimit = c.query.get("limit");
      let limit: number | undefined;
      if (rawLimit !== null && rawLimit !== "") {
        const n = Number(rawLimit);
        if (!Number.isInteger(n) || n < 1 || n > 50) throw new ApiError("invalid-input", "limit: integer 1..50");
        limit = n;
      }
      const availParam = c.query.get("available_only");
      const eligParam = c.query.get("eligible_only");
      const body = searchOpenTasks(ctx, {
        personId,
        q: c.query.get("q"),
        area: c.query.get("area"),
        stratum: c.query.get("stratum"),
        sublayer: c.query.get("sublayer"),
        topic: c.query.get("topic"),
        target: c.query.get("target"),
        pin: c.query.get("pin"),
        kind: c.query.get("kind"),
        track: c.query.get("track"),
        tool: c.query.get("tool"),
        tools: parseListParam(c.query, "tools"),
        tracks: parseListParam(c.query, "tracks"),
        model: c.query.get("model"),
        status: (rawStatus as SearchOpenTasksOptions["status"]) ?? null,
        ...(availParam !== null ? { available_only: availParam !== "false" && availParam !== "0" } : {}),
        ...(eligParam !== null ? { eligible_only: eligParam === "true" || eligParam === "1" } : {}),
        ...(limit !== undefined ? { limit } : {}),
        cursor: c.query.get("cursor"),
        viewerSeed: c.query.get("seed") || (personId !== null ? `u${personId}` : addrKey(c)),
      });
      return jsonResponse(body, { headers: { "Cache-Control": "no-store", Vary: "Authorization, Cookie" } });
    });
    const taskClaimabilityRoute = taskHandler((c, { id }) => {
      publicRead(c);
      const personId = optionalPerson(c);
      const body = checkTaskClaimability(ctx, id!, {
        personId,
        model: c.query.get("model"),
        tools: parseListParam(c.query, "tools") ?? parseListParam(c.query, "tool"),
        tracks: parseListParam(c.query, "tracks") ?? parseListParam(c.query, "track"),
        viewerSeed: personId !== null ? `u${personId}` : addrKey(c),
      });
      if (!body) throw notFound("task");
      return jsonResponse(body, { headers: { "Cache-Control": "no-store", Vary: "Authorization, Cookie" } });
    });
    const publicRoutes = HttpRouter.addAll([
      HttpRouter.route("GET", "/api/v1/status/live", liveStatus),
      HttpRouter.route("GET", "/api/v1/tasks/map", tasksMapRoute),
      HttpRouter.route("GET", "/api/v1/tasks/search", tasksSearchRoute),
      HttpRouter.route("GET", "/api/v1/tasks/:id/claimability", taskClaimabilityRoute),
      HttpRouter.route("GET", "/api/v1/implementer/watch", watch),
      HttpRouter.route("POST", "/api/v1/mcp", mcp),
      ...(["GET", "DELETE", "PUT", "PATCH"] as const).map((method) => HttpRouter.route(method, "/api/v1/mcp", mcpMethodError)),
      HttpRouter.route("GET", "/findings/:id", intake),
      HttpRouter.route("GET", "/findings/:id/", intake),
      HttpRouter.route("GET", "/findings/:id/index.html", intake),
    ]);

    const routes = Layer.mergeAll(
      snapshots, accounts, publicRoutes, writes, Internal.layer(ctx),
    ).pipe(
      Layer.provide(HttpServer.layerServices),
      Layer.provide(requiredPathParams),
      Layer.provide(taskMiddleware((c) => unauthCall(c, "internal"), ctx.shutdownSignal ? AbortSignal.any([shutdown.signal, ctx.shutdownSignal]) : shutdown.signal)),
    );
    webHandler = HttpRouter.toWebHandler(routes, {
      disableLogger: true,
      routerConfig: { ...FindMyWay.strictConfig, decodeStaticPath: true, maxParamLength: Infinity },
      ...(deps.console ? { middleware: Effect.provideService(Console.Console, deps.console) } : {}),
    }) as WebHandler;
    return webHandler;
  }

  if (!deps.lazyRouter) ensureWebHandler();

  const app: App["app"] = {
    fetch(request) {
      return ensureWebHandler().handler(request);
    },
    request(input, init) {
      const handler = ensureWebHandler().handler;
      if (input instanceof Request) return handler(init ? new Request(input, init) : input);
      const url = typeof input === "string" && input.startsWith("/") ? `http://localhost${input}` : new URL(input, "http://localhost");
      return handler(new Request(url, init));
    },
    ready() {
      // Load the content in the workers now, so the first requests do not wait for it.
      for (const worker of [snapshotWorker, toolWorker]) {
        try { worker?.refresh(); } catch { /* requests fall back to this thread */ }
      }
      return ensureWebHandler().ready();
    },
    abortRequests: () => shutdown.abort(),
    async dispose() {
      await Promise.all([snapshotWorker?.dispose(), toolWorker?.dispose()]);
      if (webHandler) await webHandler.dispose();
    },
  };

  const healthzAllowed = (headers: Headers): boolean => {
    const xff = headers.get("x-forwarded-for");
    if (!xff) return true;
    try {
      ipLimiter.take(`healthz:${addrKeyOf(xff)}`, HEALTHZ_BURST, HEALTHZ_PER_MINUTE / 60_000, nowMs(), "healthz");
      return true;
    } catch {
      return false;
    }
  };
  return { app, ctx, limiter, sweep: (now?: Date) => sweep(ctx, now ?? ctx.now()), healthzAllowed };
}

export type { LeaseRow };
