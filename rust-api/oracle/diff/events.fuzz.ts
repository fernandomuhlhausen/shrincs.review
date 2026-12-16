import { writeFileSync } from "node:fs";
// Which runtime made the traces: without `--bun` it is Node.
writeFileSync(`${process.env.ORACLE_OUT}/runtime.txt`, `bun ${process.versions.bun}\n`);
import { Effect } from "effect";
import { it } from "vitest";
import { rng, ODD, jsonSet } from "./events-random.ts";
const { makeEnv, AGENT, MIN, LEGACY_POLICY } = await import("../../../api/test/helpers.ts");
const ops = await import("../../../api/src/ops.ts");
const internal = await import("../../../api/src/internal.ts");
const leasesTs = await import("../../../api/src/leases.ts");
const { reconcilePrs, reconcileCandidates, PullReadUnavailable } = await import("../../../api/src/pr-reconcile.ts");
const HOUR = 60 * MIN;
/** The recorder leaves out calls with a reader as argument: this one takes it from the context. */
const pass = (globalThis as any).__oracleWatch("pr-reconcile.reconcilePrs", async (ctx: any, checked: Map<number, number>) => {
  const result = await reconcilePrs(ctx, ctx.pullReader, checked, undefined, () => {});
  return { result, checked: Object.fromEntries(checked) };
});

