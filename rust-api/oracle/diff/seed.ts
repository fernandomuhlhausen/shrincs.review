// Fills a database with people, leases, submissions, designations, questions, mission checks and ledger rows that no
// longer match the content, so that an import has something to settle, reverse and adjust. Start from a database that
// imports.ts left after its first tree. Every random source is fixed: two runs give the same rows.
//
//   bun seed.ts WORKTREE TREE FROM OUT
import crypto, { createHash } from "node:crypto";
import { copyFileSync, rmSync } from "node:fs";
import { plugin } from "bun";

if (process.versions.bun !== "1.4.5") throw new Error(`production runs Bun 1.4.5, this is ${process.versions.bun ? `Bun ${process.versions.bun}` : `Node ${process.version}`}`);
const [root, tree, from, out] = process.argv.slice(2) as [string, string, string, string];
let draws = 0, randoms = 0;
const mutable = crypto as unknown as Record<string, unknown>;
const bytes = (n: number) => {
  const i = draws++;
  return Buffer.concat(Array.from({ length: Math.ceil(n / 32) || 1 }, (_, b) => createHash("sha256").update(`seed:${i}:${b}`).digest())).subarray(0, n);
};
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
const random = () => createHash("sha256").update(`seed:r:${randoms++}`).digest().readUIntBE(0, 6) / 2 ** 48;

const api = `${root}/api/src`;
const { makeCtx, defaultConfig } = await import(`${api}/context.ts`);
const { openDb } = await import(`${api}/db.ts`);
const { loadRepo, loadPolicy, loadGovernance } = await import(`${root}/checker/src/index.ts`);
const L = await import(`${api}/leases.ts`);
const A = await import(`${api}/autoreview.ts`);
const M = await import(`${api}/graveyard-mission.ts`);
const { askQuestion } = await import(`${api}/questions.ts`);
const { setControl } = await import(`${api}/controls.ts`);
const { SCHNITZEL_ID } = await import(`${api}/throughput.ts`);

for (const end of ["", "-wal", "-shm"]) rmSync(out + end, { force: true });
copyFileSync(from, out);
const db = openDb(out);
let now = Date.parse("2026-12-15T22:05:00.000Z");
// The settlement of each result is left out here: the import under test must do it.
const autoReview = { functionName: "f", model: "m", invoke: async () => {}, scheduleResettle: () => {} };
const policy = loadPolicy(tree);
const repo = loadRepo(tree);
const ctx = makeCtx({ db, clock: { now: () => new Date(now) }, random, repoRoot: tree, config: defaultConfig(), secrets: { internalHmacKey: "k", addressHashKey: "k", botRequestKey: "k" }, github: {}, policy, autoReview } as never);
ctx.repo = repo;
ctx.governance = loadGovernance(tree);

const done: Record<string, number> = {};
let n = 0;
const attempt = <T>(what: string, f: (req: string) => T): T | null => {
  now += 7_000;
  try {
    const r = f(`seed-${what}-${++n}`);
    done[what] = (done[what] ?? 0) + 1;
    return r;
  } catch (e) {
    const k = `${what} refused: ${String((e as Error).message).slice(0, 90)}`;
    done[k] = (done[k] ?? 0) + 1;
    return null;
  }
};
const run = (sql: string, ...args: unknown[]) => db.prepare(sql).run(...(args as never[]));
const all = (sql: string, ...args: unknown[]) => db.prepare(sql).all(...(args as never[])) as Record<string, any>[];
const agent = (i: number) => ({ tool: "seed", model: i % 3 ? "open/llama-9" : "anthropic/claude-x", autonomy: "supervised", operator_reviewed: i % 2 === 0, protocol_version: "0.3.9" });

