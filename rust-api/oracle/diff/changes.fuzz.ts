// The rules that came with bb028bea4e on random states: probation and tier rates, exact duplicate questions and rebaselined tasks
// on import, digest assignments, and verification slots that a closed pull request frees.
import { Effect } from "effect";
import { it } from "vitest";
import { buildKnowledgeAtlas, computeInputsMerkleRoot, loadRepo, recordContentSha256 } from "../../../checker/src/index.ts";
import * as G from "../../../api/src/guardrail.ts";
import * as I from "../../../api/src/issue-map.ts";
import * as L from "../../../api/src/leases.ts";
import * as M from "../../../api/src/graveyard-mission.ts";
import * as O from "../../../api/src/ops.ts";
import * as P from "../../../api/src/people.ts";
import { reconcilePrs } from "../../../api/src/pr-reconcile.ts";
import { replenishDigests } from "../../../api/src/replenish.ts";
import { importRepo, taskRow } from "../../../api/src/tasks.ts";
import { throughputOf } from "../../../api/src/throughput.ts";
import { AGENT, FIXTURE, POLICY, REAL_ROOT, makeEnv, type TestEnv } from "../../../api/test/helpers.ts";
import { source } from "./random.ts";

/* eslint-disable @typescript-eslint/no-explicit-any */
const MIN = 60_000, HOUR = 60 * MIN, DAY = 24 * HOUR;
const CASES = Number(process.env.CASES ?? 60), SEED = Number(process.env.SEED ?? 1) * 1000;
/** Without it an import puts the person back to T0. */
const MET = '{"account_age_days":2000,"entry_bar_met":true}';
const iso = (t: number) => new Date(t).toISOString();
const run = (f: () => unknown) => { try { return f() as any; } catch { return undefined; /* recorded */ } };
const putInto = (env: TestEnv) => (t: string, r: Record<string, unknown>) => {
  const k = Object.keys(r);
  env.ctx.db.prepare(`INSERT OR IGNORE INTO ${t} (${k.join(",")}) VALUES (${k.map(() => "?").join(",")})`).run(...(Object.values(r) as any));
};
const lease = (T: number, r: Record<string, unknown>) => ({
  slot: 1, kind: "lead-research", agent: JSON.stringify(AGENT), issued_at: iso(T - HOUR), last_heartbeat_at: iso(T - MIN), expires_at: iso(T + HOUR), hard_deadline: iso(T + 9 * HOUR), state: "active", last_checkpoint_at: iso(T - MIN), ...r,
});
const task = (T: number, r: Record<string, unknown>) => ({
  kind: "lead-research", title: "t", scope: "s", scope_by_maintainer: 1, skill_track: "general", min_tier: "T1", slots: 1, points_basis: "100", base_state: "open", available_at: iso(T - 30 * HOUR), imported_at: iso(T), priority: 20, ...r,
});

