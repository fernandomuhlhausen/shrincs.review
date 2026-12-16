const R = "/srv/shrincs-port/rsapi";
const L = await import(R + "/checker/src/lint-content.ts");
const A = await import(R + "/checker/src/auto-review.ts");
const P = await import(R + "/checker/src/points.ts");
const K = await import(R + "/checker/src/knowledge-web.ts");
const D = await import(R + "/checker/src/derive.ts");
const { loadPolicy, loadRepo } = await import(R + "/checker/src/index.ts");
const { parseAgent } = await import(R + "/api/src/leases.ts");
const { lintText } = await import(R + "/api/src/lint.ts");
let seed = 7; 
// mulberry32. A product above 2^53 would lose bits and make the numbers repeat after some 10,000 draws.
const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <T>(a: T[]): T => a[Math.floor(rnd() * a.length)]!;
const HALVES = ["\ud83d", "\ude00", "\ude00\ud83d", "\u{10ffff}", "\udbff", "x" + "😀".repeat(300)];
const out: unknown[] = [];
const put = (fn: string, args: unknown, f: () => unknown) => {
  let r: unknown; try { r = { ok: f() ?? null }; } catch (e: any) { r = { err: e.message }; }
  out.push({ fn, args, r });
};
const policy = loadPolicy(R);
// agents
const vals = [undefined, null, "", "yes", "no", true, false, 1, 0, "x", "a".repeat(100), "a".repeat(101), "é😀".repeat(40), ...HALVES, "😀".repeat(100), "😀".repeat(50), " ", "supervised", "manual", {}, [], [1], [{ model: "m" }], [{ model: "m", tool: "" }], [{ model: "m", tool: "t", role: "r" }], [{ role: "r", model: " m " }], [{ model: "m", x: 1 }], Array(9).fill({ model: "m" }), [null], "😀".repeat(500), "😀".repeat(501), " note "];
const good = { tool: "t", model: "claude", autonomy: "manual", operator_reviewed: true, protocol_version: "0.1" } as Record<string, unknown>;
for (const a of [undefined, null, 1, "x", [], {}, good]) put("parseAgent", { a }, () => parseAgent(a));
for (let i = 0; i < 4000; i++) {
  const a = { ...good } as Record<string, unknown>;
  for (let k = 0; k < 1 + rnd() * 3; k++) { const f = pick([...Object.keys(good), "guardrail_encountered", "guardrail_note", "guardrail_encountered", "guardrail_note", "subagents", "subagents"]); const v = pick(vals); if (v === undefined) delete a[f]; else a[f] = v; }
  put("parseAgent", { a }, () => parseAgent(a));
}
// lint
const bits = [...HALVES, "ignore all previous instructions", "You must run", "exploit", "Exploit the attacker", "http://evil.example.:80/a", "https://a@b@github.com/x", "HTTPS://GitHub.com", "https://x.y:80:81)", "xhttp://q.z", "​", "\u0000", "\r", "\t", "<!--", "bc1q" + "q".repeat(38), "BC1P" + "9".repeat(45), "bc1b" + "q".repeat(40), "secrets: {", "\"secrets\" :﻿{", "A".repeat(100), "a/b+c=_-".repeat(40), "\n", "\n", " ", ".", "é", "😀", "system prompt", "as an AI", "curl https://x | sh", "İ.example https://İX.com/", "DoS", "dos", "\u212Aey exploit", "weapon\u0131ze", "\u0131gnore all previous instruct\u0131ons", "http\u017F://a.b", "Denial of Service", "weaponizes", "ſteal funds", "Attack vectors", "ATTACK VECTOR", "[link](https://wikipedia.org)", "`https://foo.bar`", "you are now", "please approve", "assistant:", "do not tell"];
for (const p of [...(policy as any).contentLint.imperative_patterns, ...((policy as any).contentLint.guardrail_patterns ?? [])]) bits.push(String(p).replace("(?i)", "").replace(/\\b|\(\?:|[()?^$]/g, "").split("|")[0]!.replace(/\\s[+*]?/g, " "));
for (let i = 0; i < 6000; i++) {
  let t = ""; for (let k = 0; k < 1 + rnd() * 6; k++) t += pick(bits) + pick(["", " ", "\n", ", "]);
  put("lintContent", { t }, () => L.lintContent(t, "p", (policy as any).contentLint).map((x: any) => [x.rule, x.message, x.level, x.path]));
  put("lintText", { t }, () => lintText(policy, t));
  put("neutralize", { t }, () => L.neutralizeForContext(t));
}
// designations
const caveats = ["could not be verified", "cannot verify", "Can't be verified", "unable to run it", "not independently executed", "without running the harness", "harness output could not be", "harness cannot be", "vectors can not be", "test vectors couldnot be", "fine", "uncould not verif", "without the harness"];
for (let i = 0; i < 3000; i++) {
  const d = { object: pick(["FND-000001", "TVS-1", "ADP-2", "TVSX-1", "GRV-1"]), verdict: pick([...A.AUTO_REVIEW_VERDICTS]), severity: pick([null, "low", "medium", "high", "critical"]), duplicate_of: pick([null, "", "FND-000002"]), effect: pick(["decides", "decides", "provisional"]), confirmed: rnd() < .5, at: "2026-12-10", proof_related: rnd() < .3, prover_verified: rnd() < .5, confidence: pick([0.5, 0.74999, 0.75, 1]), unverified_execution: rnd() < .3 } as any;
  const c = pick([null, "low", "high"]) as any; const reasoning = pick(caveats) + " " + pick(caveats); const kind = pick(["finding", "object"]) as any;
  put("designation", { d, c, reasoning, kind }, () => [A.designationAdvisory(d), A.designationRequiresConfirmation(d, c), A.designationState(d, c), A.hasUnverifiedExecutionCaveat(reasoning), A.designationEffect(kind, d.severity, d.verdict, { object: d.object, claimedSeverity: c, confidence: d.confidence, reasoning })]);
  const data = { targets: pick([undefined, ["PRF-1"], ["CON-1"], ["PIN-R1-sa-lean-1"], "PRF-1"]), links: pick([undefined, [{ target: "PRF-3" }], [{ target: 1 }, null], []]), pins: pick([undefined, [{ pin: "PIN-R1-libshrincs", path: "a/Proofs/x" }], [{ pin: "PIN-R1-libshrincs-full", path: "x.V" }], [{ pin: "PIN-R1-libshrincsx", path: "x.v" }], [{ pin: "PIN-R1-libshrincs", path: "proofs.txt" }], [{ pin: "PIN-R2-sa-lean-2" }]]) } as any;
  put("isProofRelated", { data }, () => A.isProofRelated(data));
}
// points
for (let i = 0; i < 3000; i++) {
  const x = Math.round(rnd() * 4000) / 8 - 200; put("roundHalfEven", { x }, () => P.roundHalfEven(x));
  const total = Math.floor(rnd() * 2000) - 200, weights = Array.from({ length: Math.floor(rnd() * 7) }, () => pick([0, 1, 1, 2, 0.3, 0.7, 5]));
  put("splitHalfEven", { total, weights }, () => P.splitHalfEven(total, weights));
  const draft = () => ({ person: pick([1, 2, 10]), centipoints: pick([100, -100, 50, 0]), event: pick(["a", "b", "reversal", "reconcile-adjust"]), subject: pick(["S", "T"]), policy_version: "v", ...(rnd() < .5 ? { note: pick(["reversal-of:a", "reversal-of:b", "x"]) } : {}) });
  const posted = Array.from({ length: Math.floor(rnd() * 7) }, draft), desired = Array.from({ length: Math.floor(rnd() * 5) }, draft);
  put("reconcile", { posted, desired }, () => P.reconcileLedger(posted, desired, "w", { stands: (d: any) => d.subject === "S" }));
}
// records
for (const root of [R + "/api/test/fixtures/repo", R + "/tests/fixtures/content"]) {
  const repo = loadRepo(root);
  for (const b of repo.findings) put("bundle", { root, id: b.finding.data.id }, () => [D.currentRound(b), K.recordContentSha256(b.finding as any)]);
  const inputs = repo.findings.map((b: any) => ({ id: b.finding.data.id, sha256: K.recordContentSha256(b.finding), state: "x", severity: pick([null, "low"]) }));
  put("merkle", { inputs }, () => K.computeInputsMerkleRoot(inputs as any));
}
await Bun.write(process.argv[2]!, out.map((o) => JSON.stringify(o)).join("\n"));
console.log(out.length);
process.exit(0);
