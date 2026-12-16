import { writeFileSync } from "node:fs";
// Which runtime made the traces: without `--bun` it is Node.
writeFileSync(`${process.env.ORACLE_OUT}/runtime.txt`, `bun ${process.versions.bun}\n`);
import { it } from "vitest";
import { rng, ODD } from "./events-random.ts";
const { makeEnv, AGENT, MIN } = await import("../../../api/test/helpers.ts");
const { signInternal } = await import("../../../checker/src/internal-hmac.ts");
const ops = await import("../../../api/src/ops.ts");

const ROUTES: [string, string, unknown][] = [
  ["POST", "/api/v1/admin/leases/LSE-000001/reassign", { reason: "stale slot" }],
  ["POST", "/api/v1/admin/leases/LSE-000002/revoke", { reason: "abuse" }],
  ["POST", "/api/v1/admin/leases/LSE-999999/revoke", { reason: "abuse" }],
  ["POST", "/api/v1/admin/questions/review", { decisions: [] }],
  ["POST", "/api/v1/admin/prs/7/approve-runner", { reason: "looks fine", head_sha: "a".repeat(40) }],
  ["POST", "/api/v1/admin/prs/0x10/approve-runner", { reason: "looks fine", head_sha: "b".repeat(64) }],
  ["POST", "/api/v1/admin/prs/1e2/approve-runner", { reason: "looks fine", head_sha: "b".repeat(64) }],
  ["POST", "/api/v1/admin/prs/%207%20/approve-runner", { reason: "looks fine", head_sha: "c".repeat(64) }],
  ["POST", "/api/v1/admin/prs/1.5/approve-runner", { reason: "looks fine", head_sha: "b".repeat(64) }],
  ["POST", "/api/v1/admin/control", { action: "pause", scope: "kind:area-review", reason: "rescoping" }],
  ["POST", "/api/v1/admin/control", { action: "mode", mode: "normal", reason: "all clear" }],
  ["GET", "/api/v1/admin/controls", undefined],
];
const INTERNAL: [string, string, unknown][] = [
  ["POST", "/internal/events", { type: "pr.checks", pr: 1, conclusion: "failure" }], ["POST", "/internal/quotas/consume", { job_id: "j1", person: 4 }],
  ["GET", "/internal/leases/verify?lease=LSE-000001&holder=4", undefined], ["GET", "/internal/ids/held?holder=4", undefined], ["GET", "/internal/people", undefined],
  ["GET", "/internal/designations", undefined], ["POST", "/internal/approvals/involvement", { pr: 1, author: 4, approvers: [1, 2, 5] }],
  ["GET", "/internal/leases/reassignable?limit=2", undefined], ["POST", "/internal/orchestrator/credential", { run_id: "run-9" }],
];

async function people(env: any) {
  const bearer = await env.signIn(4, "worker"), other = await env.signIn(5, "other");
  const device = await env.signIn(1, "maint");
  const maint = await env.browserSignIn(1, "maint"), plain = await env.browserSignIn(5, "other"), badge = await env.browserSignIn(2, "expert");
  const run = await (await env.internal("/internal/orchestrator/credential", { run_id: "run-1" })).json();
  const site = env.ctx.config.siteOrigin;
  const cookie = (b: any, o: Record<string, string | null> = {}) => {
    const h: Record<string, string> = { cookie: b.cookie, origin: site, "x-csrf-token": b.csrf };
    for (const [k, v] of Object.entries(o)) if (v === null) delete h[k]; else h[k] = v;
    return { headers: h };
  };
  return {
    none: {}, garbage: { token: "nope" }, bearer: { token: bearer }, device: { token: device }, run: { token: run.access_token }, badge: cookie(badge), plain: cookie(plain),
    maint: cookie(maint), maintBearer: { token: maint.token }, noCsrf: cookie(maint, { "x-csrf-token": null }), wrongCsrf: cookie(maint, { "x-csrf-token": plain.csrf }), noOrigin: cookie(maint, { origin: null }),
    wrongOrigin: cookie(maint, { origin: "https://evil.example" }), foreign: cookie({ cookie: maint.cookie, csrf: badge.csrf }), other: { token: other },
  } as Record<string, any>;
}
async function leases(env: any) {
  const now = () => env.clock.now().toISOString();
  const add = (id: string, state: string, holder = 4) => env.ctx.db.prepare(
    "INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, state, ended_at, last_checkpoint_at) VALUES (?, 'TASK-000001', ?, ?, 'area-review', ?, ?, ?, ?, ?, ?, ?, ?)")
      .run(id, Number(id.slice(-1)), holder, JSON.stringify(AGENT), now(), now(), "2026-12-20T00:00:00.000Z", "2026-12-21T00:00:00.000Z", state, state === "active" ? null : now(), now());
  add("LSE-000001", "expired"); add("LSE-000002", "active"); add("LSE-000003", "active", 5); add("LSE-000004", "fulfilled"); add("LSE-000005", "released");
}

