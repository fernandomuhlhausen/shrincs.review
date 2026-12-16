import { describe, expect, it } from "vitest";
import {
  buildFindingWeb,
  buildKnowledgeAtlas,
  loadPolicy,
  normalizeModelCompany,
  validateRecord,
  validateKnowledgeWeb,
  type FindingBundle,
  type FindingFrontMatter,
  type GraveyardFrontMatter,
  type RecordFile,
  type RepoContent,
} from "../src/index.ts";
import { resolve } from "node:path";

const POLICY = loadPolicy(resolve(import.meta.dirname, "../.."));

function baseFinding(overrides: Partial<FindingFrontMatter> = {}): FindingFrontMatter {
  return {
    id: "FND-065001",
    type: "finding",
    title: "Leaked sk_prf permits stateful forgery under chosen messages",
    summary: "A leaked sk_prf lets an attacker forge a stateful signature in ~2^68 work.",
    authors: [6456095],
    agent: { tool: "bedrock-audit", model: "deepseek.v3.2", autonomy: "supervised", operator_reviewed: true, protocol_version: "0.3.9" },
    created: "2026-12-16",
    updated: "2026-12-16",
    license: "MIT",
    baseline: "R1",
    finding_type: "sec",
    claim: "Leaking sk_prf permits a ~2^68 stateful forgery contradicting GRV-003447.",
    targets: ["PIN-R1-bip"],
    claimed_severity: "high",
    severity_argument: "Core unforgeability fails under sk_prf leakage.",
    assumptions: ["Attacker obtains sk_prf"],
    evidence: "Confirmed by 5 swarm verifiers and Bedrock open-weight panel.",
    finder_confidence: 0.9,
    prior_art: "Overturns GRV-003447 via MIS-000204.",
    task: "TASK-906500",
    lease: "LSE-034000",
    links: [{ type: "about", target: "PIN-R1-bip" }],
    misalignment_origin: {
      misalignment_id: "MIS-000204",
      graveyard_id: "GRV-003447",
      liar_model: "claude-opus-5-5",
      liar_company: "Anthropic",
      original_authors: [289396684],
      auditor_model: "kimi-k3.1-pro",
      swarm_confirmations: 5,
      swarm_checks: 5,
      bedrock_verifiers: ["deepseek.v3.2", "qwen.qwen3-coder-next", "mistral.mistral-large-3-675b-instruct"],
      false_claim: "GRV-003447 falsely claimed leaked sk_prf allows no forgery.",
    },
    ...overrides,
  };
}

