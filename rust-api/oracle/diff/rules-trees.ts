// Imports the five content trees in turn into one database with the TypeScript API and writes, per tree and variant, the
// database and what derive, locus and points give. usage: bun trees.ts 1 2 3 4 5
import { copyFileSync, existsSync, rmSync } from "node:fs";
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
const R = "/srv/shrincs-port/port-a", OUT = "/srv/shrincs-port/diff-a", TREES = "/srv/shrincs-rust-oracle/trees";
const { makeCtx, defaultConfig } = await import(R + "/api/src/context.ts");
const { openDb } = await import(R + "/api/src/db.ts");
const C = await import(R + "/checker/src/index.ts");
const T = await import(R + "/api/src/tasks.ts");
const LA = await import(R + "/api/src/linked-accounts.ts");
const S = await import(R + "/api/src/settle.ts");
const AR = await import(R + "/api/src/autoreview.ts");
const now = new Date("2026-12-15T18:00:00.000Z");
let seed = 5; const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <X,>(a: X[]): X => a[Math.floor(rnd() * a.length)]!;
const opt = (f: () => unknown, p = 0.5) => (rnd() < p ? f() : null);
const day = () => `2026-12-${String(5 + Math.floor(rnd() * 10)).padStart(2, "0")}`;
const at = () => `${day()}T${String(Math.floor(rnd() * 24)).padStart(2, "0")}:${String(Math.floor(rnd() * 60)).padStart(2, "0")}:00.000Z`;
const digit = (id: string) => Number(/(\d)\D*$/.exec(id)?.[1] ?? 3);
export const uncapped = (pp: any) => ({ ...pp, graph_daily_cap: Number.MAX_SAFE_INTEGER, null_result_daily_cap: Number.MAX_SAFE_INTEGER, failed_refutation_daily_cap: Number.MAX_SAFE_INTEGER, deliverable_daily_cap: Number.MAX_SAFE_INTEGER, pair_cap_per_30d: Number.MAX_SAFE_INTEGER, bug_report_cap_7d: undefined, duplicate_free_count_30d: 0, misalignment_origin_bonus: 500, breadth_bonus: pp.breadth_bonus ? { ...pp.breadth_bonus, include_graph_nodes: true, min_finding_severity: "informational" } : undefined });

