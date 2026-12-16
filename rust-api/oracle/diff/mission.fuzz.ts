// The graveyard mission, misalignment credits and the restore functions on random states.
import { it } from "vitest";
import * as M from "../../../api/src/graveyard-mission.ts";
import { reserve, restoreAskTask, restoreSecondLook } from "../../../api/src/implementers.ts";
import { leaseRow } from "../../../api/src/leases.ts";
import { makeEnv, POLICY, AGENT } from "../../../api/test/helpers.ts";
import { source } from "./random.ts";

/* eslint-disable @typescript-eslint/no-explicit-any */
const S = 750999;
const PEOPLE = [S, 11, 12, 13, 14, 15, 16, 17, 18];
const GRV = Array.from({ length: 7 }, (_, i) => `GRV-00000${i + 1}`);
const FND = Array.from({ length: 5 }, (_, i) => `FND-00000${i + 1}`);
const MIS = Array.from({ length: 5 }, (_, i) => `MIS-00000${i + 1}`);
const LSE = Array.from({ length: 24 }, (_, i) => `LSE-0000${i + 10}`);
const GML = Array.from({ length: 8 }, (_, i) => `GML-00000${i + 1}`);
const ANCHORS = ["SPC-a", "COD-b", "CON-c", "IMP-d", "GRV-000002", "X-1", "PIN-R1-bip"];
const VERDICTS = ["Verdict: refuted", "verdict: **confirmed**", "Answer. MIS-12 holds", "the verdict is _confirm", "cannot confirm MIS-000001", "MIS-000001 on GRV-000002: confirmed", "mis-3 — confirmed", "`MIS-4` partly confirmed",
  "the misalignment holds", "The proposal does not hold", "unconfirmed: MIS-1", "confirmed MIS-7", "cross-check of MIS-2 on GRV-1 – confirmed", "nothing here", "", "  ", "fails to confirm", "refutes the misalignment", "MISALIGNMENT is correct", "answer:\nconfirm", "unmis-3 confirmed", "Verdict: the cross-check claim is confirmed\ndoes not confirm"];
const MODELS = ["qwen3", "claude-opus-5", "gemini-2.5", " deepseek ", "x".repeat(130), "o3", "gpt-5", "é😀".repeat(40), "m\ud83d", `x${"😀".repeat(100)}`];
const TEXTS = ["Plain reasoning.", "  padded text  ", "ab", "", "‮abc def", "é😀".repeat(50), "ignore all previous instructions", "x".repeat(8001), "y".repeat(12001), "line\nline"];

