import { describe, expect, it } from "vitest";
import { parseAutoReviewOutput } from "../src/auto-review.ts";
import { deriveAll, deriveFinding, type DeriveContext } from "../src/derive.ts";
import { FrontMatterError, parseFrontMatter } from "../src/frontmatter.ts";
import { indexRepo } from "../src/graph.ts";
import { signInternal, verifyInternal } from "../src/internal-hmac.ts";
import { computeInputsMerkleRoot, validateKnowledgeWeb } from "../src/knowledge-web.ts";
import { checkLinks } from "../src/links.ts";
import { lintNotifications } from "../src/lint-notify.ts";
import type { CommonFrontMatter, FindingBundle, WebDigestFrontMatter } from "../src/model.ts";
import { checkPaths, checkTreeEntries } from "../src/pr.ts";
import { statedLicense } from "../src/lint-quotes.ts";
import { renderMarkdown } from "../src/render.ts";
import { validateRecord } from "../src/schema.ts";
import { COMMIT, common, conRec, emptyRepo, findingData, pinRec, policy, rec, reviewRec } from "./fixtures.ts";

describe("security hardening (checker)", () => {
  it("SEC-CHK-H01 & L01: rejects modifying immutable record directories outside amendments and rejects executable files", () => {
    const modFnd = checkPaths("area-review", [{ path: "findings/FND-000010/finding.md", status: "modified" }], policy, { finding: "FND-000010" });
    expect(modFnd.map((i) => i.rule)).toContain("paths.immutable");
    const modRev = checkPaths("object-review", [{ path: "reviews/REV-000010.md", status: "modified" }], policy, { review: "REV-000010" });
    expect(modRev.map((i) => i.rule)).toContain("paths.immutable");
    const amendOk = checkPaths("amendment", [{ path: "findings/FND-000010/finding.md", status: "modified" }], policy, { finding: "FND-000010" });
    expect(amendOk).toEqual([]);

    expect(checkTreeEntries([{ path: "findings/FND-000010/evidence/poc.sh", status: "added", executable: true }]).map((i) => i.rule)).toEqual(["paths.executable"]);
    expect(checkTreeEntries([{ path: "scripts/tool.sh", status: "added", executable: true }], { allowExecutable: true })).toEqual([]);
  });

  it("SEC-CHK-H02: rejects YAML anchors/aliases inside flow sequences and duplicate top-level keys after sequence items", () => {
    const flowAlias = "---\na: [&x 1, *x]\n---\nbody\n";
    expect(() => parseFrontMatter(flowAlias, "test.md")).toThrow(FrontMatterError);

    const flowDup = "---\na: [{x: 1, x: 2}]\n---\nbody\n";
    expect(() => parseFrontMatter(flowDup, "test.md")).toThrow(FrontMatterError);

    const multilineFlowAlias = "---\na: [\n  &x 1,\n  *x\n]\n---\nbody\n";
    expect(() => parseFrontMatter(multilineFlowAlias, "test.md")).toThrow(FrontMatterError);

    const dupAfterSeq = "---\nid: FND-000001\nlinks:\n- type: about\n  target: SPC-root\nid: FND-999999\n---\nbody\n";
    expect(() => parseFrontMatter(dupAfterSeq, "test.md")).toThrow(FrontMatterError);

    const xmlNonChar = "---\nid: FND-000001\ntitle: bad\uFFFFchar\n---\nbody\n";
    expect(() => parseFrontMatter(xmlNonChar, "test.md")).toThrow(FrontMatterError);
  });

  it("SEC-CHK-H03: flags web.merkle-mismatch unconditionally even when a declared input record is missing or dirty", () => {
    const grv = rec("graveyard/GRV-000001.md", common("GRV-000001", "graveyard", {
      kind: "null-result",
      subject: "SPC-root",
      reason_code: "claim-survived",
      what_was_tried: "t",
      where_it_broke: "b",
      links: [{ type: "about", target: "PIN-R0-bip" }],
    }) as any);
    const fakeMerkle = "0".repeat(64);
    const badInputs = [
      { id: "GRV-000001", sha256: "a".repeat(64), state: "accepted" },
      { id: "GRV-999999", sha256: "b".repeat(64), state: "accepted" }, // missing -> dirty_records.length > 0
    ];
    expect(computeInputsMerkleRoot(badInputs)).not.toBe(fakeMerkle);
    const dig = rec<CommonFrontMatter>("web/digests/DIG-proto-001.md", common("DIG-proto-001", "web-digest", {
      stratum: "core-protocol",
      targets: ["PIN-R0-bip"],
      inputs_merkle_root: fakeMerkle,
      records: badInputs,
    } as Partial<WebDigestFrontMatter>) as unknown as CommonFrontMatter);
    const repo = emptyRepo({ pins: [pinRec()], graveyard: [grv], nodes: [dig] });
    const issues = validateKnowledgeWeb(repo, policy);
    expect(issues.some((i) => i.level === "error" && i.rule === "web.merkle-mismatch")).toBe(true);
  });

  it("SEC-CHK-H04: blocks CommonMark backtick-in-info-string fence bypasses, unclosed fences, and github.com. / double-slash URLs", () => {
    const infoBacktickBypass = "```a`\n@victim https://github.com/bitcoin/bips/issues/1\n```";
    const res1 = lintNotifications(infoBacktickBypass, "PR body", ["bitcoin"]).map((i) => i.rule);
    expect(res1).toContain("notify.mention");
    expect(res1).toContain("notify.upstream-url");

    const unclosedFence = "```\n@victim see bitcoin/bips#2407";
    const res2 = lintNotifications(unclosedFence, "PR body", ["bitcoin"]).map((i) => i.rule);
    expect(res2).toContain("notify.mention");
    expect(res2).toContain("notify.cross-ref");

    expect(lintNotifications("https://github.com./bitcoin/bips/pull/1", "PR body").map((i) => i.rule)).toEqual(["notify.upstream-url"]);
    expect(lintNotifications("https://github.com//bitcoin/bips/issues/2", "PR body").map((i) => i.rule)).toEqual(["notify.upstream-url"]);
  });

  it("SEC-CHK-H05: prevents unaccepted draft/rejected nodes from deprecating accepted nodes via supersedes", () => {
    const acceptedNode = conRec("established", { authors: [10] });
    const unreviewedAttacker = conRec("unreviewed", {
      authors: [99],
      links: [{ type: "supersedes", target: "CON-established" }],
    });
    const revs = [
      reviewRec("CON-established", 201, "valid", "medium", { review_round: 1 }),
      reviewRec("CON-established", 202, "valid", "medium", { review_round: 1 }),
    ];
    const ctx: DeriveContext = {
      policy,
      now: new Date("2026-12-15T00:00:00Z"),
      people: () => ({ tier: "T2", badge: false }),
    };
    const repo = emptyRepo({ pins: [pinRec()], nodes: [acceptedNode, unreviewedAttacker], reviews: revs });
    const derived = deriveAll(repo, ctx);
    expect(derived.nodes["CON-established"]).toBe("accepted");
    expect(derived.nodes["CON-unreviewed"]).toBe("draft");
  });

  it("SEC-CHK-H06: prevents post-designation withdrawal from overriding a terminal auto-review refutation", () => {
    const bundle: FindingBundle = {
      dir: "findings/FND-000777",
      finding: rec("findings/FND-000777/finding.md", findingData("FND-000777", { claimed_severity: "medium" })),
      reviews: [],
      decisions: [],
      evidence: [],
      withdrawal: rec("findings/FND-000777/withdrawal.md", {
        id: "WDR-000777",
        type: "withdrawal",
        subject: "FND-000777",
        authors: [1],
        created: "2026-12-15",
        updated: "2026-12-15",
        reason: "trying to dodge refutation penalty",
      } as any),
    };
    const ctx: DeriveContext = {
      policy,
      now: new Date("2026-12-15T12:00:00Z"),
      people: () => ({ tier: "T2", badge: false }),
      designation: (id: string) =>
        id === "FND-000777"
          ? {
              object: "FND-000777",
              verdict: "invalid",
              severity: null,
              duplicate_of: null,
              effect: "decides",
              confirmed: false,
              at: "2026-12-14T10:00:00Z",
            }
          : undefined,
    };
    expect(deriveFinding(bundle, ctx).state).toBe("refuted");
  });

  it("SEC-CHK-M03, M05, M06 & L01: hardens auto-review output parser, rehype-sanitize, forbidden keys, duplicate URL cites, and internal HMAC v2", () => {
    const dupCit = parseAutoReviewOutput(
      JSON.stringify({
        verdict: "valid",
        severity: "low",
        confidence: 0.9,
        citations: [
          { pin: "PIN-R0-bip", path: "SHRINCS.md", check: "supports" },
          { pin: "PIN-R0-bip", path: "SHRINCS.md", check: "supports" },
        ],
        duplicate_of: null,
        reasoning: "Checked excerpt.",
      }),
      "finding",
      [{ pin: "PIN-R0-bip", path: "SHRINCS.md", repo: "SHRINCS/shrincs-bip", commit: COMMIT }],
    );
    // M03: a repeated citation must not count twice; it is folded into the one input citation.
    expect(dupCit.ok && dupCit.value.citations).toHaveLength(1);

    // One file cited at two line ranges is two input citations; judging each once is not a duplicate.
    const twoRanges = [
      { pin: "PIN-R0-bip", path: "SHRINCS.md", lines: "765-787", repo: "SHRINCS/shrincs-bip", commit: COMMIT },
      { pin: "PIN-R0-bip", path: "SHRINCS.md", lines: "919-928", repo: "SHRINCS/shrincs-bip", commit: COMMIT },
    ];
    const twoRangeOutput = (n: number) =>
      parseAutoReviewOutput(
        JSON.stringify({
          verdict: "valid",
          severity: "low",
          confidence: 0.9,
          citations: Array.from({ length: n }, (_, i) => ({ pin: "PIN-R0-bip", path: "SHRINCS.md", lines: `L${i}`, check: "supports" })),
          duplicate_of: null,
          reasoning: "Checked both excerpts.",
        }),
        "finding",
        twoRanges,
      );
    const judgedTwice = twoRangeOutput(2);
    expect(judgedTwice.ok).toBe(true);
    expect(judgedTwice.ok && judgedTwice.value.citations).toHaveLength(2);
    // A surplus judgement is folded in, never counted twice (it must not add weight in the panel's citation vote),
    // and the more conservative check wins so a contradiction is kept.
    const judgedThrice = twoRangeOutput(3);
    expect(judgedThrice.ok && judgedThrice.value.citations).toHaveLength(2);
    const withContradiction = parseAutoReviewOutput(
      JSON.stringify({
        verdict: "valid", severity: "low", confidence: 0.9, duplicate_of: null, reasoning: "Checked.",
        citations: ["supports", "supports", "contradicts"].map((check, i) => ({ pin: "PIN-R0-bip", path: "SHRINCS.md", lines: `L${i}`, check })),
      }),
      "finding",
      twoRanges,
    );
    expect(withContradiction.ok && withContradiction.value.citations.map((c) => c.check)).toEqual(["supports", "contradicts"]);

    const nonDupWithId = parseAutoReviewOutput(
      JSON.stringify({
        verdict: "valid",
        severity: "low",
        confidence: 0.9,
        citations: [],
        duplicate_of: "FND-000001",
        reasoning: "Checked.",
      }),
      "finding",
      [],
    );
    expect(nonDupWithId.ok).toBe(false);

    // A citation that was not in the input (never fetched, so never checked) is dropped, not fatal: findings with
    // `pins: []` or more than 20 pins otherwise never got a designation. Every input citation must still be judged.
    const unlisted = (inputCitations: Parameters<typeof parseAutoReviewOutput>[2], cited: { pin: string; path: string; check: string }[]) =>
      parseAutoReviewOutput(
        JSON.stringify({ verdict: "valid", severity: "low", confidence: 0.9, duplicate_of: null, reasoning: "Checked.", citations: cited }),
        "finding",
        inputCitations,
      );
    const noPins = unlisted([], [{ pin: "PIN-R4-net-node", path: "src/net.cpp", check: "supports" }]);
    expect(noPins.ok && noPins.value.citations).toEqual([]);
    const oneListed = [{ pin: "PIN-R0-bip", path: "SHRINCS.md", repo: "SHRINCS/shrincs-bip", commit: COMMIT }];
    const extra = unlisted(oneListed, [
      { pin: "PIN-R0-bip", path: "SHRINCS.md", check: "supports" },
      { pin: "PIN-R0-bip", path: "impl/shrincs.py", check: "contradicts" },
    ]);
    expect(extra.ok && extra.value.citations.map((c) => c.path)).toEqual(["SHRINCS.md"]);
    const onlyUnlisted = unlisted(oneListed, [{ pin: "PIN-R0-bip", path: "impl/shrincs.py", check: "supports" }]);
    expect(onlyUnlisted).toEqual({ ok: false, error: "citation PIN-R0-bip SHRINCS.md not judged" });

    expect(renderMarkdown("[click](javascript:alert(1))")).not.toContain("javascript:");

    const protoObj = Object.create(null) as Record<string, unknown>;
    Object.assign(protoObj, common("CON-x", "concept"));
    Object.defineProperty(protoObj, "constructor", { value: "polluted", enumerable: true });
    expect(validateRecord("concept", rec("graph/concepts/CON-x.md", protoObj)).some((i) => i.rule === "schema.unknown-field")).toBe(true);

    const dupUrlNode = conRec("dupurl", {
      links: [
        { type: "cites", target: "https://eprint.iacr.org/2024/001" },
        { type: "cites", target: "https://eprint.iacr.org/2024/001" },
      ],
    });
    const repo = emptyRepo({ pins: [pinRec()], nodes: [dupUrlNode] });
    expect(checkLinks(indexRepo(repo), policy).issues.map((i: { rule: string }) => i.rule)).toContain("link.duplicate");

    const now = new Date("2026-12-15T00:00:00Z");
    const ts = String(Math.floor(now.getTime() / 1000));
    const hdrs = signInternal("secret", ts, "deliv-1", "", { method: "GET", pathWithQuery: "/internal/people" });
    expect(
      verifyInternal(
        "secret",
        { timestamp: hdrs["x-shrincs-timestamp"], delivery: hdrs["x-shrincs-delivery"], signature: hdrs["x-shrincs-signature-256"], signatureV2: hdrs["x-shrincs-signature-v2-256"] },
        "",
        now,
        { method: "GET", pathWithQuery: "/internal/people" },
      ).ok,
    ).toBe(true);
    expect(
      verifyInternal(
        "secret",
        { timestamp: hdrs["x-shrincs-timestamp"], delivery: hdrs["x-shrincs-delivery"], signature: hdrs["x-shrincs-signature-256"], signatureV2: hdrs["x-shrincs-signature-v2-256"] },
        "",
        now,
        { method: "GET", pathWithQuery: "/internal/leases/reassignable" },
      ),
    ).toEqual({ ok: false, reason: "bad-signature" });
    expect(
      verifyInternal(
        "secret",
        { timestamp: hdrs["x-shrincs-timestamp"], delivery: hdrs["x-shrincs-delivery"], signature: hdrs["x-shrincs-signature-256"] },
        "",
        now,
        { method: "GET", pathWithQuery: "/internal/people" },
      ),
    ).toEqual({ ok: false, reason: "missing-signature-headers" });
  });

  it("SEC-FM-01: rejects bare CR (\\r) and YAML 1.2 duplicate-key / alias bypasses", () => {
    expect(() => parseFrontMatter("---\na: 1 #\ra: 2\n---\nbody\n", "cr-comment.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\na: 1\ra: 2\n---\nbody\n", "cr-dup.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\n# comment\rx: &a [1, 2]\ry: [*a, *a]\n---\nbody\n", "cr-alias.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\na: 1\na\t: 2\n---\nbody\n", "tab-key.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\nx:\n  - a : 1\n    a: 2\n---\nbody\n", "seq-space-key.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\nx:\n  - - a: 1\n      a: 2\n---\nbody\n", "nested-seq-key.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\n1: a\n01: b\n---\nbody\n", "num-dup.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\ntrue: a\nTrue: b\n---\nbody\n", "bool-dup.md")).toThrow(FrontMatterError);
    expect(() => parseFrontMatter("---\nnull: a\n~: b\n---\nbody\n", "null-dup.md")).toThrow(FrontMatterError);
  });

  it("SEC-SYM-01: filesystem walkers ignore escaping, cyclic, and dangling symlinks across loadRepo, loadCheckout, and validate-cache", async () => {
    const { mkdtempSync, mkdirSync, rmSync, symlinkSync, writeFileSync } = await import("node:fs");
    const { tmpdir } = await import("node:os");
    const { join } = await import("node:path");
    const { loadRepo, loadRepoAsync } = await import("../src/loader.ts");
    const { loadValidatedRepoAsync } = await import("../src/validate-cache.ts");
    const base = mkdtempSync(join(tmpdir(), "shrincs-sym-sec-"));
    try {
      const root = join(base, "repo");
      const outside = join(base, "outside");
      mkdirSync(join(root, "graph/concepts"), { recursive: true });
      mkdirSync(join(root, "baseline"), { recursive: true });
      mkdirSync(outside, { recursive: true });
      const secretFile = join(outside, "CON-secret.md");
      writeFileSync(secretFile, "---\nid: CON-secret\ntype: concept\ntitle: Secret\n---\nSecret.\n");
      const secretCurrent = join(outside, "CURRENT");
      writeFileSync(secretCurrent, "R99\n");
      const secretFinding = join(outside, "finding.md");
      writeFileSync(secretFinding, "---\nid: FND-000001\ntype: finding\ntitle: Secret\n---\nSecret.\n");
      mkdirSync(join(root, "findings/FND-000001"), { recursive: true });
      // Escaping file symlink, escaping dir symlink, escaping starting dir, escaping direct reads, cyclic dir symlinks, and dangling symlink
      symlinkSync(secretFile, join(root, "graph/concepts/CON-secret.md"));
      symlinkSync(outside, join(root, "graph/concepts/escape-dir"));
      symlinkSync(outside, join(root, "tasks"));
      symlinkSync(secretFinding, join(root, "findings/FND-000001/finding.md"));
      symlinkSync(secretCurrent, join(root, "baseline/CURRENT"));
      symlinkSync(".", join(root, "graph/concepts/loop-self"));
      symlinkSync("..", join(root, "graph/concepts/loop-parent"));
      symlinkSync(join(root, "graph/concepts/does-not-exist.md"), join(root, "graph/concepts/CON-dangling.md"));

      const syncRepo = loadRepo(root, []);
      expect(syncRepo.nodes.map((n) => n.path)).toEqual([]);
      expect(syncRepo.findings).toEqual([]);
      expect(syncRepo.baselineCurrent).toBe("R0");

      const asyncRepo = await loadRepoAsync(root, []);
      expect(asyncRepo.nodes.map((n) => n.path)).toEqual([]);
      expect(asyncRepo.findings).toEqual([]);
      expect(asyncRepo.baselineCurrent).toBe("R0");

      const cached = await loadValidatedRepoAsync(root, policy, [], { env: { SHRINCS_VALIDATE_CACHE: "0" } });
      expect(cached.repo.nodes.map((n) => n.path)).toEqual([]);
      expect(cached.repo.findings).toEqual([]);
      expect(cached.repo.baselineCurrent).toBe("R0");
    } finally {
      rmSync(base, { recursive: true, force: true });
    }
  });
it("SEC-R2-01: the stated-license parse is linear and keeps dotted licence versions (issue 44216)", () => {
    const cases: [string, string | undefined][] = [
      ["Licensed as stated in that document: MIT.", "MIT"], ["Licensed as stated in that document: `CC-BY-4.0`.", "CC-BY-4.0"],
      ["x. Licensed as stated in that document:   Apache-2.0  ", "Apache-2.0"], ["Licensed as stated in that document: ``", undefined],
      ["Licensed as stated in that document:", undefined],
      ["Licensed as stated in that document: a`b. Licensed as stated in that document: MIT.", "MIT"], ["licensed AS stated in that document:\n BSD \n.", "BSD"],
      ["Licensed as stated in that document: no license.", "no license"],
      ["Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.", "CC0-1.0 OR MIT"],
      ["Licensed as stated in that document: CC0-1.0 OR MIT. Not copied.", "CC0-1.0 OR MIT"],
      ["Licensed as stated in that document: BSD-3-Clause. Not copied.", "BSD-3-Clause"],
    ];
    for (const [c, want] of cases) expect(statedLicense(c), c).toBe(want);
    const t = performance.now();
    statedLicense(`Licensed as stated in that document:${" ".repeat(50_000)}\`\``);
    expect(performance.now() - t).toBeLessThan(200);
  });

  it("SEC-R2-02: a t/<task>/<lease> branch cannot write into a finding; only the finding's own branch can", () => {
    const evidence = [{ path: "findings/FND-000042/evidence/injected.txt", status: "added" as const }];
    expect(checkPaths("area-review", evidence, policy, { deliverable: true }).map((i) => i.rule)).toEqual(["paths.not-allowed"]);
    expect(checkPaths("area-review", [{ path: "findings/FND-000042/finding.md", status: "added" }], policy, { deliverable: true }).map((i) => i.rule)).toEqual(["paths.not-allowed"]);
    expect(checkPaths("area-review", [{ path: "findings/coverage/COV-x.md", status: "added" }], policy, { deliverable: true })).toEqual([]);
    expect(checkPaths("area-review", evidence, policy, { finding: "FND-000042" })).toEqual([]);
  });
});
