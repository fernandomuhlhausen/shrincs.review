// Every public and private read on random states, as each kind of caller, plus the export and the rebuild from the audit log.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { it } from "vitest";
import { allAudit, appendAudit } from "../../../api/src/audit.ts";
import { publicBoard } from "../../../api/src/board.ts";
import { buildSnapshot, exportData, intakeItems, protocolInfo, rebuildFromAudit, renderIntake, snapshotLeases } from "../../../api/src/snapshot.ts";
import { readResearchBoard } from "../../../api/src/research.ts";
import { runSqlRead } from "../../../api/src/sqlite-reads.ts";
import { allTasksPublic, taskPublic } from "../../../api/src/tasks.ts";
import { signInternal } from "../../../checker/src/internal-hmac.ts";
import { AGENT, makeEnv, POLICY, REAL_ROOT } from "../../../api/test/helpers.ts";
import { source } from "./random.ts";

/* eslint-disable @typescript-eslint/no-explicit-any */
const S = 750999, MIN = 60_000, HOUR = 60 * MIN, DAY = 24 * HOUR;
const PEOPLE = [S, 11, 12, 13, 14, 15, 16, 17, 18];
const LSE = Array.from({ length: 34 }, (_, i) => `LSE-0090${i + 10}`);
const KINDS = ["lead-research", "lead-research", "finding-review", "object-review", "area-review", "refute-attempt", "reproduce", "graph-curation", "unsolicited-finding", "statement-check", "unknown"];
const STATES = ["open", "open", "open", "open", "open", "done", "retired", "proposed", "paused", "stale-baseline"];
const TITLES = ["Plain title", "é😀 title", "  two\nlines ", "<b>&\"'", "x".repeat(139), "y".repeat(140), `${"z".repeat(139)}é!`, `${"w ".repeat(80)}end`, ""];
const MODELS = ["qwen3", "claude-opus-5", "openai/gpt-6.1-sol", "gemini-2.5", "x/o3"];
const MD = ["plain", "**b** <script>x</script>", "- a\n- b\n\n  c", "www.a.b [x](javascript:1) [y](https://z)", "# T\n\n| a | b |\n|---|:-:|\n| `c` | 2 |", "", "a[^1]\n\n[^1]: note", "```js\nlet x = '<';\n```"];
const iso = (t: number) => new Date(t).toISOString();