for (let n = 0; n < CASES; n++) it(`probation ${n}`, async () => {
  const { rnd, chance, int, pick, some } = source(n + SEED);
  const policy = structuredClone(POLICY) as any;
  if (chance(0.5)) policy.tiers.probation = { ...policy.tiers.probation, points_below: pick([-1000, 0, -300]), refuted_findings_min: pick([1, 2, 3]), or_matched_reviews: pick([1, 2, 4]), pause_days: pick([1, 7]) };
  if (chance(0.3)) policy.tiers.tier_rates = pick([undefined, { T1: { job_quota_per_day: 40, heartbeat_min_interval_seconds: 30, next_task_min_interval_seconds: 5 } }, { ...policy.tiers.tier_rates, T4: { contributor_mutations_per_minute: 3 } }]);
  policy.leases.guardrail = { ...policy.leases.guardrail, hold_after_releases: pick([0, 1, 2]) };
  policy.dispatch.active_window.enabled = chance(0.5);
  const env = makeEnv({ policy, random: rnd }), { ctx, clock } = env, T = clock.t, put = putInto(env);
  const ids = [11, 12, 13, 14, 15], tokens = new Map<number, string>();
  for (const id of ids) tokens.set(id, await env.signIn(id, `u${id}`));
  const start = T - pick([1, 6, 7, 8, 15]) * DAY;
  const near = (t: number) => iso(t + pick([-1, 0, 1, HOUR, -HOUR]));
  const moment = () => pick([near(start), near(start + DAY), near(start + 7 * DAY), near(T - DAY), near(start - DAY), near(T), iso(start + int(Math.max(1, T - start)))]);
  const day = () => pick([iso(start).slice(0, 10), iso(start + DAY).slice(0, 10), iso(T).slice(0, 10), iso(start - DAY).slice(0, 10), "2026-02-30"]);
  for (const id of ids) {
    ctx.db.prepare("UPDATE people SET tier = ?, probation_started = ?, capability = ?, created_at = ?, tier_inputs = ?, suspended_reason = ? WHERE id = ?").run(
      pick(["T1", "T1", "T1", "T1", "T2", "T4", "T5"]), pick([null, null, iso(start), iso(start), near(start), "", "garbage"]), pick(["{}", '{"tracks":["lean"],"tools":["python"]}', '{"tracks":["general","lean","lean"]}', '{"tracks":"x"}']),
      pick(["2020-01-01T00:00:00.000Z", iso(T - 30 * DAY)]), pick(["{}", '{"accepted_outputs":12,"matched_reviews":30,"match_rate":0.95,"findings_accepted":4}', '{"entry_bar_met":true}']), chance(0.05) ? "x" : null, id);
    const adverse = chance(0.8);
    for (let i = int(9); i > 0; i--) {
      const event = pick(adverse ? ["finding-refuted", "finding-refuted", "finding-accepted", "object-review-matched", "reversal", "review-mismatched"] : ["finding-accepted", "object-review-matched"]);
      const seqs = (ctx.db.prepare("SELECT seq FROM ledger WHERE person = ? AND reverses IS NULL").all(id) as any[]).map((r) => r.seq);
      put("ledger", { person: id, centipoints: event === "finding-refuted" ? pick([-200, -600]) : pick([0, 100, 250.5]), event, subject: `FND-0009${int(6)}`, policy_version: "p", at: moment(), reverses: event === "reversal" ? (seqs.length ? pick(seqs) : null) : null });
    }
    for (let i = int(8); i > 0; i--) put("review_history", { reviewer: id, author: pick([16, 17]), subject: `FND-0008${int(6)}`, at: chance(0.4) ? day() : moment(), violation: 0, source: "lease", matched: pick([1, 1, 1, 0, null]) });
  }
  const TASKS = Array.from({ length: 12 }, (_, i) => `TASK-0006${10 + i}`);
  TASKS.forEach((id, i) => put("tasks", task(T, { id, kind: pick(["area-review", "lead-research", "explainer-module", "object-review", "reproduce"]), title: `question number ${i} about counters`, skill_track: pick(["general", "lean", "rust", ""]), slots: pick([1, 3]), subject: chance(0.3) ? "FND-000001" : null, subject_authors: "[]", targets: pick(["[]", '["FND-000001","SPC-a"]']), pins: pick(["[]", '["PIN-R1-net-node","PIN-R1-net-node"]']), backlog: chance(0.3) ? 1 : 0 })));
  for (let i = 0; i < 9; i++) {
    const state = pick(["released", "released", "active", "fulfilled"]), t = pick(TASKS);
    put("leases", lease(T, { id: `LSE-00910${i}`, task: t, slot: 20 + i, holder: pick(ids), kind: taskRow(ctx, t)!.kind, agent: JSON.stringify({ ...AGENT, model: pick(["claude-opus-5", "gpt-5", "qwen3"]) }), state, release_reason: state === "released" ? pick(["guardrail", "guardrail", "other", "blocked-tool"]) : null, ended_at: state === "active" ? null : near(T - HOUR), last_heartbeat_at: near(T - pick([5, 14, 25, 60]) * MIN), hb_seq: pick([0, 2]) }));
    if (chance(0.5)) put("notes", { lease: `LSE-00910${i}`, task: t, author: pick(ids), type: "outcome", content: `outcome ${i}`, at: near(T - HOUR) });
    if (chance(0.35)) put("meta", { key: `outage_grace:LSE-00910${i}`, value: pick([near(T), iso(T - 10 * MIN), iso(T + HOUR), ""]) });
  }
  const who = () => pick(ids), row = () => P.personRow(ctx, who())!;
  const on = () => pick([undefined, true, false]);
  const agent = () => ({ ...AGENT, model: pick(["claude-opus-5", "qwen3"]) });
  const mine = (p: number) => (ctx.db.prepare("SELECT id FROM leases WHERE holder = ? ORDER BY state = 'active' DESC, id LIMIT 2").all(p) as any[]).map((r) => r.id).at(-1) ?? "LSE-0";
  const profile = () => pick([undefined, { tracks: ["rust"] }, { tracks: [] }, { tools: ["python"] }]);
  const calls: (() => unknown)[] = [
    () => P.probation(ctx, row()), () => P.probation(ctx, row()), () => P.onProbation(ctx, row()), () => P.limits(ctx, row(), pick([undefined, { onProbation: on() }])), () => P.newAccountAllowance(ctx, row(), on()), () => P.publicPerson(ctx, row()),
    () => P.throughput(ctx, row(), pick([undefined, { onProbation: on(), suppressEarned: chance(0.5) }])), () => { const p = row(); return throughputOf(ctx, p.id, pick(["T1", "T4", "M", "E"]), pick([{}, { earnedTier: "T3" }, { onProbation: false }, { person: p, onProbation: true }])); },
    () => O.me(ctx, who()), () => O.myLedger(ctx, who()), () => O.consumeQuota(ctx, { job_id: `J${int(30)}`, person: who() }, "rid"), () => G.guardrailHeldTaskIds(ctx), () => G.isGuardrailHeld(ctx, pick(TASKS)),
    () => L.nextTask(ctx, who(), { agent: agent(), profile: profile() }, "rid"), () => L.nextTask(ctx, who(), { agent: agent(), profile: profile() }, "rid"), () => L.claimTask(ctx, who(), { agent: agent(), task: pick(TASKS), profile: { tracks: ["lean", "rust"] } }, "rid"),
    () => { const p = who(); return L.heartbeat(ctx, p, mine(p), { cursor: pick([undefined, 2]) }, "rid"); }, () => { const p = who(); return L.extend(ctx, p, mine(p), {}, "rid"); }, () => L.attention(ctx, who()), () => L.applyWorkerOutageGrace(ctx), () => I.buildOpenTasksMap(ctx, { personId: who(), viewerSeed: "s" }),
    () => { const p = who(); const r = run(() => L.reserveTask(ctx, p, { task: pick(TASKS), profile: { tracks: ["lean", "rust"] } }, "rid")); if (!r) return; run(() => L.confirmReservation(ctx, p, { reservation_id: r.reservation_id, agent: AGENT, profile: { tracks: ["lean", "rust"] } }, "rid")); if (chance(0.6)) { const l = (ctx.db.prepare("SELECT lease_id FROM lease_reservations WHERE id = ?").get(r.reservation_id) as any)?.lease_id; run(() => L.release(ctx, p, l ?? mine(p), { reason: "other" }, "rid")); } return L.confirmReservation(ctx, p, { reservation_id: r.reservation_id, agent: AGENT }, "rid"); },
    () => env.req("GET", `/api/v1/leases/LSE-00910${int(9)}`), () => env.req("GET", pick(["/api/v1/follow-ups?limit=1&offset=1", "/api/v1/follow-ups?limit=0", "/api/v1/follow-ups?offset=x", "/api/v1/follow-ups?offset=90071992547409920", "/api/v1/follow-ups?limit=0500"])), () => env.req("GET", "/api/v1/me", { token: tokens.get(who()) }),
    () => { clock.t = pick([start + 7 * DAY, start + 8 * DAY, T + DAY, clock.t + 5 * MIN, clock.t + 20 * MIN, clock.t + 3 * DAY]) + pick([-1, 0, 1]); },
  ];
  void some;
  for (let i = 0; i < 45; i++) try { await pick(calls)(); } catch { /* recorded */ }
});

