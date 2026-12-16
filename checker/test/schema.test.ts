import { describe, expect, it } from "vitest";
import { activeException, validateGovernance } from "../src/governance.ts";
import { isValidId, typeOfId } from "../src/ids.ts";
import { validateRecord, type RecordKind } from "../src/schema.ts";
import { COMMIT, SHA, agent, common, conRec, decisionRec, findingData, pinRec, rec, reviewRec, spcRec } from "./fixtures.ts";

const rules = (kind: RecordKind, path: string, data: unknown) =>
  validateRecord(kind, rec(path, data)).filter((i) => i.level === "error").map((i) => i.rule);

describe("ID formats (01 §3)", () => {
  it("accepts sequential, slug and pin IDs", () => {
    expect(isValidId("FND-000001")).toBe(true);
    expect(isValidId("TASK-1234567")).toBe(true);
    expect(isValidId("CON-wots-chain")).toBe(true);
    expect(isValidId("PIN-R0-bip-impl")).toBe(true);
    expect(isValidId("EXP-01-intro")).toBe(true);
  });
  it("rejects short numbers, uppercase slugs and bad pins", () => {
    expect(isValidId("FND-123")).toBe(false);
    expect(isValidId("CON-Wots")).toBe(false);
    expect(isValidId("PIN-0-bip")).toBe(false);
    expect(isValidId("EXP-intro")).toBe(false);
    expect(typeOfId("XYZ-1")).toBeUndefined();
  });
});

describe("common front matter (§11.2)", () => {
  it("accepts a valid concept", () => {
    expect(rules("concept", "graph/concepts/CON-a.md", conRec("a").data)).toEqual([]);
  });
  it("requires id to equal the file name", () => {
    expect(rules("concept", "graph/concepts/CON-b.md", conRec("a").data)).toContain("id.file-name");
  });
  it("rejects a summary over 300 characters", () => {
    expect(rules("concept", "graph/concepts/CON-a.md", { ...conRec("a").data, summary: "x".repeat(301) })).toContain("schema.max-length");
  });
  it("requires license MIT", () => {
    expect(rules("concept", "graph/concepts/CON-a.md", { ...conRec("a").data, license: "CC0" })).toContain("schema.literal");
  });
  it("rejects a hand-written status field (REQ-311)", () => {
    expect(rules("concept", "graph/concepts/CON-a.md", { ...conRec("a").data, status: "accepted" })).toContain("schema.derived-field");
  });
  it("rejects control characters in decoded front-matter strings (REQ-576)", () => {
    expect(rules("concept", "graph/concepts/CON-a.md", { ...conRec("a").data, title: "a‮b" })).toContain("schema.control-char");
  });
  it("reports missing required fields and wrong types", () => {
    const d = { ...conRec("a").data } as Record<string, unknown>;
    delete d.agent;
    d.authors = ["alice"];
    const r = rules("concept", "graph/concepts/CON-a.md", d);
    expect(r).toContain("schema.required");
    expect(r).toContain("schema.type");
  });
  it("validates the agent declaration closed shape", () => {
    expect(rules("concept", "graph/concepts/CON-a.md", { ...conRec("a").data, agent: { ...agent(), autonomy: "yolo" } })).toContain("schema.enum");
  });
  it("accepts an optional subagents list and checks its closed entries (protocol 6.5, ADR 0024)", () => {
    const path = "graph/concepts/CON-a.md";
    const withSubs = (subagents: unknown) => rules("concept", path, { ...conRec("a").data, agent: { ...agent(), subagents } });
    expect(rules("concept", path, conRec("a").data)).toEqual([]);
    expect(withSubs([])).toEqual([]);
    expect(withSubs([{ model: "gpt-6.1-sol", role: "cross-check" }, { model: "deepseek-v4p1-flash-1017", tool: "opencode" }])).toEqual([]);
    expect(withSubs([{ role: "cross-check" }])).toContain("schema.required");
    expect(withSubs([{ model: "m", effort: "high" }])).toContain("schema.unknown-field");
    expect(withSubs([{ model: "x".repeat(101) }])).toContain("schema.max-length");
    expect(withSubs(Array.from({ length: 9 }, (_, i) => ({ model: `m${i}` })))).toContain("schema.max-items");
    expect(withSubs("gpt-6.1-sol")).toContain("schema.type");
  });
  it("flags unknown top-level fields without failing", () => {
    const issues = validateRecord("concept", rec("graph/concepts/CON-a.md", { ...conRec("a").data, colour: "red" }));
    expect(issues.map((i) => [i.rule, i.level])).toEqual([["schema.unknown-field", "flag"]]);
  });
  it("requires baseline when pins are present and pins for spec sections", () => {
    const d = { ...spcRec("a").data } as Record<string, unknown>;
    delete d.pins;
    expect(rules("spec-section", "graph/spec/SPC-a.md", d)).toContain("schema.required");
    expect(rules("concept", "graph/concepts/CON-a.md", { ...conRec("a").data, pins: [{ pin: "PIN-R0-bip", path: "x" }] })).toContain("schema.required");
  });

  it("reports an unsafe pin path under the stable rule code schema.path (issue 44239)", () => {
    for (const path of ["../x.md", "/etc/x", "a\\b", "a<<<b"]) {
      const issues = validateRecord("concept", rec("graph/concepts/CON-a.md", { ...conRec("a").data, baseline: "R0", pins: [{ pin: "PIN-R0-bip", path }] }));
      const bad = issues.filter((i) => i.level === "error" && i.message.includes("relative repository path"));
      expect(bad.map((i) => i.rule), path).toEqual(["schema.path"]);
      expect(bad[0]!.message).toMatch(/^pins\[0\]\.path: must be/);
    }
  });
});