for (const on of [true, false]) it(`every role on every admin route, controls ${on}`, async () => {
  for (const aged of [0, 10, 16]) {
    const env = makeEnv({ config: { adminHttpControls: on } });
    const who = await people(env);
    await leases(env);
    env.clock.advance(aged * MIN);
    for (const [name, opts] of Object.entries(who)) for (const [m, p, body] of ROUTES) {
      await env.req(m, p, { ...opts, body });
      if (name === "maint" || name === "run") { await env.req(m, p, { ...opts, body, key: null }); await env.req(m, p, { ...opts, body: m === "GET" ? undefined : {} }); await env.req(m === "GET" ? "POST" : "GET", p, opts); }
      env.clock.advance(1);
    }
  }
});

it("an account that lost its role or was suspended", async () => {
  for (const how of ["roster", "suspend", "role"]) {
    const env = makeEnv();
    const who = await people(env);
    await leases(env);
    if (how === "roster") env.ctx.governance.maintainers = [];
    if (how === "suspend") ops.control(env.ctx, 1, { action: "suspend", person: 1, reason: "test it" }, "r");
    if (how === "role") env.ctx.db.prepare("UPDATE sessions SET role = 'contributor' WHERE person = 1").run();
    for (const k of ["maint", "maintBearer", "device"]) for (const [m, p, body] of ROUTES) await env.req(m, p, { ...who[k], body });
  }
});

it("a session is no signature", async () => {
  const env = makeEnv();
  const who = await people(env);
  await leases(env);
  for (const opts of Object.values(who)) for (const [m, p, body] of INTERNAL) { await env.req(m, p, { ...opts, body }); env.clock.advance(1000); }
});

it("every way to sign an internal request", async () => {
  const env = makeEnv();
  await people(env);
  await leases(env);
  const t = () => String(Math.floor(env.clock.now().getTime() / 1000));
  let n = 0;
  for (const [m, p, body] of INTERNAL) {
    const raw = body === undefined ? "" : JSON.stringify(body);
    const good = () => signInternal(env.hmacKey, t(), `d-${n++}`, raw, { method: m, pathWithQuery: p });
    const send = (h: Record<string, string>, text = raw, path = p) => env.app.request(path, { method: m, headers: { "x-forwarded-for": `198.51.100.${n % 250}`, ...h }, body: m === "GET" ? undefined : text });
    const without = (k: string) => { const h = good(); delete (h as any)[k]; return h; };
    await send({});
    for (const k of Object.keys(good())) { await send(without(k)); await send({ ...good(), [k]: "x" }); await send({ ...good(), [k]: "" }); }
    await send(signInternal(env.hmacKey, t(), `d-${n++}`, raw));
    await send(signInternal("f".repeat(64), t(), `d-${n++}`, raw, { method: m, pathWithQuery: p }));
    await send(signInternal(env.hmacKey, t(), `d-${n++}`, raw, { method: m === "GET" ? "POST" : "GET", pathWithQuery: p }));
    await send(signInternal(env.hmacKey, t(), `d-${n++}`, raw, { method: m, pathWithQuery: "/internal/people" }));
    await send(good(), raw + " ");
    await send(good(), raw, p + (p.includes("?") ? "&" : "?") + "holder=5");
    for (const off of [-301, -300, 300, 301]) await send(signInternal(env.hmacKey, String(Number(t()) + off), `d-${n++}`, raw, { method: m, pathWithQuery: p }));
    const h = good();
    await send(h); await send(h);
    await send(good());
  }
});