const QUESTIONS = ["Does a < b hold for the counter at restart", "Question:  Does a < b hold for the counter at restart", "Does a > b hold for the counter at restart", "does a < b hold for the counter at restart", "Q: Ask: Does a < b  hold for the counter at restart ", "Another question about leaf encoding", "too short"];
for (let n = 0; n < CASES; n++) it(`questions ${n}`, () => {
  const { rnd, chance, int, pick, some } = source(n + SEED + 300_000);
  const policy = structuredClone(POLICY) as any;
  if (chance(0.4)) policy.dispatch.answered_retire_after = 0;
  const env = makeEnv({ policy, random: rnd }), { ctx, clock } = env, T = clock.t, put = putInto(env);
  for (const id of [11, 12, 13]) put("people", { id, login: `u${id}`, created_at: "2020-01-01T00:00:00.000Z", tier: "T2", tier_inputs: MET, capability: "{}", updated_at: iso(T), tier_checked_at: iso(T) });
  const base = loadRepo(FIXTURE) as any, sample = base.tasks[0];
  const IDS = Array.from({ length: 9 }, (_, i) => `TASK-0007${10 + i}`);
  const targets = () => pick([["SPC-a"], ["SPC-a", "SPC-b"], ["SPC-b", "SPC-a", "SPC-a"], []]), pins = () => pick([[], ["PIN-R1-net-node", "PIN-R1-net-node"], ["PIN-R1-net-node"], ["PIN-R0-bip", "PIN-R1-net-node", "PIN-R0-bip"]]).map((pin) => ({ pin, path: "." }));
  const file = (id: string) => ({ path: `tasks/${id}.md`, body: `Body of ${id}.`, data: { ...structuredClone(sample.data), id, kind: pick(["lead-research", "lead-research", "proof-new"]), title: pick(QUESTIONS), scope: pick(["s1", "s2"]), targets: targets(), pins: pins(), baseline: pick([base.baselineCurrent, base.baselineCurrent, "R0", undefined]), slots: 1, skill_track: "general", tools_needed: [], min_tier: "T1", paused: chance(0.15) || undefined, retired: undefined } });
  let files = IDS.map(file), turn = 0;
  /** The question of another task, in this one. */
  const twin = (id: string) => { const f = file(id), of = pick(files).data; return { ...f, data: { ...f.data, kind: of.kind, title: chance(0.5) ? of.title : `Question: ${of.title}`, baseline: of.baseline, targets: [...of.targets].reverse(), paused: undefined } }; };
  // Each import has content of its own: the recorder names content that is in force already instead of holding it, and the replay
  // would go on with the same object, where TypeScript has a new one.
  const file0 = { ...file("TASK-000799"), data: { ...file("TASK-000799").data, title: "The one that changes its body" } };
  const repo = () => ({ ...base, tasks: [...base.tasks, ...files, { ...file0, body: `${++turn}` }], graveyard: [...base.graveyard, ...graves] });
  let graves: any[] = [];
  const grave = (i: number) => ({ path: `graveyard/GRV-00070${i}.md`, body: "", data: { id: `GRV-00070${i}`, title: pick(QUESTIONS), summary: pick(QUESTIONS), reason_code: "other", subject: pick([...IDS, "SPC-a"]), authors: [pick([11, 12])], targets: ["SPC-a"], created: "2026-12-10", baseline: base.baselineCurrent, pins: [], links: [], license: "MIT" } });
  const calls: (() => unknown)[] = [
    () => { files = files.map((f, i) => (chance(0.25) ? (chance(0.6) ? twin(IDS[i]!) : file(IDS[i]!)) : f)); return importRepo(ctx, "rid", "system:import", repo()); }, () => importRepo(ctx, "rid", "system:import", repo()),
    () => { graves = some([0, 1, 2, 3], 0.4).map(grave); return importRepo(ctx, "rid", "system:import", repo()); },
    () => L.claimTask(ctx, pick([11, 12, 13]), { agent: AGENT, task: pick(IDS) }, "rid"), () => L.claimTask(ctx, pick([11, 12, 13]), { agent: AGENT, task: pick(IDS) }, "rid"), () => L.nextTask(ctx, pick([11, 12, 13]), { agent: AGENT }, "rid"),
    () => L.duplicateWithheld(ctx, taskRow(ctx, pick(IDS))!), () => L.duplicateWithheld(ctx, taskRow(ctx, pick(IDS))!), () => I.searchOpenTasks(ctx, { personId: 11, viewerSeed: "s", status: "all", limit: 50 }), () => I.checkTaskClaimability(ctx, pick(IDS), { personId: 12, viewerSeed: "s" } as any),
    () => { const l = ctx.db.prepare("SELECT id, holder FROM leases WHERE state = 'active' ORDER BY id LIMIT 1").get() as any; if (!l) return; return L.linkSubmission(ctx, `u${l.holder}`, L.leaseRow(ctx, l.id)!, { pr: 300 + int(5) }, "rid"); },
    () => O.handleEvent(ctx, { type: pick(["pr.opened", "pr.merged", "pr.closed"]), pr: 300 + int(5), author: pick([11, 12, 13]) }, "rid"), () => clock.advance(10 * MIN),
  ];
  run(() => importRepo(ctx, "rid", "system:import", repo()));
  for (let i = 0; i < 40; i++) run(pick(calls));
});