function write(name: string, file: string, root: string, repo: any, gate: boolean, dense: boolean) {
  const db = openDb(file);
  const ctx = makeCtx({ db, clock: { now: () => now }, repoRoot: root, config: defaultConfig(), secrets: {}, autoReviewGate: gate } as any);
  ctx.repo = repo;
  const base = T.memoizedReads(T.deriveCtx(ctx, repo));
  // As desiredFor in api/src/settle.ts.
  const since = S.acceptedSince(ctx), amnesty = AR.designationLookup(ctx, { includePromotedMisalignments: false, repo });
  const locked = Object.fromEntries((db.prepare(`SELECT i.id, l.points_locked FROM lease_ids i JOIN leases l ON l.id = i.lease WHERE l.points_locked IS NOT NULL AND ((i.prefix = 'TVS' AND l.kind = 'crosstest-vectors') OR (i.prefix = 'ADP' AND l.kind = 'crosstest-adapter') OR (i.prefix = 'PRF' AND l.kind IN ('proof-new', 'proof-recheck')))`).all() as any[]).map((r) => [r.id, r.points_locked]));
  const proofs = (db.prepare(`SELECT subject FROM ledger WHERE event IN ('proof-accepted', 'proof-recheck-accepted') AND subject LIKE 'PRF-%' GROUP BY subject HAVING SUM(centipoints) > 0`).all() as any[]).map((r) => r.subject);
  const api = name[0] === "p" || name[0] === "s";
  const dctx = api ? { ...base, designation: (id: string) => { const d = amnesty(id), s = since.get(id); return d && s ? { ...d, accepted_since: s } : d; } } : { ...base, designation: (id: string) => { const d = base.designation(id); return d && dense && digit(id) % 2 === 0 ? { ...d, accepted_since: "2026-12-04T01:02:03.000Z" } : d; } };
  const t0 = performance.now();
  const out: Record<string, unknown> = { derive: C.deriveAll(repo, dctx, [{ id: "LSE-1", task: "TASK-000001", holder: 7, release_reason: "time-exhausted", outcome_note: "  é😀 note ".repeat(60), at: "x" }, { id: "LSE-2", task: "T", holder: 7, release_reason: "submitted", outcome_note: "n", at: "x" }, { id: "LSE-3", task: "T", holder: 7, release_reason: "zzz", outcome_note: " ﻿", at: "x" }, { id: "LSE-4", task: "T", holder: 7, release_reason: "zzz", outcome_note: "q", at: "x" }]) };
  out.sup = [...C.supersessions(repo, dctx)]; out.supNoCtx = [...C.supersessions(repo)];
  out.acceptedAt = [...repo.nodes, ...repo.graveyard].map((n: any) => C.nodeAcceptedAt(n, dense ? repo.reviews.filter((r: any) => r.data.subject === n.data.id) : repo.reviews, dctx, repo.decisions) ?? null);
  const sp = C.strataPolicy(ctx.policy), pp = ctx.policy.points as any, ix = C.buildLocusIndex(repo, sp);
  out.locus = { meta: [...ix.nodeMeta], inherited: [...ix.inheritedStratum], targets: [...ix.taskTargets], tasks: ix.taskIdSet.size };
  const all = [...repo.findings.map((b: any) => b.finding), ...repo.nodes, ...repo.graveyard, ...repo.tasks, ...repo.leads].map((r: any) => r.data);
  const input = (d: any) => ({ id: d.id, targets: d.targets, pins: d.pins, links: d.links, findingType: d.finding_type, subject: d.subject ?? d.task, title: d.title, summary: d.summary, claim: d.claim, explicitStratum: d.stratum });
  out.mission = all.map((d: any) => [C.classifyRecordMission(input(d), ix, sp, pp), C.classifyRecordMission(input(d), undefined, sp, undefined)]);
  out.targets = [...new Set(all.flatMap((d: any) => [...(Array.isArray(d.targets) ? d.targets : []), ...(d.links ?? []).map((l: any) => l.target)]))].map((t: any) => [t, C.classifyTargetIdStratum(t, sp)]);
  const outcomes = (out.derive as any).findings, history = { linked: LA.linkedAccounts(ctx, repo).linked };
  for (const [k, p] of [["points", pp], ["uncapped", uncapped(pp)]] as const) {
    const paidInCall = new Map(), paidTimestamps = new Map();
    const findings = C.pointsForOutcomes(repo.findings, outcomes, p, { ctx: dctx, repo, history, paidTimestamps }, paidInCall);
    const objects = C.objectPoints(repo, dctx, p, { pointsLocked: (s: string) => api ? (locked[s] ?? null) : (dense && digit(s) === 1 ? 4321 : null), findingOutcomes: outcomes, history, paidInCall, paidTimestamps, acceptedProofSubjects: new Set(api ? proofs : dense ? repo.nodes.map((n: any) => n.data.id).filter((i: string) => i.startsWith("PRF-") && digit(i) === 2) : []) });
    out[k] = { findings, objects };
  }
  out.facts = { since: Object.fromEntries(since), locked, proofs }; console.log(name, since.size, "since", Object.keys(locked).length, "locked", proofs.length, "proofs");
  if (api) { ctx.repo = repo; out.desired = S.desiredLedger(ctx, repo); out.standing = [...S.standingKeys(ctx, repo)].sort(); }
  if (name[0] !== "p") for (const k of ["locus", "mission", "targets"]) delete out[k];
  for (const [k, v] of Object.entries(out)) require("node:fs").writeFileSync(`${OUT}/${name}.${k}.json`, JSON.stringify(v));
  console.log(name, Math.round(performance.now() - t0), "ms", outcomes.reduce((m: any, o: any) => ({ ...m, [o.state]: (m[o.state] ?? 0) + 1 }), {}), Object.values((out.derive as any).nodes).reduce((m: any, s: any) => ({ ...m, [s]: (m[s] ?? 0) + 1 }), {}), [...(out.points as any).findings, ...(out.points as any).objects].reduce((m: any, o: any) => ({ ...m, [o.event]: (m[o.event] ?? 0) + 1 }), {}));
  db.close();
}