// People: the busiest earners, some occasional ones, the mission's operator, and newcomers.
const logins = new Map<number, string>(repo.people.map((p: any) => [p.data.id, p.data.login]));
const earners = all("SELECT person, COUNT(*) AS n FROM ledger GROUP BY person ORDER BY n DESC, person").map((r) => r.person as number);
const people = [...new Set([...earners.slice(0, 90), ...earners.filter((_, i) => i % 9 === 0)])].filter((p) => p !== SCHNITZEL_ID);
for (const [i, id] of [...people, SCHNITZEL_ID, 990000001, 990000002, 990000003].entries()) {
  const at = new Date(now - (i % 40) * 86_400_000).toISOString();
  run("INSERT INTO people (id, login, created_at, tier, capability, updated_at) VALUES (?, ?, ?, ?, '{}', ?)", id, logins.get(id) ?? `person-${id}`, at, ["T1", "T2", "T3", "T0"][i % 4], at);
}

// Leases: next-task and claims, then a heartbeat, a submission, a release, or silence.
let pr = 900_000;
for (const [i, p] of people.entries()) {
  for (let k = 0; k < 1 + (i % 3); k++) {
    const open = all("SELECT id FROM tasks WHERE base_state = 'open' AND backlog = 0 AND kind IN ('area-review', 'lead-research', 'graph-curation', 'proof-new', 'crosstest-vectors', 'statement-check') ORDER BY id");
    const packet = k % 2 === 0
      ? attempt("next", (r) => L.nextTask(ctx, p, { agent: agent(i) }, r))
      : attempt("claim", (r) => L.claimTask(ctx, p, { agent: agent(i), task: open[(i * 37 + k) % open.length]!.id }, r));
    const lease = (packet as any)?.lease?.id ?? (packet as any)?.lease;
    if (typeof lease !== "string") continue;
    const row = () => L.leaseRow(ctx, lease);
    if (i % 5 === 1) attempt("heartbeat", (r) => L.heartbeat(ctx, p, lease, { seq: 1, checkpoint: "reading" }, r));
    if (i % 5 === 2) attempt("submission", (r) => L.linkSubmission(ctx, `u${p}`, row(), { pr: ++pr, claim: "c", evidence: "e", targets: [] }, r));
    if (i % 5 === 3) attempt("release", (r) => L.release(ctx, p, lease, { reason: ["cannot-assess", "guardrail", "out-of-time"][i % 3] }, r));
    if (i % 5 === 4) attempt("ids", (r) => L.reserveIds(ctx, p, { prefix: "GRV", count: 2, lease }, r));
  }
}
// Pull requests the gate saw, for some of the submissions.
for (const [i, s] of all("SELECT s.pr, s.lease, l.holder FROM submissions s JOIN leases l ON l.id = s.lease ORDER BY s.pr").entries()) {
  if (i % 2 === 0) run("INSERT INTO prs (pr, author, state, lease, updated_at) VALUES (?, ?, ?, ?, ?)", s.pr, s.holder, ["open", "merged", "closed"][i % 3], s.lease, new Date(now).toISOString());
}

// Questions, so that import and replenish see live asks.
for (const [i, p] of people.slice(0, 24).entries())
  attempt("question", (r) => askQuestion(ctx, p, { title: `Seed question ${i}: ${["tweaks", "counter reuse", "grinding", "hypertree height", "stack zeroing", "domain tags"][i % 6]} ${i * 7919}`, question: `Does property number ${i * 104729} hold for ${["WOTS", "FORS", "the hypertree", "PORS"][i % 4]} when parameter ${i} changes?`, ...(i % 2 ? { why: `reason ${i}` } : {}) }, r));