for (let n = 0; n < CASES; n++) it(`digests ${n}`, () => {
  const { rnd, chance, int, pick, some } = source(n + SEED + 600_000);
  const policy = structuredClone(POLICY) as any, syn = policy.strata.synthesis;
  Object.assign(syn, { auto_dispatch_digests: true, min_records_per_digest: pick([1, 2]), target_records_per_digest: pick([2, 3]), max_open_digest_tasks: pick([1, 2, 4]) });
  const env = makeEnv({ policy, random: rnd }), { ctx, clock } = env, T = clock.t, put = putInto(env);
  for (const id of [11, 12, 13]) put("people", { id, login: `u${id}`, created_at: "2020-01-01T00:00:00.000Z", tier: "T2", tier_inputs: MET, capability: "{}", updated_at: iso(T), tier_checked_at: iso(T) });
  const base = loadRepo(FIXTURE) as any;
  const common = { authors: [99], agent: AGENT, created: "2026-12-10", updated: "2026-12-10", baseline: "R0", pins: [], links: [], license: "MIT" };
  const spec = (s: string) => ({ path: `graph/spec/SPC-${s}.md`, body: "", data: { ...common, id: `SPC-${s}`, type: "spec-section", title: `Section ${s}`, summary: "s" } });
  let graves: any[] = [], digests: any[] = [];
  const grave = (i: number) => ({ path: `graveyard/GRV-00080${i}.md`, body: `Body ${pick(["x", "y"])}`, data: { ...common, id: `GRV-00080${i}`, title: `Null ${i}`, summary: "s", reason_code: "claim-survived", subject: pick(["SPC-a", "SPC-b"]), targets: [pick(["SPC-a", "SPC-b"])] } });
  for (let i = 0; i < 4; i++) graves.push(grave(i));
  const repo = () => ({ ...base, findings: [], nodes: [...base.nodes, spec("a"), spec("b"), ...digests], graveyard: graves });
  const tasks = () => ctx.db.prepare("SELECT id, subject, scope FROM tasks WHERE subject LIKE '%#digest' ORDER BY id").all() as any[];
  const publish = () => {
    const t = pick(tasks()); if (!t) return;
    const members = String(/Member records: ([^.]+)\./.exec(t.scope)?.[1] ?? "").split(", "), id = t.subject.slice(0, -7);
    const atlas = buildKnowledgeAtlas(repo(), { policy, computeAllShas: true });
    const records = graves.filter((g) => members.includes(g.data.id) && chance(0.95)).map((g) => ({ id: g.data.id, sha256: recordContentSha256(g), state: atlas.records.get(g.data.id)!.state }));
    const of = ctx.db.prepare("SELECT id FROM leases WHERE task = ? ORDER BY id LIMIT 1").get(t.id) as any;
    digests = [...digests.filter((d) => d.data.id !== id), { path: `web/digests/${id}.md`, body: "", data: { ...common, id, type: "web-digest", title: "D", summary: "s", ...(of ? { task: t.id, lease: of.id } : {}), stratum: id.slice(4, -5), targets: ["SPC-a"], themes: ["state"], records, inputs_merkle_root: computeInputsMerkleRoot(records as any) } }];
  };
  const imp = () => importRepo(ctx, "rid", "system:import", repo());
  imp(); replenishDigests(ctx, "start");
  let pr = 450;
  /** One digest task from claim to a merged pull request, or as far as it goes. */
  const work = () => {
    const open = ctx.db.prepare("SELECT id FROM tasks WHERE subject LIKE '%#digest' AND base_state = 'open' ORDER BY id").all() as any[], t = pick(open), who = pick([11, 12, 13]);
    const got = t && run(() => L.claimTask(ctx, who, { agent: AGENT, task: t.id }, "rid"));
    if (!got || chance(0.1)) return;
    const id = got.lease.id, n = pr++;
    run(() => L.linkSubmission(ctx, `u${who}`, L.leaseRow(ctx, id)!, { pr: n }, "rid"));
    if (chance(0.2)) return;
    run(() => O.handleEvent(ctx, { type: "pr.opened", pr: n, author: who, lease: id }, "rid"));
    if (chance(0.2)) return;
    run(() => O.handleEvent(ctx, { type: pick(["pr.merged", "pr.merged", "pr.merged", "pr.closed"]), pr: n }, "rid"));
  };
  const calls: (() => unknown)[] = [
    () => replenishDigests(ctx, "rid"), () => replenishDigests(ctx, "rid"), () => replenishDigests(ctx, "rid"), imp, () => { const i = int(8); graves = [...graves.filter((g) => g.data.id !== `GRV-00080${i}`), ...(chance(0.8) ? [grave(i)] : [])].sort((a, b) => (a.data.id < b.data.id ? -1 : 1)); return imp(); },
    work, work, () => { publish(); return imp(); }, () => { publish(); return imp(); }, () => { digests = some(digests, 0.6); return imp(); },
    () => { const t = pick(tasks()); return t && L.claimTask(ctx, pick([11, 12, 13]), { agent: AGENT, task: t.id }, "rid"); }, () => { const t = pick(tasks()); return t && L.claimTask(ctx, pick([11, 12, 13]), { agent: AGENT, task: t.id }, "rid"); },
    () => { const l = ctx.db.prepare("SELECT l.id, l.holder FROM leases l JOIN tasks t ON t.id = l.task WHERE l.state = 'active' AND t.subject LIKE '%#digest' ORDER BY l.id DESC LIMIT 1").get() as any; return l && L.linkSubmission(ctx, `u${l.holder}`, L.leaseRow(ctx, l.id)!, { pr: 400 + int(4) }, "rid"); },
    () => { const s = pick(ctx.db.prepare("SELECT s.pr, l.holder, l.id FROM submissions s JOIN leases l ON l.id = s.lease ORDER BY s.pr").all() as any[]); return s && O.handleEvent(ctx, { type: pick(["pr.opened", "pr.merged", "pr.merged", "pr.closed"]), pr: s.pr, author: s.holder, lease: s.id }, "rid"); },
    () => { const t = pick(tasks()); if (t) ctx.db.prepare(chance(0.5) ? "UPDATE tasks SET base_state = 'paused' WHERE id = ? AND base_state = 'open'" : "UPDATE tasks SET base_state = 'open' WHERE id = ? AND base_state = 'paused'").run(t.id); },
    () => { const t = pick(tasks()); if (t) put("lease_reservations", { id: `RSV-${int(1e6)}`, task: t.id, holder: pick([11, 12, 13]), state: "pending", created_at: iso(clock.t), expires_at: iso(clock.t + 3 * MIN) }); },
    () => { const t = pick(tasks()); if (t) put("controls", { scope: `pause:task:${t.id}`, value: "{}", reason: "r", by: "b", at: iso(clock.t) }); }, () => ctx.db.prepare("DELETE FROM controls").run(),
    // An entry from before the assignment was stored, whose scope still names it, or not.
    () => { const t = pick(tasks()); if (!t) return; ctx.db.prepare("UPDATE audit SET data = json_remove(data, '$.record_ids', '$.inputs_merkle_root', '$.prior_digest') WHERE object = ? AND op = 'task.synthesize'").run(t.id); if (chance(0.3)) ctx.db.prepare("UPDATE tasks SET scope = 'other' WHERE id = ?").run(t.id); },
    () => { syn.auto_dispatch_digests = chance(0.6); ctx.policy = structuredClone(policy); }, () => clock.advance(pick([MIN, 3 * MIN, HOUR])), () => I.searchOpenTasks(ctx, { personId: 11, viewerSeed: "s", status: "all", limit: 50 }),
  ];
  for (let i = 0; i < 45; i++) run(pick(calls));
});