const REASONS = ["because it is", "with a\u0000nul", "  ok ", "ab", "", null, undefined, 5, "r".repeat(1200)];
const ACTIONS = ["pause", "resume", "mode", "cap", "uncap", "redact", "flag-cluster", "unflag-cluster", "suspend", "unsuspend", "throughput", "clear-lease-penalty", "implementer-reserve", "implementer-reserve", "verify-fixed", "question-review", "nuke", "", null, 7];
const FIELDS: Record<string, unknown[]> = {
  scope: ["global", "kind:area-review", "kind:", "task:TASK-000001", "task:TASK-000002", "task:nope!", "tier:T1", "tier:T6", "tier:E", "person:4", "person:", "global\n"], mode: ["normal", "degraded-no-leases", "off"],
  leases: [0, 1, 3, 2.5, -1], person: [4, 5, 1, 77, 1.5, -3, 0], days: [0, 1, 7, 8, 2.5], profile: ["schnitzel", "toString", "high", "nope"], members: [[4, 5], [10, 9, 100], [4], [4, "5"], [4, 5.5], [5, 4], [1e15, 4, 4]],
  unreserve: [true, false, 1], note: ["a note", "  x ", "n".repeat(1200)], maintainer: [1, 1, 1, 2, 5, 1.5, "1"], finding: ["FND-000001", "FND-000002", "FND-000404", "x"], link: ["https://github.com/o/r/pull/1", "http://x", "nope"],
  decisions: [[], [{ id: "QST-1", decision: "approve" }], [{ id: "ENT-1", decision: "reject", reason: "duplicate" }, null, { decision: "x" }]], cluster: ["0123456789ab", "xyz", "0123456789abc"], object: ["FND-000001", "FND-000002", "FND-777777"], category: ["pii", "illegal-content", "license-violation", "spam"],
};
const NEEDS: Record<string, string[]> = {
  pause: ["scope"], resume: ["scope"], mode: ["mode"], cap: ["scope", "leases"], uncap: ["scope"], redact: ["object", "category"], "flag-cluster": ["members"], "unflag-cluster": ["cluster"],
  suspend: ["person"], unsuspend: ["person"], throughput: ["person", "days", "profile"], "clear-lease-penalty": ["person"],
  "implementer-reserve": ["person", "scope", "note"], "verify-fixed": ["finding", "link", "maintainer"], "question-review": ["decisions", "maintainer"],
};
for (let seed = 1; seed <= 12; seed++) it(`controls ${seed}`, async () => {
  const { pick, chance, int } = rng(seed);
  const env = makeEnv();
  const who = await people(env);
  await leases(env);
  const profiles = Object.keys(env.ctx.policy.throughput?.profiles ?? {});
  FIELDS.profile = [...profiles, "toString", "nope"];
  for (const f of ["FND-000001", "FND-000002"]) await env.internal("/internal/events", { type: "pr.opened", pr: 20 + int(5), author: 4, submission_gate: "passed", finding: { id: f, title: "T é", claim: "c", body: "b", finding_type: "bug", claimed_severity: "low" } });
  env.ctx.db.prepare("UPDATE people SET cooldown_until = '2026-12-11T00:00:00.000Z' WHERE id = 4").run();
  const clusters: string[] = [];
  let maint = who.maint;
  for (let i = 0; i < 60; i++) {
    const action = pick(ACTIONS);
    const body: Record<string, unknown> = { action, reason: chance(0.85) ? "because it is" : pick(REASONS) };
    for (const f of [...(NEEDS[String(action)] ?? []), ...(chance(0.2) ? [pick(Object.keys(FIELDS))] : [])]) {
      if (chance(0.06)) continue;
      if (action === "implementer-reserve" && f === "scope") { body.scope = pick([["net-node"], ["bip-impl", "net-node"], [], ["Bad!"], "net-node", "x y"]); if (chance(0.3)) body.unreserve = pick([true, true, 1]); continue; }
      body[f] = chance(0.1) ? pick(ODD) : f === "cluster" && clusters.length && chance(0.7) ? pick(clusters) : pick(FIELDS[f]!);
    }
    if (i % 12 === 0) maint = await (async () => { const b = await env.browserSignIn(1, "maint"); return { headers: { cookie: b.cookie, origin: env.ctx.config.siteOrigin, "x-csrf-token": b.csrf } }; })();
    const way = int(3);
    try {
      const r: any = way === 0 ? await (await env.req("POST", "/api/v1/admin/control", { ...maint, body })).json() : way === 1 ? ops.control(env.ctx, 1, body, `r${i}`) : ops.operatorControl(env.ctx, pick(["operator:ssm", "operator:ssm", "operator:ssm", "operator:On", "u1"]), body, `r${i}`);
      if (r.cluster) clusters.push(r.cluster);
    } catch { /* recorded */ }
    if (chance(0.2)) ops.listControls(env.ctx);
    if (chance(0.2)) await env.req("GET", "/api/v1/admin/controls", maint);
    if (chance(0.2)) try { ops[pick(["reassign", "revoke"])](env.ctx, "u1", pick(["LSE-000001", "LSE-000002", "LSE-000003", "LSE-000004", "LSE-000005", "x"]), { reason: pick(REASONS) }, `l${i}`); } catch { /* recorded */ }
    if (chance(0.1)) try { ops.approveRunner(env.ctx, 1, pick([1, 1, 0, 2.5, 3]), { reason: pick(REASONS), head_sha: pick(["a".repeat(40), "b".repeat(64), "A".repeat(40), "a".repeat(41), 5]) }, `a${i}`); } catch { /* recorded */ }
    if (chance(0.15)) await env.req("GET", "/api/v1/me", { token: (who.other as any).token });
    env.clock.advance(int(3 * MIN));
  }
});