// Leases that fix the points of delivered objects, and leases of accepted findings under a follow-up's task.
const lease = (id: string, task: string, holder: number, kind: string, locked: number | null) => {
  const at = new Date(now - 86_400_000).toISOString();
  run("INSERT OR IGNORE INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, points_locked, state, ended_at, last_checkpoint_at) VALUES (?, ?, 1, ?, ?, ?, ?, ?, ?, ?, ?, 'fulfilled', ?, ?)",
    id, task, holder, kind, JSON.stringify(agent(1)), at, at, at, at, locked, at, at);
};
for (const [i, r] of all("SELECT DISTINCT subject, person FROM ledger WHERE event IN ('vectors-accepted', 'adapter-accepted', 'proof-accepted') ORDER BY subject").entries()) {
  const prefix = String(r.subject).slice(0, 3);
  lease(`LSE-seed-${i}`, "TASK-000001", r.person, prefix === "PRF" ? "proof-new" : prefix === "ADP" ? "crosstest-adapter" : "crosstest-vectors", 1234 + i * 100);
  run("INSERT OR IGNORE INTO lease_ids (id, lease, prefix, person, at) VALUES (?, ?, ?, ?, ?)", r.subject, `LSE-seed-${i}`, prefix, r.person, new Date(now).toISOString());
  done["locked deliverable"] = (done["locked deliverable"] ?? 0) + 1;
}
const accepted = new Set(all("SELECT DISTINCT subject FROM ledger WHERE event = 'finding-accepted'").map((r) => r.subject));
const asked = repo.findings.map((b: any) => b.finding.data).filter((f: any) => accepted.has(f.id) && typeof f.task === "string" && typeof f.lease === "string");
for (const [i, f] of asked.slice(0, 40).entries()) {
  lease(f.lease, f.task, f.authors[0], "lead-research", null);
  const askers = JSON.stringify([people[i]!, people[i + 1]!, ...(i % 4 === 0 ? [f.authors[0]] : [])]);
  run("UPDATE tasks SET synthetic = 1, kind = 'lead-research', subject = ?, subject_authors = ? WHERE id = ?", i % 2 ? `LEAD-auto-seed-${i}` : `ASK-seed-${i}#question`, askers, f.task);
  done["follow-up task"] = (done["follow-up task"] ?? 0) + 1;
}

// Designations: every verdict, on findings and objects that have points and on some that have none.
A.enqueueFromImport(ctx, repo, "seed-enqueue");
const paid = new Set(all("SELECT DISTINCT subject FROM ledger").map((r) => r.subject));
const jobs = all("SELECT id, kind, object FROM auto_review_jobs ORDER BY object");
const some = (kind: string, withPoints: boolean, count: number) => {
  const l = jobs.filter((j) => j.kind === kind && paid.has(j.object) === withPoints);
  return Array.from({ length: Math.min(count, l.length) }, (_, i) => l[Math.floor((i * l.length) / count)]!);
};
const severities = ["informational", "low", "medium", "high", "critical"];
const judged = [...some("finding", true, 40), ...some("finding", false, 60), ...some("object", true, 60), ...some("object", false, 40)];
for (const [i, j] of judged.entries()) {
  const verdict = ["valid", "valid", "invalid", "needs-info", "valid"][i % 5];
  run("UPDATE auto_review_jobs SET state = 'dispatched' WHERE id = ?", j.id);
  const ev = { job_id: j.id, ok: true, cost_micros: 1000 + i, model: "m", input_citations: [], result: { verdict, severity: j.kind === "finding" && verdict === "valid" ? severities[i % 5] : null, confidence: [0.95, 0.6, 0.8][i % 3], citations: [], reasoning: i % 7 ? `seed ${i}` : "I could not execute the code, so this is unverified." } };
  const r = attempt(`designate ${j.kind}`, (q) => A.applyResult(ctx, ev, q)) as any;
  if (r && r.state !== "done") done[`designate state ${r.state}`] = (done[`designate state ${r.state}`] ?? 0) + 1;
}
ctx.autoReview = autoReview as never;
const resettle = ctx.repo;
ctx.repo = null; // confirm, clear and prover-verified settle at once when there is content: leave that to the import
for (const [i, d] of all("SELECT object, proof_related FROM designations ORDER BY object").entries()) {
  if (d.proof_related && i % 2) attempt("prover-verified", (r) => A.proverVerified(ctx, d.object, "admin:seed", "compiles", r));
  if (i % 3 === 0) attempt("confirm", (r) => A.confirmDesignation(ctx, d.object, "admin:seed", "seen", r));
  if (i % 11 === 0) attempt("clear", (r) => A.clearDesignation(ctx, d.object, "admin:seed", "wrong", r));
}
ctx.repo = resettle;
// Some work waits for the automatic reviewer: its entries must be left alone.
for (const j of some("finding", true, 15)) run("UPDATE auto_review_jobs SET state = 'queued' WHERE id = ? AND state IN ('skipped', 'backlog')", j.id);

