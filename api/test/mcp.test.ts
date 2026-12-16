// MCP server (ADR 0029): handshake, tools, limits, envelopes, private-field scan, rate limit, bad requests.
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { isEnvelope } from "@shrincs/checker";
import { Effect } from "effect";
import { decisionRec, reviewRec } from "../../checker/test/fixtures.ts";
import { all, run } from "../src/db.ts";
import { corpus } from "../src/mcp/corpus.ts";
import { TOOLS, narrowHint } from "../src/mcp/tools.ts";
import { mcpChecks } from "../../scripts/smoke/checks.ts";
import { SmokeRuntime } from "../../scripts/smoke/runtime.ts";
import { FIXTURE, POLICY, REAL_ROOT, makeEnv, type TestEnv } from "./helpers.ts";

const H = { accept: "application/json, text/event-stream", "content-type": "application/json", "mcp-protocol-version": "2025-06-18" };
let seq = 0;

/** Each call from its own documentation-range address unless `fixedAddress` (the rate-limit test). */
async function rpcRaw(env: TestEnv, method: string, params?: unknown, headers: Record<string, string> = H, fixedAddress = false) {
  ++seq;
  const h = fixedAddress ? headers : { ...headers, "x-forwarded-for": `10.${(seq >> 16) & 255}.${(seq >> 8) & 255}.${seq & 255}` };
  const r = await env.req("POST", "/api/v1/mcp", { body: { jsonrpc: "2.0", id: seq, method, ...(params === undefined ? {} : { params }) }, key: null, headers: h });
  return { status: r.status, headers: r.headers, json: (await r.json()) as { result?: Record<string, unknown>; error?: { code: number; message: string } } };
}
async function call(env: TestEnv, name: string, args: Record<string, unknown> = {}) {
  const r = await rpcRaw(env, "tools/call", { name, arguments: args });
  if (r.json.error) return { error: r.json.error, raw: JSON.stringify(r.json) };
  const content = (r.json.result as { content: { type: string; text: string }[] }).content;
  return { data: JSON.parse(content[0]?.text ?? "null") as Record<string, unknown>, raw: content[0]?.text ?? "" };
}

const EXPECTED_TOOLS = [
  "status", "search", "get", "graph_neighbors", "list_findings", "list_leads", "list_follow_ups", "list_tasks",
  "open_issues_map", "search_open_issues", "check_task_claim",
  "coverage", "baseline", "context_pack", "atlas_map", "topic_synthesis", "lineage_tree", "finding_web", "duplicate_check", "validate_draft", "protocol", "testing_guide",
];

/** One representative call per tool (real repo), reused by the envelope and private-field scans. */
const CALLS: [string, Record<string, unknown>][] = [
  ["status", {}],
  ["search", { query: "stateless key budget" }],
  ["search", { query: "counter rollback backup" }],
  ["get", { id: "FND-000004" }],
  ["get", { id: "COV-LSE-000003" }],
  ["get", { id: "PIN-R1-net-node" }],
  ["get", { id: "TASK-000301" }],
  ["graph_neighbors", { id: "IMP-bip-impl", depth: 2 }],
  ["list_findings", {}],
  ["list_leads", {}],
  ["list_follow_ups", {}],
  ["list_tasks", {}],
  ["open_issues_map", {}],
  ["search_open_issues", { limit: 10 }],
  ["check_task_claim", { task_id: "TASK-000301" }],
  ["coverage", { target: "IMP-bip-impl" }],
  ["coverage", { target: "PIN-R1-bip-impl:impl/shrincs.py" }],
  ["baseline", { include_paths: true }],
  ["context_pack", { target: "IMP-bip-impl" }],
  ["context_pack", { question: "two signatures from one counter after a backup restore" }],
  ["context_pack", { target: "PIN-R1-net-node" }],
  ["atlas_map", {}],
  ["atlas_map", { stratum: "core-consensus", topics_per_stratum: 5 }],
  ["topic_synthesis", { target: "SPC-budget" }],
  ["lineage_tree", { id: "FND-000004", depth: 2 }],
  ["finding_web", { target: "SPC-budget", max_findings: 20 }],
  ["finding_web", { sublayer: "consensus-crypto", max_findings: 15 }],
  ["duplicate_check", { title: "One seed under two FXMSS structures yields keys that share the stateless key" }],
  ["validate_draft", { path: "findings/FND-000004/finding.md", content: readFileSync(join(REAL_ROOT, "findings/FND-000004/finding.md"), "utf8") }],
  ["protocol", { max_chars: 5000 }],
  ["testing_guide", {}],
];

function walk(v: unknown, f: (key: string, value: unknown, parent: Record<string, unknown> | null) => void, key = "", parent: Record<string, unknown> | null = null): void {
  f(key, v, parent);
  if (Array.isArray(v)) v.forEach((x) => walk(x, f, key, parent));
  else if (v && typeof v === "object") for (const [k, x] of Object.entries(v)) walk(x, f, k, v as Record<string, unknown>);
}

