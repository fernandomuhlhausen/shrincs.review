// Imports content trees in turn into one database, as a content sync does, and keeps a copy of the database after each.
// imports.rs does the same with the Rust API; imports.py compares the copies. The clock and every random source are fixed.
//
//   bun imports.ts WORKTREE TREES OUT SEED ORDER FLAGS
//
// TREES: the directory with t1, t2, ...  SEED: a database to start from, or "-".  ORDER: "1,2,3,1".
// FLAGS, comma separated or "-": sweep (also the window rule and the question pool), auto-review (queue automatic reviews),
// gate (automatic review decides, without a queue), no-settle,
// no-digests (the pool opens no digest tasks), all-digests (it opens one for every shard, of another size at each import),
// no-copies.
import crypto, { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, rmSync } from "node:fs";
import { plugin } from "bun";

if (process.versions.bun !== "1.4.5") throw new Error(`production runs Bun 1.4.5, this is ${process.versions.bun ? `Bun ${process.versions.bun}` : `Node ${process.version}`}`);
const [root, trees, out, seed, order, flagText] = process.argv.slice(2) as [string, string, string, string, string, string];
const flags = new Set(flagText.split(","));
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
plugin({ name: "fixed-random", setup: (b) => void b.onLoad({ filter: /\/api\/src\/(autoreview|util)\.ts$/ }, async ({ path }) => {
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
const { refillWindow } = await import(`${root}/api/src/window.ts`);
const { replenish } = await import(`${root}/api/src/replenish.ts`);

mkdirSync(out, { recursive: true });
const file = `${out}/ts.db`;
for (const end of ["", "-wal", "-shm"]) rmSync(file + end, { force: true });
if (seed !== "-") copyFileSync(seed, file);
const db = openDb(file);
let now = 0;
const first = `${trees}/t${order.split(",")[0]}`;
const ctx = makeCtx({
  db, clock: { now: () => new Date(now) }, random, repoRoot: first, config: defaultConfig(), secrets: { internalHmacKey: "k", addressHashKey: "k", botRequestKey: "k" }, github: {},
  ...(flags.has("auto-review") ? { autoReview: { functionName: "f", model: "m", invoke: async () => {} } } : {}), ...(flags.has("gate") ? { autoReviewGate: true } : {}),
} as never);
for (const [i, t] of order.split(",").entries()) {
  step = `${i + 1}-t${t}`;
  draws = randoms = 0;
  now = Date.parse(seed === "-" ? "2026-12-15T22:00:00.000Z" : "2026-12-16T02:00:00.000Z") + i * 3_600_000;
  ctx.repoRoot = `${trees}/t${t}`;
  const t0 = performance.now();
  ctx.policy = loadPolicy(ctx.repoRoot);
  if (flags.has("all-digests")) Object.assign(ctx.policy.strata.synthesis, { max_open_digest_tasks: 1000 - i * 10, min_records_per_digest: 1, target_records_per_digest: 40 - i });
  if (flags.has("no-digests")) ctx.policy.strata.synthesis.auto_dispatch_digests = false;
  const repo = loadRepo(ctx.repoRoot);
  const t1 = performance.now();
  const result: Record<string, unknown> = { step, import: importRepo(ctx, `sync-${step}`, "system:content-sync", repo, { settle: !flags.has("no-settle") }) };
  const t2 = performance.now();
  if (flags.has("sweep")) {
    result.window = refillWindow(ctx, `sweep-${step}`, { force: true });
    result.pool = replenish(ctx, `sweep-${step}`, { force: true });
  }
  result.draws = [draws, randoms];
  console.log(JSON.stringify(result));
  console.error(`ts   ${step} on Bun ${process.versions.bun} load ${(t1 - t0).toFixed(0)} ms, import ${(t2 - t1).toFixed(0)} ms, peak ${(process.resourceUsage().maxRSS / 1024).toFixed(0)} MB`);
  if (!flags.has("no-copies")) {
    rmSync(`${out}/ts-${step}.db`, { force: true });
    db.exec(`VACUUM INTO '${out}/ts-${step}.db'`);
  }
}
process.exit(0);