for (let n = 0; n < Number(process.env.CASES ?? 40); n++) it(`reads ${n}`, async () => {
  if (!process.versions.bun) throw new Error("run this with bun x --bun vitest");
  const { rnd, chance, int, pick, some } = source(n + Number(process.env.SEED ?? 1) * 1000);
  const policy = structuredClone(POLICY) as any;
  const set = (o: any, k: string, values: unknown[], p = 0.4) => { if (chance(p)) { const v = pick(values); if (v === undefined) delete o[k]; else o[k] = v; } };
  const lp = policy.leases, dp = policy.dispatch;
  Object.assign(policy.rates, { signin_start_per_hour_per_address: 1000, ...(chance(0.9) ? { public_reads_per_minute: 100_000, public_burst: 10_000, internal_per_minute_per_address: 10_000 } : { public_burst: 7, internal_per_minute_per_address: 4 }) });
  set(lp, "guardrail", [undefined, { ...lp.guardrail, hold_after_releases: pick([0, 1, 2]) }, { ...lp.guardrail, held_from_model_pattern: pick(["", "qwen|o3\\b"]) }]);
  set(lp, "stuck", [undefined, { ...lp.stuck, no_progress_minutes: 30, release_after_minutes: 60 }]);
  set(lp, "review_kinds", [["finding-review"], ["finding-review"], undefined], 0.3);
  set(lp, "grace_minutes", [60, 0, 0.1]);
  set(lp, "attention_block_hours", [1, 24]);
  set(lp, "heartbeat_interval_minutes", [5, 30]);
  set(dp, "single_answer_kinds", [undefined, [], ["lead-research"], ["lead-research", "area-review"]], 0.5);
  set(dp, "active_window", [{ ...dp.active_window, enabled: false }, { ...dp.active_window, enabled: true, size: 4, refill_below: 2 }, undefined], 0.6);
  set(policy.rates, "questions", [undefined, { ...policy.rates.questions, queue_max_pending: 3 }]);
  const autoReview = chance(0.5) ? { functionName: "f", model: "m", invoke: async () => undefined, ...(chance(0.5) ? { maxInFlight: 7 } : {}), ...(chance(0.5) ? { limits: { perItemUsd: 1, perDayUsd: 12.5, perMonthUsd: 99 } } : {}) } : undefined;
  const root = chance(0.5) ? `${REAL_ROOT}/tests/fixtures/content` : undefined;
  const env = makeEnv({ policy, random: rnd, ...(root ? { root } : {}), ...(autoReview ? { autoReview: autoReview as any } : {}), config: { contentRepo: pick(["shrincsnet/shrincs.review", "a/b"]), siteOrigin: pick(["https://shrincs.review", "https://x.y/&"]) } });
  const { ctx, clock } = env;
  const T = clock.t;
  const near = (t: number) => iso(t + pick([-1, 0, 1]));
  const at = () => (chance(0.3) ? near(T - pick([0, 5 * MIN, 15 * MIN, 20 * MIN, 30 * MIN, HOUR, DAY, 7 * DAY])) : iso(T - int(300) * pick([7_000, MIN, 10 * MIN]) + pick([0, 1, 500])));
  const soon = () => pick([near(T), near(T + 20 * MIN), iso(T + int(48) * HOUR), iso(T - int(90) * MIN), "bad date"]);
  const put = (t: string, r: Record<string, unknown>) => { const k = Object.keys(r); ctx.db.prepare(`INSERT OR IGNORE INTO ${t} (${k.join(",")}) VALUES (${k.map(() => "?").join(",")})`).run(...(Object.values(r) as any)); };
  const gov = structuredClone(ctx.governance) as any;
  gov.maintainers = [...(gov.maintainers ?? []), { id: 12, login: "u12" }];
  const day = (d: number) => iso(T + d * DAY).slice(0, 10);
  if (chance(0.5)) gov.throughput = some([11, 13, 14], 0.6).map((id) => ({ id, login: `u${id}`, profile: pick(Object.keys(policy.throughput.profiles)), granted_by: "m", granted_at: day(-3), expires: iso(T + pick([-DAY, 0, HOUR, 9 * DAY])), reason: "r" }));
  if (chance(0.5)) gov.implementers = some([13, 14], 0.7).map((id) => ({ id, login: `u${id}`, scope: ["bip"], affiliation: "x", granted_by: "m", granted_at: day(-3), expires: day(pick([-1, 0, 5])), reason: "r" }));
  ctx.governance = gov;

  const callers: [string, Record<string, string>][] = [["anonymous", {}]];
  for (const id of [11, 12, 14, S]) callers.push([`u${id}`, { authorization: `Bearer ${await env.signIn(id, `u${id}`)}` }]);
  const b = await env.browserSignIn(13, "u13");
  callers.push(["cookie", { cookie: b.cookie }]);
  const orchestrator = await (await env.internal("/internal/orchestrator/credential", { run_id: `run-${n}` })).json() as any;
  callers.push(["orchestrator", { authorization: `Bearer ${orchestrator.access_token}` }], ["bad bearer", { authorization: "Bearer shr_at_x" }]);

  for (const id of PEOPLE) if (chance(0.85)) put("people", { id, login: `u${id}`, created_at: at(), tier: pick(["T0", "T1", "T2", "T3"]), updated_at: at() });
  for (const id of PEOPLE) ctx.db.prepare("UPDATE people SET probation_started = ?, suspended_reason = ?, tier_inputs = ? WHERE id = ?").run(chance(0.2) ? at() : null, chance(0.15) ? pick(["x", ""]) : null, pick(["{}", '{"accepted_outputs":3,"b":1,"2":0}', "bad"]), id);
  const odd = chance(0.1), loose = chance(0.12), wrong = (v: unknown, p = 0.2) => (loose && chance(p) ? pick(["x", "0x10", "", 1.5, 1e300, "7 "]) : v);
  const own = (ctx.db.prepare("SELECT id FROM tasks ORDER BY id").all() as any[]).map((r) => r.id as string);
  const TASK = Array.from({ length: 30 }, (_, i) => `TASK-0005${i + 10}`);
  const subjects = ["FND-000001#escalation", "FND-000001", "ASK-000001#question", "ASK-000002#question", "IMN-000001#focus", "LEAD-auto-FND-000001-1", "LEAD-auto-GRV-000001-12", "MIS-000001#misalignment", "MIS-000002#misalignment", "AREA-x#sourcing", "strat#digest", null, "z"];
  for (const id of TASK) {
    const synthetic = pick([0, 1, 1]);
    put("tasks", { id, kind: pick(KINDS), title: pick(TITLES), scope: "s", targets: pick(["[]", "[]", '["SPC-state","X"]', "bad", '"text"', "{}"]), baseline: pick(["R0", "R1"]), skill_track: pick(["general", "lean"]), min_tier: pick(["T0", "T1"]), tools: odd ? pick(["[]", "null", '{"2":1,"1":2}', '"text"']) : pick(["[]", '["Python 3"]', "bad"]),
      slots: wrong(pick([0, 1, 1, 2, 3])), priority: wrong(pick([0, 0, 5, 98, -1]), 0.1), points_basis: "x", base_state: pick(STATES), synthetic, subject: synthetic ? pick(subjects) : null, subject_round: int(50), available_at: pick([at(), near(T), iso(T + HOUR)]), flagged: pick([0, 0, 1, 2]),
      path: synthetic && chance(0.8) ? null : `tasks/${id}.md`, imported_at: at(), backlog: pick([0, 0, 1]) });
  }
  const everyTask = [...own, ...TASK];
  const leasesInContent = [...ctx.repo!.findings.flatMap((f) => [f.finding.data.lease, ...f.reviews.map((r) => r.data.lease)]), ...ctx.repo!.graveyard.map((g) => g.data.lease), ...ctx.repo!.coverage.map((g) => g.data.lease)].filter((l) => typeof l === "string") as string[];
  const tie = at();
  // SQLite refuses `guardrailStats`, and with it the snapshot, when an agent is not JSON.
  const badAgent = chance(0.1) ? "bad" : "{}";
  for (const id of [...LSE, ...new Set(leasesInContent)]) {
    const state = pick(["active", "active", "active", "fulfilled", "fulfilled", "released", "released", "expired", "revoked"]);
    put("leases", { id, task: chance(0.8) ? pick(TASK.slice(0, 16)) : pick([...everyTask, "TASK-000999"]), slot: 1 + int(5), holder: pick(PEOPLE), kind: pick(KINDS), agent: [JSON.stringify({ ...AGENT, model: pick(MODELS) }), JSON.stringify({ model: "q", subagents: [{ model: pick(MODELS) }] }), "{}", badAgent, '{"z":1,"2":3,"a":null}'][int(5)]!,
      issued_at: at(), last_heartbeat_at: pick([at(), at(), "bad"]), expires_at: soon(), hard_deadline: soon(), extensions_used: int(3), points_locked: pick([null, 100, 2.5]), state, release_reason: state === "released" ? pick(["guardrail", "guardrail", "submitted", "other", "blocked-tool", "blocked-knowledge", "premise-doubtful"]) : null,
      ended_at: state === "active" ? null : at(), last_checkpoint_at: at(), public_reason: pick([null, null, "", "a <reason> & more"]), hb_seq: int(4), exclusive: pick([0, 0, 1]), picked: pick([0, 1]) });
    for (let k = int(3); k > 0; k--) put("submissions", { lease: id, pr: 1 + int(22), pr_url: `https://github.com/a/b/pull/${int(99)}`, claim_hash: "h", receipt_time: at(), closing: pick([0, 1, 1]), finding_id: pick([null, null, "FND-000001"]), at: chance(0.5) ? tie : at() });
    for (let k = int(3); k > 0; k--) put("notes", { lease: id, task: "T", author: 11, type: pick(["progress", "obstacle"]), content: pick(["we are blocked on x", "progress: 1 of 2", "é <b>"]), at: at() });
    for (let k = int(3); k > 0; k--) put("lease_ids", { id: `${pick(["REV", "FND"])}-00${1000 + int(999)}`, lease: id, prefix: "REV", person: 11, at: at() });
  }
  for (let pr = 1; pr <= 22; pr++) if (chance(0.8)) put("prs", { pr, author: pick([...PEOPLE, 999]), state: pick(["open", "open", "merged", "merged", "closed"]), failing_since: chance(0.4) ? pick([at(), "bad"]) : null, lease: chance(0.5) ? pick(LSE) : null, updated_at: at() });
  for (let k = 0; k < 8; k++) put("lease_reservations", { id: `RSV-${k}`, task: pick(TASK.slice(0, 20)), holder: pick([S, 11, 40 + k]), state: pick(["pending", "pending", "confirmed", "expired"]), created_at: at(), expires_at: pick([near(T), iso(T + 2 * MIN)]) });
  for (const id of ["ASK-000001", "ASK-000002", "ASK-000003", "ASK-000004", "IMN-000001", "IMC-000001"]) if (chance(0.8)) {
    put("implementer_entries", { id, kind: id.startsWith("ASK") ? "question" : id.startsWith("IMN") ? "focus" : "context", subject: pick(["general", "sourcing:LSE-009010", "FND-000001"]), author: pick(PEOPLE), version: 1, category: id.startsWith("IMC") ? "note" : null, body: pick([`${pick(TITLES)}\n\nsecond`, pick(TITLES)]), why: null, at: at(), ...(id.startsWith("ASK") ? { link: pick([null, "SPC-state", "X,SPC-state", "SPC-statex", ""]) } : {}) });
    if (id.startsWith("ASK") && chance(0.8)) put("question_reviews", { question: id, decision: pick(["pending", "pending", "approved", "rejected"]), reason: pick([null, "spam"]), note: pick([null, "n"]), by: 12, queued_at: pick([tie, at()]), decided_at: null });
  }
  for (let k = 1; k < 34; k++) if (chance(0.7)) put("intake", { id: `FND-0001${k + 10}`, pr: 1 + int(40), pr_url: pick([`https://github.com/a/b/pull/${k}`, `https://github.com/a/b/pull/${k}?x`, "javascript:1"]), title: pick(TITLES), claim: pick(MD), body: pick(MD), finding_type: "a<b", claimed_severity: pick(["low", "high"]), author: pick([11, 77]), author_login: pick(["u11", "", "<x>"]), received_at: pick([at(), tie]),
    state: pick(["intake", "intake", "intake", "intake-rejected", "withdrawn", "merged", "redacted", "secret"]), redaction: pick([null, '{"category":"c<","content_sha256":"s","reason":"r"}', "bad", '{"category":"c"}']) });
  for (let k = 0; k < 40; k++) put("auto_review_jobs", { id: `ARJ-${k}`, kind: "finding", object: `FND-${k}`, content_hash: "c", state: pick(["queued", "dispatched", "done", "done", "auto-review-failed", "auto-review-failed", "backlog"]), reserved_micros: int(3e6), actual_micros: int(9e6), day: pick([day(0), day(0), day(-1), null]), month: pick([day(0).slice(0, 7), "2026-01", null]), created_at: at(), updated_at: pick([at(), tie, near(T - 10 * MIN)]),
    error: pick([null, "", "Dispatch TIMEOUT after", "it timed out", "result failed validation: x", "duplicate_of FND-9", "invoke rejected: y", "PayLoad big", "over 240000", "Too Large", "secret text"]) });
  const objects = [...ctx.repo!.findings.map((f) => f.finding.data.id as string), ...ctx.repo!.nodes.map((x) => x.data.id as string).slice(0, 6), "GRV-000001", "NONE-1"];
  for (const object of some(objects, 0.7)) put("designations", { object, kind: object.startsWith("FND") ? "finding" : "object", job: "j", content_hash: "c", verdict: pick(["valid", "invalid", "duplicate", "needs-info"]), severity: pick([null, "low", "high", "critical"]), confidence: pick([0.5, 1, 0.905, 0.333]), duplicate_of: pick([null, "FND-000002"]), citations: pick(["[]", '[{"pin":"p","path":"x","check":"verified"}]']), reasoning: "ok", model: "m", cost_micros: 1234567,
    effect: pick(["decides", "provisional", "provisional"]), confirmed_by: pick([null, null, "u1"]), confirmed_at: pick([null, at()]), at: pick([at(), tie]), proof_related: pick([0, 1]), prover_verified_by: pick([null, "u1"]), prover_verified_at: null, finding_hash: null });
  for (let k = 0; k < 24; k++) put("reports", { id: `RPT-${k}`, kind: pick(["prior-work", "content-concern"]), reporter: 11, object: `FND-${k}`, note: "private note", at: pick([at(), tie]), state: pick(["open", "open", "closed"]) });
  for (let k = 0; k < 12; k++) { put("merges", { subject: `S-${k}`, merged_at: at() }); put("deliveries", { id: `D-${k}`, at: at() }); put("bug_reports", { id: `B-${k}`, reporter: 11, day: pick([day(0), day(-1)]), component: "api", severity: "minor", title: "t", outcome: pick(["filed", "plus-one", "manual"]), at: at() }); }
  for (let k = 0; k < 20; k++) put("ledger", { seq: 100 + k, person: pick(PEOPLE), centipoints: pick([100, -50, 12.5, 0]), event: pick(["review", "reversal", "reconcile-adjust"]), subject: "s", policy_version: "p", at: at(), agent: pick([null, '{"model":"x"}', "bad"]), reverses: pick([null, 3, 101, 105]) });
  for (let k = 0; k < 3; k++) put("orchestrator_runs", { id: `R-${k}`, at: pick([tie, at()]), data: `{"b":${k},"a":[2.50]}` });
  for (const scope of some(["pause:global", "pause:kind:lead-research", "mode"], 0.12)) put("controls", { scope, value: scope === "mode" ? '{"mode":"degraded-no-leases"}' : "{}", reason: "why <b>", by: "u12", at: at() });
  if (chance(0.3)) put("implementer_accepted", { person: 11, scope: '["bip"]', at: at() });
  for (let k = int(30); k > 0; k--) appendAudit(ctx.db, { at: at(), actor: pick(["u11", "u12", "u999", "u00011", "system:x", "u1x"]), op: pick(["content.sync", "content.sync", "x.y"]), object: pick(["a".repeat(40), "FND-000001", "TASK-000510"]), new_state: pick(["imported", "failed", null as any]), request_id: "r", data: chance(0.5) ? { k, "2": "é", "1": [1.5] } : undefined } as any);

  // Outage grace, seen by the live status. Runs of the scheduler: proposals, and answers to the board as it is now or was.
  for (const id of some(LSE, 0.3)) put("meta", { key: `outage_grace:${id}`, value: pick([at(), near(T), iso(T + HOUR), "bad", ""]) });
  // The strict catalog refuses text in a number column.
  const board = loose ? { questions: [], revision: "x" } : JSON.parse(JSON.stringify(runSqlRead(ctx.db, readResearchBoard(ctx)))) as any;
  const asked = [...board.questions.map((q: any) => q.task), "TASK-000999"];
  const pass = () => {
    const actions = some([0, 1, 2], 0.6).map(() => ({ type: pick(["pr.task-split", "pr.task-merge", "issue.open"]), status: pick(["done", "done", "failed", undefined]), object: pick([`${pick(everyTask)},${pick(everyTask)}`, pick(asked), 5, "x"]), inverse: "i" }));
    const assessments = some(["scope", "evidence", "coverage", "x"], 0.7).map((role) => ({ role, selection: pick([null, { task: pick(asked), reason: pick(["clarify-scope", "seek-controls", "z"]) }]) }));
    return { at: pick([iso(T - HOUR), iso(T - 23 * HOUR), iso(T - DAY), iso(T + HOUR), undefined]), dry_run: pick([false, false, true, undefined]), actions: pick([actions, actions, "x"]), council: pick([undefined, { revision: pick([board.revision, board.revision, "x"]), assessments }]) };
  };
  for (let k = 0; k < 6; k++) put("orchestrator_runs", { id: `P-${k}`, at: pick([near(T), near(T - DAY), iso(T - HOUR), iso(T - 5 * HOUR)]), data: JSON.stringify(pass()) });

  const ids = [...some(TASK, 0.35), ...some(own, 0.2), "TASK-999999", "x%20y", "%ZZ"];
  const PATHS = ["/api/v1/tasks",
    ...some(["limit=3", "limit=1&cursor=c2", "cursor=c1", "limit=", "cursor=", "limit=0", "limit=501", "limit=500", "limit=2.0", "limit=0x2", "limit=1e2", "limit=%202", "limit=x", "cursor=c9999999", "cursor=c999999", "cursor=1", "limit=2&state=open", "limit=2&claimable=1&cursor=c1", "limit=4&kind=lead-research", "limit=2&limit=3", "state=open&claimable=1"], 0.5).map((q) => `/api/v1/tasks?${q}`),
    ...some(["limit=1", "limit=2&offset=1", "offset=1", "offset=9999", "limit=0", "limit=x", "offset=-1", "limit=&offset=", "limit=1.0", "target=SPC-state", "target=FND-000001&limit=1", "target=", "target=a%20b", "target=-x", "limit=x&target=-", `target=${"a".repeat(126)}`, `target=${"a".repeat(127)}`], 0.4).map((q) => `/api/v1/follow-ups?${q}`), "/api/v1/tasks?claimable=1", "/api/v1/tasks?claimable=true&kind=lead-research", "/api/v1/tasks?claimable=no&state=backlog", "/api/v1/tasks?state=open&kind=", "/api/v1/tasks?state=nope", "/api/v1/tasks?kind=area-review&kind=lead-research&x=1", ...ids.map((id) => `/api/v1/tasks/${id}`),
    "/api/v1/queue", "/api/v1/status", "/api/v1/designations", `/api/v1/designations/${pick(objects)}`, "/api/v1/protocol/latest", "/api/v1/protocol/0.3.9", "/api/v1/protocol/a%2Fb", "/api/v1/board", "/api/v1/leases", "/api/v1/leases?include_grace=0", ...some(LSE, 0.2).map((id) => `/api/v1/leases/${id}`), "/api/v1/leases/none",
    "/api/v1/audit", `/api/v1/audit?after=${pick(["0", "3", "-1", "2.9", "1e300", "x", "", "0x3", " 4 "])}&limit=${pick(["1", "0", "500", "501", "500.9", "x", "", "3.9", "1e300", "-2"])}`, `/api/v1/audit?op=${pick(["content.sync", "", "task.import"])}&object=${pick(["FND-000001", ""])}&limit=2&limit=9`, "/api/v1/audit/verify", "/api/v1/snapshot", "/api/v1/status/live", "/api/v1/guardrails",
    ...some(Array.from({ length: 34 }, (_, i) => `FND-0001${i + 10}`), 0.25).flatMap((id) => [`/findings/${id}`, `/findings/${id}/`, `/findings/${id}/index.html`]), "/findings/x%22%3E", "/findings/FND-1", "/api/v1/me", "/api/v1/me/attention", "/api/v1/me/ledger", "/api/v1/auth/sessions", "/api/v1/follow-ups", "/api/v1/questions", ...some(["target=SPC-state", "target=X", "target=", "target=a/b", "target=X&target=SPC-state"], 0.5).map((q) => `/api/v1/questions?${q}`), "/api/v1/questions/queue", "/api/v1/implementer"];
  const signed = async (path: string, change: Record<string, string> = {}) => env.req("GET", path, { headers: { ...signInternal(env.hmacKey, String(Math.floor(clock.t / 1000)), `dlv-${int(1e9)}`, "", { method: "GET", pathWithQuery: path }) as any, ...change } });
  for (const path of PATHS) {
    for (const [, headers] of some(callers, chance(0.25) ? 1 : 0.3)) {
      await env.req(chance(0.04) && !path.endsWith("/live") ? "HEAD" : "GET", path, { headers: { ...headers, ...(chance(0.2) ? { "x-forwarded-for": ["2001:db8::1", "::ffff:1.2.3.4", "a, 9.9.9.9", ""][int(4)]! } : {}) } });
      if (chance(0.5)) clock.advance(pick([1, 1_000, 1_999, 2_000, 14_999, 15_000, 16_000]));
    }
  }
  const grace = "/api/v1/leases?include_grace=1";
  await signed(grace);
  await signed("/internal/orchestrator/research");
  await env.req("GET", "/internal/orchestrator/research");
  await signed(`${grace}&include_grace=0`);
  await env.req("GET", grace);
  for (const change of [{ "x-shrincs-timestamp": "1" }, { "x-shrincs-signature-v2-256": `sha256=${"0".repeat(64)}` }, { "x-shrincs-signature-256": "" }, { "x-shrincs-delivery": "" }]) await signed(grace, change);

  const run = (f: () => unknown) => { try { return f(); } catch { return undefined; } };
  run(() => allTasksPublic(ctx)); run(() => allTasksPublic(ctx, { backlog: false })); run(() => publicBoard(ctx)); run(() => intakeItems(ctx)); run(() => protocolInfo(ctx, "latest"));
  for (const sel of [undefined, { all: true }, { active: true }, { graceSince: iso(T - HOUR) }, { recentSince: iso(T - DAY) }, { id: pick(LSE) }]) run(() => snapshotLeases(ctx, sel as any));
  if (!loose) for (const t of ctx.db.prepare("SELECT * FROM tasks ORDER BY id").all().slice(-12)) run(() => taskPublic(ctx, t as any));
  // The two versions word a failure differently: no redaction that lacks a field, and no broken agent.
  if (!ctx.db.prepare("SELECT 1 FROM intake WHERE id = 'FND-000111' AND state = 'redacted'").get()) run(() => renderIntake(ctx, "FND-000111"));
  if (badAgent !== "bad") run(() => buildSnapshot(ctx, pick([0, 1, 5]), { allTasks: true }));
  const dir = mkdtempSync(join(tmpdir(), "reads-export-"));
  run(() => exportData(ctx, dir, pick([1, 7, 1000])));
  rmSync(dir, { recursive: true, force: true });

  // Rebuild from what the log holds, with entries of every kind that the rebuild replays.
  const entries: any[] = [];
  const log = (op: string, object: string, data?: unknown, more: Record<string, unknown> = {}) => entries.push({ at: at(), actor: pick(["u11", "u12"]), op, object, request_id: "r", ...(data === undefined ? {} : { data }), ...more });
  const l = () => pick(LSE.slice(0, 8));
  for (const id of LSE.slice(0, 8)) log("lease.issue", id, { task: pick(everyTask), slot: 1 + LSE.indexOf(id), holder: pick(PEOPLE), kind: pick(KINDS), agent: pick([AGENT, null, undefined]), issued_at: at(), expires_at: at(), hard_deadline: at(), points_locked: pick([null, 5, undefined]), exclusive: pick([true, false, undefined]), picked: pick([true, 1]), reserved_ids: pick([undefined, [`REV-00${2000 + LSE.indexOf(id)}`]]) });
  const ops: (() => void)[] = [
    () => log("task.synthesize", pick(TASK), { subject: pick(["FND-000001#second-look", "ASK-000001#question", "IMN-000001#focus", "AREA-x#sourcing", "strat#digest", "MIS-000001#misalignment", "FND-000001"]), kind: "lead-research", title: "t", scope: "s", targets: ["X"], available_at: pick([at(), undefined]), backlog: pick([true, undefined]) }),
    () => log("task.import", pick(everyTask), { backlog: pick([true, false]) }, { reason: pick([undefined, "moved"]) }), () => log(pick(["task.reid", "lease.retask"]), pick(TASK), { to: pick(["TASK-000777", "", undefined]), leases: pick([[l(), l()], [], [1, l()]]) }),
    () => log("lease.checkpoint", l(), { expires_at: at(), last_heartbeat_at: at(), hb_seq: pick([3, undefined]) }), () => log("lease.extend", l(), { hard_deadline: at(), extensions_used: 1, ext_seq: pick([undefined, 2]) }), () => log("lease.release", l(), { release_reason: "other", ended_at: at() }), () => log("lease.expire", l(), { ended_at: at() }),
    () => log("lease.fulfill", l()), () => log("lease.revoke", l(), { ended_at: at() }, { reason: "bad" }), () => log("lease.reassign", l()), () => log("lease.submission", l(), { pr: 1 + int(3), pr_url: "u", claim_hash: pick(["h", "i"]), receipt_time: at(), closing: pick([true, false]), finding_id: pick([null, "FND-000001"]) }),
    () => log("lease.note", l(), { seq: entries.length + 1, task: "T", type: "progress", content: "c", flags: pick([undefined, ["a"]]) }), () => log("id.reserve", l(), { ids: [`FND-00${3000 + entries.length}`, `TASK-${pick(["000900", "900123"])}`].slice(0, 1 + int(2)), lease: l(), prefix: "FND", person: 11 }),
    () => log("ledger.post", "x", { seq: entries.length + 1, person: 11, centipoints: pick([5, -2.5]), event: "review", subject: "s", policy_version: "p", at: at(), agent: pick([null, AGENT]), reverses: pick([null, 1]) }), () => log("person.tier", pick(["u11", "u90"]), { login: pick(["zed", undefined, ""]), inputs: pick([undefined, { a: 1 }]) }, { new_state: pick(["T2", undefined]) }),
    () => log("implementer.accept", "u11", { scope: ["bip"] }), () => log(pick(["implementer.context", "question.ask", "implementer.focus"]), pick(["IMC-000021", "ASK-000031", "IMN-000001"]), { kind: "question", subject: "s", author: 11, version: pick([undefined, 2]), body: pick(["b", undefined]), why: pick([null, "w"]) }), () => log("question.queue", "ASK-000031"),
    () => log("question.review", "ASK-000031", { reason: "spam", by: pick([12, null, undefined]) }, { new_state: pick(["approved", undefined]) }), () => log("person.profile", "u11", { capability: pick([undefined, { tools: ["x"] }]) }), () => log("person.cooldown", "u11", { cooldown_until: pick([null, at()]) }), () => log("control.clear-lease-penalty", pick(["u11", "x"]), { since: pick([undefined, at()]) }),
    () => log("task.flag", pick(everyTask)), () => log("task.state", pick(everyTask), { subject: pick(["FND-000001", "LEAD-auto-GRV-000001-12", undefined]), prior_round: 1, backlog: pick([true, undefined]) }, { new_state: pick(["retired", "open"]), reason: pick(["round-superseded", "follow-up-restored", "answered-retired", "answer-reverted", "misalignment-decided", "sourcing-complete", "other", undefined]) }),
    () => log(pick(["window.promote", "window.trim", "window.release"]), "window", { tasks: some(everyTask, 0.3), kinds: ["lead-research"], kept: some(everyTask, 0.2), protected: [] }), () => log("auto-review.designate", "FND-000001", { verdict: "valid", kind: "finding", confidence: 0.5 }), () => log("unknown.op", "x", { a: 1 }),
  ];
  for (let k = 0; k < 45; k++) pick(ops)();
  const scratch = makeEnv({ policy, ...(root ? { root } : {}) });
  // Every entry is appended once, so that the chain holds; then a new database is rebuilt from them.
  scratch.ctx.db.exec("DROP TRIGGER audit_no_delete; DELETE FROM audit");
  for (const e of entries) appendAudit(scratch.ctx.db, e);
  const chain = allAudit(scratch.ctx.db);
  const fresh = makeEnv({ policy, ...(root ? { root } : {}) });
  for (const t of ["leases", "lease_ids", "tasks", "audit", "ledger", "notes", "counters"]) { fresh.ctx.db.exec(`DROP TRIGGER IF EXISTS ${t}_no_delete; DELETE FROM ${t}`); }
  run(() => rebuildFromAudit(fresh.ctx, chain));
  if (chance(0.3)) { const bad = structuredClone(chain); bad[3]!.object = "changed"; run(() => rebuildFromAudit(fresh.ctx, bad)); }
});
