// Questions to the swarm (ADR 0039): POST /api/v1/questions for anyone at T1 or above, an open lead-research task at
// once, the asker cannot claim it, a daily cap, duplicate refusal, content lints, snapshot and rebuild, credit, and the
// implementer focus route unchanged. All IDs here are synthetic; no real person's name or ID appears in this file.
import { mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { isEnvelope, loadRepo, type RepoContent } from "@shrincs/checker";
import { defaultConfig, makeCtx } from "../src/context.ts";
import { all, get, openDb, run } from "../src/db.ts";
import { eligibleFor } from "../src/leases.ts";
import { personRow } from "../src/people.ts";
import { exportData, rebuildFromAudit } from "../src/snapshot.ts";
import { importRepo, taskPublic, taskRow } from "../src/tasks.ts";
import { FIXTURE, POLICY, REAL_ROOT, makeEnv, type TestEnv } from "./helpers.ts";

const CONTENT = resolve(REAL_ROOT, "tests", "fixtures", "content");
const ASKER = 7_100_001;
const OTHER = 7_100_002;
const OBSERVER = 7_100_003;
const EXCEPTED = 7_100_004;
const IMPL = 7_100_005;
const MAINT = 1; // the maintainer in api/test/fixtures/repo/governance/maintainers.yaml

const j = async (r: Response) => (await r.json()) as any;
const policyWith = (extra: Record<string, unknown> = {}) => {
  const p = structuredClone(POLICY);
  (p.rates as Record<string, unknown>).questions = { auto_task: true, auto_tasks_per_person_per_day: 25, auto_task_slots: 1, priority: 5, ...extra };
  return p;
};
const ask = (env: TestEnv, token: string, body: Record<string, unknown>) => env.req("POST", "/api/v1/questions", { token, body });
const Q = { title: "Counter rollback after a hot restore", question: "Which signer paths re-read the counter from durable storage before the next signature?" };

describe("POST /api/v1/questions (ADR 0039)", () => {
  it("a T1 person's question opens an open lead-research task at once, enveloped and audited", async () => {
    const env = makeEnv({ policy: policyWith() });
    const t = await env.signIn(ASKER, "asker");
    const res = await ask(env, t, { ...Q, why: "Decides whether reuse is reachable.", targets: ["FND-000001", "SPC-wots-c"] });
    expect(res.status).toBe(200);
    const r = await j(res);
    expect(r).toMatchObject({ state: "open", approval: expect.stringContaining("none needed"), you: expect.stringContaining("cannot claim") });
    expect(r.question).toMatchObject({ id: "ASK-000001", label: "Question", asker: ASKER, asker_login: "asker", targets: ["FND-000001", "SPC-wots-c"], task: r.task, state: "open", priority: 5 });
    for (const f of ["title", "question", "why"]) expect(isEnvelope(r.question[f])).toBe(true);
    expect(r.question.title.content).toContain(Q.title);
    expect(r.question.why.content).toContain("Decides whether reuse is reachable.");
    const task = env.ctx.db.prepare("SELECT * FROM tasks WHERE id = ?").get(r.task) as any;
    expect(task).toMatchObject({ kind: "lead-research", subject: "ASK-000001#question", synthetic: 1, base_state: "open", slots: 1, priority: 5, min_tier: "T1" });
    expect(task.title).toBe("Question: ASK-000001");
    expect(taskPublic(env.ctx, { ...task, title: `Question: ${Q.title}` }).title).toBe("Question: ASK-000001");
    expect(JSON.parse(task.subject_authors)).toEqual([ASKER]);
    expect(JSON.parse(task.targets)).toEqual(["FND-000001", "SPC-wots-c"]);
    expect(task.scope).toContain("ASK-000001");
    // Public audit: the question (with its text) and the task synthesis, both under the asker's ID.
    expect(env.ctx.db.prepare("SELECT actor, op FROM audit WHERE object = 'ASK-000001'").get()).toEqual({ actor: `u${ASKER}`, op: "question.ask" });
    expect(env.ctx.db.prepare("SELECT actor, op FROM audit WHERE object = ?").get(r.task)).toEqual({ actor: `u${ASKER}`, op: "task.synthesize" });
    // Public, cached list.
    const list = await env.req("GET", "/api/v1/questions");
    expect(list.headers.get("cache-control")).toContain("public");
    const body = await j(list);
    expect(body.questions.map((q: any) => q.id)).toEqual(["ASK-000001"]);
    // ?target= keeps only questions naming that record; the filtered read has its own cache entry.
    expect((await j(await env.req("GET", "/api/v1/questions?target=SPC-wots-c"))).questions.map((q: any) => q.id)).toEqual(["ASK-000001"]);
    expect((await j(await env.req("GET", "/api/v1/questions?target=SPC-other"))).questions).toEqual([]);
    expect((await env.req("GET", "/api/v1/questions?target=..%2F")).status).toBe(400);
    // The longest target a question may name (5-letter prefix, 120 characters) can be filtered on; one more is refused.
    expect((await env.req("GET", `/api/v1/questions?target=SPCAB-${"a".repeat(120)}`)).status).toBe(200);
    expect((await env.req("GET", `/api/v1/questions?target=SPCAB-${"a".repeat(121)}`)).status).toBe(400);
    expect(body.ask).toMatchObject({ route: "POST /api/v1/questions", limits: { per_person_per_utc_day: 25, open: true } });
    // The task is listed like any other.
    expect((await j(await env.req("GET", `/api/v1/tasks/${r.task}`))).kind).toBe("lead-research");
  });

  it("the repository policy opens two slots per question above batch lead-research priority", async () => {
    // rates-10: priority 92 (above batch lead-research 66-90), 2 slots.
    expect((POLICY.rates as any).questions).toEqual({ auto_task: true, auto_tasks_per_person_per_day: 25, auto_task_slots: 2, priority: 92, review_tiers: ["T0"], queue_per_person_per_day: 10, queue_max_pending: 500 });
    expect((POLICY.rates as any).questions.priority).toBeGreaterThanOrEqual((POLICY.dispatch as any).directed_priority_min);
    const env = makeEnv();
    const t = await env.signIn(ASKER, "asker");
    const r = await j(await ask(env, t, Q));
    expect(taskRow(env.ctx, r.task)).toMatchObject({ slots: 2, priority: 92, base_state: "open" });
  });

  it("an eligibility exception and a maintainer open a task at once, the maintainer at implementer priority; no sign-in is refused", async () => {
    const env = makeEnv({ policy: policyWith() });
    expect((await env.req("POST", "/api/v1/questions", { body: Q })).status).toBe(401);

    env.ctx.governance.exceptions = [{ id: EXCEPTED, login: "excepted", tier: "T1", reason: "synthetic", issue: 1, granted_by: "maint", granted_at: "2026-12-01", expires: "2999-01-01" } as never];
    const te = await env.signIn(EXCEPTED, "excepted", { ageDays: 10 });
    expect((await j(await ask(env, te, Q))).state).toBe("open");

    const tm = await env.signIn(MAINT, "maint");
    const m = await j(await ask(env, tm, { title: "Grinding counter bound", question: "Is the lowest valid WOTS+C grinding counter required of every signer or only recommended?" }));
    expect(m.question.priority).toBe((POLICY.rates as any).implementer_focus.priority);
    expect(taskRow(env.ctx, m.task)?.priority).toBe((POLICY.rates as any).implementer_focus.priority);
  });

  it("caps tasks per person per UTC day; past the cap the request is refused until the next day", async () => {
    const env = makeEnv({ policy: policyWith({ auto_tasks_per_person_per_day: 2 }) });
    const t = await env.signIn(ASKER, "asker");
    const q = (n: string) => ({ title: `Distinct topic ${n}`, question: `Unrelated question number ${n} about subject ${n}?` });
    expect((await j(await ask(env, t, q("alpha")))).state).toBe("open");
    expect((await j(await ask(env, t, q("bravo")))).state).toBe("open");
    const third = await ask(env, t, q("charlie"));
    expect(third.status).toBe(403);
    const b = await j(third);
    expect(b).toMatchObject({ error: "limit-reached", reason: expect.stringContaining("at most 2 questions per person per UTC day") });
    expect(b.retry_after).toBeGreaterThan(0);
    expect((env.ctx.db.prepare("SELECT COUNT(*) AS n FROM implementer_entries WHERE kind = 'question'").get() as any).n).toBe(2);
    // Per person.
    const t2 = await env.signIn(OTHER, "other");
    expect((await j(await ask(env, t2, q("delta")))).state).toBe("open");
    // The next UTC day the cap starts again.
    env.clock.advance(b.retry_after * 1000);
    const t3 = await env.signIn(ASKER, "asker");
    expect((await j(await ask(env, t3, q("echo")))).state).toBe("open");
    // With the switch off every question is refused.
    const off = makeEnv({ policy: policyWith({ auto_task: false }) });
    const to = await off.signIn(ASKER, "asker");
    expect(await j(await ask(off, to, Q))).toMatchObject({ error: "not-eligible", reason: expect.stringContaining("questions-closed") });
  });

  it("the asker cannot claim the task; another eligible person can", async () => {
    const env = makeEnv({ policy: policyWith() });
    const t = await env.signIn(ASKER, "asker");
    const r = await j(await ask(env, t, Q));
    await env.signIn(OTHER, "other");
    const task = taskRow(env.ctx, r.task)!;
    const cap = { tracks: [], tools: [] } as any;
    expect(eligibleFor(env.ctx, personRow(env.ctx, ASKER)!, task, cap, { conflicted: false, probation: false })).toEqual({ ok: false, reason: "independence:own-question" });
    expect(eligibleFor(env.ctx, personRow(env.ctx, OTHER)!, task, cap, { conflicted: false, probation: false })).toEqual({ ok: true });
  });

  it("refuses near-duplicates of open questions, implementer focus and open follow-ups, naming the existing ID", async () => {
    const env = makeEnv({ root: CONTENT, policy: policyWith() });
    const t = await env.signIn(ASKER, "asker");
    expect((await j(await ask(env, t, Q))).question.id).toBe("ASK-000001");
    // Same words, different case and punctuation, from someone else.
    const t2 = await env.signIn(OTHER, "other");
    const dup = await ask(env, t2, { title: "counter rollback, after a HOT restore!", question: "Something else entirely about signatures and grinding?" });
    expect(dup.status).toBe(409);
    expect(await j(dup)).toMatchObject({ error: "invalid-input", reason: expect.stringMatching(/^duplicate-of ASK-000001: /) });
    // An open follow-up from merged work (tests/fixtures/content FND-000001).
    const fu = await ask(env, t2, { title: "Hot backup and the stateless fallback", question: "After restoring from a hot backup, is anything in the spec forcing the signer onto the stateless path before the next stateful signature?" });
    expect(await j(fu)).toMatchObject({ reason: expect.stringMatching(/^duplicate-of LEAD-auto-FND-000001-1: /) });
    // An implementer focus question.
    env.ctx.governance.implementers = [{ id: IMPL, login: "impl", scope: ["net-node"], affiliation: "Synthetic", granted_by: "maint", granted_at: "2000-01-01", expires: "2999-01-01" }];
    const ti = await env.signIn(IMPL, "impl");
    const f = await j(await env.req("POST", "/api/v1/implementer/focus", { token: ti, body: { title: "Mempool policy for hybrid keys", question: "Which hybrid key types does the node relay by default?" } }));
    const dupFocus = await ask(env, t2, { title: "Mempool policy for hybrid keys", question: "A different question body with other words?" });
    expect(await j(dupFocus)).toMatchObject({ reason: expect.stringMatching(new RegExp(`^duplicate-of ${f.entry.id}: `)) });
    // Once the earlier question's task is done it is no longer open, and the same question may be asked again.
    env.ctx.db.prepare("UPDATE tasks SET base_state = 'done' WHERE subject = 'ASK-000001#question'").run();
    expect((await j(await ask(env, t2, Q))).state).toBe("open");
  });

  it("lints and validates every field", async () => {
    const env = makeEnv({ policy: policyWith() });
    const t = await env.signIn(ASKER, "asker");
    const bad = async (body: Record<string, unknown>, reason: RegExp) => {
      const r = await ask(env, t, body);
      expect(r.status, JSON.stringify(body).slice(0, 80)).toBe(400);
      expect((await j(r)).reason).toMatch(reason);
    };
    await bad({ ...Q, question: "Does the bidi override ‮ hide anything?" }, /^question: control-or-bidi-characters/);
    await bad({ ...Q, title: "Zero​width⁦isolate" }, /^title: control-or-bidi-characters/);
    await bad({ ...Q, why: "tab\u0007bell" }, /^why: control-or-bidi-characters/);
    await bad({ ...Q, title: "x".repeat(201) }, /^title: at most 200/);
    await bad({ ...Q, question: "y ".repeat(501) }, /^question: at most 1000/);
    await bad({ ...Q, why: "z".repeat(1001) }, /^why: at most 1000/);
    await bad({ ...Q, title: "Two\nlines" }, /^title: one line/);
    await bad({ question: Q.question }, /^title: text required/);
    await bad({ title: Q.title }, /^question: text required/);
    await bad({ ...Q, targets: ["not an id"] }, /^targets: /);
    await bad({ ...Q, targets: "FND-000001" }, /^targets: /);
    await bad({ ...Q, scope: "net-node" }, /^unknown field scope/);
    expect(all(env.ctx.db, "SELECT id FROM implementer_entries")).toHaveLength(0);
    // Exactly at the limits is fine.
    expect((await ask(env, t, { title: "t".repeat(200), question: "q".repeat(1000), why: "w".repeat(1000) })).status).toBe(200);
  });

  it("is in the snapshot and the bulk export, not in the implementer views, and survives a rebuild from the audit log", async () => {
    const env = makeEnv({ policy: policyWith() });
    const t = await env.signIn(ASKER, "asker");
    const r = await j(await ask(env, t, { ...Q, why: "Because." }));
    const snap = await j(await env.req("GET", "/api/v1/snapshot"));
    expect(snap.questions).toHaveLength(1);
    expect(snap.questions[0]).toMatchObject({ id: "ASK-000001", task: r.task, task_state: "open", state: "open", asker: ASKER });
    expect(isEnvelope(snap.questions[0].question)).toBe(true);
    expect(snap.implementer.entries).toEqual([]);
    expect((await j(await env.req("GET", "/api/v1/implementer"))).entries).toEqual([]);
    expect((await j(await env.req("GET", "/api/v1/implementer/focus"))).proposals).toEqual([]);

    const dir = mkdtempSync(join(tmpdir(), "questions-export-"));
    exportData(env.ctx, dir);
    const file = readdirSync(join(dir, "api")).find((f) => f.startsWith("questions-"))!;
    expect(JSON.parse(readFileSync(join(dir, "api", file), "utf8"))[0].id).toBe("ASK-000001");

    const before = env.ctx.db.prepare("SELECT id, kind, subject, title, slots, priority, targets, subject_authors, available_at FROM tasks WHERE id = ?").get(r.task);
    const entries = env.ctx.db.prepare("SELECT * FROM audit ORDER BY seq").all().map((x: any) => ({ ...x, data: x.data ? JSON.parse(x.data) : null }));
    const fresh = makeCtx({ db: openDb(":memory:"), clock: env.clock, github: env.gh, repoRoot: FIXTURE, config: defaultConfig(), secrets: env.ctx.secrets, policy: env.ctx.policy, random: () => 0 });
    rebuildFromAudit(fresh, entries as any);
    expect(fresh.db.prepare("SELECT id, kind, subject, title, slots, priority, targets, subject_authors, available_at FROM tasks WHERE id = ?").get(r.task)).toEqual(before);
    expect(fresh.db.prepare("SELECT kind, round_task, why FROM implementer_entries WHERE id = 'ASK-000001'").get()).toEqual({ kind: "question", round_task: r.task, why: "Because." });
    // The ID counter continues after the replayed question.
    expect((fresh.db.prepare("SELECT next FROM counters WHERE prefix = 'ASK'").get() as any).next).toBe(2);
  });

  it("credits the asker (follow_up_credit) when someone else's accepted finding came from the question's task", async () => {
    const env = makeEnv({ root: CONTENT, policy: policyWith() });
    const t = await env.signIn(ASKER, "asker");
    const r = await j(await ask(env, t, Q));
    expect(all(env.ctx.db, "SELECT * FROM ledger WHERE event = 'follow-up-credit'")).toEqual([]);
    // FND-000001 (accepted in the fixture; authors 9000005 and 9000007) was written under the question's task, on a
    // lease its author held for that task.
    const at = env.clock.now().toISOString();
    run(env.ctx.db, `INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, state, last_checkpoint_at)
      VALUES ('LSE-900001', ?, 1, 9000005, 'lead-research', '{}', ?, ?, ?, ?, 'fulfilled', ?)`, r.task, at, at, at, at, at);
    const base = loadRepo(CONTENT);
    const repo = { ...base, findings: base.findings.map((b) => b.finding.data.id === "FND-000001" ? { ...b, finding: { ...b.finding, data: { ...b.finding.data, task: r.task, lease: "LSE-900001" } } } : b) } as RepoContent;
    importRepo(env.ctx, "r2", "system:import", repo);
    const credit = all<{ person: number; centipoints: number; subject: string }>(env.ctx.db, "SELECT person, centipoints, subject FROM ledger WHERE event = 'follow-up-credit'");
    expect(credit).toEqual([{ person: ASKER, centipoints: (POLICY.points as any).follow_up_credit, subject: "FND-000001" }]);
    expect(importRepo(env.ctx, "r3", "system:import", repo).ledger_posted).toBe(0);
  });

  it("leaves implementer focus unchanged and keeps the Discussions answer route", async () => {
    const env = makeEnv({ policy: policyWith() });
    env.ctx.governance.implementers = [{ id: IMPL, login: "impl", scope: ["net-node"], affiliation: "Synthetic", granted_by: "maint", granted_at: "2000-01-01", expires: "2999-01-01" }];
    const ti = await env.signIn(IMPL, "impl");
    const f = await j(await env.req("POST", "/api/v1/implementer/focus", { token: ti, body: { title: "Restore paths", question: "Which wallets re-sync counters on restore?", scope: "net-node" } }));
    expect(f).toMatchObject({ state: "open", entry: { id: "IMN-000001", label: "Implementer", kind: "focus", subject: "net-node" } });
    const task = env.ctx.db.prepare("SELECT subject, priority, title FROM tasks WHERE id = ?").get(f.task);
    expect(task).toEqual({ subject: "IMN-000001#focus", priority: (POLICY.rates as any).implementer_focus.priority, title: "Implementer focus: IMN-000001" });
    expect(env.ctx.db.prepare("SELECT op FROM audit WHERE object = 'IMN-000001'").get()).toEqual({ op: "implementer.focus" });
    // An implementer's own question through the general route is a question, not focus, and is not in implementer views.
    const q = await j(await ask(env, ti, Q));
    expect(q.question.id).toBe("ASK-000001");
    expect((await j(await env.req("GET", "/api/v1/questions"))).questions.map((x: any) => x.id)).toEqual(["ASK-000001"]);
    expect((await j(await env.req("GET", "/api/v1/implementer/focus"))).proposals.map((x: any) => x.id)).toEqual(["IMN-000001"]);
    // The focus asker still cannot claim focus tasks and earns nothing from them (no credit path for #focus).
    expect(eligibleFor(env.ctx, personRow(env.ctx, IMPL)!, taskRow(env.ctx, f.task)!, { tracks: [], tools: [] } as any, { conflicted: false, probation: false }))
      .toEqual({ ok: false, reason: "independence:own-question" });
    // POST /questions/:n/accept-answer still reaches its own handler (badge holders only), not the new route.
    const t = await env.signIn(ASKER, "asker");
    const acc = await env.req("POST", "/api/v1/questions/5/accept-answer", { token: t, body: { comment_id: "DC_x" } });
    expect(acc.status).toBe(403);
    expect(await j(acc)).toMatchObject({ error: "not-eligible", reason: "badge-required" });
    expect(get<{ n: number }>(env.ctx.db, "SELECT COUNT(*) AS n FROM implementer_entries WHERE kind = 'question'")?.n).toBe(1);
  });
});