describe("finding schema", () => {
  const path = "findings/FND-000001/finding.md";
  it("accepts a valid finding", () => {
    expect(rules("finding", path, findingData("FND-000001"))).toEqual([]);
  });
  it("requires severity_argument for low and above", () => {
    const d = { ...findingData("FND-000001") } as Record<string, unknown>;
    delete d.severity_argument;
    expect(rules("finding", path, d)).toContain("finding.severity-argument");
    expect(rules("finding", path, { ...d, claimed_severity: "informational" })).not.toContain("finding.severity-argument");
  });
  it("id must equal its directory", () => {
    expect(rules("finding", "findings/FND-000002/finding.md", findingData("FND-000001"))).toContain("id.file-name");
  });
  it("rejects derived fields such as verified_severity", () => {
    expect(rules("finding", path, { ...findingData("FND-000001"), verified_severity: "high" })).toContain("schema.derived-field");
  });
  it("checks co-finder shares sum to 1 and name authors", () => {
    const d = { ...findingData("FND-000001"), authors: [1, 2], co_finder_shares: { "1": 0.5, "3": 0.4 } };
    const r = rules("finding", path, d);
    expect(r).toContain("finding.shares-sum");
    expect(r).toContain("finding.shares-author");
  });
  it("rejects a bad finder_confidence", () => {
    expect(rules("finding", path, { ...findingData("FND-000001"), finder_confidence: 2 })).toContain("schema.range");
  });
});

describe("review schema", () => {
  it("accepts a valid finding review", () => {
    const r = reviewRec("FND-000001", 2, "valid");
    expect(rules("review", r.path, r.data)).toEqual([]);
  });
  it("requires duplicate_of with duplicate-of verdict", () => {
    const r = reviewRec("FND-000001", 2, "duplicate-of");
    const d = { ...r.data } as Record<string, unknown>;
    delete d.duplicate_of;
    expect(rules("review", r.path, d)).toContain("review.duplicate-of");
  });
  it("requires severity_assessment on finding reviews and subject matching directory", () => {
    const r = reviewRec("FND-000001", 2, "valid");
    const d = { ...r.data } as Record<string, unknown>;
    delete d.severity_assessment;
    expect(rules("review", r.path, d)).toContain("review.severity-assessment");
    expect(rules("review", r.path, { ...r.data, subject: "FND-000002" })).toContain("review.subject-dir");
  });
  it("allows exactly one author and rejects derived counted", () => {
    const r = reviewRec("FND-000001", 2, "valid");
    expect(rules("review", r.path, { ...r.data, authors: [2, 3] })).toContain("schema.max-items");
    expect(rules("review", r.path, { ...r.data, counted: true })).toContain("schema.derived-field");
  });
  it("requires a full hex subject_blob_sha", () => {
    const r = reviewRec("FND-000001", 2, "valid");
    expect(rules("review", r.path, { ...r.data, subject_blob_sha: "abc" })).toContain("schema.format");
  });
  it("accepts optional task TASK-ID without unknown-field flag (#37537)", () => {
    const r = reviewRec("FND-000001", 2, "valid");
    expect(validateRecord("review", rec(r.path, { ...r.data, task: "TASK-000042" }))).toEqual([]);
    expect(rules("review", r.path, { ...r.data, task: "FND-000001" })).toContain("schema.format");
  });
});