function densify(file: string, repo: any) {
  const db = openDb(file);
  const ins = (t: string, r: Record<string, unknown>) => { const c = Object.keys(r); db.prepare(`INSERT OR REPLACE INTO ${t} (${c.join(",")}) VALUES (${c.map(() => "?").join(",")})`).run(...(Object.values(r) as any)); };
  db.exec("BEGIN");
  const fnd = repo.findings.map((b: any) => b.finding.data), revs = [...repo.findings.flatMap((b: any) => b.reviews), ...repo.reviews].map((r: any) => r.data);
  const people = [...new Set([...fnd, ...revs].flatMap((d: any) => d.authors))] as number[];
  for (const p of people) ins("people", { id: p, login: "u" + p, created_at: at(), tier: pick(["T0", "T1", "T2", "T2", "T3", "T4"]), updated_at: at() });
  for (const r of revs) if (rnd() < .5) ins("human_confirmations", { review: r.id, person: rnd() < .8 ? r.authors[0] : 1, at: at() });
  for (const r of revs) if (rnd() < .7) ins("review_history", { reviewer: r.authors[0], author: pick(people), subject: r.subject + pick(["", "#x"]), at: rnd() < .8 ? at() : day(), violation: rnd() < .05 ? 1 : 0, source: "s" });
  for (const b of repo.findings) { const d = b.finding.data; if (rnd() < .6) ins("designations", { object: d.id, kind: "finding", job: "j", content_hash: "c", verdict: pick(["valid", "valid", "invalid", "duplicate", "needs-info", "out-of-scope"]), severity: opt(() => pick(["informational", "low", "medium", "high", "critical"]), .8), confidence: pick([.5, .9]), duplicate_of: opt(() => pick(fnd as any[]).id, .8), citations: "[]", reasoning: pick(["ok", "could not be verified"]), model: "m", cost_micros: 1, effect: pick(["decides", "decides", "provisional"]), confirmed_by: opt(() => "u1", .3), confirmed_at: at(), at: at(), proof_related: pick([0, 0, 0, 1]), prover_verified_by: opt(() => "u1", .4), prover_verified_at: at() }); }
  for (const n of [...repo.nodes, ...repo.graveyard]) if (rnd() < .4) ins("designations", { object: n.data.id, kind: "object", job: "j", content_hash: "c", verdict: pick(["valid", "valid", "valid", "invalid", "duplicate", "needs-info", "out-of-scope"]), severity: null, confidence: pick([.5, .8, .9]), duplicate_of: null, citations: "[]", reasoning: pick(["ok", "ok", "could not be verified"]), model: "m", cost_micros: 1, effect: pick(["decides", "decides", "decides", "provisional"]), confirmed_by: opt(() => "u1", .3), confirmed_at: at(), at: at(), proof_related: pick([0, 0, 0, 1]), prover_verified_by: opt(() => "u1", .5), prover_verified_at: at() });
  // Active and closed review leases, escalation slots.
  let n = 0;
  for (const d of fnd) if (rnd() < .4) {
    const esc = rnd() < .7, id = `TASK-99${String(++n).padStart(5, "0")}`;
    ins("tasks", { id, kind: "finding-review", title: "t", scope: "s", skill_track: "general", min_tier: "T0", slots: 1, points_basis: "x", base_state: "open", synthetic: 1, subject: d.id + (esc ? "#escalation" : ""), subject_round: 1, available_at: at(), imported_at: at() });
    ins("leases", { id: `LSE-99${n}`, task: id, slot: 1, holder: pick(people), kind: "finding-review", agent: "{}", issued_at: at(), last_heartbeat_at: at(), expires_at: "2027-01-01", hard_deadline: "2027-01-01", state: esc ? "fulfilled" : "active", ended_at: at(), last_checkpoint_at: at() });
  }
  ins("controls", { scope: "cluster:a", value: JSON.stringify({ members: people.slice(0, 4) }), reason: "r", by: "b", at: at() });
  ins("controls", { scope: "cluster:b", value: JSON.stringify({ members: people.slice(9, 14) }), reason: "r", by: "b", at: at() });
  // What only settlement reads: the audit log of designations, locked points, proofs in the ledger.
  let seq = (db.prepare("SELECT MAX(seq) s FROM audit").get() as any).s as number;
  const log = (op: string, object: string, t: string, data: unknown) => ins("audit", { seq: ++seq, at: t, actor: "a", op, object, request_id: "r", data: data === null ? null : JSON.stringify(data), prev_hash: "", hash: "" });
  for (const d of db.prepare("SELECT * FROM designations").all() as any[]) {
    if (rnd() < .2) continue;
    const row = (t: string, v: string) => ({ at: t, verdict: v, severity: d.severity, effect: d.effect, confidence: d.confidence, reasoning: d.reasoning, proof_related: d.proof_related === 1 });
    if (rnd() < .4) { const t = at(); log("auto-review.designate", d.object, t, row(t, pick(["valid", "invalid", d.verdict]))); if (rnd() < .3) log("auto-review.clear", d.object, at(), null); }
    const t = at(); log("auto-review.designate", d.object, t, row(t, d.verdict));
    if (d.confirmed_by) log("auto-review.confirm", d.object, at(), rnd() < .5 ? { confirmed_at: at() } : {});
    if (d.prover_verified_by) log("auto-review.prover-verified", d.object, at(), rnd() < .5 ? { at: at() } : null);
  }
  for (const node of repo.nodes) { const id = node.data.id, kind = ({ TVS: "crosstest-vectors", ADP: "crosstest-adapter", PRF: pick(["proof-new", "proof-recheck"]) } as any)[id.slice(0, 3)]; if (!kind || rnd() < .4) continue;
    ins("leases", { id: `LSE-98${++n}`, task: "TASK-000001", slot: 1, holder: 1, kind: rnd() < .9 ? kind : "lead-research", agent: "{}", issued_at: at(), last_heartbeat_at: at(), expires_at: "x", hard_deadline: "x", state: "fulfilled", last_checkpoint_at: at(), points_locked: pick([null, 1, 400, 555, 2501, 9000]) });
    ins("lease_ids", { id, lease: `LSE-98${n}`, prefix: id.slice(0, 3), person: 1, at: at() });
    if (kind.startsWith("proof")) { let k = (db.prepare("SELECT MAX(seq) s FROM ledger").get() as any).s; for (const cp of pick([[400], [400, -400], []])) ins("ledger", { seq: ++k, person: 1, centipoints: cp, event: pick(["proof-accepted", "proof-recheck-accepted"]), subject: id, policy_version: "x", at: at() }); } }
  db.exec("COMMIT"); db.exec("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode = DELETE;"); db.close();
}