const N = Number(process.env.CASES ?? 60), FROM = Number(process.env.FROM ?? 1);
for (let seed = FROM; seed <= N; seed++) it(`events ${seed}`, async () => {
  const { rnd, pick, chance, int } = rng(seed);
  const states: Record<number, unknown> = {};
  let listing: "none" | "null" | "fails" | "ok" = "none";
  const live = (pr: number) => states[pr] ?? { state: "open", merged: false, merged_at: null };
  const reader: any = {
    pull: (pr: number) => states[pr] === "down" ? Effect.fail(new PullReadUnavailable({ reason: "HTTP 503" })) : Effect.succeed(states[pr] === null ? null : live(pr)),
    openPullNumbers: () => listing === "fails" ? Effect.fail(new Error("no")) : Effect.succeed(listing === "null" ? null : jsonSet([...Array(60).keys()].filter((p) => (live(p) as any)?.state === "open")) as any),
  };
  const env = makeEnv({ ...(seed % 2 ? { policy: structuredClone(LEGACY_POLICY) } : {}), pullReader: reader });
  if (seed % 3 === 0) { env.ctx.policy = structuredClone(env.ctx.policy); (env.ctx.policy.quorum as any).independence = { reviewed_author_per_30d: 2 }; }
  const tokens: Record<number, string> = {};
  for (const id of [4, 5, 6, 7]) tokens[id] = await env.signIn(id, `user${id}`, { ageDays: 500 });
  await env.signIn(666, "author");
  await env.browserSignIn(1, "maint"); await env.browserSignIn(2, "expert");
  const db = env.ctx.db;
  const when = () => new Date(env.clock.t + (int(60) - 40) * HOUR).toISOString();
  const LSE = Array.from({ length: 9 }, (_, i) => `LSE-00000${i + 1}`);
  const TASKS = ["TASK-000001", "TASK-000002", "TASK-000003"];
  db.prepare("UPDATE tasks SET slots = 5").run();
  LSE.forEach((id, i) => {
    const state = pick(["active", "active", "fulfilled", "fulfilled", "released", "expired", "revoked"]), end = new Date(env.clock.t + (1 + int(60)) * HOUR).toISOString(), at = new Date(env.clock.t - int(30) * HOUR).toISOString();
    db.prepare("INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, state, release_reason, ended_at, last_checkpoint_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
      .run(id, TASKS[i % 3]!, 1 + Math.floor(i / 3), pick([4, 5, 6, 7]), pick(["area-review", "finding-review", "lead-research"]), JSON.stringify(AGENT), at, at, end, end, state, state === "released" ? pick(["submitted", "no-progress", "guardrail"]) : null, state === "active" ? null : new Date(env.clock.t - int(90) * MIN).toISOString(), at);
    for (let k = 0; k < int(3); k++) db.prepare("INSERT OR IGNORE INTO lease_ids (id, lease, prefix, person, at) VALUES (?, ?, 'FND', ?, ?)").run(`FND-${900000 + i * 10 + k}`, id, pick([4, 5, 6, 7]), at);
  });
  for (let k = 0; k < 8; k++) db.prepare("INSERT OR IGNORE INTO submissions (lease, pr, pr_url, claim_hash, receipt_time, closing, finding_id, at) VALUES (?, ?, ?, 'h', ?, ?, ?, ?)").run(pick(LSE), 1 + int(12), `u${k}`, when(), int(2), chance(0.3) ? "FND-900001" : null, when());
  for (let k = 0; k < 8; k++) db.prepare("INSERT OR IGNORE INTO review_history (reviewer, author, subject, at, violation, source) VALUES (?, ?, ?, ?, 0, 's')").run(pick([1, 2, 4, 5]), pick([4, 5, 6]), `S-${int(6)}`, chance(0.8) ? when() : "2026-10-01T00:00:00.000Z");
  if (chance(0.4)) db.prepare("INSERT INTO controls (scope, value, reason, by, at) VALUES ('cluster:aaaaaaaaaaaa', ?, 'r', 'u1', ?)").run(JSON.stringify({ members: [pick([1, 2, 5]), 4] }), when());
  const PR = () => 1 + int(12), person = () => pick([4, 4, 5, 6, 7, 77]), fnd = () => pick(["FND-000001", "FND-900001", "FND-900010", "FND-900020"]);
  const finding = () => {
    const f: Record<string, unknown> = { id: fnd(), title: pick(["Title", "é😀".repeat(200)]), claim: pick(["claim", "c".repeat(5100)]), finding_type: "bug", claimed_severity: pick(["low", "high"]) };
    if (chance(0.5)) f.body = pick(["body", null, "b"]); if (chance(0.5)) f.evidence = pick(["ev", ""]); if (chance(0.5)) f.targets = pick([["SPC-signing"], []]);
    if (chance(seed > 60 ? 0.5 : 0.12)) { const k = pick(seed > 60 ? ["id", "id", "claimed_severity", "finding_type", "title", "claim", "evidence", "targets"] : Object.keys(f)); { const v = pick([undefined, null, 5, 5, {}, [1], true, "FND-000009"]); if (v === undefined) delete f[k]; else f[k] = v; } }
    return f;
  };
  const make: Record<string, () => Record<string, unknown>> = {
    "pr.opened": () => ({ pr: PR(), author: person(), ...(chance(0.7) ? { lease: pick([...LSE, "LSE-404", ""]) } : {}), ...(chance(0.6) ? { checks: pick(["failing", "passing"]) } : {}), ...(chance(0.6) ? { finding: finding(), submission_gate: pick(["passed", "passed", "failed", "pending"]), author_login: "x" } : {}), ...(chance(0.3) ? { pr_url: "https://github.com/o/r/pull/9" } : {}) }),
    "pr.closed": () => ({ pr: PR(), ...(chance(0.6) ? { lease_release: pick(["time-exhausted", "no-progress", "submitted", "nope"]) } : {}), ...(chance(0.4) ? { lease: pick([...LSE, "LSE-404"]) } : {}), ...(chance(0.4) ? { reason: pick(["stale " + "z".repeat(int(300)), "z".repeat(int(2)) + "😀".repeat(int(150))]) } : {}) }),
    "pr.merged": () => ({ pr: PR(), ...(chance(0.5) ? { merged_at: when() } : {}), ...(chance(0.4) ? { subject: fnd() } : {}) }),
    "pr.checks": () => ({ pr: PR(), conclusion: pick(["failure", "success", "neutral"]) }),
    "lease.link": () => ({ lease: pick([...LSE, "LSE-404"]), pr: PR(), pr_url: `https://github.com/shrincsnet/shrincs.review/pull/${PR()}`, claim: "c", evidence: "e", closing: chance(0.6), targets: ["SPC-signing"], ...(chance(0.3) ? { finding_id: fnd() } : {}) }),
    "ledger.post": () => ({ person: person(), centipoints: pick([100, 2500, -50, 0, 1.5]), event: pick(["finding-accepted", "review-matched"]), subject: fnd(), ...(chance(0.3) ? { agent: pick([{ model: "m" }, null, "", "x"]) } : {}) }),
    "ledger.reverse": () => ({ seq: int(10) }),
    "review.result": () => ({ reviewer: pick([4, 5, 77]), authors: pick([[4], [5, 6], [4, 5], [], [null, 6], "x", undefined]), subject: fnd(), matched: pick([true, false, null, undefined, "yes"]), violation: chance(0.2), ...(chance(0.5) ? { at: when() } : {}) }),
    "question.needs-expert": () => ({ object: pick(["discussion:4", "discussion:4", undefined, 5]) }),
    "orchestrator.run": () => ({ run: pick([{ id: "run-1", n: 1.5, "2": 1 }, { id: "run-1" }, { id: 5 }, null, undefined, "x", []]) }),
    push: () => ({ ref: pick(["refs/heads/x", undefined]), after: "a".repeat(40) }),
    "auto-review.result": () => ({ job_id: "ARJ-none", ok: true }),
    nonsense: () => ({}),
  };
  make["pr.synchronized"] = make["pr.opened"]!;
  const weights = ["pr.opened", "pr.opened", "pr.opened", "pr.synchronized", "pr.closed", "pr.closed", "pr.merged", "pr.merged", "pr.checks", "lease.link", "lease.link", "ledger.post", "ledger.reverse", "review.result", "question.needs-expert", "orchestrator.run", "push", "auto-review.result", "nonsense"];
  const sent: [Record<string, unknown>, string][] = [];
  const checked = new Map<number, number>();
  for (let i = 0; i < 70; i++) {
    const type = pick(weights);
    let ev: Record<string, unknown> = { type, ...make[type]!() }, delivery = `d-${seed}-${i}`;
    if (chance(0.06)) { const k = pick(Object.keys(ev)); const v = pick(ODD); if (k !== "finding" && k !== "authors" && k !== "lease") ev[k] = v; }
    if (sent.length && chance(0.2)) [ev, delivery] = [pick(sent)[0], chance(0.5) ? delivery : pick(sent)[1]]; // again, or late
    sent.push([ev, delivery]);
    if (chance(0.85)) await env.internal("/internal/events", ev, { delivery }); else try { ops.handleEvent(env.ctx, ev, `x-${i}`); } catch { /* recorded */ }
    if (chance(0.25)) { const l = pick([...LSE, "LSE-404"]); await env.internal(`/internal/leases/verify?lease=${l}${chance(0.6) ? `&holder=${pick([4, 5, 6, 7, "0x4", "", "a"])}` : ""}${chance(0.4) ? `&finding=${pick([fnd(), "FND-900000"])}` : ""}`, undefined, { method: "GET" }); }
    if (chance(0.1)) await env.internal(`/internal/ids/held?holder=${pick([4, 5, "05", "0", "x", "", "99999999999999999999", "9007199254740993"])}`, undefined, { method: "GET" });
    if (chance(0.15)) await env.internal("/internal/approvals/involvement", { pr: chance(0.9) ? PR() : pick(ODD), author: chance(0.9) ? person() : pick(ODD), approvers: chance(0.9) ? pick([[1, 2], [1, 1, 5], [4, 666, 99], [2, 5, 6, 7]]) : pick(ODD), ...(chance(0.4) ? { co_authors: chance(0.8) ? pick([[5], [4, 4], []]) : pick(ODD) } : {}) });
    if (chance(0.1)) await env.internal(`/internal/leases/reassignable?limit=${pick([1, 2, 500, 501, "", "1e1", "0x2", 1.5, "x"])}${chance(0.5) ? `&after=${pick(["LSE-000003", "lse-1", "LSE-1234567890123"])}` : ""}`, undefined, { method: "GET" });
    if (chance(0.15)) internal.queueSnapshot(env.ctx);
    if (chance(0.05)) try { ops.reassign(env.ctx, "orchestrator:run-1", pick(LSE), { reason: "stale slot" }, `ra-${i}`); } catch { /* recorded */ }
    if (chance(0.3)) env.clock.advance(int(90 * MIN));
    if (chance(0.05)) env.clock.advance(30 * HOUR);
    if (chance(0.2)) {
      const pr = PR();
      states[pr] = pick([null, "down", { state: "open", merged: false, merged_at: null, author_id: person() }, { state: "closed", merged: false, merged_at: null, author_id: 4 }, { state: "closed", merged: true, merged_at: pick(["2026-12-10T13:00:00Z", null, "garbage"]) }]);
      if (seed % 5 === 0 && chance(0.3)) { listing = pick(["null", "fails", "ok"]); for (let p = 20; p < 50; p++) db.prepare("INSERT OR IGNORE INTO prs (pr, author, state, updated_at) VALUES (?, 4, 'open', '2026-12-09T00:00:00.000Z')").run(p); }
      const before = [...checked];
      reconcileCandidates(env.ctx, new Map(before), pick([undefined, 1, 3, 0]));
      await pass(env.ctx, checked);
    }
    if (chance(0.06)) leasesTs.sweep(env.ctx);
  }
  for (const id of [4, 5]) { await env.req("GET", "/api/v1/me", { token: tokens[id] }); await env.req("GET", "/api/v1/me/ledger", { token: tokens[id] }); }
});