describe("decision, withdrawal, task, lead, graveyard", () => {
  it("decision REQ-413 fields", () => {
    const d = decisionRec("FND-000001", { outcome: "accepted", verified_severity: "medium" });
    expect(rules("decision", d.path, d.data)).toEqual([]);
    expect(rules("decision", d.path, { ...d.data, verified_severity: undefined })).toContain("decision.verified-severity");
    expect(rules("decision", d.path, { ...d.data, kind: "nope" })).toContain("schema.enum");
  });
  it("withdrawal", () => {
    const p = "findings/FND-000001/withdrawal.md";
    expect(rules("withdrawal", p, { id: "FND-000001", reason_code: "wrong-assumption", authors: [1], created: "2026-12-02" })).toEqual([]);
    expect(rules("withdrawal", p, { id: "FND-000002", reason_code: "x", authors: [1], created: "2026-12-02" })).toContain("id.file-name");
  });
  const task = {
    ...common("TASK-000001", "task"),
    baseline: "R0",
    pins: [{ pin: "PIN-R0-bip" }],
    kind: "area-review",
    scope: "Section 3",
    targets: ["SPC-a"],
    skill_track: "cryptography",
    min_tier: "T1",
    slots: 3,
    priority: 5,
    points_basis: "by-outcome",
    deliverable: "findings + coverage note",
    source: "seed-pack",
    created_by_pr: "seed",
    links: [{ type: "about", target: "SPC-a" }],
  };
  it("task", () => {
    expect(rules("task", "tasks/TASK-000001.md", task)).toEqual([]);
    expect(rules("task", "tasks/TASK-000001.md", { ...task, pins: [] })).toContain("schema.min-items");
    expect(rules("task", "tasks/TASK-000001.md", { ...task, state: "open" })).toContain("schema.derived-field");
    expect(rules("task", "tasks/TASK-000001.md", { ...task, kind: "bogus" })).toContain("schema.enum");
  });
  it("lead", () => {
    const lead = {
      ...common("LEAD-000001", "lead"),
      hypothesis: "Maybe X.",
      source_questions: ["QST-000001"],
      targets: ["SPC-a"],
      suggested_kind: "lead-research",
      proposed_by: "orchestrator run 1",
      asker_credit: [5],
      state: "proposed",
    };
    expect(rules("lead", "leads/LEAD-000001.md", lead)).toEqual([]);
    expect(rules("lead", "leads/LEAD-000001.md", { ...lead, state: "done" })).toContain("schema.enum");
  });
  it("graveyard", () => {
    const g = {
      ...common("GRV-000001", "graveyard"),
      kind: "null-result",
      subject: "LEAD-000001",
      reason_code: "claim-survived",
      what_was_tried: "x",
      where_it_broke: "y",
    };
    expect(rules("graveyard", "graveyard/GRV-000001.md", g)).toEqual([]);
    expect(rules("graveyard", "graveyard/GRV-000001.md", { ...g, reason_code: "meh" })).toContain("schema.enum");
  });
});

describe("pins (REQ-1104, 02 §7.1)", () => {
  it("accepts a valid pin", () => {
    const p = pinRec();
    expect(rules("baseline-pin", p.path, p.data)).toEqual([]);
  });
  it("requires 40 or 64 hex commits matching object_format", () => {
    const p = pinRec();
    expect(rules("baseline-pin", p.path, { ...p.data, commit: "5a6878a" })).toContain("schema.format");
    expect(rules("baseline-pin", p.path, { ...p.data, commit: "b".repeat(64) })).toContain("pin.object-format");
    expect(rules("baseline-pin", p.path, { ...p.data, commit: "b".repeat(64), object_format: "sha256" })).toEqual([]);
  });
  it("key and baseline must match the ID and directory", () => {
    const p = pinRec();
    expect(rules("baseline-pin", p.path, { ...p.data, key: "other" })).toContain("pin.key");
    expect(rules("baseline-pin", "baseline/R1/PIN-R0-bip.md", p.data)).toContain("pin.location");
  });
  it("path values must be hex blobs or sha256 digests", () => {
    const p = pinRec();
    expect(rules("baseline-pin", p.path, { ...p.data, paths: { "a.pdf": `sha256:${"c".repeat(64)}` } })).toEqual([]);
    expect(rules("baseline-pin", p.path, { ...p.data, paths: { "a.pdf": "nope" } })).toContain("schema.type");
  });
});

