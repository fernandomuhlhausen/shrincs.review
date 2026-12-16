// Auto-review on a real content tree: import, backfill, then passes of dispatch with a result for every second job, confirm,
// clear and retry, and one settlement at the end. reviews.rs does the same with the Rust API: the outputs (which hold a hash
// of every payload sent) must be equal, and imports.py compares the databases.
//
//   bun reviews.ts WORKTREE TREES OUT TREE PASSES
import crypto, { createHash } from "node:crypto";
import { mkdirSync, rmSync } from "node:fs";
import { plugin } from "bun";

const [root, trees, out, tree, passText] = process.argv.slice(2) as [string, string, string, string, string];
let step = "", draws = 0, randoms = 0;
const bytes = (n: number) => {
  const i = draws++;
  return Buffer.concat(Array.from({ length: Math.ceil(n / 32) || 1 }, (_, b) => createHash("sha256").update(`${step}:${i}:${b}`).digest())).subarray(0, n);
};
const mutable = crypto as unknown as Record<string, unknown>;
mutable.randomBytes = (n: number) => bytes(n);
mutable.randomUUID = () => {
  const b = bytes(16);
  b[6] = (b[6]! & 0x0f) | 0x40;
  b[8] = (b[8]! & 0x3f) | 0x80;
  return b.toString("hex").replace(/^(.{8})(.{4})(.{4})(.{4})/, "$1-$2-$3-$4-");
};
// Bun keeps the named imports of a built-in module when a property of it changes, so the API's files that draw random
// bytes get this object instead of the import, in memory only.
(globalThis as Record<string, unknown>).fixedCrypto = { ...crypto, ...mutable };
plugin({ name: "fixed-random", setup: (b) => void b.onLoad({ filter: /\/(api\/src\/(autoreview|util)|checker\/src\/envelope)\.ts$/ }, async ({ path }) => {
  const text = await Bun.file(path).text();
  const contents = text.replace(/^import \{([^}]*)\} from "node:crypto";$/m, "const {$1} = (globalThis as any).fixedCrypto;");
  if (contents === text) throw new Error(`${path}: no import of node:crypto`);
  return { contents, loader: "ts" };
}) });
const random = () => createHash("sha256").update(`${step}:r:${randoms++}`).digest().readUIntBE(0, 6) / 2 ** 48;

const { makeCtx, defaultConfig } = await import(`${root}/api/src/context.ts`);
const { openDb } = await import(`${root}/api/src/db.ts`);
const { loadRepo, loadPolicy } = await import(`${root}/checker/src/index.ts`);
const { importRepo } = await import(`${root}/api/src/tasks.ts`);
const AR = await import(`${root}/api/src/autoreview.ts`);

mkdirSync(out, { recursive: true });
const file = `${out}/ts.db`;
for (const end of ["", "-wal", "-shm"]) rmSync(file + end, { force: true });
const db = openDb(file);
let now = Date.parse("2026-12-15T22:00:00.000Z");
const jobs: any[] = [];
const say = (v: unknown) => console.log(JSON.stringify(v));
const ctx = makeCtx({
  db, clock: { now: () => new Date(now) }, random, repoRoot: `${trees}/t${tree}`, config: defaultConfig(), secrets: { internalHmacKey: "k", addressHashKey: "k", botRequestKey: "k" }, github: {},
  autoReview: {
    functionName: "f", model: "m", maxInFlight: 40, scheduleResettle: () => {}, log: (l: string) => say(l),
    invoke: async (_: string, p: any) => { jobs.push(p); const text = JSON.stringify(p); say([p.object, text.length, createHash("sha256").update(text).digest("hex")]); },
  },
} as never);
ctx.policy = loadPolicy(ctx.repoRoot);
const begin = (s: string) => { step = s; draws = randoms = 0; };
begin("import");
importRepo(ctx, "sync", "system:content-sync", loadRepo(ctx.repoRoot));
begin("backfill");
const b = AR.backfill(ctx, {}, "operator:test", "bf");
say([b.queued, b.would_queue]);
const VERDICTS = ["valid", "valid", "invalid", "needs-info", "out-of-scope"], SEVERITIES = ["low", "medium", "high", "critical", "informational"];
let n = 0;
for (let i = 0; i < Number(passText); i++) {
  begin(`pass-${i}`);
  now += 11 * 60_000;
  const t0 = performance.now();
  say(await AR.dispatch(ctx));
  console.error(`ts   pass ${i}: ${(performance.now() - t0).toFixed(0)} ms`);
  for (const j of jobs.splice(0)) {
    const k = n++;
    if (k % 2) continue;
    const verdict = VERDICTS[k % 5]!, valid = verdict === "valid";
    say(AR.applyResult(ctx, {
      job_id: j.job_id, ok: k % 14 !== 0, error: "model call failed: ValidationException: x", cost_micros: 1000 + k, input_citations: j.citations,
      result: { verdict, severity: valid ? SEVERITIES[(k / 2) % 5] : null, confidence: 0.8, duplicate_of: null, reasoning: k % 8 ? "Checked." : "I could not execute the code.", citations: j.citations.map((c: any) => ({ pin: c.pin, path: c.path, check: "supports" })) },
    }, `r-${k}`));
  }
}
begin("end");
const status = AR.autoReviewStatus(ctx);
for (const [i, object] of (status.provisional as string[]).slice(0, 20).entries()) if (i % 3 === 0) AR.clearDesignation(ctx, object, "u1", "wrong", `c-${i}`); else if (i % 3 === 1) AR.confirmDesignation(ctx, object, "u1", "right", `c-${i}`);
AR.retryFailed(ctx, {}, "operator:test", "retry");
say(AR.resettle(ctx, "settle"));
say(AR.autoReviewStatus(ctx));
say(AR.effectiveDesignations(ctx));
say(createHash("sha256").update(JSON.stringify(AR.allDesignations(ctx))).digest("hex"));
rmSync(`${out}/ts-1-t${tree}.db`, { force: true });
db.exec(`VACUUM INTO '${out}/ts-1-t${tree}.db'`);
process.exit(0);
