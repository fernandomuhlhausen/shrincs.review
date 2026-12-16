// Regression coverage for the Dec 16 lease/author verification wait fixes: separate labels and reasons,
// recovery label removal, green-but-unverified merge-group blocking, train-verdict classification, resync labels,
// retryable open-PR count holds, and single-commit fixup guidance.
import { describe, expect, it } from "vitest";
import { loadPolicy } from "../../../checker/src/policy.ts";
import type { NormalizedEvent } from "../webhook-ingest/core.ts";
import { PeopleCache, makeTaskApiPort, type TrustedConfig } from "../hygiene/adapters.ts";
import { formatGateCloseComment, formatRecordPrCloseComment, evaluateGate, type GateInput } from "../hygiene/gate.ts";
import { handleHygiene, type GithubPort, type HygieneDeps, type PrDetails, type TaskApiPort } from "../hygiene/handler.ts";
import { trainVerdict } from "../hygiene/train-verdict.ts";
import { reconcileOnce } from "../reconciler/handler.ts";
import type { ReconcilerDeps } from "../reconciler/ports.ts";

const policy = loadPolicy(new URL("../../..", import.meta.url).pathname);
const FORM = "## Record\n\n```\ntask: TASK-000001\nlease: 7\nfinding: FND-000010\nreview: none\nsubject: none\n```\n\n- [x] No writes outside the `shrincsnet` organisation: neither I nor my agent created anything outside it.\n";
const MSG = "FND-000010 sec: claim\n\nbody\n\nAgent: claude-code/claude-opus-5-5\nTask: TASK-000001\nSigned-off-by: A <a@users.noreply.github.com>\n";
const FINDING = "---\nid: FND-000010\ntitle: A short claim\nclaim: The bound is loose.\nfinding_type: sec\nclaimed_severity: low\n---\nDetails.\n";
const HEAD = "b".repeat(40);

function gateBase(over: Partial<GateInput> = {}): GateInput {
  return {
    event: "pull_request",
    pr: { number: 5, head_sha: HEAD, branch: "t/TASK-000001/7/FND-000010", title: "FND-000010 sec: a short claim summary", body: FORM, author_id: 42, author_login: "alice" },
    commits: [{ sha: "c".repeat(40), message: MSG }],
    files: [{ path: "findings/FND-000010/finding.md", status: "added", bytes: 1000 }],
    contents: { "findings/FND-000010/finding.md": FINDING },
    author: { tier: "T1", open_prs: 1, maintainer: false },
    lease: { status: "active", lease: "LSE-000007", owns_finding_id: true, task_kind: "area-review" },
    approvals: [],
    treeIssues: [],
    ...over,
  };
}

function fake(over: { pr?: Partial<PrDetails>; api?: Partial<TaskApiPort>; gh?: Partial<GithubPort> } = {}) {
  const calls: { checks: unknown[]; labels: unknown[]; closed: unknown[] } = { checks: [], labels: [], closed: [] };
  const pr: PrDetails = { number: 5, head_sha: HEAD, head_ref: "t/TASK-000001/7/FND-000010", title: "FND-000010 sec: a short claim summary", body: FORM, author_id: 42, author_login: "alice", changed_files: 1, ...over.pr };
  const github: GithubPort = {
    getPr: async () => pr,
    listCommits: async () => [{ sha: "c".repeat(40), message: MSG }],
    listFiles: async () => [{ path: "findings/FND-000010/finding.md", status: "added", bytes: 300 }],
    readFile: async (_sha, path) => (path === "findings/FND-000010/finding.md" ? FINDING : undefined),
    listApprovals: async () => [],
    prsForMergeGroup: async () => [5],
    isMaintainer: async () => false,
    postCheckRun: async (r) => void calls.checks.push(r),
    setLabels: async (_n, c) => void calls.labels.push(c),
    close: async (n, reason) => void calls.closed.push([n, reason]),
    ...over.gh,
  };
  const api: TaskApiPort = {
    verifyLease: async () => ({ valid: true, reason: "ok", in_grace: false, kind: "area-review", reserved_ids: ["FND-000010"] }),
    postEvent: async () => {},
    person: async () => ({ tier: "T1", open_prs: 1 }),
    approvers: async () => [],
    ...over.api,
  };
  const deps: HygieneDeps = { policy, github, api, isQueueTip: async () => false, validateTree: async () => [], repoUrl: "https://github.com/example/repo" };
  return { deps, calls };
}

