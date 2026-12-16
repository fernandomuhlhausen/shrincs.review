const R = "/srv/shrincs-port/rsapi", OUT = "/srv/shrincs-port/diff";
const { makeCtx, defaultConfig } = await import(R + "/api/src/context.ts");
const { openDb } = await import(R + "/api/src/db.ts");
const { loadRepo, loadPolicy } = await import(R + "/checker/src/index.ts");
const T = await import(R + "/api/src/tasks.ts");
const AR = await import(R + "/api/src/autoreview.ts");
const G = await import(R + "/api/src/guardrail.ts");
const W = await import(R + "/api/src/window.ts");
const LS = await import(R + "/api/src/leases.ts");
const LA = await import(R + "/api/src/linked-accounts.ts");
const { runSqlRead } = await import(R + "/api/src/sqlite-reads.ts");
const root = R + "/tests/fixtures/content", now = new Date("2026-12-10T12:00:00Z");
let seed = 11; 
// mulberry32. A product above 2^53 would lose bits and make the numbers repeat after some 10,000 draws.
const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <T,>(a: T[]): T => a[Math.floor(rnd() * a.length)]!;
const repo = loadRepo(root);
const FND = repo.findings.map((b: any) => b.finding.data.id), REV = repo.findings.flatMap((b: any) => b.reviews.map((r: any) => r.data.id));
const LREV = repo.findings.flatMap((b: any) => b.reviews.map((r: any) => r.data.lease)).filter(Boolean);
const people = [...new Set([...repo.findings.flatMap((b: any) => [...b.finding.data.authors, ...b.reviews.flatMap((r: any) => r.data.authors)]), 42, 43])] as number[];
const at = () => new Date(now.getTime() + Math.floor((rnd() - 0.8) * 4) * 3600_000 - Math.floor(rnd() * 3) * 60_000).toISOString();
const TASK = ["TASK-000001", "TASK-000002", "TASK-000003", "TASK-900001", "TASK-900002"], LSE = [...new Set([...LREV, "LSE-000901", "LSE-000902", "LSE-000903", "LSE-000904"])] as string[];
const agents = ['{"model":"claude-opus","tool":"t"}', '{"model":"Gemini 4"}', '{"model":"qwen","subagents":[{"model":"GPT-6"}]}', '{}', '{"model":5}', '{"model":" AéB "}'];
const opt = (f: () => unknown, p = 0.5) => (rnd() < p ? f() : null);
const tables: Record<string, [number, () => Record<string, unknown>]> = {
  people: [12, () => ({ id: pick(people), login: "u" + pick([1, 2, 3, 4, 5, 6]), created_at: at(), tier: pick(["T0", "T1", "T3"]), probation_started: opt(at, .2), suspended_reason: opt(() => pick(["x", ""]), .3), updated_at: at() })],
  tasks: [9, () => { const synthetic = pick([0, 1, 1]); return { id: pick(TASK.concat(["TASK-000004", "TASK-000005", "TASK-900003"])), kind: pick(["lead-research", "finding-review", "area-review"]), title: "t", scope: "s", skill_track: "general", min_tier: "T0", slots: pick([0, 1, 2]), points_basis: "x", base_state: pick(["open", "open", "done"]), synthetic, subject: pick([...FND.map((f: string) => f + "#escalation"), FND[0], "A#sourcing", "A#misalignment", "ASK-1#question", "ASK-2#question", null]), subject_round: pick([1, 1, 2]), available_at: at(), imported_at: at(), backlog: pick([0, 0, 1]), targets: pick(["[]", '["CON-a"]', "bad"]) }; }],
  leases: [16, () => ({ id: pick(LSE), task: pick(TASK), slot: pick([1, 2, 3, 4, 5, 6, 7, 8]), holder: pick(people), kind: pick(["lead-research", "finding-review"]), agent: pick(agents), issued_at: at(), last_heartbeat_at: at(), expires_at: at(), hard_deadline: at(), state: pick(["active", "fulfilled", "released", "released", "expired"]), release_reason: opt(() => pick(["guardrail", "guardrail", "no-progress"]), .9), ended_at: opt(at, .8), last_checkpoint_at: at(), public_reason: opt(() => pick(["", "why"])) })],
  lease_ids: [8, () => ({ id: pick([...REV, "REV-000900", "TASK-000007", "TASK-900009"]), lease: pick(LSE), prefix: pick(["REV", "TASK"]), person: 1, at: at() })],
  submissions: [8, () => ({ lease: pick(LSE), pr: pick([1, 2, 3, 4, 5]), pr_url: "u" + pick([1, 2, 3]), claim_hash: "h", receipt_time: at(), closing: pick([0, 1]), finding_id: opt(() => "F", .3), at: at() })],
  prs: [5, () => ({ pr: pick([1, 2, 3, 4, 5]), author: 1, state: pick(["open", "merged", "closed"]), lease: opt(() => pick(LSE)), updated_at: at() })],
  human_confirmations: [4, () => ({ review: pick(REV), person: pick(people), at: at() })],
  review_history: [10, () => ({ reviewer: pick(people), author: pick(people), subject: pick([...FND, FND[0] + "#second-look"]), at: rnd() < .7 ? at() : "2026-12-01", violation: pick([0, 0, 1]), source: "s" })],
  controls: [2, () => ({ scope: pick(["cluster:a", "cluster:b", "pause:global"]), value: JSON.stringify({ members: [pick(people), pick(people)] }), reason: "r", by: "b", at: at() })],
  implementer_entries: [2, () => ({ id: pick(["ASK-1", "ASK-2"]), kind: "question", subject: pick(["sourcing:LSE-1", "-"]), author: 1, version: 1, body: "b", at: at() })],
  audit: [10, () => ({ seq: Math.floor(rnd() * 1e6), at: at(), actor: "a", op: pick(["task.state", "task.state", "x"]), object: pick(TASK), reason: pick(["subject-decided", "answered-retired", "answered-retired", "z", null]), request_id: "r", data: pick([null, '{"rule":"q"}', "{}"]), prev_hash: "", hash: "" })],
  misalignments: [3, () => ({ id: "MIS-" + pick([1, 2, 3, 4]), grv_id: pick(["GRV-000001", "GRV-000002", FND[0]]), mission_lease: "m", proposer: 1, title: "t", proposal: "p", task_id: "T", state: pick(["promoted", "promoted", "open"]), created_at: at(), decided_at: opt(at), promoted_at: opt(at) })],
  designations: [6, () => { const object = pick([...FND, "GRV-000001", "TVS-000001", "CON-a"]); const b = repo.findings.find((x: any) => x.finding.data.id === object); return { object, kind: b ? "finding" : "object", job: "j", content_hash: "c", verdict: pick(["valid", "invalid", "duplicate", "needs-info"]), severity: opt(() => pick(["low", "high"])), confidence: pick([0.5, 1, 0.9]), duplicate_of: opt(() => FND[1], .3), citations: "[]", reasoning: pick(["ok", "could not be verified"]), model: "m", cost_micros: pick([100, 1234567]), effect: pick(["decides", "provisional"]), confirmed_by: opt(() => "u1", .4), confirmed_at: opt(at, .4), at: at(), proof_related: pick([0, 0, 1]), prover_verified_by: opt(() => "u1", .3), prover_verified_at: opt(at, .3), finding_hash: b ? pick([null, AR.findingContentHash(b), "0".repeat(64)]) : null }; }],
};
const enc = (v: any): unknown => v instanceof Map ? Object.fromEntries([...v].map(([k, x]) => [k, enc(x)]).sort()) : v instanceof Set ? [...v] : v === undefined ? null : v;
const all: unknown[] = [];
for (let n = 0; n < 150; n++) {
  const file = `${OUT}/t${n}.db`, db = openDb(file);
  for (const b of repo.findings as any[]) for (const r of b.reviews) if (rnd() < .5) {
    const t = "TASK-9001" + b.finding.data.id.slice(-2);
    db.prepare("INSERT OR IGNORE INTO tasks (id, kind, title, scope, skill_track, min_tier, slots, points_basis, base_state, synthetic, subject, subject_round, available_at, imported_at) VALUES (?, 'finding-review', 't', 's', 'general', 'T0', ?, 'x', 'open', 1, ?, 1, ?, ?)").run(t, pick([1, 2]), b.finding.data.id + "#escalation", at(), at());
    db.prepare("INSERT OR IGNORE INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, state, last_checkpoint_at) VALUES (?, ?, 1, 1, 'finding-review', '{}', ?, ?, ?, ?, 'fulfilled', ?)").run(pick([r.data.lease, "LSE-00099" + Math.floor(rnd() * 9)]), t, at(), at(), at(), at(), at());
  }
  for (const [t, [k, f]] of Object.entries(tables)) for (let i = 0; i < k; i++) { const r = f(); const c = Object.keys(r); db.prepare(`INSERT OR IGNORE INTO ${t} (${c.join(",")}) VALUES (${c.map(() => "?").join(",")})`).run(...(Object.values(r) as any)); }
  db.exec("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode = DELETE;");
  const ctx = makeCtx({ db, clock: { now: () => now }, repoRoot: root, config: defaultConfig(), secrets: {}, policy: loadPolicy(R) } as any);
  (ctx.policy.dispatch as any).question_pick_delay_minutes = 120; ctx.repo = repo;
  const d = T.memoizedReads(T.deriveCtx(ctx)), ids = [...FND, "GRV-000001", "GRV-000002", "TVS-000001", "CON-a", "NONE"];
  const o: Record<string, unknown> = {};
  o.people = people.map((p) => d.people(p)); o.leases = FND.map((f: string) => d.activeReviewLeases!(f));
  o.closed = FND.flatMap((f: string) => [1, 2].map((r) => d.escalationClosed!(f, r)));
  o.designation = ids.map((i) => d.designation!(i) ?? null); o.noPromoted = ids.map((i) => AR.designationLookup(ctx, { includePromotedMisalignments: false })(i) ?? null);
  o.notCounted = REV.map((r: string) => LA.linkedAccountNotCounted(ctx, repo)(r) ?? null);
  o.recorded = REV.flatMap((r: string) => people.slice(0, 4).flatMap((p) => FND.slice(0, 2).map((f: string) => d.reviewRecordedAt!(r, p, f) ?? null)));
  o.confirmed = REV.flatMap((r: string) => people.map((p) => d.humanConfirmed!(r, p))); o.final = d.requireFinalAutoReview;
  o.fingerprint = AR.designationsFingerprint(ctx); o.effective = AR.effectiveDesignations(ctx); o.all = AR.allDesignations(ctx);
  const rows = (db.prepare("SELECT * FROM tasks ORDER BY id").all() as any[]);
  o.embargo = rows.map((t) => T.questionPickEmbargo(ctx, t)); o.decided = TASK.map((t) => [T.closedAsDecided(ctx, t), T.retiredAsAnswered(ctx, t)]);
  o.live = enc(runSqlRead(db, T.readSlotCounts(undefined, now.toISOString()))); o.merged = enc(T.allMergedSlots(ctx)); o.escalations = T.closedEscalations(ctx);
  o.stats = G.guardrailStats(ctx); o.isHeld = TASK.map((t) => G.isGuardrailHeld(ctx, t)); o.fromAgent = agents.map((a) => G.heldFromAgent(ctx, JSON.parse(a)));
  o.window = W.windowStatus(ctx) ?? null;
  const ls = (db.prepare("SELECT * FROM leases ORDER BY id").all() as any[]); o.grace = ls.map((l) => LS.inGrace(ctx, l, now)); o.public = ls.map((l) => LS.leasePublic(ctx, l)); o.room = people.map((p) => LS.hasActiveLeaseRoom(ctx, p));
  all.push(o); db.close();
}
await Bun.write(OUT + "/db.json", JSON.stringify({ people, FND, REV, ids: [...FND, "GRV-000001", "GRV-000002", "TVS-000001", "CON-a", "NONE"], TASK, agents, all }));
console.log("ok"); process.exit(0);
