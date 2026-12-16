// Implementers, questions, reports and bug reports on random states and texts.
import { it } from "vitest";
import * as I from "../../../api/src/implementers.ts";
import * as Q from "../../../api/src/questions.ts";
import { acceptAnswer, confirmHuman, report } from "../../../api/src/ops.ts";
import { previewBug, BUG_COMPONENTS, BUG_FREQUENCIES, BUG_SEVERITIES } from "../../../api/src/bugreport.ts";
import { appendAudit } from "../../../api/src/audit.ts";
import { makeEnv, POLICY } from "../../../api/test/helpers.ts";
import { source } from "./random.ts";

/* eslint-disable @typescript-eslint/no-explicit-any */
const PEOPLE = [11, 12, 13, 14, 15, 16, 9001];
const SEED = "abandon ability able about above absent absorb abstract absurd abuse access accident account accuse achieve acid acoustic acquire across act action actor actress actual".split(" ");
/** Pieces of report text: secrets, links, mentions, code spans, and what surrounds them. */
const BITS = ["word", "a b", "é😀", "ſK", "\n", "\n\n", " ", "`", "``", "```", "\\`", "|", "@alice", "@", "a@b", "me@example.com", "bitcoin/bips#12", "shrincsnet/x#3", "SHRINCSNET/y#3", "x/y#z", "org.a/re-po#9b", "_a/b#7",
  "https://github.com/bitcoin/bips/pull/2407", "https://GitHub.com/a/b/issues/1?x=`y", "http://www.github.com/a/b/commit/abc)", "https://github.com/shrincsnet/q/pull/2", "https://github.com/a/b/blob/x", "xhttps://github.com/a/b/issues", "github.com/a/b/issues/4",
  "ghp_abcdefghijklmnopqrstuvwxyz0123456789", "github_pat_ABCDEFGHIJKLMNOPQRSTUV_1", "shr_at_abcdefghijklmnop", "shr_pt_abc.def~ghi+jkl/m", "__Host-shrincs_session=abc;", "sk-ant-abcdefghijklmnop", "sk-abcdefghijklmnopqrstuv", "AKIAABCDEFGHIJKLMNOP",
  "eyJabcdefghij.abcdefghij.abcdefghij", "https://user:pass@host/x", "Bearer abcdefghijklmnop", "token   abcdefghijklmnop", "cookie=abcdef123", "Set-Cookie: 'abcdefg", "password\" : \"hunter22222", "session_id=12", '"secrets": {"a": 1}',
  "-----BEGIN PRIVATE KEY-----\nMII\n-----END PRIVATE KEY-----", "-----BEGIN RSA PRIVATE KEY-----x", "f".repeat(64), `${"0aF".repeat(22)} is the commit`, `${"ab".repeat(33)} txid`, SEED.slice(0, 12).join(" "), SEED.slice(0, 13).join(" "), SEED.slice(0, 24).join("\n"), `${SEED.slice(0, 11).join(" ")} the`, SEED.slice(0, 15).join("  "),
  "bug: ", "Feature:  ", "<b>", "&", "%20+", "\t", " ", "﻿", "\r", "\0", " ", "1.", "'", "~*()-._!"];
const LINKS = ["https://example.com/a b", "https://example.com", "HTTPS://EXAMPLE.com:443/../x?q=é#f", "http://example.com", "https://é.example/ü", "https://user:p@h/", "https://[::1]/x", "https://1.2.3/", "https://exa mple.com", "https:/x.y", "https:x.y/%zz|\\a", "a".repeat(40), "0".repeat(41), "", null, 5, undefined, "x".repeat(501), "https://x.y/'\"<>`{}", "https://xn--a/", "https://a%41.com/", " https://t.co/\n ", "ftp://a/", "//a.b"];
const QUESTIONS = ["Does the signer keep its state after a restore?", "does the signer keep its STATE after a restore", "Is the checksum over every chain?", "Is the checksum computed over every chain here?", "What bounds the number of signatures?", "Could a fault reveal two one-time keys?", "ｆｕｌｌｗｉｄｔｈ question about the state rule", "İstanbul ﬁ ligature checksum question?"];