it("caps of orchestrator runs", async () => {
  const env = makeEnv();
  await leases(env);
  const run = await (await env.internal("/internal/orchestrator/credential", { run_id: "run-1" })).json();
  for (let i = 0; i < 103; i++) await env.req("POST", `/api/v1/admin/leases/LSE-00000${1 + (i % 5)}/reassign`, { token: run.access_token, body: { reason: "stale slot" } });
  for (const run_id of ["run-1", "", "a b", "x".repeat(64), "x".repeat(65), "é", 5, null, ["a"]]) await env.internal("/internal/orchestrator/credential", { run_id });
  for (let i = 0; i < 62; i++) { await env.internal("/internal/orchestrator/credential", { run_id: `r-${i}` }); env.clock.advance(MIN); }
  env.clock.advance(23 * 60 * MIN);
  for (let i = 0; i < 5; i++) { await env.internal("/internal/orchestrator/credential", { run_id: `s-${i}` }); env.clock.advance(5 * MIN); }
  await env.req("POST", "/api/v1/admin/leases/LSE-000005/reassign", { token: run.access_token, body: { reason: "stale slot" } });
});

for (let seed = 1; seed <= 10; seed++) it(`quotas ${seed}`, async () => {
  const { pick, chance, int } = rng(seed + 500);
  const env = makeEnv();
  await people(env);
  const db = env.ctx.db, profiles = Object.keys(env.ctx.policy.throughput?.profiles ?? {}), shas = ["a".repeat(40), "b".repeat(64)];
  for (let i = 0; i < 120; i++) {
    const body: Record<string, unknown> = { job_id: chance(0.85) ? `j-${i}` : `j-${int(i + 1)}`, person: pick([1, 2, 4, 4, 4, 5, 5, 77]), ...(chance(0.5) ? { job_type: pick(["harness-untrusted", "x", "", 5]) } : {}), ...(chance(0.4) ? { pr: int(4), head_sha: pick(shas) } : {}) };
    if (chance(0.1)) body[pick(Object.keys(body))] = pick(ODD);
    if (chance(0.7)) await env.internal("/internal/quotas/consume", body); else try { ops.consumeQuota(env.ctx, body, `q${i}`); } catch { /* recorded */ }
    if (chance(0.05)) try { ops.approveRunner(env.ctx, 1, int(4), { reason: "looks fine", head_sha: pick(shas) }, `a${i}`); } catch { /* recorded */ }
    if (chance(0.06)) ops.control(env.ctx, 1, { action: "throughput", person: pick([4, 5]), days: pick([0, 1, 3]), profile: pick(profiles), reason: "more jobs" }, `t${i}`);
    if (chance(0.04)) ops.control(env.ctx, 1, { action: pick(["suspend", "unsuspend", "unsuspend"]), person: pick([4, 5]), reason: "testing" }, `s${i}`);
    if (chance(0.05)) db.prepare("UPDATE people SET tier = ? WHERE id = ?").run(pick(["T0", "T1", "T2", "E", "M", "odd"]), pick([4, 5]));
    if (chance(0.1)) env.clock.advance(int(12) * 60 * MIN);
  }
});