// Graveyard mission: verdicts, misalignments, and checks that promote or refute some.
const mission = attempt("mission claim", (r) => M.claimMissionBatch(ctx, SCHNITZEL_ID, { agent: agent(1), count: 20 }, r));
const batch = all("SELECT id, grv_id FROM graveyard_mission_leases WHERE state = 'active' ORDER BY id");
if (mission) for (const [i, l] of batch.entries())
  if (i < 16) attempt("mission verdict", (r) => M.submitMissionVerdicts(ctx, SCHNITZEL_ID, { lease: l.id, decision: i % 2 ? "confirm" : "misalignment", reasoning: `seed check ${i}`, title: `Seed misalignment ${i}` }, r));
for (const [i, m] of all("SELECT * FROM misalignments ORDER BY id").entries()) {
  for (const p of people.slice(i * 9, i * 9 + 9)) {
    if (!attempt("mis claim", (r) => L.claimTask(ctx, p, { agent: agent(1), task: m.task_id }, r))) continue;
    attempt("mis verify", (r) => M.verifyMisalignment(ctx, p, m.id, { verdict: i % 3 === 2 ? "refute" : "confirm", reasoning: "seen", ...(i % 2 ? { finding_id: asked[i]!.id } : {}) }, r));
  }
}

// Linked accounts, a violation, and ledger rows that do not fit the content any more.
setControl(ctx, "cluster:seed", { members: people.slice(3, 7) }, "seed", "admin:seed");
for (const r of all("SELECT reviewer, author, subject FROM review_history WHERE reviewer != author ORDER BY subject LIMIT 4000").filter((_, i) => i % 200 === 0))
  run("UPDATE review_history SET violation = 1 WHERE reviewer = ? AND author = ? AND subject = ?", r.reviewer, r.author, r.subject);
const version = (policy as any).points.version;
const { postLedger } = await import(`${api}/ops.ts`);
for (const [i, r] of all("SELECT person, event, subject FROM ledger ORDER BY seq").filter((_, i) => i % 350 === 0).entries()) {
  // A second entry for paid work (an amount to adjust), one for work that is not there, and one for another person.
  if (i % 3 === 0) postLedger(ctx, { person: r.person, centipoints: 111 + i, event: r.event, subject: r.subject }, "system:settle", "seed-ledger", null);
  if (i % 3 === 1) postLedger(ctx, { person: r.person, centipoints: 500, event: "finding-accepted", subject: `FND-99${1000 + i}`, agent: agent(i) }, "system:settle", "seed-ledger", null);
  if (i % 3 === 2) postLedger(ctx, { person: people[i % people.length], centipoints: 75, event: r.event, subject: r.subject, agent: agent(i) }, "system:settle", "seed-ledger", null);
  done["stale ledger row"] = (done["stale ledger row"] ?? 0) + 1;
}
console.log(JSON.stringify(done, null, 1), version);
for (const t of ["people", "leases", "lease_ids", "submissions", "prs", "designations", "auto_review_jobs", "misalignments", "misalignment_checks", "implementer_entries", "ledger", "audit"]) console.log(t, all(`SELECT COUNT(*) AS n FROM ${t}`)[0]!.n);
console.log("leases", JSON.stringify(all("SELECT state, kind, COUNT(*) AS n FROM leases GROUP BY 1, 2")), JSON.stringify(all("SELECT state, COUNT(*) AS n FROM misalignments GROUP BY 1")), JSON.stringify(all("SELECT kind, verdict, effect, proof_related, COUNT(*) AS n FROM designations GROUP BY 1, 2, 3, 4")));
db.exec("PRAGMA wal_checkpoint(TRUNCATE)");
db.close();
process.exit(0);