describe("deliverable nodes", () => {
  it("proof requires pins, model_scope and rejects build_status", () => {
    const prf = {
      ...common("PRF-000001", "proof"),
      baseline: "R0",
      pins: [{ pin: "PIN-R0-bip", path: "SHRINCS.md" }],
      system: "lean",
      statement_ref: "Foo.lean:thm",
      model_scope: "ROM",
      origin: "original",
      assumptions: [],
    };
    expect(rules("proof", "proofs/registry/PRF-000001.md", prf)).toEqual([]);
    expect(rules("proof", "proofs/registry/PRF-000001.md", { ...prf, build_status: "ok" })).toContain("schema.derived-field");
    expect(rules("proof", "proofs/registry/PRF-000001.md", { ...prf, model_scope: "vibes" })).toContain("schema.enum");
  });
  it("vectors, adapter, explainer, question, coverage, person", () => {
    const tvs = { ...common("TVS-000001", "test-vector-set"), origin: "project", format: "shrincs-vector/1", generator: "gen", count: 10 };
    expect(rules("test-vector-set", "crosstest/vectors/TVS-000001.md", tvs)).toEqual([]);
    const adp = { ...common("ADP-000001", "adapter"), implementation: "IMP-libshrincs", commit: COMMIT, build_recipe: "make", operations: ["verify"], baseline_license: "MIT" };
    expect(rules("adapter", "crosstest/adapters/ADP-000001/ADP-000001.md", adp)).toEqual([]);
    expect(rules("adapter", "crosstest/adapters/ADP-000002/ADP-000001.md", adp)).toContain("id.file-name");
    expect(rules("explainer", "explainer/modules/EXP-01-intro.md", common("EXP-01-intro", "explainer"))).toEqual([]);
    const qst = { ...common("QST-000001", "question"), discussion_url: "https://github.com/o/r/discussions/1", asker: 5 };
    expect(rules("question", "graph/questions/QST-000001.md", qst)).toEqual([]);
    const cov = { id: "COV-LSE-000001", task: "TASK-000001", lease: "LSE-000001", targets: ["SPC-a"], authors: [1], created: "2026-12-01" };
    expect(rules("coverage", "findings/coverage/COV-LSE-000001.md", cov)).toEqual([]);
    expect(rules("person", "people/u5.md", { id: "u5", login: "alice" })).toEqual([]);
    expect(SHA.length).toBe(40);
  });
});

describe("governance yaml", () => {
  it("validates roster entries", () => {
    const ok = validateGovernance({
      maintainers: [{ id: 1, login: "m", since: "2026-12-01", reason: "founder", granted_by: "owner" }],
      badges: [{ id: 2, login: "b", path: 1, reason: "r", granted_by: "m", date: "2026-12-01" }],
      exceptions: [{ id: 3, login: "t", tier: "T1", reason: "r", issue: 4, granted_by: "m", granted_at: "2026-12-01", expires: "2027-03-01" }],
      conflicts: [{ name: "Someone", relationship: "author", source: "paper", date: "2026-12-01" }],
    });
    expect(ok).toEqual([]);
    const bad = validateGovernance({
      maintainers: [],
      badges: [{ id: 2, login: "b", path: 7, reason: "r", granted_by: "m", date: "2026-12-01" }],
      exceptions: [],
      conflicts: [{ relationship: "author", source: "paper", date: "2026-12-01" }],
    } as never);
    expect(bad.map((i) => i.rule).sort()).toEqual(["governance.conflict-party", "schema.range"]);
  });
  it("a conflicts entry with a login needs the account's numeric id (a login can be renamed)", () => {
    const entry = { login: "someone", relationship: "author", source: "paper", date: "2026-12-01" };
    const rules = (conflicts: unknown[]) => validateGovernance({ maintainers: [], badges: [], exceptions: [], conflicts } as never).map((i) => i.rule);
    expect(rules([entry])).toEqual(["governance.conflict-login-without-id"]);
    expect(rules([{ ...entry, id: 7 }])).toEqual([]);
  });
});