describe("backlog Dec 16 verification holds", () => {
  it("separates author-unverified from lease-unverified and lets a verified lease remove its label", () => {
    const unverified = evaluateGate(gateBase({ author: { tier: "T1", open_prs: 1, maintainer: false, unverified: true } }), policy);
    expect(unverified.reasons).toContain("author-unverified");
    expect(unverified.reasons).not.toContain("lease-unverified");
    expect(unverified.labels.add).toContain("hygiene:author-unverified");
    expect(unverified.labels.remove).toContain("hygiene:lease-unverified");
    expect(unverified.labels.add).not.toContain("hygiene:lease-unverified");
    expect(unverified.conclusion).toBe("success");

    const leaseDown = evaluateGate(gateBase({ lease: { status: "unreachable" } }), policy);
    expect(leaseDown.reasons).toEqual(["lease-unverified"]);
    expect(leaseDown.labels.add).toContain("hygiene:lease-unverified");
    expect(leaseDown.labels.remove).toContain("hygiene:author-unverified");
    expect(leaseDown.close).toBeNull();

    // Both holds tell the author the PR is re-checked automatically (issue 43281); a merge group gets no note.
    expect(unverified.notes).toEqual([expect.stringMatching(/^author-unverified: a lookup the gate needs .*checked again automatically.*within 30 minutes.*do not need to push again/)]);
    expect(leaseDown.notes).toEqual([expect.stringMatching(/^lease-unverified: a lookup the gate needs .*checked again automatically.*within 30 minutes.*do not need to push again/)]);
    expect(evaluateGate(gateBase({ event: "merge_group", lease: { status: "unreachable" } }), policy).notes).toEqual([]);

    const recovered = evaluateGate(gateBase(), policy);
    expect(recovered.reasons).toEqual(["ok"]);
    expect(recovered.notes).toEqual([]);
    expect(recovered.labels.remove).toEqual(expect.arrayContaining(["hygiene:lease-unverified", "hygiene:author-unverified"]));
  });

  it("blocks a green merge group that still carries a wait reason", async () => {
    const { deps, calls } = fake({ api: { person: async () => { throw new Error("people outage"); } } });
    await handleHygiene({ kind: "merge_group.checks_requested", delivery: "d2", repo: null, sender: { id: null, login: null }, merge_group: { head_sha: "e".repeat(40), head_ref: "gh-readonly-queue/main/pr-5" } }, deps);
    expect(calls.checks).toEqual([expect.objectContaining({ head_sha: "e".repeat(40), conclusion: "failure", output: expect.objectContaining({ summary: expect.stringContaining("author-unverified") }) })]);
    expect(calls.closed).toEqual([]);
  });

  it("classifies wait-only and green-but-unverified verdicts as unavailable, preserving genuine failures", async () => {
    const mk = (api: Partial<TaskApiPort>) => fake({ api }).deps;
    const leaseDown = (await trainVerdict(mk({ verifyLease: async () => { throw new Error("504"); }, person: async () => { throw new Error("504"); } }), [{ number: 5, head_sha: HEAD }])).verdicts[0];
    expect(leaseDown).toMatchObject({ conclusion: "unavailable" });
    expect(leaseDown?.reasons).toContain("lease-unverified");

    const greenUnverified = (await trainVerdict(mk({ person: async () => { throw new Error("search down"); } }), [{ number: 5, head_sha: HEAD }])).verdicts[0];
    expect(greenUnverified).toMatchObject({ conclusion: "unavailable" });
    expect(greenUnverified?.reasons).toContain("author-unverified");

    const genuine = (await trainVerdict(mk({ verifyLease: async () => ({ valid: false, reason: "expired", in_grace: false, kind: "area-review", reserved_ids: [] }) }), [{ number: 5, head_sha: HEAD }])).verdicts[0];
    expect(genuine?.conclusion).toBe("failure");
  });

  it("resyncs open PRs labelled author-unverified as well as lease-unverified", async () => {
    const labelsSeen: string[] = [];
    const invoked: number[] = [];
    const deps: ReconcilerDeps = {
      config: { lookbackHours: 24, maxRedeliveriesPerRun: 5, maxPages: 2, maxResyncPerRun: 10, pageSize: 100 },
      broker: {
        listHookDeliveries: async () => ({ deliveries: [] }),
        redeliverHookDelivery: async () => {},
        listIssues: async ({ labels, page }) => {
          if (page === 1) labelsSeen.push(labels);
          return labels === "hygiene:author-unverified" && page === 1 ? [{ number: 8, pull_request: {} }] : [];
        },
      },
      checkpoint: { getObject: async () => undefined, putObject: async () => {} },
      taskApiReachable: async () => true,
      invokeHygiene: async (ev) => void invoked.push(ev.pr!.number),
      now: () => new Date("2026-12-16T01:00:00Z"),
      log: () => {},
      sleep: async () => {},
    };
    const r = await reconcileOnce(deps);
    expect(r.resynced).toEqual([8]);
    expect(invoked).toEqual([8]);
    expect(labelsSeen).toEqual(["hygiene:lease-unverified", "hygiene:author-unverified"]);
  });

  it("holds an open-PR count outage as retryable author-unverified instead of admitting with zero", async () => {
    const trusted = { governance: { maintainers: [] } } as unknown as TrustedConfig;
    const ev = { delivery: "d-1", kind: "pull_request.opened", repo: "shrincsnet/shrincs.review", sender: { id: null, login: null } } as NormalizedEvent;
    const api = { publicGet: async () => ({ people: [{ id: 1, login: "alice", tier: "T2" as const }] }) } as unknown as Parameters<typeof makeTaskApiPort>[0];
    const gh = {
      repo: "shrincsnet/shrincs.review",
      searchIssuesCount: async () => { throw new Error("search rate limited"); },
      listOpenPrNumbers: async () => { throw new Error("issues outage"); },
    } as unknown as Parameters<typeof makeTaskApiPort>[1];
    const taskPort = makeTaskApiPort(api, gh, new PeopleCache(), trusted, ev, async () => {});
    await expect(taskPort.person(1)).rejects.toThrow("issues outage");
  });

  it("leaves the hold note out when another failure needs the author (issue 43281 review)", () => {
    const down = { lease: { status: "unreachable" as const } };
    // Too many commits beside a lease hold: the author must squash and push, so no "do not need to push" note.
    const commits = Array.from({ length: 6 }, (_, i) => ({ sha: String(i).repeat(40), message: MSG }));
    const manyCommits = evaluateGate(gateBase({ ...down, commits }), policy);
    expect(manyCommits.reasons).toEqual(expect.arrayContaining(["lease-unverified", "trailers"]));
    expect(manyCommits.notes.join("\n")).not.toContain("hold, not a rejection");
    // A bad branch closes the PR: the note to open a new one stands alone.
    const badBranch = evaluateGate(gateBase({ ...down, author: { tier: "T1", open_prs: 1, maintainer: false, unverified: true }, pr: { ...gateBase().pr, branch: "patch-1" } }), policy);
    expect(badBranch.close).not.toBeNull();
    expect(badBranch.notes.join("\n")).not.toContain("hold, not a rejection");
    expect(badBranch.notes.join("\n")).toContain("open a new pull request");
  });

  it("gives too many commits squash advice, not trailer advice (issue 44222)", () => {
    const decision = { ...evaluateGate(gateBase(), policy), conclusion: "failure" as const, reasons: ["trailers" as const], issues: [{ path: "commits", rule: "pr.commit-count" }] };
    const comment = formatGateCloseComment({ number: 5, headSha: HEAD, branchParsed: true, decision, closed: false });
    expect(comment).toContain("more commits than the gate accepts");
    expect(comment).toContain("git reset --soft $(git merge-base HEAD FETCH_HEAD)");
    expect(comment).toContain("git fetch https://github.com/shrincsnet/shrincs.review.git main");
    expect(comment).not.toContain("Every commit must end with a trailer paragraph");
    // A trailer failure still gets trailer advice, with or without a commit-count failure.
    const both = { ...decision, issues: [...decision.issues, { path: "commit c", rule: "pr.trailer-agent" }] };
    expect(formatGateCloseComment({ number: 5, headSha: HEAD, branchParsed: true, decision: both, closed: false })).toContain("Every commit must end with a trailer paragraph");
  });

  it("advises a single amended commit instead of fixup commits", () => {
    const decision = { ...evaluateGate(gateBase(), policy), conclusion: "failure" as const, reasons: ["schema" as const], issues: [{ path: "findings/FND-000010/finding.md", rule: "schema.invalid" }] };
    const gateComment = formatGateCloseComment({ number: 5, headSha: HEAD, branchParsed: true, decision, closed: false });
    expect(gateComment).toContain("git commit --amend && git push --force-with-lease");
    expect(gateComment).toContain("do not push a separate fixup commit");
    const recordComment = formatRecordPrCloseComment(5, HEAD);
    expect(recordComment).toContain("git commit --amend && git push --force-with-lease");
    expect(recordComment).toContain("do not push a fixup commit");
  });
});