for (let n = 0; n < Number(process.env.CASES ?? 40); n++) it(`community ${n}`, async () => {
  const { rnd, chance, int, pick, some, list } = source(n + Number(process.env.SEED ?? 1) * 1000);
  const policy = structuredClone(POLICY) as any;
  policy.rates.signin_start_per_hour_per_address = 1000;
  if (chance(0.5)) policy.rates.questions = { ...policy.rates.questions, ...(chance(0.5) ? { auto_tasks_per_person_per_day: pick([null, 1, 2, 0]) } : {}), ...(chance(0.5) ? { queue_per_person_per_day: pick([1, 3, "x"]) } : {}), ...(chance(0.3) ? { queue_max_pending: pick([0, 2]) } : {}), ...(chance(0.4) ? { review_tiers: pick([[], ["T0", "T1"], "T0"]) } : {}), ...(chance(0.1) ? { auto_task: false } : {}) };
  if (chance(0.2)) delete policy.rates.questions;
  if (chance(0.5)) policy.rates.implementer_focus = pick([undefined, { auto_task: false }, { auto_task: true, auto_tasks_per_person_per_day: 2, priority: 7 }, { auto_task: true, auto_tasks_per_person_per_day: null }]);
  const env = makeEnv({ policy, random: rnd });
  const { ctx, clock } = env;
  const day = (d: number) => new Date(clock.t + d * 86400_000).toISOString().slice(0, 10);
  const strip = (o: Record<string, unknown>) => Object.fromEntries(Object.entries(o).filter(([, v]) => v !== undefined));
  const put = (t: string, r: Record<string, unknown>) => { const k = Object.keys(r); ctx.db.prepare(`INSERT OR IGNORE INTO ${t} (${k.join(",")}) VALUES (${k.map(() => "?").join(",")})`).run(...(Object.values(r) as any)); };
  const tokens: [number, string][] = [];
  const signedIn = new Map<number, number>(PEOPLE.map((id) => [id, clock.t]));
  for (const id of PEOPLE) tokens.push([id, await env.signIn(id, pick([`user${id}`, `user-${id}`, "x_y", "bad login", "a".repeat(40)]))]);
  for (const id of PEOPLE) ctx.db.prepare("UPDATE people SET tier = ?, suspended_reason = ? WHERE id = ?").run(pick(["T0", "T0", "T1", "T2"]), chance(0.05) ? "s" : null, id);
  const scopes = ["bip", "net-node", "bip-impl", "a"];
  const grant = (id: number) => ({ id, login: `g${id}`, scope: some(scopes, 0.6), affiliation: "x", granted_by: "m", granted_at: day(-int(3)), expires: day(int(8) - 1), reason: "r" });
  ctx.governance = { ...ctx.governance, implementers: some(PEOPLE, 0.6).concat(777).map(grant) as any, badges: some(PEOPLE, 0.6).map((id) => ({ id, login: `b${id}` })) as any, trusted_reporters: some(PEOPLE, 0.3).map(grant) as any, maintainers: [...(ctx.governance.maintainers ?? []), ...some(PEOPLE, 0.15).map((id) => ({ id, login: `m${id}` }))] as any };
  for (const id of some(PEOPLE, 0.3)) put("implementer_accepted", { person: id, scope: pick(['["bip"]', "[]", "bad", '["net-node","bip"]']), at: day(-1) });
  for (const id of some(PEOPLE, 0.5)) put("implementer_reservations", { person: id, scope: pick(['["bip"]', "null", "bad"]), note: "n", by: "u1", at: day(-1) });
  for (const id of some(["REV-000001", "REV-000002", "REV-000003"], 0.7)) put("lease_ids", { id, lease: "LSE-1", person: pick(PEOPLE), prefix: "REV", at: day(-1) });
  const findings = ctx.repo!.findings.map((b) => b.finding.data.id);
  const reviews = [...ctx.repo!.reviews.map((r) => r.data.id), ...ctx.repo!.findings.flatMap((b) => b.reviews.map((r) => r.data.id))];
  for (const id of some([...findings, "FND-000099"], 0.6)) put("intake", { id, pr: 1, pr_url: "u", title: "t", claim: "c", body: "b", finding_type: "sec", claimed_severity: "low", author: 11, author_login: "l", received_at: day(-2), state: pick(["open", "redacted"]) });
  appendAudit(ctx.db, { at: "2026-12-01T00:00:00.000Z", actor: "u11", op: "a.b", object: "x|y", new_state: pick(["see https://github.com/a/b/issues/3 @bob | x\ny", null as any]), request_id: "req_Known1", data: {} } as any);

  const run = async (f: () => unknown) => { try { return await f(); } catch { return undefined; } };
  const person = () => pick(PEOPLE);
  const active = (ctx.governance.implementers as any[]).filter((e) => e.granted_at <= day(0) && day(0) < e.expires && PEOPLE.includes(e.id)).map((e) => e.id as number);
  const voice = () => (active.length && chance(0.8) ? pick(active) : person());
  const badge = () => (ctx.governance.badges.length && chance(0.8) ? pick(ctx.governance.badges as any[]).id as number : person());
  const bits = (k: number) => list(k, () => pick(BITS)).join(pick(["", " ", " "]));
  const text = () => pick([...Array(6).fill("A plain piece of text."), undefined, "", "ab", 5, null, "‮x text", "  padded out  ", "x".repeat(20001), bits(5)]);
  const entryIds = () => (ctx.db.prepare("SELECT id FROM implementer_entries ORDER BY id").all() as any[]).map((r) => r.id as string);
  const asks = () => (ctx.db.prepare("SELECT question FROM question_reviews ORDER BY question").all() as any[]).map((r) => r.question as string);
  const fresh = () => `Is ${some(SEED, 0.3).join(" ")} a ${pick(SEED)} of the ${pick(SEED)}?`;
  const sup = () => pick([undefined, undefined, "", 4, ...entryIds().slice(-3)]);
  const bugBody = () => {
    const kind = pick([undefined, undefined, "bug", "feature"]);
    const good = chance(0.85);
    const long = (max: number) => (chance(0.15) ? (bits(6) + "é😀 %/".repeat(max)).slice(0, max) : bits(9) || "some text");
    const b: Record<string, unknown> = strip({
      kind, title: pick(["Claim fails for a review task", "claim FAILS for a review task!", "bug: Claim fails", "Missing task", bits(3).slice(0, 120) || "t"]), component: pick(BUG_COMPONENTS.slice(0, 3)), severity: pick(BUG_SEVERITIES), steps: chance(0.9) ? long(4000) : undefined, expected: chance(0.9) ? long(2000) : undefined, actual: chance(0.9) ? long(4000) : undefined,
      suggestion: kind === "feature" || chance(0.1) ? long(4000) : undefined, request_ids: pick([undefined, [], ["req_Known1"], ["req_none1", "req_Known1"]]), lease_id: pick([undefined, "LSE-1|2"]), task_id: pick([undefined, "TASK-1"]), urls: pick([undefined, [], ["https://github.com/shrincsnet/shrincs.review/pull/3", "https://github.com/shrincsnet/a-b.c/issues/1"]]),
      endpoint: pick([undefined, "GET /x", bits(3).slice(0, 200)]), http_status: pick([undefined, "500", 409]), error_body: pick([undefined, long(3000)]), agent_client: pick([undefined, "cc 2", " "]), agent_model: pick([undefined, "m @x"]), environment: pick([undefined, long(1000)]), protocol_version_seen: pick([undefined, "0.3.2"]), frequency: pick([undefined, ...BUG_FREQUENCIES]), workaround: pick([undefined, long(2000)]) });
    if (!good) Object.assign(b, pick<Record<string, unknown>>([{ title: "" }, { title: "t".repeat(121) }, { extra: 1 }, { toString: "x" }, { constructor: 1 }, { component: "nope" }, { severity: 4 }, { steps: null }, { http_status: "600" }, { http_status: 12 }, { urls: ["https://github.com/bitcoin/bips/pull/1"] }, { urls: "x" }, { request_ids: ["req_a"] }, { request_ids: [1] }, { request_ids: Array(11).fill("req_abcd") }, { steps: ["x"] }, { endpoint: "😀".repeat(101) }, { endpoint: "😀".repeat(100) }, { http_status: 5e2 }, { kind: "x" }, { agent_client: true }]));
    return b;
  };
  const issues: { number: number; url: string; title: string; labels: string[] }[] = [];
  const boom = (p: number) => { if (chance(p)) throw new Error("boom"); };
  const filer = {
    hasIssuesWrite: async () => { boom(0.05); return !chance(0.05); },
    // A copy: the recorder writes answers down at the end of the step.
    searchOpenBugs: async () => { boom(0.05); return chance(0.03) ? ([{ number: 1 }] as any) : structuredClone(issues); },
    create: async (title: string, _b: string, labels: string[]) => { boom(0.06); const number = issues.length + 1; const url = `https://github.com/shrincsnet/shrincs.review/issues/${number}`; issues.push({ number, url, title, labels: pick([labels, labels, ["enhancement", ...labels, "bug"]]) }); return { number, url }; },
    comment: async (issue: number) => { boom(0.06); return { url: chance(0.05) ? "" : `x#${issue}` }; },
  };
  if (chance(0.8)) ctx.issueFiler = filer as any;
  else if (chance(0.5)) ctx.issueFilerAbsence = "disabled";

  const context = () => strip({ subject: pick([...findings, ...reviews, "FND-9", undefined]), category: pick([...I.CONTEXT_CATEGORIES, "x", undefined]), body: text(), link: chance(0.5) ? pick(LINKS) : undefined, supersedes: sup() });
  const targets = () => pick([undefined, undefined, [], ["FND-000001"], ["SPC-wots.c", "SPC-wots.c", "LEAD-x"], ["bad"], "x", null, Array.from({ length: 22 }, (_, i) => `COD-${i}`), [1], ["TOOLONG-1"], [`ABC-${"x".repeat(121)}`]]);
  const ops: Record<string, [number, () => unknown]> = {
    context: [6, () => I.addContext(ctx, voice(), context(), "rid")],
    addressed: [3, () => I.addAddressed(ctx, voice(), strip({ finding: pick([...findings, "x", 4]), link: pick(LINKS), note: text() }), "rid")],
    answer: [2, () => I.addAnswer(ctx, voice(), strip({ question: pick([1, 12, 0, 1.5, "1", undefined, 1e21, 9007199254740993]), body: text(), supersedes: sup() }), "rid")],
    look: [3, () => I.requestSecondLook(ctx, voice(), strip({ finding: pick([...findings, 4, undefined]), reason: pick(["A long enough public reason.", "short", undefined]) }), "rid")],
    focus: [4, () => I.proposeFocus(ctx, voice(), strip({ title: pick(["A focus title", "t".repeat(201), undefined]), question: text(), targets: targets(), scope: pick([undefined, "bip", "net-node", "zz", 4]) }), "rid")],
    respond: [2, () => I.respond(ctx, person(), chance(0.6), "rid")],
    verifyFixed: [1, () => I.verifyFixed(ctx, person(), strip({ finding: pick(findings), link: pick(LINKS) }), "why", "rid")],
    entries: [1, () => I.allEntries(ctx, pick([undefined, { kind: "all" }, { kind: "implementer-only" }, { kind: "entry-kind", entryKind: "answer" }]) as any)],
    subject: [2, () => I.subjectView(ctx, pick([...findings, ...reviews, "Q#1"]))],
    section: [1, () => I.snapshotSection(ctx)],
    index: [1, () => I.contextIndex(ctx)],
    watch: [2, () => I.watchItems(ctx, some(scopes.concat("bip-340"), 0.6))],
    ask: [12, () => Q.askQuestion(ctx, person(), strip({ title: pick([...QUESTIONS, ...QUESTIONS.map(fresh), ...QUESTIONS.map(fresh), "two\nlines", "t".repeat(201), undefined]), question: pick([...QUESTIONS, ...QUESTIONS.map(fresh), ...QUESTIONS.map(fresh), text() as any]), why: pick([undefined, undefined, "", null, "Because it matters.", "w".repeat(1001)]), targets: chance(0.6) ? undefined : targets(), lease: chance(0.05) ? pick(["LSE-1", 4, null]) : undefined, extra: chance(0.03) ? 1 : undefined }), "rid")],
    review: [5, () => Q.reviewQuestions(ctx, person(), pick<any>([{ decisions: list(4, () => pick<any>([null, "x", strip({ id: pick([...asks(), ...asks(), ...asks(), "ASK-9", 4]), decision: pick(["approve", "approve", "reject", "x"]), reason: pick([...Q.REJECT_REASONS, undefined, "y"]), note: pick([undefined, "", "a note", "ab", "n".repeat(301)]), force: pick([undefined, true, 1]) })])) }, { decisions: [] }, {}, { decisions: asks().slice(-3).map((id) => ({ id, decision: "approve", force: chance(0.7) })) }, { decisions: asks().slice(-4).map((id) => ({ id, decision: pick(["approve", "reject"]), reason: "spam", note: "a note" })) }]), "rid")],
    dup: [2, () => Q.duplicateOf(ctx, pick(QUESTIONS), pick(QUESTIONS), pick([undefined, null, ...asks()]) as any)],
    views: [1, () => Q.questionViews(ctx)],
    queue: [1, () => Q.queueView(ctx)],
    how: [1, () => Q.howToAsk(ctx)],
    report: [4, () => report(ctx, person(), pick(["prior-work", "content-concern"]), strip({ object: pick([undefined, "FND-000001", "LSE-1#x", "bad", "é-1", `F-${"1".repeat(120)}`]), object_id: pick([undefined, undefined, "FND-000001"]), lease_id: pick([undefined, undefined, null]), url: pick([undefined, " https://x.y/é ", "HTTP://a", "http://a b", "ftp://x", "", 4, `https://${"a".repeat(493)}`, "https://😀"]), note: pick([undefined, "n", "é😀".repeat(1001), 4]), reason: pick([undefined, undefined, "n"]) }), "rid")],
    confirm: [2, () => confirmHuman(ctx, badge(), pick(["REV-000001", "REV-000002", "REV-000003", "REV-1"]), "rid")],
    accept: [2, () => acceptAnswer(ctx, badge(), pick([1, 2, 0, 1.5, 2 ** 53]), strip({ comment_id: pick(["DC_é", "x", "", undefined, 4]) }), "rid")],
    preview: [6, () => previewBug(ctx, bugBody())],
    bug: [14, async () => { const t = pick(tokens); if (clock.t - signedIn.get(t[0])! > 1800_000) { signedIn.set(t[0], clock.t); t[1] = await env.signIn(t[0], `again${t[0]}`); } const [, token] = t; return env.req("POST", "/api/v1/reports/bug", { token, body: bugBody() }); }],
    reads: [2, () => env.req("GET", pick(["/api/v1/follow-ups", "/api/v1/implementer", "/api/v1/questions", "/api/v1/implementer/focus", "/api/v1/implementer/context-index", "/api/v1/questions/queue", "/api/v1/implementer/watch?scope=bip,net-node,bip-impl&format=rss", "/api/v1/implementer/watch?scope=bip-impl,%20bip", "/api/v1/implementer/watch?scope="]))],
    time: [5, () => clock.advance(pick([60_000, 60_000, 600_000, 3600_000, 9 * 3600_000]))],
  };
  const bag = Object.entries(ops).flatMap(([k, [w]]) => Array.from({ length: w }, () => k));
  for (let i = 0; i < 90; i++) await run(ops[bag[int(bag.length)]!]![1]);
});
