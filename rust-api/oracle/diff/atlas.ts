// Writes the knowledge atlas of a content tree, the knowledge context of every task and the digest shards, one value per
// line. atlas.rs writes the same from the Rust API: `cmp` the two.
//
//   bun atlas.ts WORKTREE TREE OUT.jsonl EVERY [DB]
//
// EVERY: contexts for one task in so many (all of them take 1 GB). DB: a database after an import of TREE, for example the one
// that imports.ts leaves with `sweep`; then also every task whose subject has a suffix (#digest, #sourcing, ...).
import { createWriteStream, rmSync } from "node:fs";
import { once } from "node:events";

const [root, tree, out, every, given] = process.argv.slice(2) as [string, string, string, string, string | undefined];
const { makeCtx, defaultConfig } = await import(`${root}/api/src/context.ts`);
const { openDb } = await import(`${root}/api/src/db.ts`);
const { deriveCtx, importRepo } = await import(`${root}/api/src/tasks.ts`);
const { buildKnowledgeAtlas, buildLeaseKnowledgeContext, deriveAll, deriveFollowUps, loadPolicy, loadRepo, planDigestShards } = await import(`${root}/checker/src/index.ts`);

if (!process.versions.bun) throw new Error("run this with Bun");
rmSync(out, { force: true });
const file = createWriteStream(out);
const line = async (...v: unknown[]) => { if (!file.write(`${JSON.stringify(v)}\n`)) await once(file, "drain"); };
const sorted = (o: object) => Object.fromEntries(Object.entries(o).filter(([, v]) => v !== undefined).sort(([a], [b]) => (a < b ? -1 : 1)));

const policy = loadPolicy(tree);
policy.strata.synthesis.auto_dispatch_digests = false;
const ctx = makeCtx({
  db: openDb(given ?? ":memory:"), clock: { now: () => new Date("2026-12-15T22:00:00.000Z") }, random: () => 0.5, repoRoot: tree, config: defaultConfig(),
  secrets: { internalHmacKey: "k", addressHashKey: "k", botRequestKey: "k" }, github: {},
} as never);
ctx.policy = policy;
const repo = loadRepo(tree);
if (given) ctx.repo = repo;
else importRepo(ctx, "sync", "system:content-sync", repo, { settle: false });

const derived = deriveAll(repo, deriveCtx(ctx, repo));
const followUps = deriveFollowUps(repo);
const shapes: [string, object][] = [
  ["lease", { policy, ctx: deriveCtx(ctx) }],
  ["map", { policy, followUps }],
  ["mcp", { policy, outcomes: derived.findings, nodeStatuses: derived.nodes, followUps }],
  ["shas", { policy, ctx: deriveCtx(ctx), liveTaskStates: new Map(repo.tasks.slice(0, 50).map((t: any, i: number) => [t.data.id, i % 2 ? "full" : "done"])), computeAllShas: true }],
];
for (const [name, opts] of shapes) {
  let a: any, best = Infinity;
  for (let i = 0; i < 8; i++) {
    const t0 = performance.now();
    a = buildKnowledgeAtlas(repo, opts);
    best = Math.min(best, performance.now() - t0);
  }
  console.error(`ts   ${name} ${best.toFixed(0)} ms (best of 8), ${a.records.size} records, ${(process.memoryUsage().rss / 1048576).toFixed(0)} MB`);
  await line(name, "baseline", a.baseline);
  await line(name, "strata", a.strata);
  for (const [id, r] of a.records) await line(name, "record", id, sorted(r));
  await line(name, "curated", [...a.curatedNodeIds]);
  for (const e of a.curatedNeighbors) await line(name, "neighbors", ...e);
  for (const e of a.topics) await line(name, "topic", ...e);
  for (const e of a.topicsByTarget) await line(name, "by-target", ...e);
  for (const e of a.webFreshness) await line(name, "fresh", ...e);
  for (const e of a.edgesOut) await line(name, "out", ...e);
  for (const e of a.edgesIn) await line(name, "in", ...e);
  for (const p of planDigestShards(a)) await line(name, "shard", p);
  if (name !== "lease") continue;
  const tasks = ctx.db.prepare(`SELECT id, targets, pins, subject FROM tasks WHERE CAST(substr(id, 6) AS INTEGER) % ${every} = 0 ${given ? "OR instr(subject, '#') > 0" : ""} ORDER BY id`).all() as { id: string; targets: string; pins: string; subject: string | null }[];
  const t1 = performance.now();
  for (const t of tasks) {
    const of = (taskId: string, subject: string | null, targets: string[]) =>
      buildLeaseKnowledgeContext(a, { taskId, targets, pins: JSON.parse(t.pins), subject, siteOrigin: "https://x" }, "b0unda4y");
    await line("context", t.id, of(t.id, t.subject, JSON.parse(t.targets)));
    await line("context of no task", t.id, of("TASK-none", t.subject, []), of("TASK-none", null, JSON.parse(t.targets)), of(t.id, null, []));
  }
  console.error(`ts   ${tasks.length} contexts ${(performance.now() - t1).toFixed(0)} ms`);
}
file.end();
await once(file, "close");
process.exit(0);