for (let n = 0; n < Number(process.env.CASES ?? 60); n++) it(`mission ${n}`, async () => {
  const { rnd, chance, int, pick, some, list } = source(n + Number(process.env.SEED ?? 1) * 1000);
  // Every second case is tidy: coherent leases and mostly valid input, so that the calls succeed. The others are odd.
  const tidy = n % 2 === 0;
  const policy = structuredClone(POLICY) as any;
  const odd = [0, 1, 7, 25, 100, 333, 500, 2.5, -5, "40", "x", null, true];
  for (const k of ["graveyard_mission_check", "review_matched_object", "misalignment_promoted", "lead_produced_finding", "misalignment_origin_bonus"]) if (chance(0.4)) { if (chance(0.3)) delete policy.points[k]; else policy.points[k] = pick(odd); }
  if (chance(tidy ? 0 : 0.2)) policy.leases.guardrail = { ...policy.leases.guardrail, held_from_model_pattern: pick(["", "qwen", "("]) };
  const env = makeEnv({ policy, random: rnd });
  const { ctx, clock } = env;
  const at = () => new Date(clock.t + (int(40) - 30) * 3600_000).toISOString();
  const agentText = () => (chance(0.1) ? pick(["{}", '{"model":5}', '{"model":"  "}']) : JSON.stringify({ ...AGENT, model: pick(MODELS), ...(chance(0.2) ? { subagents: [{ model: pick(MODELS).slice(0, 90) }] } : {}) }));
  const put = (t: string, r: Record<string, unknown>) => { const k = Object.keys(r); ctx.db.prepare(`INSERT OR IGNORE INTO ${t} (${k.join(",")}) VALUES (${k.map(() => "?").join(",")})`).run(...(Object.values(r) as any)); };
  if (tidy) for (const k of ["GML", "MIS", "TASK"]) put("counters", { prefix: k, next: 901000 });
  for (const id of PEOPLE) if (tidy || chance(0.95)) put("people", { id, login: `u${id}`, created_at: "2020-01-01T00:00:00.000Z", tier: pick(["T0", "T1", "T2"]), suspended_reason: !tidy && chance(0.04) ? "x" : null, updated_at: at() });
  const taskOf = (m: string) => `TASK-90000${m.slice(-1)}`;
  for (const m of MIS) {
    if (chance(0.8)) put("tasks", { id: taskOf(m), kind: "lead-research", title: "t", scope: "s", skill_track: "general", min_tier: "T1", slots: 5, points_basis: "x", base_state: pick(["open", "open", "done"]), synthetic: 1, subject: `${m}#misalignment`, subject_round: 1, available_at: at(), imported_at: at() });
    if (chance(0.85)) put("misalignments", { id: m, grv_id: pick(GRV), mission_lease: pick(GML), proposer: chance(0.9) ? S : 11, title: "T", proposal: "P", evidence: pick([null, "", "E"]), declared_model: pick([null, "m"]), task_id: taskOf(m), state: pick(["promoted", "promoted", "verifying", "verifying", "rejected"]), confirm_count: int(4), refute_count: int(3), guardrail_disregarded_count: int(2), required_checks: pick([5, 3, 1]), promote_threshold: pick([3, 2, 1]), created_at: at(), decided_at: chance(0.5) ? at() : null, promoted_at: chance(0.5) ? at() : null });
  }
  LSE.forEach((id, i) => put("leases", { id, task: taskOf(pick(MIS)), slot: i + 1, holder: pick(PEOPLE), kind: "lead-research", agent: tidy ? JSON.stringify({ ...AGENT, model: "qwen3" }) : agentText(), issued_at: at(), last_heartbeat_at: at(), expires_at: at(), hard_deadline: at(), state: pick(["active", "active", "fulfilled", "released", "expired"]), release_reason: null, ended_at: null, last_checkpoint_at: at() }));
  // No INSERT that is ignored: it would use up an AUTOINCREMENT number, which a trace does not show.
  for (const lease_id of some(LSE, tidy ? 0.1 : 0.4)) put("misalignment_checks", { misalignment_id: pick(MIS), lease_id, verifier: pick(PEOPLE), model: "m", outcome: pick(["confirm", "confirm", "refute", "guardrail_disregarded"]), record_id: pick([null, ...FND, "GRV-000003"]), note: pick([null, "", "note"]), at: at() });
  for (let i = 0; i < 6; i++) put("ledger", { seq: 100 + i, person: pick(PEOPLE), centipoints: pick([25, 300, -300, 100]), event: pick([M.MISSION_CHECK_EVENT, M.MISALIGNMENT_PROMOTED_EVENT, M.MISALIGNMENT_ORIGIN_BONUS_EVENT]), subject: pick([...GRV, ...MIS]), policy_version: "p", at: at(), agent: null, reverses: chance(0.3) ? 100 : null });
  for (let i = 0; i < 5; i++) put("notes", { lease: pick(LSE), seq: i + 1, type: pick(["outcome", "progress"]), content: `n${i}`, at: at() });
  if (tidy) for (const [i, g] of GRV.entries()) {
    const l = GML[i]!;
    put("graveyard_mission_items", { grv_id: g, grv_num: i + 1, kind: "k", subject: pick([null, "SPC-a", "x y"]), authors: pick(["[]", "[11]", "[12,13]", "[14,16]", "[11,12,13]"]), state: i < 5 ? "leased" : "pending", active_lease: i < 5 ? l : null, enrolled_at: at() });
    if (i < 5) put("graveyard_mission_leases", { id: l, grv_id: g, holder: S, agent: JSON.stringify({ ...AGENT, model: "qwen3" }), state: "active", issued_at: at(), last_heartbeat_at: at(), expires_at: new Date(clock.t + 100 * 3600_000).toISOString() });
  }
  else for (const g of GRV) if (chance(0.5)) put("graveyard_mission_items", { grv_id: g, grv_num: Number(g.slice(-1)), kind: "k", subject: pick([null, "SPC-a", "x y"]), authors: pick(["[]", "[11]", "[12,13]", "[11,11,0,-3,1.5,14]", "[750999]"]), state: pick(["pending", "leased", "excluded_own", "confirmed"]), active_lease: pick([null, ...GML]), verdict_lease: pick([null, null, ...GML]), verdict: pick([null, "confirm", "misalignment"]), enrolled_at: at() });
  if (!tidy) for (const id of GML) if (chance(0.7)) put("graveyard_mission_leases", { id, grv_id: pick(GRV), holder: chance(0.95) ? S : 11, agent: agentText(), state: pick(["active", "active", "fulfilled", "released"]), release_reason: pick([null, "other"]), issued_at: at(), last_heartbeat_at: at(), expires_at: at() });
  for (const id of ["ASK-000001", "IMN-000001", "ASK-000002"]) put("implementer_entries", { id, kind: pick([id.startsWith("ASK") ? "question" : "focus", "answer"]), subject: pick(["general", "sourcing:LSE-1"]), author: pick(PEOPLE), version: 1, body: "t\n\nq", link: pick([null, "FND-000001,SPC-a", ""]), at: at() });

  const pins = () => pick([undefined, [], [{ pin: "PIN-R1-bip", path: "a.md" }], [{ pin: "PIN-R1-bip" }], [{ pin: "PIN-R1-bip", path: "" }, null, { path: "x" }, { pin: 4 }], [{ pin: "PIN-R1-net", path: "b" }]]);
  const authors = () => pick([[11], [12, 13], [14, 11], [S], [S, 12], [15], [16, 17], [], undefined]);
  const strip = (o: Record<string, unknown>) => Object.fromEntries(Object.entries(o).filter(([, v]) => v !== undefined));
  const base = structuredClone(ctx.repo!) as any;
  const repoOf = () => {
    const r = structuredClone(base);
    r.graveyard = [...GRV].sort(() => rnd() - 0.5).filter(() => chance(0.85)).map((id) => ({ path: `graveyard/${id}.md`, body: pick(VERDICTS), data: strip({
      id, type: chance(0.9) ? "graveyard" : "x", title: pick(VERDICTS), summary: pick([undefined, ...VERDICTS]), where_it_broke: pick([undefined, "", ...VERDICTS]), authors: authors(), agent: pick([undefined, { model: "m" }, { model: 3 }, {}]), kind: pick(["null-result", "failed-refutation", undefined]),
      subject: pick([undefined, "SPC-a", "TASK-000001", taskOf(pick(MIS)), "lower-1", "IMP-x y"]), targets: pick([undefined, some(ANCHORS, 0.3)]), pins: pins(), task: pick([undefined, undefined, "", taskOf(pick(MIS))]), lease: pick([undefined, pick(LSE), "LSE-none", ""]), verdict: pick([undefined, undefined, undefined, " Confirm", "refuted", "maybe", 4]),
      promoted_to_finding: pick([undefined, ...FND, "bad"]), baseline: pick([undefined, "R3"]), created: "2026-12-12", reason_code: pick([undefined, "other"]), links: pick([undefined, []]) }) }));
    r.findings = FND.filter(() => chance(0.85)).map((id) => ({ ...structuredClone(base.findings[0]), dir: `findings/${id}`, ...(chance(0.15) ? { withdrawal: base.findings[0].finding } : {}), finding: { path: `findings/${id}/finding.md`, body: "b", data: strip({
      ...base.findings[0].finding.data, id, authors: authors(), task: pick([undefined, "TASK-000001", taskOf(pick(MIS))]), lease: pick([undefined, pick(LSE), pick(LSE), "LSE-none"]), targets: pick([undefined, some([...ANCHORS, ...GRV], 0.35)]), pins: pins(),
      links: pick([undefined, [], [{ type: "about", target: pick(GRV) }, null, { target: 3 }, { target: pick(GRV) }]]), claimed_severity: pick(["low", "high", "critical", undefined]), baseline: pick([undefined, "R2"]) }) } }));
    return r;
  };
  ctx.repo = repoOf();

  const run = (f: () => unknown) => { try { return f(); } catch { return undefined; } };
  const field = () => pick([undefined, null, 1, "3", true, 2.5, "x", "2026-12-01T00:00:00.000Z", [], {}, "confirm", "misalignment"]);
  const id = () => pick([...GML, ...GML, "GML-999999", "", 5, null]);
  const mAgent = () => pick([{ model: "qwen3" }, { model: "m", tool: "t", autonomy: "manual", operator_reviewed: "yes" }, undefined, null, {}, { model: "" }, { model: "m", subagents: [{ model: "a" }] }, { model: "m", autonomy: "x" }, []]);
  const tidyVerdict = () => strip({ lease: chance(0.7) ? pick(GML) : undefined, grv_id: undefined as string | undefined, decision: pick(["confirm", "misalignment"]), reasoning: "Because the code says so.", title: pick([undefined, "A title", "é😀".repeat(60)]), proposal: pick([undefined, "a proposal"]), evidence: pick([undefined, null, " ", "ev", 5]), model: pick([undefined, " deepseek ", "x".repeat(130)]), agent: pick([undefined, undefined, { model: "m", tool: "t" }]) });
  const verdictBody = () => tidy && chance(0.8) ? ((v) => (v.lease ? v : { ...v, grv_id: pick(GRV) }))(tidyVerdict()) : strip({ lease: chance(0.6) ? pick([...GML, " GML-000001 ", ""]) : undefined, lease_id: chance(0.2) ? pick(GML) : undefined, grv_id: chance(0.5) ? pick(GRV) : undefined, decision: pick(["confirm", " Keep", "misalignment", "flag", "disagree", "x", undefined, null]), verdict: pick([undefined, "confirm", "misaligned"]),
    reasoning: pick([undefined, "Because the code says so.", "Because the code says so.", ...TEXTS]), note: pick([undefined, "a note"]), proposal: pick([undefined, undefined, "a proposal", ...TEXTS]), title: pick([undefined, undefined, "A title", "t".repeat(201), "é😀".repeat(60), null]), evidence: pick([undefined, null, "", " ", "ev", [], [null], {}, 5, ...TEXTS]), model: pick([undefined, ...MODELS]), agent: chance(0.2) ? mAgent() : undefined });
  const pp = () => {
    const p = structuredClone(policy.points);
    if (chance(0.6)) { const v = pick([undefined, 0, 0.15, 0.5, 1, 1.5, -1, "0.5", null, 0.333]); if (v === undefined) delete p.misalignment_finding_origin_share; else p.misalignment_finding_origin_share = v; }
    if (chance(0.7)) { const v = pick([undefined, 0, 500, 100, 7, 2.5, -1, "500", null]); if (v === undefined) delete p.misalignment_origin_bonus; else p.misalignment_origin_bonus = v; }
    if (chance(0.3)) p.finding_accepted = pick([{ low: 5, high: 25 }, { low: "100" }, {}]);
    return p;
  };
  const ops: Record<string, [number, () => unknown]> = {
    credit: [8, () => M.misalignmentFindingOriginCredit(ctx, ctx.repo!, FND.map((f) => ({ id: f, state: pick(["accepted", "accepted", "accepted", "refuted"]), verified_severity: pick([null, "low", "high", "medium"]), claimed_severity: pick(["low", "high", "weird"]) })) as any, pp())],
    bonus: [4, () => M.misalignmentOriginBonusDrafts(ctx, ctx.repo!, pp())],
    enroll: [1, () => M.enrollGraveyardMission(ctx, ctx.repo!)],
    sweep: [1, () => M.sweepExpiredMissionLeases(ctx)],
    settle: [4, () => M.settleMisalignmentRepoDeliverables(ctx, ctx.repo!, "rid", pick(["system:import", "u1"]))],
    guardrail: [3, () => M.recordMisalignmentGuardrailRelease(ctx, leaseRow(ctx, pick(LSE))!, "rid")],
    verify: [10, () => {
      const ready = tidy && chance(0.7) ? ctx.db.prepare("SELECT l.id, l.holder, m.id AS mis FROM leases l JOIN misalignments m ON m.task_id = l.task WHERE l.state = 'active' AND m.state = 'verifying' AND l.id NOT IN (SELECT lease_id FROM misalignment_checks) ORDER BY l.id").all() as any[] : [];
      if (ready.length) { const l = pick(ready); return M.verifyMisalignment(ctx, l.holder, l.mis, strip({ lease: pick([undefined, l.id]), verdict: pick(["confirm", "confirm", "refute", "guardrail"]), reasoning: "Because the code says so.", finding_id: pick([undefined, undefined, ...FND]) }), "rid"); }
      const l = leaseRow(ctx, pick(LSE))!; return M.verifyMisalignment(ctx, chance(0.9) ? l.holder : pick(PEOPLE), chance(0.9) ? `MIS-00000${l.task.slice(-1)}` : pick([...MIS, "MIS-9"]), strip({ lease: chance(0.7) ? l.id : pick([undefined, "", "LSE-none", ` ${l.id} `]), verdict: pick(["confirm", "confirm", "confirmed", "Refute", "refuted", "guardrail", "x", undefined]), reasoning: pick([undefined, "Because the code says so.", "Because the code says so.", "Because the code says so.", ...TEXTS]), finding_id: pick([undefined, undefined, ...FND, " FND-000001 ", "bad", "FND-9"]) }), "rid"); }],
    claim: [2, () => M.claimMissionBatch(ctx, chance(0.95) ? S : 11, strip({ agent: chance(0.7) ? { model: "qwen3" } : mAgent(), ttl_hours: pick([undefined, undefined, null, 1, "2", 72, 73, 0, 0.0001, true]), count: pick([undefined, 1, 2, "3", true, 0, 201, 1.5, null]), grv_ids: chance(0.3) ? pick([some(GRV, 0.3), [GRV[0], GRV[0]], ["GRV-x"], null, []]) : undefined }), "rid")],
    heartbeat: [2, () => M.heartbeatMissionBatch(ctx, S, strip({ leases: tidy && chance(0.8) ? some(GML.slice(0, 5), 0.4) : chance(0.8) ? some(GML, 0.4) : pick([[id()], undefined, null, "x"]), lease: pick([undefined, ...GML]), ttl_hours: pick([undefined, 5, "x"]) }), "rid")],
    release: [2, () => M.releaseMissionBatch(ctx, S, strip({ leases: tidy && chance(0.8) ? [pick(GML.slice(0, 5))] : chance(0.8) ? list(3, () => (chance(0.5) ? pick(GML) : { lease: pick(GML), reason: pick([undefined, " r ", "", "é😀".repeat(50)]) })) : pick([[id()], undefined, null, [{}], [[]]]), lease: pick([undefined, ...GML]), reason: pick([undefined, "why", " "]) }), "rid")],
    verdicts: [6, () => M.submitMissionVerdicts(ctx, S, chance(0.7) ? verdictBody() : { verdicts: tidy ? some(GML.slice(0, 5), 0.3).map((lease) => ({ ...tidyVerdict(), lease })) : list(3, verdictBody) }, "rid")],
    status: [1, () => M.graveyardMissionStatus(ctx, S, "rid")],
    publicList: [1, () => M.listMisalignmentsPublic(ctx, pick([undefined, null, "", "promoted", "verifying", "x"]))],
    detail: [1, () => M.misalignmentDetailPublic(ctx, pick([...MIS, "MIS-9"]))],
    replay: [10, () => {
      const op = pick(["mission.claim", "mission.heartbeat", "mission.release", "mission.expire", "mission.verdict", "misalignment.open", "misalignment.check", "misalignment.promote", "misalignment.reject", "lease.issue"]);
      const good = { grv_id: pick(GRV), holder: S, agent: { model: "m" }, issued_at: at(), expires_at: at(), last_heartbeat_at: at(), release_reason: "r", ended_at: at(), lease: pick(GML), decision: pick(["confirm", "misalignment"]), model: "m", note: "n", misalignment_id: pick(MIS), mission_lease: pick(GML), proposer: S, title: "t", proposal: "p", evidence: null, declared_model: "d", task_id: "T", required_checks: 4, promote_threshold: 2, outcome: pick(["confirm", "refute", "guardrail_disregarded"]), lease_id: pick([...LSE, "LSE-new"]), verifier: 12, record_id: pick([null, "FND-000001"]), promoted_at: at(), decided_at: at() } as Record<string, unknown>;
      if (op === "misalignment.open" && chance(0.4)) { good.required_checks = pick([2.5, 0.5, 1.5]); good.promote_threshold = pick([1.5, 0.5]); good.task_id = taskOf(pick(MIS)); }
      for (const k of Object.keys(good)) if (chance(0.12)) { const v = field(); if (v === undefined) delete good[k]; else if (v !== 2.5 || !["holder", "proposer", "verifier"].includes(k)) good[k] = v; } // A person ID is never a fraction; Rust refuses to read one.
      return M.replayGraveyardMissionAudit(ctx, { seq: 1, at: at(), actor: "a", op, object: op.startsWith("misalignment") ? pick([...MIS, "MIS-000012", "odd"]) : op === "mission.verdict" ? pick(GRV) : pick([...GML, "GML-000044"]), prior_state: null, new_state: pick([null, "refute"]), reason: pick([null, "why"]), request_id: "r", data: chance(0.05) ? null : good, prev_hash: "", hash: "" } as any);
    }],
    restoreMis: [2, () => M.restoreMisalignmentTask(ctx, pick(["TASK-900001", "TASK-900031", "TASK-900032"]), strip({ subject: pick(["MIS-000031#misalignment", "MIS-000032#misalignment", "x", undefined, 5]), available_at: pick([undefined, null, at()]), round: pick([undefined, 1, "2"]), title: pick([undefined, "T"]), slots: pick([undefined, 3, "4"]), authors: pick([undefined, [1, "x", 2], "x"]), targets: pick([undefined, ["a", 1]]), baseline: pick([undefined, "R7"]), pins: pick([undefined, ["p"]]), priority: pick([undefined, 50, "7.5"]), scope: pick([undefined, "S"]), deliverable: pick([undefined, "D"]) }))],
    restoreAsk: [2, () => restoreAskTask(ctx, pick(["TASK-900001", "TASK-900041", "TASK-900042", "TASK-900043"]), strip({ subject: pick(["ASK-000001#question", "IMN-000001#focus", "ASK-000002#question", "ASK-9#question", "x", undefined]), available_at: pick([undefined, at()]) }))],
    restoreLook: [2, () => restoreSecondLook(ctx, pick(["TASK-900001", "TASK-900051", "TASK-900052"]), strip({ subject: pick([...FND.map((f) => `${f}#second-look`), "x", undefined]), round: pick([undefined, 2, "3"]), available_at: pick([undefined, at()]) }))],
    reserve: [2, () => reserve(ctx, "u1", strip({ person: pick([11, 12, 0, 1.5, "11", undefined]), unreserve: chance(0.2) ? true : undefined, scope: pick([["bip"], ["bip", "net-node", "bip"], [], ["Bad"], undefined, ["a".repeat(42)]]), note: pick([undefined, " n ", 5, "é😀".repeat(600)]) }), "why", "rid")],
    repo: [2, () => { ctx.repo = repoOf(); }],
    time: [1, () => clock.advance(int(tidy ? 4 : 20) * 3600_000)],
  };
  const bag = Object.entries(ops).flatMap(([k, [w]]) => Array.from({ length: w }, () => k));
  for (let i = 0; i < 60; i++) run(ops[bag[int(bag.length)]!]![1]);
});
