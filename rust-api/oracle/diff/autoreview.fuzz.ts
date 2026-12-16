import { writeFileSync } from "node:fs";
// Which runtime made the traces: without `--bun` it is Node.
writeFileSync(`${process.env.ORACLE_OUT}/runtime.txt`, `bun ${process.versions.bun}\n`);
import { resolve } from "node:path";
import { it } from "vitest";
import { rng, ODD } from "./events-random.ts";
const { makeEnv, MIN, REAL_ROOT } = await import("../../../api/test/helpers.ts");
const ar = await import("../../../api/src/autoreview.ts");
const { importRepo } = await import("../../../api/src/tasks.ts");
const { allAudit } = await import("../../../api/src/audit.ts");
const HOUR = 60 * MIN;
const quiet = (f: () => unknown) => { try { return f(); } catch { return undefined; } };
const N = Number(process.env.CASES ?? 40), FROM = Number(process.env.FROM ?? 1);
for (let seed = FROM; seed <= N; seed++) it(`autoreview ${seed}`, async () => {
  const { pick, chance, int } = rng(seed);
  const env = makeEnv({ root: resolve(REAL_ROOT, "tests", "fixtures", "content") });
  const { ctx } = env, db = ctx.db;
  ctx.policy = structuredClone(ctx.policy);
  ctx.policy.quorum.auto_review_min_swarm_reviews = pick([0, 0, 1, 2, undefined]);
  const sent: any[] = [];
  const failure = () => {
    if (chance(0.1)) return {};
    const name = pick(["TooManyRequestsException", "ThrottlingException", "Throttling", "ValidationException", "RequestTooLargeException", "RequestEntityTooLargeException", "InvalidParameterException", "InvalidParameterValueException", "InvalidRequestContentException", "AccessDeniedException", "ResourceNotFoundException", "TimeoutError", "AbortError", "Error", "", "Odd"]);
    const e: any = new Error(pick(["service busy", "ValidationException: no", "RequestTooLargeException", "m".repeat(400), "é😀".repeat(160), "", "other: ValidationException"]));
    if (chance(0.6)) e.name = name;
    if (chance(0.3)) e.code = pick(["ECONNREFUSED", "ENOTFOUND", "EAI_AGAIN", "ECONNRESET", "EPIPE", "ETIMEDOUT", "", 5, "Error"]);
    if (chance(0.5)) e.$metadata = pick([{}, null, "x", { httpStatusCode: pick([400, 403, 404, 408, 413, 429, 500, 503, 200, "429", 401]), ...(chance(0.6) ? { attempts: pick([1, 1, 1, 2, 0, "1"]) } : {}) }, { attempts: pick([1, 2]) }]);
    return e;
  };
  let bad = 0.3;
  ctx.autoReview = {
    functionName: "fn", model: pick(["m-1", "global.x.y-1,global.z"]), log: () => {}, invoke: async (_f: string, p: any) => { sent.push(p); if (chance(bad)) throw failure(); },
    ...(chance(0.6) ? { limits: { perItemUsd: pick([2, 0.1, 0.333333, 1.0000004]), perDayUsd: pick([2, 5, 6.5, 2000]), perMonthUsd: pick([5, 9, 30000]) } } : {}), ...(chance(0.6) ? { maxInFlight: pick([0, 1, 2, 3, 40]) } : {}),
  };
  importRepo(ctx, "enable");
  const ids = [...ctx.repo.findings.map((b: any) => b.finding.data.id), ...ctx.repo.nodes.map((n: any) => n.data.id)];
  const object = () => chance(0.9) ? pick(ids) : pick(["FND-999999", "", "x"]);
  const designated = () => { const r = db.prepare("SELECT object FROM designations").all() as any[]; return r.length && chance(0.8) ? pick(r).object : object(); };
  const verdict = (job: any) => {
    const v = pick(["valid", "valid", "valid", "invalid", "duplicate", "needs-info", "out-of-scope"]);
    const o: any = {
      verdict: v, severity: v === "valid" ? pick(["informational", "low", "medium", "high", "critical"]) : null, confidence: pick([0.8, 1, 0, 0.55, 0.9]), duplicate_of: v === "duplicate" ? pick(["FND-000001", "FND-000002", "FND-000006", "FND-999999"]) : null,
      reasoning: pick(["Checked.", "  é reasoning  ", "I could not execute the code to verify this.", "execution was not verified in this environment", "unable to run the tests"]),
      citations: job.citations.map((c: any) => ({ pin: c.pin, path: c.path, check: pick(["supports", "contradicts", "not-found"]), ...(chance(0.3) ? { lines: "1-2" } : {}), ...(chance(0.3) ? { note: "n".repeat(int(700)) } : {}) })), ...(chance(0.4) ? { proof_related: chance(0.3) } : {}),
    };
    if (chance(0.15)) { const k = pick(Object.keys(o)); const x = pick([undefined, ...ODD, 2, "high"]); if (x === undefined) delete o[k]; else o[k] = x; }
    if (chance(0.1) && Array.isArray(o.citations)) o.citations.push(pick([o.citations[0] ?? {}, { pin: "p", path: "q", check: "supports" }, null]));
    if (chance(0.03)) o.extra = 1;
    return o;
  };
  let n = 0;
  const result = (job: any) => {
    const ok = chance(0.85);
    const ev: any = { type: "auto-review.result", job_id: job.job_id, ok, ...(ok ? { result: verdict(job), input_citations: job.citations } : { error: pick(["model call failed: ValidationException: x", "model call failed: ThrottlingException", "e".repeat(700), 5]) }), cost_micros: pick([0, 87, 1234.2, 2_000_000, 3_500_000, -1, "5", undefined]), ...(chance(0.7) ? { model: pick(["model-x", "m".repeat(300), 5]) } : {}) };
    if (chance(0.05)) ev[pick(Object.keys(ev))] = pick(ODD);
    return ev;
  };
  for (let i = 0; i < 60; i++) {
    const r = `r${i}`, act = pick(["dispatch", "dispatch", "dispatch", "result", "result", "result", "result", "result", "backfill", "time", "time", "retry", "confirm", "confirm", "prover", "clear", "content", "read", "late", "mode"]);
    if (act === "dispatch") await ar.dispatch(ctx).catch(() => {});
    if (act === "result" && sent.length) {
      const ev = result(chance(0.8) ? sent[sent.length - 1 - int(Math.min(4, sent.length))] : pick(sent));
      if (chance(0.5)) quiet(() => ar.applyResult(ctx, ev, r)); else { await env.internal("/internal/events", ev, { delivery: `d-${seed}-${n++}` }); if (chance(0.3)) await env.internal("/internal/events", ev, { delivery: `d-${seed}-${n++}` }); }
    }
    if (act === "backfill") quiet(() => ar.backfill(ctx, { ...(chance(0.4) ? { kind: pick(["finding", "object", "object", "x", ""]) } : {}), ...(chance(0.3) ? { dryRun: true } : {}) }, "operator:test", r));
    if (act === "time") env.clock.advance(pick([MIN, 10 * MIN, 20 * MIN, 21 * MIN, 5 * HOUR, 30 * HOUR]));
    if (act === "late") env.clock.advance(chance(0.1) ? 25 * 24 * HOUR : MIN);
    if (act === "retry") quiet(() => ar.retryFailed(ctx, { ...(chance(0.3) ? { object: object() } : {}), ...(chance(0.2) ? { dryRun: true } : {}) }, "operator:test", r));
    if (act === "confirm") quiet(() => ar.confirmDesignation(ctx, designated(), pick(["operator:test", "u1"]), pick(["ok then", "  ", "r".repeat(600)]), r));
    if (act === "prover") quiet(() => ar.proverVerified(ctx, designated(), "u1", pick(["ci run 5", " ", "e".repeat(2500)]), r));
    if (act === "clear" && chance(0.5)) quiet(() => ar.clearDesignation(ctx, designated(), "u1", pick(["wrong", "", "wrong again"]), r));
    if (act === "content") {
      const repo = structuredClone({ ...ctx.repo });
      const b = pick(repo.findings) as any;
      const how = int(6);
      if (how === 0) b.finding.data.claimed_severity = pick(["low", "high", "critical", "medium"]);
      if (how === 1) b.finding.body += " more";
      if (how === 2) b.finding.body = "é".repeat(pick([1000, 119_000, 130_000]));
      if (how === 3 && b.reviews.length) b.reviews = b.reviews.slice(1);
      if (how === 4) b.finding.data.pins = [...(b.finding.data.pins ?? []), ...(b.finding.data.pins ?? []), { pin: "nope", path: "x" }];
      if (how === 5) { const k = pick(repo.nodes) as any; k.body += "x"; }
      ctx.repo = repo;
      quiet(() => ar.enqueueFromImport(ctx, repo, r));
    }
    if (act === "read") { ar.autoReviewStatus(ctx); ar.allDesignations(ctx); ar.spend(ctx); ar.budgetCheck(ctx, 2_000_000); await env.internal("/internal/designations", undefined, { method: "GET" }); }
    if (act === "mode") bad = pick([0, 0.3, 0.6, 1]);
  }
  // A rebuild: the tables from the audit log alone, then entries no API wrote.
  const entries = allAudit(db);
  db.exec("DELETE FROM designations; DELETE FROM auto_review_jobs");
  for (const e of entries) ar.replayAutoReview(ctx, e);
  for (const e of entries.filter((x: any) => x.op.startsWith("auto-review.") && x.data).slice(0, 25)) {
    const data = { ...e.data };
    data[pick(Object.keys(data))] = pick([null, 5, true, "x", 1.5, "", "1"]);
    if (chance(0.3)) delete data[pick(Object.keys(data))];
    quiet(() => ar.replayAutoReview(ctx, { ...e, data }));
  }
});