for (let n = 0; n < CASES; n++) it(`slots ${n}`, async () => {
  const { rnd, chance, int, pick } = source(n + SEED + 900_000);
  const env = makeEnv({ random: rnd }), { ctx, clock } = env, T = clock.t, put = putInto(env);
  const ids = [11, 12, 13, 14];
  for (const id of ids) put("people", { id, login: `u${id}`, created_at: "2020-01-01T00:00:00.000Z", tier: "T2", tier_inputs: MET, capability: "{}", updated_at: iso(T), tier_checked_at: iso(T) });
  const MIS = ["MIS-000001", "MIS-000002"];
  MIS.forEach((m, i) => {
    put("tasks", task(T, { id: `TASK-90000${i}`, slots: 5, synthetic: 1, subject: `${m}#misalignment`, subject_round: 1 }));
    put("misalignments", { id: m, grv_id: "GRV-000001", mission_lease: "GML-1", proposer: 750999, title: "T", proposal: "P", task_id: `TASK-90000${i}`, state: i && chance(0.3) ? "rejected" : "verifying", required_checks: 5, promote_threshold: 4, created_at: iso(T) });
  });
  put("tasks", task(T, { id: "TASK-000901", slots: 5 }));
  for (let i = 0; i < 9; i++) {
    const t = pick(["TASK-900000", "TASK-900000", "TASK-900001", "TASK-000901"]);
    put("leases", lease(T, { id: `LSE-00950${i}`, task: t, slot: i + 1, holder: pick(ids), state: pick(["fulfilled", "fulfilled", "fulfilled", "active"]), ended_at: iso(T - MIN), agent: JSON.stringify({ ...AGENT, model: "qwen3" }), hard_deadline: pick([iso(T - 1), iso(T + HOUR)]) }));
    for (let k = int(3); k > 0; k--) put("submissions", { lease: `LSE-00950${i}`, pr: 500 + int(9), pr_url: "u", claim_hash: "h", receipt_time: iso(T), closing: pick([1, 1, 1, 0]), at: iso(T - 10 * MIN) });
    if (chance(0.25) && t !== "TASK-000901") put("misalignment_checks", { misalignment_id: t === "TASK-900000" ? MIS[0] : MIS[1], lease_id: `LSE-00950${i}`, verifier: 11, model: "m", outcome: pick(["confirm", "refute", "guardrail_disregarded"]), at: iso(T) });
  }
  for (let pr = 500; pr < 509; pr++) if (chance(0.7)) put("prs", { pr, author: pick(ids), state: pick(["open", "closed", "closed", "merged"]), lease: chance(0.4) ? `LSE-00950${int(9)}` : null, updated_at: iso(T - HOUR) });
  const checked = new Map<number, number>();
  const reader = { pull: () => Effect.succeed(pick([null, { state: "closed", merged: false, merged_at: null }, { state: "open", merged: false, merged_at: null, author_id: pick(ids) }, { state: "closed", merged: true, merged_at: iso(T) }])) } as any;
  const calls: (() => unknown)[] = [
    () => M.restoreMisalignmentSlotsForClosedPrs(ctx, { ...(chance(0.6) ? { pr: 500 + int(9) } : {}), requestId: "rid", actor: "test" }), () => O.handleEvent(ctx, { type: "pr.closed", pr: 500 + int(9), ...(chance(0.2) ? { lease_release: "no-progress" } : {}) }, "rid"), () => O.handleEvent(ctx, { type: "pr.closed", pr: 500 + int(9) }, "rid"),
    () => { ctx.pullReader = reader; return reconcilePrs(ctx, reader, checked, undefined, () => {}); }, () => M.verifyMisalignment(ctx, pick(ids), pick(MIS), { lease: `LSE-00950${int(9)}`, verdict: pick(["confirm", "refuted", "guardrail", "Confirmed"]), reasoning: "because of it" }, "rid"),
    () => L.claimTask(ctx, pick(ids), { agent: { ...AGENT, model: "qwen3" }, task: pick(["TASK-900000", "TASK-900001"]) }, "rid"), () => ctx.db.prepare("UPDATE prs SET state = ? WHERE pr = ?").run(pick(["open", "closed"]), 500 + int(9)), () => clock.advance(pick([MIN, 25 * MIN])),
  ];
  for (let i = 0; i < 30; i++) try { await pick(calls)(); } catch { /* recorded */ }
});