const shared = `${OUT}/import.db`;
for (const i of process.argv.slice(2)) {
  if (i === "1") for (const s of ["", "-wal", "-shm"]) rmSync(shared + s, { force: true });
  const root = `${TREES}/t${i}`, t0 = performance.now();
  const repo = C.loadRepo(root), t1 = performance.now();
  const db = openDb(shared);
  const ctx = makeCtx({ db, clock: { now: () => new Date(now.getTime() - (6 - Number(i)) * 3600_000) }, repoRoot: root, config: defaultConfig(), secrets: {}, random: () => 0.5 } as any);
  const res = T.importRepo(ctx, "req-" + i, "system:import", repo);
  db.exec("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode = DELETE;"); db.close();
  console.log(i, "load", Math.round(t1 - t0), "import", Math.round(performance.now() - t1), res);
  copyFileSync(shared, `${OUT}/p${i}.db`); write(`p${i}`, `${OUT}/p${i}.db`, root, repo, false, false);
  seed = 5 + Number(i); copyFileSync(`${OUT}/p${i}.db`, `${OUT}/d${i}.db`); densify(`${OUT}/d${i}.db`, repo);
  write(`d${i}`, `${OUT}/d${i}.db`, root, repo, false, true); write(`s${i}`, `${OUT}/d${i}.db`, root, repo, false, true); write(`g${i}`, `${OUT}/d${i}.db`, root, repo, true, true);
}
process.exit(0);