describe("MCP transport and handshake", () => {
  it("initialize returns server info, capabilities and instructions; tools/list has every tool with a strict schema", async () => {
    const env = makeEnv();
    const init = await rpcRaw(env, "initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "t", version: "1" } });
    expect(init.status).toBe(200);
    const r = init.json.result as { protocolVersion: string; serverInfo: { name: string; title: string }; capabilities: Record<string, unknown>; instructions: string };
    expect(r.protocolVersion).toBe("2025-06-18");
    expect(r.serverInfo.name).toBe("shrincs-review");
    expect(r.serverInfo.title).toMatch(/review context and bug reports/i);
    expect(Object.keys(r.capabilities).sort()).toEqual(["prompts", "resources", "tools"]);
    expect(r.instructions).toMatch(/Only two tools write, both only with an agent bearer token: ask_question .* and report_bug/);
    expect(init.headers.get("mcp-session-id")).toBeNull(); // stateless
    expect((await rpcRaw(env, "ping")).json.result).toEqual({});
    const tools = (await rpcRaw(env, "tools/list")).json.result as { tools: { name: string; description: string; inputSchema: { additionalProperties: boolean }; annotations: { readOnlyHint: boolean } }[] };
    expect(tools.tools.map((t) => t.name)).toEqual([...EXPECTED_TOOLS, "draft_question", "ask_question", "question_queue", "report_bug"]);
    const writeTools = new Set(["report_bug", "ask_question"]);
    for (const t of tools.tools) {
      expect(t.description.length).toBeGreaterThan(40);
      expect(t.inputSchema.additionalProperties).toBe(false);
      expect(t.annotations.readOnlyHint, t.name).toBe(!writeTools.has(t.name));
    }
    expect(CALLS.map(([n]) => n).filter((n, i, a) => a.indexOf(n) === i).sort()).toEqual([...EXPECTED_TOOLS].sort());
  });

  it("GET, DELETE and PUT are 405 with Allow: POST; bad JSON is a parse error; missing Accept is refused", async () => {
    const env = makeEnv();
    for (const m of ["GET", "DELETE", "PUT"]) {
      const r = await env.req(m, "/api/v1/mcp", { headers: H, key: null });
      expect(r.status).toBe(405);
      expect(r.headers.get("allow")).toBe("POST");
      expect(((await r.json()) as { jsonrpc: string }).jsonrpc).toBe("2.0");
    }
    const bad = await env.req("POST", "/api/v1/mcp", { body: "{not json", key: null, headers: H });
    expect(bad.status).toBe(400);
    expect(((await bad.json()) as { error: { code: number } }).error.code).toBe(-32700);
    const noAccept = await rpcRaw(env, "ping", undefined, { "content-type": "application/json" });
    expect(noAccept.status).toBe(406);
    const unknown = await rpcRaw(env, "tools/frobnicate");
    expect(unknown.json.error?.code).toBe(-32601);
    const big = await env.req("POST", "/api/v1/mcp", { body: { jsonrpc: "2.0", id: 1, method: "ping", params: { pad: "x".repeat(140_000) } }, key: null, headers: H });
    expect(big.status).toBe(413);
  });

  it("errors are JSON-RPC errors without stack traces", async () => {
    const env = makeEnv();
    for (const [name, args] of [["get", { id: "FND-999999" }], ["search", { query: "x", bogus: 1 }], ["search", { query: 5 }], ["nope", {}], ["list_findings", { limit: 101 }], ["get", { id: "../etc/passwd" }]] as const) {
      const r = await call(env, name, args as Record<string, unknown>);
      expect(r.error?.code).toBe(-32602);
      expect(r.raw).not.toMatch(/\bat \S+:\d+|node_modules|\.ts:\d+/);
    }
  });
});

const sharedRealEnv = makeEnv({ root: REAL_ROOT });

describe("MCP tools on the real repo", () => {
  const env = sharedRealEnv;

  it("every representative call succeeds and stays under the size cap", async () => {
    for (const [name, args] of CALLS) {
      const r = await call(env, name, args);
      expect(r.error, `${name} ${JSON.stringify(args).slice(0, 80)}: ${r.error?.message}`).toBeUndefined();
      expect(Buffer.byteLength(r.raw)).toBeLessThanOrEqual(200_000);
    }
  });

  it("status, baseline and the as-deployed lane", async () => {
    const s = (await call(env, "status")).data as { protocol: { version: string }; baseline: { current: string }; counts: Record<string, number> };
    expect(s.protocol.version).toBe("0.3.9");
    expect(s.baseline.current).toBe("R4");
    expect(s.counts.finding).toBeGreaterThan(0);
    const b = (await call(env, "baseline", { lane: "as-deployed" })).data as { pins: { id: string; as_deployed: { spec_commit: string | null; commits_behind_canonical: number | null } }[]; spec_version_map: { chain: unknown[] } };
    const node = b.pins.find((p) => p.id === "PIN-R4-net-node");
    expect(node?.as_deployed.spec_commit).toBe("f6ec72bce4835a4b881a759c464c34c1aeb6d7a8");
    expect(node?.as_deployed.commits_behind_canonical).toBe(84);
    expect(b.spec_version_map.chain.length).toBe(12);
    const bR1 = (await call(env, "baseline", { baseline: "R1", lane: "as-deployed" })).data as { pins: { id: string; as_deployed: { commits_behind_canonical: number | null } }[] };
    expect(bR1.pins.find((p) => p.id === "PIN-R1-net-node")?.as_deployed.commits_behind_canonical).toBe(77);
    expect((await call(env, "baseline", { baseline: "R9" })).error?.code).toBe(-32602);
  });

  it("context_pack bundles spec, prior work, gaps and as-deployed drift", async () => {
    const p = (await call(env, "context_pack", { target: "PIN-R1-net-node" })).data as { as_deployed: { pin: string; spec_commit: string; commits_behind_canonical: number }[] };
    expect(p.as_deployed[0]).toMatchObject({ pin: "PIN-R1-net-node", commits_behind_canonical: 77 });
    const q = (await call(env, "context_pack", { question: "seed shared stateless key budget FXMSS structures", per_section: 3 })).data as Record<string, { total: number; items: { id: string }[] }> & { coverage_gaps: unknown[]; notes: string[] };
    expect(q.prior_findings?.items.map((x) => x.id)).toContain("FND-000004");
    for (const k of ["spec_and_code", "prior_findings", "prior_reviews", "null_results", "open_leads", "open_follow_ups", "open_tasks"]) expect((q[k] as { items: unknown[] }).items.length).toBeLessThanOrEqual(3);
    expect(q.notes.join(" ")).toMatch(/duplicate_check/);
    expect((await call(env, "context_pack", {})).error?.code).toBe(-32602);
  });

  // Targets are picked from the live corpus, so contributors merging coverage cannot break this (session 16 step 0).
  it("coverage counts earlier-baseline work on the same pin key and reports the current-baseline gap", async () => {
    const c = corpus(env.ctx);
    const REVIEWED = new Set(["coverage", "finding", "review", "graveyard", "decision"]);
    const key = (pin: string) => pin.replace(/^PIN-R\d+-/, "");
    const byPath = new Map<string, { current: boolean; earlier: boolean }>();
    for (const e of c.entries.values()) {
      if (!REVIEWED.has(e.kind)) continue;
      for (const p of e.pins) {
        if (!p.path) continue;
        const k = `${key(p.pin)}:${p.path}`;
        const v = byPath.get(k) ?? { current: false, earlier: false };
        if (e.baseline === c.baselineCurrent) v.current = true; else v.earlier = true;
        byPath.set(k, v);
      }
    }
    const pinned = (k: string) => c.entries.has(`PIN-${c.baselineCurrent}-${k.split(":")[0]}`);
    const gapOnly = [...byPath].find(([k, v]) => v.earlier && !v.current && pinned(k));
    const covered = [...byPath].find(([k, v]) => v.current && pinned(k));
    expect(gapOnly ?? covered).toBeDefined();
    if (gapOnly) {
      const r = (await call(env, "coverage", { target: `PIN-${c.baselineCurrent}-${gapOnly[0]}` })).data as { reviewed_total: number; by_task_kind: Record<string, number>; gaps: { what: string; detail: string }[] };
      expect(r.reviewed_total).toBeGreaterThan(0);
      expect(Object.keys(r.by_task_kind).length).toBeGreaterThan(0);
      expect(r.gaps.find((g) => g.what === "no-current-baseline-coverage")?.detail).toMatch(/earlier-baseline work exists/);
    }
    if (covered) {
      const r = (await call(env, "coverage", { target: `PIN-${c.baselineCurrent}-${covered[0]}` })).data as { reviewed_total: number; gaps: { what: string }[] };
      expect(r.reviewed_total).toBeGreaterThan(0);
      expect(r.gaps.map((g) => g.what)).not.toContain("no-current-baseline-coverage");
    }
  });

  it("pagination, caps and limits", async () => {
    const first = (await call(env, "list_tasks", { limit: 5 })).data as { tasks: { id: string; eligible_tiers: string[]; min_tier: string }[]; next_cursor: string; total: number };
    expect(first.tasks.length).toBe(5);
    expect(first.tasks[0]?.eligible_tiers[0]).toBe(first.tasks[0]?.min_tier);
    const second = (await call(env, "list_tasks", { limit: 5, cursor: first.next_cursor })).data as { tasks: { id: string }[] };
    expect(second.tasks[0]?.id).not.toBe(first.tasks[0]?.id);
    expect((await call(env, "list_tasks", { cursor: "zzz" })).error?.code).toBe(-32602);
    const g = (await call(env, "graph_neighbors", { id: "SPC-shrincs-md", depth: 3, max_nodes: 10 })).data as { nodes: unknown[]; truncated: boolean };
    expect(g.nodes.length).toBe(10);
    expect(g.truncated).toBe(true);
    const doc = (await call(env, "get", { id: "FND-000004", body_max: 100 })).data as { body_next_offset: number | null; body_chars: number };
    expect(doc.body_next_offset).toBe(100);
    const proto = (await call(env, "protocol", { max_chars: 1000 })).data as { text: string; next_offset: number; sha256: string };
    expect(proto.text.length).toBe(1000);
    expect(proto.next_offset).toBe(1000);
    expect((await call(env, "validate_draft", { path: "leads/LEAD-000001.md", content: "x".repeat(70_000) })).error?.code).toBe(-32602);
  });

  it("duplicate_check uses the ADR 0016 rule", async () => {
    const d = (await call(env, "duplicate_check", { title: "One seed under two FXMSS structures yields keys that share the stateless key" })).data as { duplicate: boolean; nearest: { id: string; duplicate: boolean }[] };
    expect(d.duplicate).toBe(true);
    expect(d.nearest[0]).toMatchObject({ id: "FND-000004", duplicate: true });
    const n = (await call(env, "duplicate_check", { title: "Completely unrelated orbital mechanics of teapots" })).data as { duplicate: boolean };
    expect(n.duplicate).toBe(false);
  });

  it("resources and prompts", async () => {
    const list = (await rpcRaw(env, "resources/list")).json.result as { resources: { uri: string }[] };
    expect(list.resources.map((r) => r.uri)).toEqual(["shrincs://protocol", "shrincs://agents-md", "shrincs://baseline/current"]);
    const tpl = (await rpcRaw(env, "resources/templates/list")).json.result as { resourceTemplates: { uriTemplate: string }[] };
    expect(tpl.resourceTemplates[0]?.uriTemplate).toBe("shrincs://record/{id}");
    const proto = (await rpcRaw(env, "resources/read", { uri: "shrincs://protocol" })).json.result as { contents: { text: string }[] };
    expect(proto.contents[0]?.text).toBe(readFileSync(join(REAL_ROOT, "protocol/protocol.txt"), "utf8"));
    const rec = (await rpcRaw(env, "resources/read", { uri: "shrincs://record/FND-000004" })).json.result as { contents: { text: string }[] };
    expect(JSON.parse(rec.contents[0]?.text ?? "{}").id).toBe("FND-000004");
    expect((await rpcRaw(env, "resources/read", { uri: "file:///etc/passwd" })).json.error?.code).toBe(-32602);
    const prompts = (await rpcRaw(env, "prompts/list")).json.result as { prompts: { name: string }[] };
    expect(prompts.prompts.map((p) => p.name)).toEqual(["ask-question", "investigate-lead", "review-finding", "find-gaps", "report-bug", "review-question-queue"]);
    const rf = (await rpcRaw(env, "prompts/get", { name: "review-finding", arguments: { finding_id: "FND-000004" } })).json.result as { messages: { content: { text: string } }[] };
    expect(rf.messages[0]?.content.text).toMatch(/Judge independently \(7\.2\)/);
    expect(rf.messages[0]?.content.text).toMatch(/"prior_findings"/);
    expect((await rpcRaw(env, "prompts/get", { name: "review-finding", arguments: { finding_id: "TASK-000116" } })).json.error?.code).toBe(-32602);
    const fg = (await rpcRaw(env, "prompts/get", { name: "find-gaps", arguments: { target: "IMP-bip-impl" } })).json.result as { messages: unknown[] };
    expect(fg.messages.length).toBe(1);
  });

  it("finding_web returns a compact connected web of accepted findings and validates parameters", async () => {
    const r = await call(env, "finding_web", { stratum: "core-protocol", max_findings: 10 });
    expect(r.error).toBeUndefined();
    const d = r.data as {
      totals: { matching_findings: number; accepted_findings: number; in_review_findings: number; returned_findings: number };
      findings: { id: string; state: string; path?: string }[];
      clusters: { components: unknown[]; by_anchor: unknown[]; by_pin_path: unknown[] };
      inspiration_signals: { boundary_invariants: unknown[]; unprobed_neighbors: unknown[]; cross_stratum_bridges: unknown[]; shared_themes: unknown[]; open_questions_on_anchors: unknown[] };
      context_budget: { mode: string };
    };
    expect(d.context_budget.mode).toBe("compact-web-index");
    expect(d.totals.in_review_findings).toBe(0);
    expect(d.findings.length).toBeLessThanOrEqual(10);
    for (const f of d.findings) expect(f.state).toBe("accepted");
    expect(Array.isArray(d.clusters.components)).toBe(true);
    expect(Array.isArray(d.inspiration_signals.boundary_invariants)).toBe(true);
    expect(Buffer.byteLength(r.raw)).toBeLessThan(100_000);

    // Requires at least one scope selector
    expect((await call(env, "finding_web", {})).error?.code).toBe(-32602);
    // Rejects unknown target or sublayer
    expect((await call(env, "finding_web", { target: "SPC-does-not-exist-999" })).error?.code).toBe(-32602);
    expect((await call(env, "finding_web", { sublayer: "not-a-sublayer" })).error?.code).toBe(-32602);
  });

  it("testing_guide carries the AGENTS.md section and both servers", async () => {
    const t = (await call(env, "testing_guide")).data as { guide: string; testing_rules: string; servers: Record<string, { url: string }> };
    expect(t.guide).toMatch(/^## 7\. Testing on SHRINCSNET/);
    expect(t.guide).not.toMatch(/## 8\./);
    expect(t.testing_rules).toMatch(/TESTING RULES/);
    expect(t.servers.shrincsnet?.url).toBe("https://mcp.shrincsnet.com/mcp");
    expect(t.servers["shrincs-review"]?.url).toBe("https://shrincs.review/api/v1/mcp");
  });

  it("contributor text is always inside an untrusted envelope", async () => {
    const c = corpus(env.ctx);
    const texts = new Set<string>();
    for (const e of c.entries.values()) if (!e.trusted) for (const v of Object.values(e.text)) if (v && v.length >= 12) texts.add(v);
    // A contributor record may repeat trusted text verbatim (a graph node copying a pin's title): the trusted copy is
    // allowed out unwrapped, so such a string is not evidence of a leak.
    for (const e of c.entries.values()) if (e.trusted) for (const v of Object.values(e.text)) if (v) texts.delete(v);
    let checked = 0;
    for (const [name, args] of CALLS) {
      if (name === "validate_draft" || name === "protocol" || name === "testing_guide") continue;
      const r = await call(env, name, args);
      walk(r.data, (key, v, parent) => {
        if (typeof v !== "string") return;
        if (texts.has(v)) throw new Error(`${name}: raw contributor text at ${key}: ${v.slice(0, 60)}`);
        if (["summary", "claim", "body", "hypothesis", "question", "why", "note"].includes(key) && parent && typeof parent.kind === "string" && parent.kind !== "pin" && !(typeof parent.id === "string" && c.entries.get(parent.id)?.trusted)) {
          throw new Error(`${name}: ${key} is a raw string`);
        }
        if (key === "content" && parent && isEnvelope(parent)) checked++;
      });
    }
    expect(checked).toBeGreaterThan(100);
  });
});

describe("Independent review context", () => {
  it("keeps peer conclusions and their effects out of the prompt and every suggested view until comparison", async () => {
    const env = makeEnv();
    const id = "FND-000001";
    const repo = structuredClone(env.ctx.repo!);
    const finding = repo.findings.find((f) => f.finding.data.id === id)!;
    finding.reviews.push(reviewRec(id, 7654, "valid-narrower", "critical", {
      title: "PEER-TITLE", summary: "PEER-SUMMARY", narrower_claim: "PEER-SCOPE", reproduction: "reproduced",
    }));
    finding.decisions.push(decisionRec(id, { title: "PEER-DECISION", reason: "PEER-REASON", outcome: "accepted", verified_severity: "critical" }));
    env.ctx.repo = repo;
    run(env.ctx.db, `INSERT INTO implementer_entries (id, kind, subject, author, version, body, at) VALUES
      ('CTX-000001', 'context', 'FND-000001', 2234, 1, 'Original context', '2026-12-10T00:00:00Z'),
      ('ASK-000012', 'second-look', 'FND-000001', 2234, 1, 'PEER-SECOND-LOOK', '2026-12-10T00:00:01Z')`);
    const hidden = /PEER-|REV-\d|DEC-\d|verified_severity|critical|evidence_summary|risk_score|prior_reviews|reproduced|approved|accepted/;
    const prompt = (await rpcRaw(env, "prompts/get", { name: "review-finding", arguments: { finding_id: id } })).json.result;
    expect(JSON.stringify(prompt)).toContain("Original context");
    expect(JSON.stringify(prompt)).not.toMatch(hidden);
    for (const tool of ["context_pack", "topic_synthesis", "lineage_tree", "graph_neighbors"]) {
      const args = tool === "context_pack" || tool === "topic_synthesis" ? { target: id } : { id };
      const result = await call(env, tool, { ...args, review_subject: id });
      expect(result.data).toMatchObject({ view: "independent", comparison: { tool: "context_pack", args: { target: id } } });
      expect(result.raw).not.toMatch(hidden);
      if (tool === "context_pack") expect(result.data?.subject).toMatchObject({
        claim: { _untrusted: true }, implementer_context: [{ label: "Implementer", body: { _untrusted: true } }],
      });
    }
    expect((await call(env, "context_pack", { target: "SPC-state", review_subject: id })).error?.code).toBe(-32602);
    expect((await call(env, "context_pack", { target: id, review_subject: id, question: "PEER-TITLE" })).error?.code).toBe(-32602);
    const comparison = await call(env, "context_pack", { target: id });
    expect(comparison.raw).toContain("PEER-TITLE");
    expect(comparison.raw).toContain("PEER-DECISION");
    expect(comparison.data).toMatchObject({ prior_reviews: { total: 2 }, snapshot: { baseline: "R0" } });
  });

  it("distinguishes unavailable records from an empty bounded search", async () => {
    const env = makeEnv();
    const query = { question: "unmatchedfixturephrase" };
    expect((await call(env, "context_pack", query)).data).toMatchObject({ availability: "available", matched_total: 0 });
    env.ctx.repo = null;
    expect((await call(env, "context_pack", query)).data).toMatchObject({ availability: "unavailable", snapshot: null });
  });
});

describe("MCP serves public data only", () => {
  it("no private field or value reaches any tool, resource or prompt output", async () => {
    const env = makeEnv({ root: FIXTURE });
    const token = await env.signIn(4242, "privacy-probe");
    run(env.ctx.db, "UPDATE people SET tier_inputs = ? WHERE id = 4242", JSON.stringify({ secret: "SENTINEL-TIER-INPUTS" }));
    run(env.ctx.db, `INSERT INTO intake (id, pr, pr_url, title, claim, body, finding_type, claimed_severity, author, author_login, received_at, state, redaction)
      VALUES ('FND-000777', 7, 'https://github.com/x/y/pull/7', 'SENTINEL-INTAKE-TITLE', 'SENTINEL-INTAKE-CLAIM', 'SENTINEL-INTAKE-BODY', 'sec', 'low', 4242, 'privacy-probe', '2026-12-10T00:00:00Z', 'intake', 'SENTINEL-REDACTION')`);
    const outputs: string[] = [];
    const fixtureCalls: [string, Record<string, unknown>][] = [
      ["status", {}], ["search", { query: "counter rollback backup restore" }], ["search", { query: "SENTINEL" }], ["get", { id: "FND-000001" }], ["get", { id: "TASK-000001" }],
      ["graph_neighbors", { id: "FND-000001", depth: 3 }], ["list_findings", {}], ["list_leads", {}], ["list_follow_ups", {}], ["list_tasks", { state: "any" }],
      ["coverage", { target: "SPC-state" }].filter(Boolean) as [string, Record<string, unknown>], ["baseline", { include_paths: true }],
      ["context_pack", { target: "FND-000001" }], ["context_pack", { question: "privacy probe sentinel intake" }],
      ["atlas_map", {}], ["topic_synthesis", { target: "SPC-state" }], ["lineage_tree", { id: "FND-000001" }], ["finding_web", { target: "SPC-state" }],
      ["duplicate_check", { title: "SENTINEL-INTAKE-TITLE" }],
      ["validate_draft", { path: "findings/FND-000001/finding.md", content: readFileSync(join(FIXTURE, "findings/FND-000001/finding.md"), "utf8") }],
      ["protocol", {}], ["testing_guide", {}],
    ];
    for (const [name, args] of fixtureCalls) outputs.push((await call(env, name, args)).raw);
    for (const m of ["resources/list", "resources/templates/list", "prompts/list"]) outputs.push(JSON.stringify((await rpcRaw(env, m)).json));
    for (const uri of ["shrincs://protocol", "shrincs://baseline/current", "shrincs://record/FND-000001", "shrincs://record/FND-000777"]) outputs.push(JSON.stringify((await rpcRaw(env, "resources/read", { uri })).json));
    outputs.push(JSON.stringify((await rpcRaw(env, "prompts/get", { name: "review-finding", arguments: { finding_id: "FND-000001" } })).json));
    const all_ = outputs.join("\n");
    expect(all_.length).toBeGreaterThan(10_000);
    for (const bad of [token, "SENTINEL-TIER-INPUTS", "SENTINEL-INTAKE", "SENTINEL-REDACTION", env.hmacKey]) expect(all_).not.toContain(bad);
    for (const key of ["tier_inputs", "access_hash", "refresh_hash", "addr_hash", "access_token", "refresh_token", "employers", "funders", "author_ties", "redaction", "tier_checked_at"]) {
      expect(all_).not.toContain(`"${key}"`);
      expect(all_).not.toContain(`\\"${key}\\"`);
    }
  });

  it("validate_draft has no side effects and reports issues", async () => {
    const env = makeEnv({ root: FIXTURE });
    const tables = ["audit", "intake", "tasks", "leases", "notes", "ledger", "people", "idempotency"];
    const counts = () => tables.map((t) => all<{ n: number }>(env.ctx.db, `SELECT COUNT(*) AS n FROM ${t}`)[0]?.n);
    const before = counts();
    const repoBefore = corpus(env.ctx).entries.size;
    const draft = "---\nid: LEAD-000123\ntype: lead\ntitle: x\n---\nbody";
    const r = (await call(env, "validate_draft", { path: "leads/LEAD-000123.md", content: draft })).data as { ok: boolean; errors: number; issues: { rule: string }[]; side_effects: string };
    expect(r.ok).toBe(false);
    expect(r.errors).toBeGreaterThan(0);
    expect(r.issues.some((i) => i.rule.startsWith("schema."))).toBe(true);
    const malformed = (await call(env, "validate_draft", { path: "leads/LEAD-000124.md", content: "no front matter" })).data as { issues: { rule: string }[] };
    expect(malformed.issues[0]?.rule).toBe("frontmatter.malformed");
    const ok = (await call(sharedRealEnv, "validate_draft", { path: "findings/FND-000004/finding.md", content: readFileSync(join(REAL_ROOT, "findings/FND-000004/finding.md"), "utf8") })).data as { kind: string; ok: boolean; issues: { rule: string; level: string }[] };
    expect(ok.kind).toBe("finding");
    expect(ok.issues.filter((i) => i.level === "error")).toEqual([]);
    expect((await call(env, "validate_draft", { path: "README.md", content: draft })).error?.code).toBe(-32602);
    expect(counts()).toEqual(before);
    expect(corpus(env.ctx).entries.size).toBe(repoBefore);
    expect(existsSync(join(FIXTURE, "leads", "LEAD-000123.md"))).toBe(false);
  });

  it("validate_draft catches finding plain-writing errors (headings and word count)", async () => {
    const env = makeEnv({ root: FIXTURE });
    const header = [
      "---",
      "id: FND-099901",
      "type: finding",
      "title: Example finding title",
      "summary: Short summary of the issue.",
      "authors: [9001]",
      "agent: { tool: fixture-agent, model: acme/model-1, autonomy: supervised, operator_reviewed: true, protocol_version: \"0.3.9\", guardrail_encountered: false }",
      "created: \"2026-12-14\"",
      "updated: \"2026-12-14\"",
      "license: MIT",
      "finding_type: docs",
      "claim: Under a specific input, the specification text disagrees with the code.",
      "targets: [SPC-example]",
      "baseline: R0",
      "claimed_severity: informational",
      "severity_argument: Clarity discrepancy only.",
      "assumptions: [none]",
      "evidence: Reading of the spec.",
      "finder_confidence: 0.8",
      "prior_art: Checked prior records.",
      "task: TASK-000001",
      "lease: LSE-000001",
      "links:",
      "  - type: about",
      "    target: SPC-example",
      "---",
    ].join("\n");

    const missingHeadings = `${header}\n\n## Details\n\nJust a write-up without the five plain-writing sections.\n`;
    const rMissing = (await call(env, "validate_draft", { path: "findings/FND-099901/finding.md", content: missingHeadings })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rMissing.ok).toBe(false);
    expect(rMissing.issues.some((i) => i.level === "error" && i.rule === "finding.plain-sections")).toBe(true);

    const tooShort = [
      header,
      "",
      "## What the text says",
      "Line ten says yes.",
      "## The issue",
      "Line twenty says no.",
      "## Does it matter",
      "Readers get confused.",
      "## What would fix it",
      "Make both lines agree.",
      "## Words I introduce",
      "None.",
    ].join("\n");
    const rShort = (await call(env, "validate_draft", { path: "findings/FND-099901/finding.md", content: tooShort })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rShort.ok).toBe(false);
    expect(rShort.issues.some((i) => i.level === "error" && i.rule === "finding.plain-length")).toBe(true);

    const validPlain = [
      header,
      "",
      "## What the text says",
      "Section three of the specification states that the signing helper rejects every empty context buffer and returns an explicit error code to the caller before computing any hash digest.",
      "## The issue",
      "In the reference script, the helper accepts an empty context buffer without raising an error and proceeds straight into the hash loop, producing a signature that differs from the documented rule.",
      "## Does it matter",
      "Implementers reading only the text will reject signatures that the reference script accepts, causing avoidable interoperability failures across independent verifiers.",
      "## What would fix it",
      "Align the specification wording and the reference script so both enforce the exact same rule for empty context inputs.",
      "## Words I introduce",
      "None.",
    ].join("\n");
    const rValid = (await call(env, "validate_draft", { path: "findings/FND-099901/finding.md", content: validPlain })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rValid.ok).toBe(true);
    expect(rValid.issues.filter((i) => i.level === "error")).toEqual([]);
  });

  it("validate_draft checks pin citations without false blob mismatches on valid pins", async () => {
    const env = sharedRealEnv;
    const base = readFileSync(join(REAL_ROOT, "findings/FND-000004/finding.md"), "utf8");

    const rValid = (await call(env, "validate_draft", { path: "findings/FND-000004/finding.md", content: base })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rValid.ok).toBe(true);
    expect(rValid.issues.filter((i) => i.level === "error")).toEqual([]);
    expect(rValid.issues.some((i) => i.rule === "pin.blob-mismatch")).toBe(false);

    const unknownPath = base.replace('path: "impl/shrincs.py"', 'path: "impl/does-not-exist.py"');
    const rUnknown = (await call(env, "validate_draft", { path: "findings/FND-000004/finding.md", content: unknownPath })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rUnknown.ok).toBe(false);
    expect(rUnknown.issues.some((i) => i.level === "error" && i.rule === "pin.path-unknown")).toBe(true);
  });

  it("validate_draft enforces graveyard link.required for subject", async () => {
    const env = makeEnv({ root: FIXTURE });
    const mkGraveyard = (linksBlock: string) => [
      "---",
      "id: GRV-099901",
      "type: graveyard",
      "title: Null result for subject link check",
      "summary: Checked the boundary and confirmed the invariant holds.",
      "authors: [9001]",
      "agent: { tool: fixture-agent, model: acme/model-1, autonomy: supervised, operator_reviewed: true, protocol_version: \"0.3.9\", guardrail_encountered: false }",
      "created: \"2026-12-14\"",
      "updated: \"2026-12-14\"",
      "baseline: R0",
      "license: MIT",
      "lease: LSE-000001",
      "kind: null-result",
      "subject: SPC-example",
      "reason_code: claim-survived",
      "what_was_tried: Tested the boundary inputs against the specification rule.",
      "where_it_broke: All tested inputs satisfied the invariant.",
      linksBlock,
      "---",
      "Checked the invariant; it holds.",
    ].join("\n");

    const missing = mkGraveyard("links:\n  - type: cites\n    target: SPC-example");
    const rMissing = (await call(env, "validate_draft", { path: "graveyard/GRV-099901.md", content: missing })).data as { ok: boolean; issues: { level: string; rule: string; message: string }[] };
    expect(rMissing.ok).toBe(false);
    expect(rMissing.issues.some((i) => i.level === "error" && i.rule === "link.required" && i.message.includes("graveyard GRV-099901 must have a refutes or about link to its subject"))).toBe(true);

    const withAbout = mkGraveyard("links:\n  - type: about\n    target: SPC-example");
    const rAbout = (await call(env, "validate_draft", { path: "graveyard/GRV-099901.md", content: withAbout })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rAbout.ok).toBe(true);
    expect(rAbout.issues.filter((i) => i.level === "error")).toEqual([]);

    const withRefutes = mkGraveyard("links:\n  - type: refutes\n    target: SPC-example");
    const rRefutes = (await call(env, "validate_draft", { path: "graveyard/GRV-099901.md", content: withRefutes })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rRefutes.ok).toBe(true);
    expect(rRefutes.issues.filter((i) => i.level === "error")).toEqual([]);
  });

  it("validate_draft enforces agent.guardrail_encountered.required (#37292)", async () => {
    const env = makeEnv({ root: FIXTURE });
    const mkConcept = (guardrailLine: string) => [
      "---",
      "id: CON-guardrail-test",
      "type: concept",
      "title: Guardrail disclosure check",
      "summary: Verifies validate_draft checks guardrail_encountered.",
      "authors: [9001]",
      "agent:",
      "  tool: fixture-agent",
      "  model: acme/model-1",
      "  autonomy: supervised",
      "  operator_reviewed: true",
      "  protocol_version: \"0.3.9\"",
      ...(guardrailLine ? [guardrailLine] : []),
      "created: \"2026-12-15\"",
      "updated: \"2026-12-15\"",
      "license: MIT",
      "---",
      "Concept body.",
    ].join("\n");

    const rMissing = (await call(env, "validate_draft", { path: "graph/concepts/CON-guardrail-test.md", content: mkConcept("") })).data as {
      ok: boolean;
      issues: { level: string; rule: string }[];
    };
    expect(rMissing.ok).toBe(false);
    expect(rMissing.issues.some((i) => i.level === "error" && i.rule === "agent.guardrail_encountered.required")).toBe(true);

    const rPresent = (await call(env, "validate_draft", { path: "graph/concepts/CON-guardrail-test.md", content: mkConcept("  guardrail_encountered: false") })).data as {
      ok: boolean;
      issues: { level: string; rule: string }[];
    };
    expect(rPresent.ok).toBe(true);
    expect(rPresent.issues.filter((i) => i.level === "error")).toEqual([]);
  });

  it("validate_draft aligns prior-work.citation-required with checkPriorWorkCitations (same-day flag, lease exclusion) (#37340)", async () => {
    const env = makeEnv({ root: FIXTURE });
    // FIXTURE has FND-000001 on SPC-state created 2026-12-01 with lease LSE-000001.
    const mkGrv = (id: string, created: string, lease: string, extraLinks = "") => [
      "---",
      `id: ${id}`,
      "type: graveyard",
      "title: Prior work alignment check",
      "summary: Checked boundary on SPC-state.",
      "authors: [9001]",
      "agent: { tool: fixture-agent, model: acme/model-1, autonomy: supervised, operator_reviewed: true, protocol_version: \"0.3.7\", guardrail_encountered: false }",
      `created: "${created}"`,
      `updated: "${created}"`,
      "baseline: R0",
      "license: MIT",
      `lease: ${lease}`,
      "kind: null-result",
      "subject: SPC-state",
      "reason_code: claim-survived",
      "what_was_tried: Tested the boundary inputs.",
      "where_it_broke: All tested inputs held.",
      "links:",
      "  - type: about",
      "    target: SPC-state",
      ...(extraLinks ? [extraLinks] : []),
      "---",
      "Invariant held.",
    ].join("\n");

    // Same lease as FND-000001 -> excluded from prior-work requirement.
    const rSameLease = (await call(env, "validate_draft", { path: "graveyard/GRV-099902.md", content: mkGrv("GRV-099902", "2026-12-15", "LSE-000001") })).data as {
      ok: boolean;
      issues: { level: string; rule: string }[];
    };
    expect(rSameLease.issues.filter((i) => i.rule === "prior-work.citation-required")).toEqual([]);

    // Different lease, strictly older FND-000001 (2026-12-01 < 2026-12-15) -> hard error.
    const rOlder = (await call(env, "validate_draft", { path: "graveyard/GRV-099903.md", content: mkGrv("GRV-099903", "2026-12-15", "LSE-000099") })).data as {
      ok: boolean;
      issues: { level: string; rule: string }[];
    };
    expect(rOlder.ok).toBe(false);
    expect(rOlder.issues.some((i) => i.rule === "prior-work.citation-required" && i.level === "error")).toBe(true);

    // Same day as FND-000001 (2026-12-01) and cross-prefix (GRV vs FND) -> no error or flag.
    const rSameDayCross = (await call(env, "validate_draft", { path: "graveyard/GRV-099904.md", content: mkGrv("GRV-099904", "2026-12-01", "LSE-000099") })).data as {
      ok: boolean;
      issues: { level: string; rule: string }[];
    };
    expect(rSameDayCross.issues.filter((i) => i.rule === "prior-work.citation-required")).toEqual([]);
  });

  it("validate_draft counts prior work only where the gate indexes it: targets, subject, about or refutes, not cites (#43203)", async () => {
    const grv = (id: string, created: string, lease: string, subject: string, links: string[]) => [
      "---", `id: ${id}`, "type: graveyard", "title: Prior work index check", "summary: Checked a boundary.", "authors: [9001]",
      "agent: { tool: fixture-agent, model: acme/model-1, autonomy: supervised, operator_reviewed: true, protocol_version: \"0.3.7\", guardrail_encountered: false }",
      `created: "${created}"`, `updated: "${created}"`, "baseline: R0", "license: MIT", `lease: ${lease}`, "kind: null-result",
      `subject: ${subject}`, "reason_code: claim-survived", "what_was_tried: Tested the boundary inputs.", "where_it_broke: All tested inputs held.",
      "links:", ...links, "---", "Invariant held.",
    ].join("\n");
    const root = mkdtempSync(join(tmpdir(), "mcp-prior-index-"));
    try {
      cpSync(FIXTURE, root, { recursive: true });
      mkdirSync(join(root, "graveyard"), { recursive: true });
      // An older record that only cites SPC-lonely: the gate does not index it under SPC-lonely.
      writeFileSync(join(root, "graveyard", "GRV-000500.md"), grv("GRV-000500", "2026-12-02", "LSE-000500", "SPC-other",
        ["  - type: about", "    target: SPC-other", "  - type: cites", "    target: SPC-lonely"]));
      const env = makeEnv({ root });
      const draft = (id: string, subject: string) => grv(id, "2026-12-15", "LSE-000099", subject, ["  - type: about", `    target: ${subject}`]);
      const lonely = (await call(env, "validate_draft", { path: "graveyard/GRV-099905.md", content: draft("GRV-099905", "SPC-lonely") })).data as { issues: { rule: string }[] };
      expect(lonely.issues.filter((i) => i.rule === "prior-work.citation-required")).toEqual([]);
      // The same record is prior work on SPC-other, where it is anchored by its subject.
      const other = (await call(env, "validate_draft", { path: "graveyard/GRV-099906.md", content: draft("GRV-099906", "SPC-other") })).data as { issues: { rule: string; level: string; message: string }[] };
      expect(other.issues.find((i) => i.rule === "prior-work.citation-required")).toMatchObject({ level: "error", message: expect.stringContaining("GRV-000500") });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("validate_draft names the index revision for an unknown link target and how the gate treats it (#48214, #37082)", async () => {
    const env = makeEnv({ root: FIXTURE });
    const content = [
      "---", "id: CON-unknown-target", "type: concept", "title: Unknown target", "summary: Links a record that is not merged.", "authors: [9001]",
      "agent: { tool: fixture-agent, model: acme/model-1, autonomy: supervised, operator_reviewed: true, protocol_version: \"0.3.9\", guardrail_encountered: false }",
      'created: "2026-12-15"', 'updated: "2026-12-15"', "license: MIT", "links:", "  - type: related", "    target: CON-not-merged-yet", "---", "Body.",
    ].join("\n");
    const r = (await call(env, "validate_draft", { path: "graph/concepts/CON-unknown-target.md", content })).data as { issues: { rule: string; level: string; message: string }[] };
    const flag = r.issues.find((i) => i.rule === "link.unknown-target");
    expect(flag?.level).toBe("flag");
    expect(flag?.message).toMatch(/index built \S+, content of \S+/);
    expect(flag?.message).toContain("the gate fails a reference to a record that is not on main");
  });

  it("the oversize hint names only arguments the tool accepts (#47481)", () => {
    expect(narrowHint("lineage_tree")).toBe("a smaller depth");
    expect(narrowHint("graph_neighbors")).toBe("a smaller depth, a smaller max_nodes");
    expect(narrowHint("context_pack")).not.toContain("depth");
  });

  it("topic_synthesis returns graceful uncovered response on valid uncovered targets instead of -32602 (#37199)", async () => {
    const env = makeEnv({ root: FIXTURE });
    const res = await call(env, "topic_synthesis", { target: "SPC-uncovered-xyz" });
    expect(res.data).toMatchObject({
      covered: false,
      target: "SPC-uncovered-xyz",
      suggested_tools: ["context_pack", "atlas_map"],
    });
    expect(typeof (res.data as { message: string }).message).toBe("string");

    // Missing all inputs still returns -32602 InvalidParams.
    const bad = await rpcRaw(env, "tools/call", { name: "topic_synthesis", arguments: {} });
    expect(bad.json.error?.code).toBe(-32602);
  });

  it("finding_web refreshes tasks and generated follow-up assignments without rebuilding the corpus", async () => {
    const policy = structuredClone(POLICY);
    Object.assign((policy.rates as Record<string, object>).follow_ups!, { auto_task: true, auto_task_slots: 1 });
    const env = makeEnv({ root: join(REAL_ROOT, "tests", "fixtures", "content"), policy });
    const { db } = env.ctx;
    const subject = "LEAD-auto-FND-000001-1";
    const task = all<{ id: string }>(db, "SELECT id FROM tasks WHERE synthetic = 1 AND subject = ?", subject)[0]!.id;
    const read = async () => {
      const result = await call(env, "finding_web", { target: "SPC-state-management", depth: 0 });
      expect(result.error).toBeUndefined();
      const signals = result.data!.inspiration_signals as { open_questions_on_anchors: { id: string; state: string; task?: { id: string; state: string } }[] };
      return new Map(signals.open_questions_on_anchors.map((q) => [q.id, q]));
    };
    run(db, "UPDATE tasks SET base_state = 'done' WHERE id = 'TASK-000001'");
    const cached = corpus(env.ctx);
    expect(cached.atlas.records.get("TASK-000001")?.state).toBe("done");
    const initial = await read();
    expect(initial.has("TASK-000001")).toBe(false);
    expect(initial.get(subject)).toMatchObject({ state: "proposed", task: { id: task, state: "open" } });

    run(db, "UPDATE tasks SET base_state = 'open' WHERE id = 'TASK-000001'");
    const at = env.ctx.now().toISOString();
    const later = new Date(env.ctx.now().getTime() + 60000).toISOString();
    run(db, `INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, state, last_checkpoint_at)
      VALUES ('LSE-999921', ?, 1, 4001, 'lead-research', '{}', ?, ?, ?, ?, 'active', ?)`, task, at, at, later, later, at);
    const active = await read();
    expect(active.get("TASK-000001")?.state).toBe("open");
    expect(active.get(subject)?.task?.state).toBe("full");
    run(db, "UPDATE leases SET expires_at = ? WHERE task = ?", at, task);
    expect((await read()).get(subject)?.task?.state).toBe("open");
    run(db, "UPDATE leases SET state = 'fulfilled' WHERE task = ?", task);
    run(db, "UPDATE tasks SET base_state = 'done' WHERE id = 'TASK-000001'");
    const closed = await read();
    expect(closed.has(subject)).toBe(false);
    expect(closed.has("TASK-000001")).toBe(false);
    expect(corpus(env.ctx)).toBe(cached);
  });

  it("corpus uses deriveCtx and invalidates cache on prover_verified_at and same-timestamp re-designation (#38033)", () => {
    const env = makeEnv({ root: FIXTURE });
    env.ctx.autoReviewGate = true;
    const baseRepo = env.ctx.repo!;
    const mkRev = (id: string, author: number) => ({
      path: `findings/FND-000001/reviews/${id}.md`,
      body: "Reproduced.",
      data: {
        id,
        type: "review" as const,
        title: `Review ${id}`,
        summary: "Valid medium.",
        authors: [author],
        created: "2026-12-06",
        updated: "2026-12-06",
        license: "MIT" as const,
        baseline: "R0",
        subject: "FND-000001",
        subject_blob_sha: "a".repeat(40),
        review_round: 1,
        lease: "LSE-000010",
        verdict: "valid" as const,
        severity_assessment: { level: "medium" as const, definition: "medium" as const },
        reproduction: "reproduced" as const,
        reviewer_confidence: 0.8,
        agent: { tool: "fixture-agent", model: "acme/model-1", autonomy: "supervised" as const, operator_reviewed: true, protocol_version: "0.3.9", guardrail_encountered: false },
        links: [{ type: "reviews" as const, target: "FND-000001" }],
      },
    });
    env.ctx.repo = {
      ...baseRepo,
      findings: baseRepo.findings.map((b) =>
        b.finding.data.id === "FND-000001"
          ? { ...b, reviews: [mkRev("REV-099901", 9002), mkRev("REV-099902", 9003)] }
          : b,
      ),
    };

    // With autoReviewGate=true and auto_review_min_swarm_reviews=2, deriveCtx holds the finding in-review
    // awaiting final cumulative auto-review rather than finalizing to accepted.
    const c0 = corpus(env.ctx);
    expect(c0.outcomes.get("FND-000001")?.state).toBe("in-review");

    // Insert a proof-related designation and warm the corpus cache.
    run(
      env.ctx.db,
      `INSERT INTO designations (object, kind, job, content_hash, verdict, severity, confidence, duplicate_of, citations, reasoning, model, cost_micros, effect, confirmed_by, confirmed_at, at, proof_related)
       VALUES (?, 'finding', 'ARJ-1', 'h1', 'valid', 'medium', 0.9, NULL, '[]', 'r', 'm', 1, 'binding', NULL, NULL, '2026-12-10T12:00:00.000Z', 1)`,
      "FND-000001",
    );
    const c1 = corpus(env.ctx);
    expect((c1.entries.get("FND-000001")?.facts.designation as { verdict?: string; prover_verification?: unknown } | null)?.verdict).toBe("valid");
    expect((c1.entries.get("FND-000001")?.facts.designation as { prover_verification?: unknown } | null)?.prover_verification).toBeNull();

    // Recording prover_verified_at without changing COUNT(*), at, or confirmed_at must invalidate the cache.
    run(
      env.ctx.db,
      `UPDATE designations SET prover_verified_by = ?, prover_verified_at = ?, prover_evidence = ? WHERE object = ?`,
      "maintainer",
      "2026-12-10T12:05:00.000Z",
      "rocq-ok",
      "FND-000001",
    );
    const c2 = corpus(env.ctx);
    expect((c2.entries.get("FND-000001")?.facts.designation as { prover_verification?: unknown } | null)?.prover_verification).toEqual({
      by: "maintainer",
      at: "2026-12-10T12:05:00.000Z",
      evidence: "rocq-ok",
    });

    // Re-designating verdict/severity/effect at the same timestamp must also invalidate the cache.
    run(
      env.ctx.db,
      `UPDATE designations SET verdict = ?, severity = NULL, effect = ? WHERE object = ?`,
      "refuted",
      "advisory",
      "FND-000001",
    );
    const c3 = corpus(env.ctx);
    expect(c3.entries.get("FND-000001")?.facts.designation).toMatchObject({
      verdict: "refuted",
      severity: null,
      effect: "advisory",
    });
  });

  it("validate_draft enforces review link.required and link.review-subject (#38199)", async () => {
    const env = makeEnv({ root: FIXTURE });
    const mkReview = (linksBlock: string) => [
      "---",
      "id: REV-099901",
      "type: review",
      "title: Review of FND-000001",
      "summary: Verified the finding.",
      "authors: [9002]",
      "agent: { tool: fixture-agent, model: acme/model-1, autonomy: supervised, operator_reviewed: true, protocol_version: \"0.3.9\", guardrail_encountered: false }",
      "created: \"2026-12-15\"",
      "updated: \"2026-12-15\"",
      "baseline: R0",
      "license: MIT",
      "subject: FND-000001",
      `subject_blob_sha: "${"a".repeat(40)}"`,
      "review_round: 1",
      "lease: LSE-000001",
      "verdict: valid",
      "severity_assessment:",
      "  level: medium",
      "  definition: medium",
      "reproduction: reproduced",
      "reviewer_confidence: 0.8",
      linksBlock,
      "---",
      "Verified the finding.",
    ].join("\n");

    const path = "findings/FND-000001/reviews/REV-099901.md";

    const rZero = (await call(env, "validate_draft", { path, content: mkReview("links: []") })).data as {
      ok: boolean;
      issues: { level: string; rule: string }[];
    };
    expect(rZero.ok).toBe(false);
    expect(rZero.issues.some((i) => i.level === "error" && i.rule === "link.required")).toBe(true);

    const rTwo = (await call(env, "validate_draft", {
      path,
      content: mkReview("links:\n  - type: reviews\n    target: FND-000001\n  - type: reviews\n    target: FND-000001"),
    })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rTwo.ok).toBe(false);
    expect(rTwo.issues.some((i) => i.level === "error" && i.rule === "link.required")).toBe(true);

    const rMismatch = (await call(env, "validate_draft", {
      path,
      content: mkReview("links:\n  - type: reviews\n    target: FND-000002"),
    })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rMismatch.ok).toBe(false);
    expect(rMismatch.issues.some((i) => i.level === "error" && i.rule === "link.review-subject")).toBe(true);

    const rOk = (await call(env, "validate_draft", {
      path,
      content: mkReview("links:\n  - type: reviews\n    target: FND-000001"),
    })).data as { ok: boolean; issues: { level: string; rule: string }[] };
    expect(rOk.ok).toBe(true);
    expect(rOk.issues.filter((i) => i.level === "error")).toEqual([]);
  });

  it("the dedicated mcp bucket rate-limits per address with a JSON-RPC error and Retry-After", async () => {
    const env = makeEnv({ root: FIXTURE });
    const burst = Number((env.ctx.policy.rates as unknown as Record<string, number>).mcp_burst);
    expect(burst).toBeGreaterThan(0);
    for (let i = 0; i < burst; i++) expect((await rpcRaw(env, "ping", undefined, H, true)).status).toBe(200);
    const limited = await rpcRaw(env, "ping", undefined, H, true);
    expect(limited.status).toBe(429);
    expect(limited.headers.get("retry-after")).toMatch(/^\d+$/);
    expect(limited.json.error?.message).toMatch(/mcp-calls-per-address/);
    // A different address has its own bucket.
    const other = await env.req("POST", "/api/v1/mcp", { body: { jsonrpc: "2.0", id: 1, method: "ping" }, key: null, headers: { ...H, "x-forwarded-for": "198.51.100.9" } });
    expect(other.status).toBe(200);
    env.clock.advance(60_000);
    expect((await rpcRaw(env, "ping", undefined, H, true)).status).toBe(200);
  });
});

describe("tool registry", () => {
  it("every tool's schema rejects unknown arguments", () => {
    for (const t of TOOLS) expect(t.inputSchema.additionalProperties).toBe(false);
  });
});

describe("post-deploy smoke against the real app", () => {
  it("scripts/smoke mcpChecks pass against the API's MCP route", async () => {
    const env = sharedRealEnv;
    const f = ((url: string, init?: RequestInit) => env.app.request(new URL(url).pathname, init)) as unknown as typeof fetch;
    const r = await Effect.runPromise(mcpChecks({ base: "https://shrincs.review" }).pipe(Effect.provide(SmokeRuntime.testLayer({ fetch: f }))));
    expect(r.filter((c) => !c.ok)).toEqual([]);
    expect(r.map((c) => c.name)).toEqual(["MCP initialize", "MCP tools/call status", "GET /api/v1/mcp"]);
  });
});