describe("eligibility exceptions (ADR 0019)", () => {
  const base = { id: 3, login: "t", tier: "T1", reason: "r", issue: 4, granted_by: "m", granted_at: "2026-12-01", expires: "2027-03-01" };
  const check = (exceptions: unknown[]) => validateGovernance({ maintainers: [], badges: [], conflicts: [], exceptions } as never).map((i) => i.rule).sort();
  it("accepts a complete entry", () => expect(check([base])).toEqual([]));
  it("rejects a missing expiry", () => expect(check([{ ...base, expires: undefined }]).length).toBeGreaterThan(0));
  it("rejects an expiry not after the grant", () => expect(check([{ ...base, expires: "2026-12-01" }])).toContain("governance.exception-expiry"));
  it("rejects unknown tiers", () => expect(check([{ ...base, tier: "T9" }]).length).toBeGreaterThan(0));
  it("rejects duplicates", () => expect(check([base, { ...base, login: "t2" }])).toContain("governance.exception-duplicate"));
  it("rejects date-times, terms over 366 days and a second id for the same login", () => {
    expect(check([{ ...base, granted_at: "2026-12-01T12:00:00Z" }])).toContain("governance.exception-date");
    expect(check([{ ...base, expires: "2028-01-01" }])).toContain("governance.exception-term");
    expect(check([base, { ...base, id: 99, login: "T" }])).toContain("governance.exception-duplicate");
    expect(check([base, { ...base, id: 99, login: "other" }])).toEqual([]);
  });
  it("rejects a missing issue number", () => expect(check([{ ...base, issue: undefined }]).length).toBeGreaterThan(0));
  it("activeException honours granted_at and expires", () => {
    const g = { exceptions: [base as never] };
    expect(activeException(g, 3, new Date("2026-11-30T12:00:00Z"))).toBeUndefined();
    expect(activeException(g, 3, new Date("2026-12-01T00:00:00Z"))?.tier).toBe("T1");
    expect(activeException(g, 3, new Date("2027-03-01T00:00:00Z"))).toBeUndefined();
    expect(activeException(g, 4, new Date("2026-12-05T00:00:00Z"))).toBeUndefined();
  });
});

describe("lead decisions on pins and governance (integration)", () => {
  it("accepts uppercase pin keys from docs/02 but keeps slug IDs lowercase", () => {
    expect(isValidId("PIN-R0-famB-spec")).toBe(true);
    expect(isValidId("PIN-R0-famC-quip")).toBe(true);
    expect(isValidId("CON-famB")).toBe(false);
    const p = pinRec("famB-spec");
    expect(rules("baseline-pin", p.path, p.data)).toEqual([]);
    expect(rules("baseline-pin", p.path, { ...p.data, key: "fam_b" })).toContain("schema.format");
  });
  it("accepts unverified path values and directory entries only with unverified", () => {
    const p = pinRec();
    expect(rules("baseline-pin", p.path, { ...p.data, paths: { "SHRINCS.md": "unverified", "tests/": "unverified" } })).toEqual([]);
    expect(rules("baseline-pin", p.path, { ...p.data, paths: { "tests/": "a".repeat(40) } })).toContain("pin.directory-path");
    // license_paths may name only the pin's own paths.
    expect(rules("baseline-pin", p.path, { ...p.data, license_paths: ["SHRINCS.md"] })).not.toContain("pin.license-paths");
    expect(rules("baseline-pin", p.path, { ...p.data, license_paths: ["other.md"] })).toContain("pin.license-paths");
  });
  it("allows unverified: true on maintainers and badges", () => {
    expect(
      validateGovernance({
        maintainers: [{ id: 1, login: "m", since: "2026-12-01", reason: "founder", granted_by: "owner", unverified: true }],
        badges: [{ id: 2, login: "b", path: 1, reason: "r", granted_by: "m", date: "2026-12-01", unverified: true }],
        exceptions: [],
        conflicts: [],
      }),
    ).toEqual([]);
  });
});