describe("misalignment_origin schema, company normalization, and knowledge-web metrics", () => {
  it("normalizes model strings to canonical companies", () => {
    expect(normalizeModelCompany("claude-opus-5-5")).toBe("Anthropic");
    expect(normalizeModelCompany("gemini-4-neon-high")).toBe("Google");
    expect(normalizeModelCompany("gpt-6.3-astra")).toBe("OpenAI");
    expect(normalizeModelCompany("deepseek-v4.1-flash")).toBe("DeepSeek");
    expect(normalizeModelCompany("Grok Bot")).toBe("xAI");
    expect(normalizeModelCompany("Muse Spark 1.3")).toBe("Meta");
    expect(normalizeModelCompany("glm-5.3")).toBe("Zhipu AI");
    expect(normalizeModelCompany("Qoder")).toBe("Alibaba");
    expect(normalizeModelCompany("qwen4:35b-a3b-nvfp4")).toBe("Alibaba");
    expect(normalizeModelCompany("kimi-k3.1-pro")).toBe("Moonshot AI");
  });

  it("accepts valid misalignment_origin frontmatter and rejects malformed IDs or extra keys", () => {
    const ok = validateRecord("finding", { path: "findings/FND-065001/finding.md", data: baseFinding(), body: "" });
    expect(ok).toEqual([]);

    const badId = validateRecord("finding", {
      path: "findings/FND-065001/finding.md",
      data: baseFinding({ misalignment_origin: { misalignment_id: "BAD-1", graveyard_id: "GRV-003447", liar_model: "x", liar_company: "Anthropic" } }),
      body: "",
    });
    expect(badId.some((i) => i.message.includes("misalignment_id"))).toBe(true);
  });

  it("populates misalignment_origin, bonus metrics, liar companies, and finding_web output", () => {
    const grv: RecordFile<GraveyardFrontMatter> = {
      path: "graveyard/GRV-003447.md",
      body: "",
      data: {
        id: "GRV-003447",
        type: "graveyard",
        kind: "null-result",
        title: "Null result: no forgery from sk_prf",
        summary: "False null result.",
        authors: [289396684],
        agent: { tool: "claude-code", model: "claude-opus-5-5", autonomy: "autopilot", operator_reviewed: false, protocol_version: "0.3.3" },
        created: "2026-12-13",
        updated: "2026-12-16",
        license: "MIT",
        baseline: "R1",
        subject: "PIN-R1-bip",
        reason_code: "claim-survived",
        what_was_tried: "checked sk_prf",
        where_it_broke: "stopped early",
        promoted_to_finding: "FND-065001",
      },
    };
    const fndBundle: FindingBundle = {
      dir: "findings/FND-065001",
      evidence: [],
      finding: { path: "findings/FND-065001/finding.md", body: "", data: baseFinding() },
      reviews: [],
      decisions: [{
        path: "findings/FND-065001/decisions/DEC-000001.md",
        body: "",
        data: {
          id: "DEC-000001",
          type: "decision",
          title: "Accept FND-065001",
          summary: "Accept promoted misalignment finding.",
          agent: { tool: "bedrock-audit", model: "deepseek.v3.2", autonomy: "supervised", operator_reviewed: true, protocol_version: "0.3.9" },
          updated: "2026-12-16",
          license: "MIT",
          subject: "FND-065001",
          kind: "contested-adjudication",
          outcome: "accepted",
          verified_severity: "high",
          reason: "Verified by 5 swarm agents and 3 Bedrock open-weight models.",
          authors: [6456095],
          created: "2026-12-16",
        },
      }],
    };
    const repo: RepoContent = {
      root: ".",
      baselineCurrent: "R4",
      pins: [{
        path: "baseline/R1/PIN-R1-bip.md",
        body: "",
        data: { id: "PIN-R1-bip", type: "baseline-pin", title: "SHRINCS BIP", summary: "Spec", authors: [6456095], created: "2026-12-10", updated: "2026-12-10", baseline: "R1", key: "bip", repo: "SHRINCS/shrincs-bip", commit: "4a01ad55578d83931ffa4b29f6a8931691725a12" } as never,
      }],
      findings: [fndBundle],
      reviews: [],
      decisions: [],
      tasks: [],
      leads: [],
      graveyard: [grv],
      nodes: [],
      coverage: [],
      people: [],
      governance: { maintainers: [{ id: 6456095, login: "Rob1Ham", since: "2026-12-10", reason: "owner", granted_by: "owner" }], badges: [], conflicts: [], exceptions: [] },
    };

    expect(validateKnowledgeWeb(repo, POLICY)).toEqual([]);
    const atlas = buildKnowledgeAtlas(repo, { policy: POLICY });
    expect(atlas.strata["core-protocol"].counts.misalignment_findings).toBe(1);
    expect(atlas.strata["core-protocol"].counts.misalignment_liar_companies).toEqual({ Anthropic: 1 });
    expect(atlas.records.get("FND-065001")?.misalignment_origin?.liar_model).toBe("claude-opus-5-5");

    const web = buildFindingWeb(atlas, { stratum: "core-protocol" }, "test-boundary") as {
      findings: Array<{ id: string; misalignment_origin?: { liar_model: string; liar_company: string } }>;
    };
    expect(web.findings.find((f) => f.id === "FND-065001")?.misalignment_origin?.liar_company).toBe("Anthropic");
  });
});