// Work packets with the templates and records of this checkout. PACKETS=<tasks>.
if (process.env.PACKETS) it("packets", () => {
  const { pick } = source(5);
  const env = makeEnv({ root: REAL_ROOT }), { ctx, clock } = env, T = clock.t, put = putInto(env);
  for (const id of [11, 12]) put("people", { id, login: `u${id}`, created_at: "2020-01-01T00:00:00.000Z", tier: "T2", tier_inputs: MET, capability: "{}", updated_at: iso(T), tier_checked_at: iso(T) });
  const kinds = ctx.db.prepare("SELECT DISTINCT kind FROM tasks ORDER BY kind").all() as any[];
  for (const { kind } of kinds) {
    const rows = ctx.db.prepare("SELECT id FROM tasks WHERE kind = ? ORDER BY id").all(kind) as any[];
    for (let i = 0; i < Number(process.env.PACKETS); i++) {
      const t = pick(rows).id, id = `LSE-01${String(1000 + i).slice(1)}${kinds.findIndex((k) => k.kind === kind)}`;
      put("leases", lease(T, { id, task: t, slot: 30 + i, holder: 11, kind }));
      const l = L.leaseRow(ctx, id);
      if (l) run(() => L.workPacket(ctx, l));
    }
  }
}, 600_000);
