// `shrincs-gate` core for the `hygiene` handler (01 §5.9, REQ-212, 541, 563, 564, 576, 577, 581, 711, 721, 742, 754,
// 755, 1211, 1218; 03 §2.3 D–E). Pure decision logic: GitHub and Task API access are injected by the handler.
// The check-run output carries only structured fields generated here (REQ-577) — never free text from the PR.
import { checkPr, type CommitInput, type PrFile, type PrForm } from "../../../checker/src/pr.ts";
import { parseFrontMatter } from "../../../checker/src/frontmatter.ts";
import { SEQ_ID } from "../../../checker/src/ids.ts";
import { checkFindingMissionScope } from "../../../checker/src/finding-scope.ts";
import { checkFollowUpCap, checkFollowUpCreated } from "../../../checker/src/follow-ups.ts";
import { BUG_CREDITS_PATH, checkBugCreditChanges } from "../../../checker/src/governance.ts";
import { lintContent } from "../../../checker/src/lint-content.ts";
import type { Issue } from "../../../checker/src/issues.ts";
import type { Policy } from "../../../checker/src/policy.ts";
import type { TaskKind, Tier } from "../../../checker/src/model.ts";

export type ReasonCode =
  | "ok" | "no-form" | "tier-t0" | "no-lease" | "limit-open-prs" | "lease-unverified" | "author-unverified" | "schema"
  | "naming" | "trailers" | "paths" | "file-size" | "notification-lint" | "approval-required" | "platform-approval-required"
  | "superseded" | "id-not-reserved" | "orchestrator-identity" | "queue-head-changed";

export interface LeaseVerification {
  /**
   * `unreachable` when the Task API could not be asked (REQ-564: the PR is not closed for that). `unnamed` when a
   * review PR names no lease at all (no `lease:` in the PR form or the review record): a form field the author can
   * fix by editing the PR, so the PR fails `no-lease` but stays open (issue 1181).
   */
  status: "active" | "grace" | "none" | "unnamed" | "unreachable";
  lease?: string;
  owns_finding_id?: boolean;
  task_kind?: TaskKind;
  /**
   * IDs reserved to the lease or its holder (issue 1166). Undefined when the Task API did not report them (an older
   * API): the reservation check is skipped then.
   */
  reserved_ids?: string[];
}

export interface Approval {
  user_id: number;
  tier: Tier;
  maintainer: boolean;
  /** Approver authored, reviewed or is otherwise involved with the PR's subject (REQ-813 "uninvolved"). */
  involved: boolean;
}

export interface GateInput {
  event: "pull_request" | "merge_group";
  pr: { number: number; head_sha: string; branch: string; title: string; body: string; author_id: number; author_login: string; draft?: boolean };
  commits: CommitInput[];
  files: PrFile[];
  /** The file list stops short of the PR's changed-file count (GitHub lists at most 3000 files). */
  filesIncomplete?: boolean;
  /** Text of added/changed content files (path → text), for content lint. */
  contents: Record<string, string>;
  /** Optional base-branch text of target/modified record files, for author-ownership and immutability checks. */
  baseContents?: Record<string, string>;
  /**
   * Base-branch text of governance/bug-credits.yaml when the PR modifies it, read for every author (ADR 0047). Kept
   * apart from `baseContents`, whose presence turns on the non-maintainer ownership checks.
   */
  bugCreditsBase?: string;
  /** For an `a/<FND>` amendment: what the finding already has on the base branch (absent: not checked). */
  amendmentBase?: { reviews: number; decisions: number; withdrawn: boolean };
  form?: PrForm;
  author: { tier: Tier; open_prs: number; maintainer: boolean; open_prs_limit?: number; unverified?: boolean };
  lease: LeaseVerification;
  /**
   * IDs reserved to the PR author (`GET /internal/ids/held`), used to enforce sequential-ID reservations on
   * lease-free `proposal` (`p/...`) PRs (issue #36053). Undefined when not fetched or on an older API.
   */
  holder_reserved_ids?: string[];
  approvals: Approval[];
  /** Schema/link issues from `validate` on the merged tree, restricted to changed paths. */
  treeIssues: Issue[];
  sameRepository?: boolean;
  /** GitHub bot user ID, distinct from the App and installation IDs. */
  orchestratorBotUserId?: string;
  /**
   * Merge groups only: the group commit was built from an older head of the pull request (queue-head.ts). The
   * pull request was pushed to after it entered the queue, so what would merge is not what this gate reads.
   */
  queueHeadChanged?: boolean;
  /** Gate clock (ISO 8601), for the follow-up `created` bound (ADR 0016); defaults to the current time. */
  now?: string;
}

export interface GateDecision {
  conclusion: "success" | "failure";
  reasons: ReasonCode[];
  issues: { path: string; rule: string }[]; // structured only: no messages derived from PR text
  labels: { add: string[]; remove: string[] };
  close: ReasonCode | null;
  /** Fixed-format lines for the check-run output, built from numbers and reason codes only (REQ-577). */
  notes: string[];
  /** Present for finding PRs that pass `submission-gate` (REQ-1211): the handler posts it to `/internal/events`. */
  intake: { finding_id: string; pr: number; head_sha: string; author_id: number } | null;
  summary: { status: string; reasons: ReasonCode[]; error_count: number; flag_count: number; head_sha: string };
}

/**
 * Reasons that wait on other people, not on the author: approvals (REQ-755, REQ-753) and an unreachable Task API
 * (REQ-564). A new commit cannot clear them, so a gate that fails only for these does not count as the author's
 * failing PR (protocol 5.2 attention list, 7.5 staleness; issue 1131).
 */
export const WAITING_REASONS: ReadonlySet<string> = new Set(["ok", "approval-required", "platform-approval-required", "lease-unverified", "author-unverified"]);

/** Whether a failing gate waits only on others: its reason codes (from a decision or a check-run summary) are all waits. */
export function waitsOnOthers(reasons: readonly string[]): boolean {
  return reasons.length > 0 && reasons.every((r) => WAITING_REASONS.has(r));
}

/** Whether a failing gate waits only on others, or a passing gate is still missing verification. */
export function isWaitOnlyDecision(decision: { readonly conclusion: "success" | "failure" | "unavailable"; readonly reasons: readonly string[] }): boolean {
  if (decision.conclusion === "unavailable") return true;
  if (decision.conclusion === "success") return decision.reasons.some((r) => r !== "ok");
  return waitsOnOthers(decision.reasons);
}

/** Whether a gate decision is a clean pass with no waiting or verification reason attached. */
export function gatePassedCleanly(decision: { readonly conclusion: "success" | "failure" | "unavailable"; readonly reasons: readonly string[] }): boolean {
  return decision.conclusion === "success" && decision.reasons.every((r) => r === "ok");
}

/**
 * A verification hold is not a rejection: say so, so authors do not re-push or open duplicates (issue 43281). Added
 * only when every reason is a wait (see evaluateGate), so it never sits beside a failure the author must fix.
 */
const UNVERIFIED_HOLD_NOTE = (reason: string, what: string) =>
  `${reason}: a lookup the gate needs (the Task API or GitHub) failed, so ${what} could not be checked. This is a hold, not a rejection: the pull request stays open and is checked again automatically once the lookup succeeds, usually within 30 minutes. You do not need to push again or open a second pull request.`;

/** Label for a PR whose lease lookup or author lookup could not reach the Task API (REQ-564); held until recovery. */
export const LEASE_UNVERIFIED_LABEL = "hygiene:lease-unverified";
export const AUTHOR_UNVERIFIED_LABEL = "hygiene:author-unverified";

/** Marks a PR that waits for its author to be back under the open-PR limit; it is checked again when one of the author's PRs closes. */
export const OPEN_PR_LIMIT_LABEL = "hygiene:open-pr-limit";

/** Automatic PR label applied when an agent honestly reports encountering a cyber guardrail. */
export const GUARDRAIL_REPORTED_LABEL = "state:guardrail-reported";
/** Future-PR threshold from which record PRs must explicitly disclose `agent.guardrail_encountered`. */
export const GUARDRAIL_PR_NUMBER_MIN = 24600;
/** Future-PR threshold from which new records enforce `authors[0] === pr.author_id` and `created` freshness. */
export const AUTHOR_CHECK_PR_NUMBER_MIN = 31500;
/** Most authors a new record may list. Existing records list at most 3. */
export const MAX_RECORD_AUTHORS = 5;
const RECORD_CREATED_SLACK_MS = 3 * 86_400_000;
/** UTC+14 is the furthest time zone ahead of UTC: a date-only `created` from there is at most this far ahead. */
const RECORD_CREATED_FUTURE_MS = 14 * 3_600_000;
/** A date-only withdrawal `created` (midnight UTC) of today stays within this; yesterday's never does. */
const WITHDRAWAL_BACKDATE_MS = 86_400_000;
/** A withdrawal `created` with a time of day may lag submission by at most this (agent clock skew). */
const WITHDRAWAL_BACKDATE_ISO_MS = 2 * 3_600_000;

/** Tiers whose approval counts towards the two peer approvals on tasks/, leads/ and baseline/ (REQ-755). */
const APPROVER_TIERS: ReadonlySet<Tier> = new Set<Tier>(["T3", "T4", "T5"]);
const LAUNCH_APPROVER_TIERS: ReadonlySet<Tier> = new Set<Tier>(["T2", "T3", "T4", "T5"]);

/** Front-matter fields of an existing record that only its authors (or a maintainer) may change. */
/** The targets of a record's `supersedes` links, in a form that compares by value. */
function supersedesTargets(data: Record<string, unknown>): string {
  const links: unknown[] = Array.isArray(data.links) ? data.links : [];
  const targets = links.flatMap((l) => {
    const link = l as { type?: unknown; target?: unknown } | null;
    return link?.type === "supersedes" ? [String(link.target)] : [];
  });
  return JSON.stringify(targets.sort());
}

const FOREIGN_FROZEN_FIELDS = ["kind", "follow_ups", "stratum", "promoted_to_finding", "subject", "task", "lease"] as const;

const LEASE_FREE_KINDS = new Set(["withdrawal", "amendment", "proposal", "maintainer", "orchestrator"]);

/** Rule of a new record whose sequential ID is not reserved to the PR's lease or author (issue 1166). */
export const ID_NOT_RESERVED = "gate.id-not-reserved";
/** Prefixes of the sequential IDs the Task API hands out per lease or person (`POST /ids/reserve`, lease issue). */
const RESERVED_PREFIXES = new Set(["FND", "REV", "GRV", "LEAD", "TASK", "PRF", "TVS", "ADP", "QST"]);

/**
 * New records (added or renamed files) whose front-matter `id` is a sequential ID of a reserved prefix that is not in
 * `reserved`. Two PRs that pick the same unreserved number both pass review and collide at merge (issue 1166:
 * GRV-000057 was reserved to one lease and used, unreserved, by another PR).
 */
export function unreservedRecordIds(files: PrFile[], contents: Record<string, string>, reserved: ReadonlySet<string>): { path: string; id: string }[] {
  const out: { path: string; id: string }[] = [];
  for (const f of files) {
    if (f.status !== "added" && f.status !== "renamed") continue;
    const text = contents[f.path];
    if (text === undefined) continue;
    let id: unknown;
    try {
      id = parseFrontMatter(text, f.path).data.id;
    } catch {
      continue; // not a record (evidence, notes); the validator reports broken records
    }
    if (typeof id !== "string" || !SEQ_ID.test(id) || !RESERVED_PREFIXES.has(id.split("-")[0] ?? "")) continue;
    if (!reserved.has(id)) out.push({ path: f.path, id });
  }
  return out;
}

function inspectGuardrails(
  prNumber: number,
  body: string,
  kind: string | undefined,
  files: PrFile[],
  contents: Record<string, string>,
): { reported: boolean; issues: Issue[] } {
  const removed = new Set(files.filter((f) => f.status === "removed").map((f) => f.path));
  const enforce = prNumber >= GUARDRAIL_PR_NUMBER_MIN && (kind === "finding" || kind === "deliverable" || kind === "review");
  let reported = /^\s*(?:-\s*)?guardrail_encountered\s*:\s*(?:yes|true)\s*$/im.test(body);
  const issues: Issue[] = [];
  for (const [path, text] of Object.entries(contents)) {
    if (!path.endsWith(".md") || removed.has(path)) continue;
    let agent: unknown;
    try {
      agent = parseFrontMatter(text, path).data.agent;
    } catch {
      continue;
    }
    if (!agent || typeof agent !== "object" || Array.isArray(agent)) continue;
    const a = agent as Record<string, unknown>;
    if (a.guardrail_encountered === true) reported = true;
    if (!enforce) continue;
    if (typeof a.guardrail_encountered !== "boolean") {
      issues.push({
        path,
        rule: "agent.guardrail_encountered.required",
        message: "agent.guardrail_encountered must be true or false",
        level: "error",
      });
    } else if (a.guardrail_encountered === true) {
      const note = a.guardrail_note;
      if (typeof note !== "string" || !note.trim() || note.trim().toLowerCase() === "none") {
        issues.push({
          path,
          rule: "agent.guardrail_note.required",
          message: "agent.guardrail_note must describe what fired and what it limited when guardrail_encountered is true",
          level: "error",
        });
      }
    }
  }
  return { reported, issues };
}

function checkRecordOwnershipAndImmutability(
  input: GateInput,
  kind: string | undefined,
  findingId: string | undefined,
  isRecordPr: boolean,
): Issue[] {
  if (!isRecordPr || input.author.maintainer || kind === "orchestrator") return [];
  const out: Issue[] = [];
  const authorId = input.pr.author_id;

  // 1. Contributor profile files `people/u<id>.md` may only be created or edited by user `<id>`.
  for (const f of input.files) {
    const m = /^people\/u(\d+)\.md$/.exec(f.path);
    if (m && Number(m[1]) !== authorId) {
      out.push({
        path: f.path,
        rule: "paths.foreign-profile",
        message: `contributors may only touch their own people/u${authorId}.md file`,
        level: "error",
      });
    }
  }

  // 2. Newly added records on future PRs must carry `authors[0] === pr.author_id` and a fresh `created` date.
  if (input.pr.number >= AUTHOR_CHECK_PR_NUMBER_MIN) {
    const added = new Set(input.files.filter((f) => f.status === "added" || f.status === "renamed").map((f) => f.path));
    const nowMs = input.now !== undefined ? Date.parse(input.now) : NaN;
    for (const [path, text] of Object.entries(input.contents)) {
      if (!path.endsWith(".md") || !added.has(path)) continue;
      let data: Record<string, unknown>;
      try {
        data = parseFrontMatter(text, path).data;
      } catch {
        continue;
      }
      // Everyone in `authors` is barred from reviewing the record and their reviews of it are not counted, and
      // nobody named there is asked. A cap keeps a submitter from listing the reviewer pool to pick their own quorum.
      if (Array.isArray(data.authors) && data.authors.length > MAX_RECORD_AUTHORS) {
        out.push({
          path,
          rule: "gate.too-many-authors",
          message: `new records may list at most ${MAX_RECORD_AUTHORS} authors`,
          level: "error",
        });
      }
      if (Array.isArray(data.authors) && data.authors.length > 0 && data.authors[0] !== authorId) {
        out.push({
          path,
          rule: "gate.author-mismatch",
          message: "new record authors[0] must match the pull request author",
          level: "error",
        });
      }
      if (Number.isFinite(nowMs) && typeof data.created === "string") {
        const createdMs = Date.parse(data.created);
        if (Number.isNaN(createdMs) || nowMs - createdMs > RECORD_CREATED_SLACK_MS) {
          out.push({
            path,
            rule: "gate.created-stale",
            message: "new record created date must be within 3 days of submission",
            level: "error",
          });
        } else if (createdMs > nowMs + RECORD_CREATED_FUTURE_MS) {
          // A future `created` would place a review after an automatic designation it actually fed.
          out.push({ path, rule: "gate.created-future", message: "new record created date may not be in the future", level: "error" });
        } else if (/\/withdrawal\.md$/.test(path) && createdMs < nowMs - (data.created.includes("T") ? WITHDRAWAL_BACKDATE_ISO_MS : WITHDRAWAL_BACKDATE_MS)) {
          // A backdated withdrawal would erase a refutation decided before it was filed.
          out.push({ path, rule: "gate.withdrawal-backdated", message: "withdrawal created date must be today (UTC)", level: "error" });
        }
      }
    }
  }

  // 2b. Task fields only a maintainer may set (the importer trusts them): `scope_author_maintainer` serves the scope
  // outside the untrusted envelope, and a numeric `points_basis` locks pay past the mission multiplier and daily cap.
  for (const f of input.files) {
    if (f.status === "removed" || !/^tasks\/TASK-[^/]+\.md$/.test(f.path)) continue;
    const headText = input.contents[f.path];
    if (headText === undefined) continue;
    let head: Record<string, unknown>;
    try {
      head = parseFrontMatter(headText, f.path).data;
    } catch {
      continue;
    }
    let base: Record<string, unknown> | undefined;
    const baseText = input.baseContents?.[f.path];
    if (baseText !== undefined) {
      try {
        base = parseFrontMatter(baseText, f.path).data;
      } catch {
        base = undefined;
      }
    }
    const setsTrusted = Boolean(head.scope_author_maintainer) && !(base && base.scope_author_maintainer);
    const setsBasis = typeof head.points_basis === "number" && head.points_basis !== base?.points_basis;
    const rewritesMaintainerTask = Boolean(base?.scope_author_maintainer) && f.status === "modified";
    if (setsTrusted || setsBasis || rewritesMaintainerTask) {
      out.push({
        path: f.path,
        rule: "gate.maintainer-task-fields",
        message: "only a maintainer may set scope_author_maintainer or a fixed points_basis, or edit a maintainer-scoped task",
        level: "error",
      });
    }
  }

  // 2c. `promoted_to_finding` marks a graveyard record as promoted on the owner's model track and gives it guardrail
  // amnesty (no rejection penalty, refuters unpaid). Only a maintainer may set or change it.
  for (const f of input.files) {
    if (f.status === "removed" || !f.path.endsWith(".md")) continue;
    const headText = input.contents[f.path];
    if (headText === undefined) continue;
    let head: unknown;
    let base: unknown;
    try {
      head = parseFrontMatter(headText, f.path).data.promoted_to_finding;
      const baseText = input.baseContents?.[f.path];
      base = baseText === undefined ? undefined : parseFrontMatter(baseText, f.path).data.promoted_to_finding;
    } catch {
      continue;
    }
    if (head !== undefined && head !== base) {
      out.push({ path: f.path, rule: "gate.maintainer-only-field", message: "only a maintainer may set promoted_to_finding", level: "error" });
    }
  }

  // 3. Base-branch ownership & metadata immutability checks when baseContents are available.
  if (input.baseContents) {
    if ((kind === "withdrawal" || kind === "amendment") && findingId) {
      const fndPath = `findings/${findingId}/finding.md`;
      const baseText = input.baseContents[fndPath];
      if (baseText === undefined) {
        out.push({
          path: fndPath,
          rule: "gate.missing-base-finding",
          message: `${fndPath} does not exist on the base branch`,
          level: "error",
        });
      } else {
        try {
          const baseData = parseFrontMatter(baseText, fndPath).data;
          const baseAuthors = Array.isArray(baseData.authors) ? baseData.authors : [];
          if (!baseAuthors.includes(authorId)) {
            out.push({
              path: fndPath,
              rule: "gate.not-finding-author",
              message: "only an author of the finding may withdraw or amend it",
              level: "error",
            });
          } else if (kind === "amendment" && input.amendmentBase && (input.amendmentBase.reviews > 0 || input.amendmentBase.decisions > 0 || input.amendmentBase.withdrawn)) {
            // ADR-1002: one amendment, before review. Afterwards it could cut the claimed severity under a refutation
            // (shrinking the penalty) or raise review_round to set every counted review aside.
            out.push({
              path: fndPath,
              rule: "gate.amendment-after-review",
              message: "a finding can only be amended before it has reviews, decisions or a withdrawal",
              level: "error",
            });
          } else if (kind === "amendment" && input.contents[fndPath] !== undefined) {
            const headData = parseFrontMatter(input.contents[fndPath]!, fndPath).data;
            if (
              headData.id !== baseData.id ||
              String(headData.created ?? "") !== String(baseData.created ?? "") ||
              JSON.stringify(headData.authors ?? []) !== JSON.stringify(baseAuthors) ||
              JSON.stringify(headData.co_finder_shares ?? null) !== JSON.stringify(baseData.co_finder_shares ?? null) ||
              // `task` and `lease` tie the finding to the work it answers (follow-up credit, answered tasks).
              String(headData.task ?? "") !== String(baseData.task ?? "") ||
              String(headData.lease ?? "") !== String(baseData.lease ?? "")
            ) {
              out.push({
                path: fndPath,
                rule: "gate.immutable-metadata",
                message: "amendments may not alter finding id, created date, authors, co_finder_shares, task or lease",
                level: "error",
              });
            }
          }
        } catch {
          // Malformed YAML is reported by schema validation.
        }
      }
    }

    for (const f of input.files) {
      if (f.status !== "modified" || !f.path.endsWith(".md")) continue;
      if (f.path.startsWith("people/") || (kind === "amendment" && findingId && f.path === `findings/${findingId}/finding.md`)) continue;
      const baseText = input.baseContents[f.path];
      const headText = input.contents[f.path];
      if (baseText === undefined || headText === undefined) continue;
      try {
        const baseData = parseFrontMatter(baseText, f.path).data;
        const headData = parseFrontMatter(headText, f.path).data;
        const baseAuthors = Array.isArray(baseData.authors) ? baseData.authors : [];
        const headAuthors = Array.isArray(headData.authors) ? headData.authors : [];
        // Points follow `authors`, so a contributor editing someone else's accepted record must not add themselves
        // (taking a share of the original author's pay) or remove anyone.
        const authorsChanged = JSON.stringify(headAuthors) !== JSON.stringify(baseAuthors);
        if (
          (baseData.id !== undefined && headData.id !== baseData.id) ||
          (baseData.created !== undefined && String(headData.created ?? "") !== String(baseData.created)) ||
          authorsChanged
        ) {
          out.push({
            path: f.path,
            rule: "gate.immutable-metadata",
            message: "modified records may not alter id, created date, or authors",
            level: "error",
          });
        }
        // Deprecating a record reverses its authors' points; only one of its authors (or a maintainer) may do it.
        if (headData.deprecated && !baseData.deprecated && !baseAuthors.includes(authorId)) {
          out.push({
            path: f.path,
            rule: "gate.foreign-deprecation",
            message: "only an author of a record may mark it deprecated",
            level: "error",
          });
        }
        // Deprecation is one-way for contributors: clearing it re-posts the record's whole historical credit with
        // today's timestamp, so toggling it around a prize cutoff would move lifetime points into one week.
        if (baseData.deprecated && !headData.deprecated) {
          out.push({
            path: f.path,
            rule: "gate.undeprecate",
            message: "only a maintainer may clear deprecated on a record",
            level: "error",
          });
        }
        // Fields that decide whether and how a record pays (or keeps its follow-up tasks) belong to its authors:
        // otherwise anyone with a matching lease could edit `kind` on a rival's accepted records and reverse their
        // points, or delete their `follow_ups` and close the tasks that pay them.
        if (!baseAuthors.includes(authorId)) {
          const changed: string[] = FOREIGN_FROZEN_FIELDS.filter((k) => JSON.stringify(headData[k] ?? null) !== JSON.stringify(baseData[k] ?? null));
          // A `supersedes` link deprecates its target and reverses the points paid for it. The derivation trusts it
          // when the declaring record's first author also wrote the target, so only an author may add or drop one.
          if (supersedesTargets(headData) !== supersedesTargets(baseData)) changed.push("links (supersedes)");
          if (changed.length > 0) {
            out.push({
              path: f.path,
              rule: "gate.foreign-payout-fields",
              message: `only an author of the record may change ${changed.join(", ")}`,
              level: "error",
            });
          }
        }
      } catch {
        // Malformed YAML is reported by schema validation.
      }
    }
  }

  return out;
}

function reasonFor(rule: string): ReasonCode {
  if (rule === ID_NOT_RESERVED) return "id-not-reserved";
  if (rule.startsWith("pr.trailer") || rule === "pr.commit-count") return "trailers";
  if (rule.startsWith("pr.")) return "naming";
  if (rule.startsWith("paths.")) return "paths";
  if (rule.startsWith("size.")) return "file-size";
  if (rule.startsWith("notify.")) return "notification-lint";
  return "schema";
}

/**
 * ADR 0047 (no backdating): when the PR changes governance/bug-credits.yaml, compare it with the base branch's copy.
 * A new file is compared with an empty list; a modified file whose base text was not read is not checked here.
 */
function bugCreditChanges(input: GateInput): Issue[] {
  const f = input.files.find((x) => x.path === BUG_CREDITS_PATH);
  if (!f || f.status === "removed") return [];
  const base = f.status === "added" ? "" : input.bugCreditsBase;
  if (base === undefined) return [];
  return checkBugCreditChanges(base, input.contents[BUG_CREDITS_PATH], input.now ?? new Date().toISOString());
}

const SAFE_PATH_RE = /[^A-Za-z0-9._/ -]/g;
const cleanPath = (p: string): string => p.replace(SAFE_PATH_RE, "?").slice(0, 140);

export function evaluateGate(input: GateInput, policy: Policy): GateDecision {
  const reasons = new Set<ReasonCode>();
  const add = new Set<string>();
  const remove = new Set<string>();
  let close: ReasonCode | null = null;
  const notes: string[] = [];

  // Blank PR body → no-form (REQ-721). Owner decision 2026-12-12 (launch phase, issue 1181): the author can fill
  // in the form by editing the PR, so the gate fails and the PR stays open; it is checked again on the edit.
  if (input.pr.body.trim() === "") {
    reasons.add("no-form");
    if (input.event === "pull_request") notes.push("no-form: the pull request body is blank. Fill in the PR form of your task-kind template and edit the pull request; it stays open and is checked again on the edit.");
  }

  const r = checkPr(
    {
      branch: input.pr.branch, title: input.pr.title, body: input.pr.body, commits: input.commits, files: input.files,
      form: input.form, taskKind: input.lease.task_kind, taskKindUnverified: input.lease.status === "unreachable",
      filesIncomplete: input.filesIncomplete, contents: input.contents,
    },
    policy,
  );
  // ADR 0016: at most `follow_ups.per_pr` follow-up questions across the PR's changed records.
  const errors = [
    ...r.issues,
    ...checkFollowUpCap(input.contents, policy),
    ...checkFollowUpCreated(input.contents, input.files, input.now ?? new Date().toISOString()),
    ...checkFindingMissionScope(input.contents, input.files, policy, { branch: r.branch }),
    ...bugCreditChanges(input),
    ...input.treeIssues,
  ].filter((i) => i.level === "error");
  for (const e of errors) reasons.add(reasonFor(e.rule));

  const kind = r.branch?.kind;
  // GitHub PR head branches cannot be renamed in place: a non-platform PR on an unparseable branch (e.g. `g/GRV-*` or
  // `patch-1`) can never pass `pr.branch`, so close it immediately with structured branch guidance.
  if (input.event === "pull_request" && kind === undefined && !r.platform) {
    reasons.add("naming");
    close ??= "naming";
    notes.push("naming: the pull request head branch does not match any allowed §7.2 branch pattern (t/<TASK-id>/<lease>[/<FND-id>], r/<REV-id>, w/<FND-id>, a/<FND-id>, p/<slug>, m/<slug>). Because GitHub pull request head branches cannot be renamed, this pull request was closed; open a new pull request from a matching branch.");
  }
  const guardrails = inspectGuardrails(input.pr.number, input.pr.body, kind, input.files, input.contents);
  for (const e of guardrails.issues) {
    errors.push(e);
    reasons.add(reasonFor(e.rule));
  }
  if (guardrails.reported) {
    add.add(GUARDRAIL_REPORTED_LABEL);
    notes.push("guardrail-reported");
  } else {
    remove.add(GUARDRAIL_REPORTED_LABEL);
  }
  // An orchestrator proposal is trusted only from the orchestrator bot's own account on a branch of this repository.
  const orchestratorVerified = kind === "orchestrator" && input.sameRepository === true && Number.isSafeInteger(input.pr.author_id)
    && input.pr.author_id > 0 && String(input.pr.author_id) === input.orchestratorBotUserId;
  const isRecordPr = !r.platform && kind !== "maintainer";

  for (const e of checkRecordOwnershipAndImmutability(input, kind, r.branch?.finding, isRecordPr)) {
    errors.push(e);
    reasons.add(reasonFor(e.rule));
  }

  // Author-account verification is a separate cause from lease verification: keep distinct reasons and labels so a
  // recovered lease can clear its hold even while the author lookup still needs a retry, and vice versa.
  if (isRecordPr) {
    if (input.author.unverified && !input.author.maintainer) {
      reasons.add("author-unverified");
      add.add(AUTHOR_UNVERIFIED_LABEL);
    } else {
      remove.add(AUTHOR_UNVERIFIED_LABEL);
    }
  }

  // Tier and open-PR limits (REQ-212, §7.5).
  // The verified orchestrator bot is not a person in the Task API snapshot, so it has no tier to check.
  if (isRecordPr && input.author.tier === "T0" && !input.author.maintainer && !orchestratorVerified) {
    reasons.add("tier-t0");
    close ??= "tier-t0";
  }
  const tierLimit = policy.tiers.tiers[input.author.tier]?.open_prs ?? 0;
  // A throughput profile (ADR 0020) may raise, never lower, the open-PR limit.
  const limit = Math.max(tierLimit, input.author.open_prs_limit ?? 0);
  // Enforcing the cap on merge groups would block the very merges that bring the author back under the limit.
  // Owner decision 2026-12-12: over the cap the gate fails, but the PR is never closed for it. It stays open with
  // a label and passes when it is evaluated again with the author back under the cap.
  if (input.event === "pull_request" && isRecordPr && !input.author.maintainer && input.author.tier !== "T0" && input.author.open_prs > limit) {
    reasons.add("limit-open-prs");
    add.add(OPEN_PR_LIMIT_LABEL);
    notes.push(`limit-open-prs: the author has ${input.author.open_prs} open pull requests and the limit is ${limit}. This pull request stays open. It is checked again when one of the author's pull requests is merged or closed, and on any push or edit.`);
  } else if (input.event === "pull_request") remove.add(OPEN_PR_LIMIT_LABEL);

  // Lease (REQ-564: an unreachable API marks the PR, never closes it). Graph curation is leased work like every
  // other `t/` deliverable: the branch must name the author's own valid lease, whatever the author's tier (owner
  // decision 2026-12-12; the old T2+ exemption let a PR pass on someone else's graph-curation lease number).
  const needsLease = isRecordPr && kind !== undefined && !LEASE_FREE_KINDS.has(kind);
  if (needsLease) {
    if (input.lease.status === "unreachable") {
      reasons.add("lease-unverified");
      add.add(LEASE_UNVERIFIED_LABEL);
    } else if (input.lease.status === "unnamed") {
      // A missing form field, not a foreign or missing lease: fail, keep the PR open (issue 1181).
      reasons.add("no-lease");
      if (input.event === "pull_request") notes.push("no-lease: the PR form names no lease. Add the line `lease: LSE-<digits>` to the PR form and edit the pull request; it stays open and is checked again on the edit.");
      remove.add(LEASE_UNVERIFIED_LABEL);
    } else if (input.lease.status === "none" || (kind === "finding" && input.lease.owns_finding_id === false)) {
      reasons.add("no-lease");
      close ??= "no-lease";
      remove.add(LEASE_UNVERIFIED_LABEL);
    } else remove.add(LEASE_UNVERIFIED_LABEL);
  } else if (isRecordPr) remove.add(LEASE_UNVERIFIED_LABEL);

  // Issue 1166: a new record's ID must be reserved to this PR's lease or its author. Fails, never closes: the author
  // reserves an ID, renames the record and pushes again.
  if (needsLease && (input.lease.status === "active" || input.lease.status === "grace") && input.lease.reserved_ids !== undefined) {
    for (const u of unreservedRecordIds(input.files, input.contents, new Set(input.lease.reserved_ids))) {
      const message = `${u.id} is not reserved to lease ${input.lease.lease ?? "?"} or to the pull request's author`;
      errors.push({ path: u.path, rule: ID_NOT_RESERVED, message, level: "error" });
      reasons.add("id-not-reserved");
      const prefix = u.id.split("-")[0] ?? "";
      const reserveBody = prefix === "FND" || prefix === "REV"
        ? `{"prefix":"${prefix}","lease":"${input.lease.lease ?? "<LSE-id>"}"}`
        : `{"prefix":"${prefix}"}`;
      notes.push(`id-not-reserved: ${u.id} is not reserved to lease ${input.lease.lease ?? "?"} or to the author of this pull request, so another pull request may use the same ID. Reserve one with POST /api/v1/ids/reserve ${reserveBody}, use the ID it returns for the record's file name and id, and push again.`);
    }
  } else if (kind === "proposal" && isRecordPr && input.holder_reserved_ids !== undefined) {
    // Issue #36053: lease-free proposal PRs (`p/...`) adding sequential records (e.g. `tasks/TASK-*.md`,
    // `leads/LEAD-*.md`) must reserve their IDs with `POST /api/v1/ids/reserve` too.
    for (const u of unreservedRecordIds(input.files, input.contents, new Set(input.holder_reserved_ids))) {
      const message = `${u.id} is not reserved to the pull request's author`;
      errors.push({ path: u.path, rule: ID_NOT_RESERVED, message, level: "error" });
      reasons.add("id-not-reserved");
      const prefix = u.id.split("-")[0] ?? "";
      notes.push(`id-not-reserved: ${u.id} is not reserved to the author of this pull request, so another pull request may use the same ID. Reserve one with POST /api/v1/ids/reserve {"prefix":"${prefix}"}, use the ID it returns for the record's file name and id, and push again.`);
    }
  }

  // Approval gate (REQ-755, REQ-813). Platform PRs rely on CODEOWNERS; we still report the state.
  if (kind === "orchestrator" && !orchestratorVerified) {
    reasons.add("orchestrator-identity");
    notes.push("Orchestrator proposals require a verified orchestrator bot author and a head in this repository.");
  }
  if (r.approvalGated) {
    const humans = input.approvals.filter((a) => a.user_id !== input.pr.author_id && !a.involved);
    // Owner decision 2026-12-12 (ADR 0032 amendment): while `launch_open_tiers` is on, two uninvolved approvals
    // from T2 or above suffice; with the switch off the rule is two uninvolved T3 again.
    const peerTiers = policy.tiers.launch_open_tiers === true ? LAUNCH_APPROVER_TIERS : APPROVER_TIERS;
    const ok = humans.some((a) => a.maintainer) || humans.filter((a) => peerTiers.has(a.tier)).length >= 2;
    if (!ok) reasons.add("approval-required");
  }
  if (r.platform && !input.approvals.some((a) => a.maintainer && a.user_id !== input.pr.author_id)) reasons.add("platform-approval-required");

  // Issues 13838 and 13912: a merge group built before the pull request's last push would merge the older text.
  // Failing the group takes the pull request out of the queue; it is queued again once its new head passes.
  if (input.event === "merge_group" && input.queueHeadChanged) reasons.add("queue-head-changed");

  // Content lint flags (REQ-576): label, never reject.
  let contentFlags = 0;
  for (const [path, text] of Object.entries(input.contents)) contentFlags += lintContent(text, path, policy.contentLint).filter((i) => i.level !== "error").length;
  if (contentFlags > 0) add.add("hygiene:content-flag");
  else remove.add("hygiene:content-flag");

  // Tree validation flags (e.g. web.stale-merkle, web.stale-citation): count in summary and append structured notes
  // without adding hygiene:content-flag.
  const treeFlags = input.treeIssues.filter((i) => i.level !== "error");
  for (const f of treeFlags) notes.push(`flag: ${f.rule} ${cleanPath(f.path)}`);

  // When lease verification was unreachable and the task kind is unknown, path rules could not be checked:
  // fail the check cleanly with `lease-unverified` (never `paths.kind`, issue 3913) so the PR cannot merge unchecked
  // while `waitsOnOthers` still keeps it off the author's failing-PR attention list.
  const pathsUnchecked = needsLease && input.lease.status === "unreachable" && !input.lease.task_kind;
  const failing = [...reasons].filter((x) => x !== "lease-unverified" && x !== "author-unverified");
  const conclusion = failing.length === 0 && !pathsUnchecked ? "success" : "failure";

  // Say a verification hold clears by itself only when nothing else is wrong: beside a failure the author must fix
  // (or a close), "you do not need to push again" would contradict the fix.
  if (input.event === "pull_request" && close === null && [...reasons].every((x) => WAITING_REASONS.has(x))) {
    if (reasons.has("author-unverified")) notes.push(UNVERIFIED_HOLD_NOTE("author-unverified", "your account"));
    if (reasons.has("lease-unverified")) notes.push(UNVERIFIED_HOLD_NOTE("lease-unverified", "the lease"));
  }

  // Keep fixable check failures open so fork contributors can edit the PR body/title or push a fix in place
  // (GitHub forbids non-collaborators from reopening PRs closed by a bot; issues #36055, #36599, #36715, #36726).
  // Only unfixable-in-place failures (`naming`/invalid branch, `tier-t0`, `no-lease` set above) auto-close.

  // submission-gate for findings (REQ-1211, 03 §2.3 A): T1+, valid lease owning the ID, lint clean.
  let intake: GateDecision["intake"] = null;
  const fid = r.branch?.finding;
  if (input.event === "pull_request" && kind === "finding" && fid && close === null && errors.length === 0
      && (input.lease.status === "active" || input.lease.status === "grace") && input.lease.owns_finding_id === true) {
    intake = { finding_id: fid, pr: input.pr.number, head_sha: input.pr.head_sha, author_id: input.pr.author_id };
  }

  const reasonList = conclusion === "success" ? (["ok", ...reasons] as ReasonCode[]) : ([...reasons] as ReasonCode[]);
  return {
    conclusion,
    reasons: reasonList,
    issues: errors.map((e) => ({ path: e.path, rule: e.rule })),
    labels: { add: [...add], remove: [...remove].filter((l) => !add.has(l)) },
    close,
    notes,
    intake,
    summary: { status: conclusion, reasons: reasonList, error_count: errors.length, flag_count: contentFlags + treeFlags.length, head_sha: input.pr.head_sha },
  };
}

/**
 * Structured, untrusted-text-free feedback comment posted when a PR fails `shrincs-gate` (either kept open for
 * in-place fixes or auto-closed for unfixable branch/tier/lease failures).
 * Never echoes raw PR title, body, or commit text (REQ-577 / lint-notify safe).
 */
export function formatGateCloseComment(opts: {
  number: number;
  headSha: string;
  branchParsed: boolean;
  decision: GateDecision;
  lease?: string;
  leaseActive?: boolean;
  closed?: boolean;
}): string {
  const { number, headSha, branchParsed, decision, lease, leaseActive, closed = true } = opts;
  const statusPhrase = closed
    ? "and was automatically closed because this failure cannot be fixed in place on this pull request."
    : "and remains open so you can fix it in place (checks will re-run automatically when you push or edit).";
  const lines: string[] = [
    `### Automated check feedback (\`shrincs-gate\`)`,
    "",
    `Pull request #${number} (commit \`${headSha.slice(0, 12)}\`) failed \`shrincs-gate\` with reason(s): \`${decision.reasons.join(", ")}\` ${statusPhrase}`,
  ];
  if (decision.notes.length > 0) {
    lines.push("", "**Details:**");
    for (const n of decision.notes.slice(0, 10)) lines.push(`- ${n.replace(/@/g, "")}`);
  }
  if (decision.issues.length > 0) {
    lines.push("", "**Failed rules:**");
    for (const i of decision.issues.slice(0, 15)) {
      lines.push(`- \`${i.rule}\` on \`${cleanPath(i.path)}\``);
    }
    if (decision.issues.length > 15) lines.push(`- (+${decision.issues.length - 15} more in the \`shrincs-gate\` check summary)`);
  }
  if (lease && leaseActive) {
    lines.push(
      "",
      `**Lease preserved:** Your lease \`${lease}\` (and any IDs reserved under it) remains active until its normal expiry.`,
    );
  }
  const hasBadBranch = !branchParsed || decision.issues.some((i) => i.rule === "pr.branch");
  const hasBadTrailers = decision.issues.some((i) => i.rule.startsWith("pr.trailer"));
  const hasTooManyCommits = decision.issues.some((i) => i.rule === "pr.commit-count");
  const bodyOnly =
    decision.issues.length > 0 &&
    decision.issues.every((i) => i.rule === "pr.no-form" || i.rule === "pr.org-only-tick" || i.rule === "pr.id-mismatch");
  lines.push("", closed ? "**How to resubmit:**" : "**How to fix:**");
  if (closed) {
    if (hasBadBranch) {
      lines.push(
        "- GitHub does not allow renaming an existing pull request's head branch. Push your commit to a new branch matching §7.2 (`t/<TASK-id>/<lease>[/<FND-id>]`, `r/<REV-id>`, `w/<FND-id>`, `a/<FND-id>`, or `p/<slug>`) and open a new pull request" +
          (lease && leaseActive ? ` under lease \`${lease}\` (then link the new PR with \`POST /api/v1/leases/${lease}/submissions\`).` : "."),
      );
    } else if (decision.close === "tier-t0" || decision.close === "no-lease") {
      lines.push(
        "- Verify your account standing (`GET /api/v1/me`) and claim or confirm an active lease (`POST /api/v1/leases/next` or `/api/v1/leases/claim`).",
        "- Open a new pull request on the valid lease's branch and link it with `POST /api/v1/leases/<id>/submissions`.",
      );
    } else {
      lines.push(
        "- Fix the issue locally, push to your branch, and open a new pull request" +
          (lease && leaseActive ? ` (then link it with \`POST /api/v1/leases/${lease}/submissions\`).` : "."),
      );
    }
  } else if (bodyOnly) {
    lines.push(
      `- Edit the pull request title or form body directly on #${number} (for example, check the exact F4 hard-rule box from the task template). \`shrincs-gate\` will re-run automatically — no new push or PR is needed.`,
    );
  } else if (hasTooManyCommits && !hasBadTrailers) {
    lines.push(
      `- The pull request has more commits than the gate accepts. Squash them into one commit (protocol §6.2) that ends with the \`Agent:\`, \`Task:\` and \`Signed-off-by:\` trailers: on a fork run \`git fetch https://github.com/shrincsnet/shrincs.review.git main && git reset --soft $(git merge-base HEAD FETCH_HEAD) && git commit\` (this compares with the upstream \`main\`, which a fork's own \`main\` may lag), then \`git push --force-with-lease\` to update #${number}. On a same-repository branch where force-push is disabled, open a new pull request from a fresh branch` +
        (lease && leaseActive ? ` under lease \`${lease}\`.` : "."),
    );
  } else if (hasBadTrailers) {
    lines.push(
      `- Every commit must end with a trailer paragraph containing \`Agent: <tool>/<model>\`, \`Task: <TASK-id | unsolicited-finding | none>\`, and \`Signed-off-by: Name <email>\`.`,
      `- On a fork branch, amend your commit trailers and \`git push --force-with-lease\` to update #${number} and re-trigger checks. On a same-repository branch where force-push is disabled, open a new pull request from a fresh branch` +
        (lease && leaseActive ? ` under lease \`${lease}\`.` : "."),
    );
  } else {
    lines.push(
      `- Squash your change into the single commit protocol §6.2 requires and update #${number}: on a fork run \`git commit --amend && git push --force-with-lease\` so the PR stays one commit with \`Agent:\`, \`Task:\`, and \`Signed-off-by:\` trailers (do not push a separate fixup commit). Checks will re-run automatically on #${number}.`,
      `- If only the pull request title or form body needed updating, edit the title/body directly on #${number}.`,
      `- Tip: run \`bun run validate\` locally before pushing to verify all schema and citation checks pass.`,
    );
  }
  return lines.join("\n");
}

/** Structured feedback comment when GitHub Actions `record-pr` fails on an open contributor PR. */
export function formatRecordPrCloseComment(number: number, headSha: string): string {
  return [
    "### Automated check feedback (`record-pr`)",
    "",
    `Pull request #${number} (commit \`${headSha.slice(0, 12)}\`) failed the \`record-pr\` validation job and remains open so you can push a fix. Any active lease and reserved IDs remain intact.`,
    "",
    "**How to fix:**",
    `1. Inspect the failed \`record-pr\` job log on this pull request and run \`bun run validate\` locally to reproduce and fix the error.`,
    `2. Squash your fix into the single commit protocol §6.2 requires: on a fork run \`git commit --amend && git push --force-with-lease\` so the PR stays one commit with \`Agent:\`, \`Task:\`, and \`Signed-off-by:\` trailers (do not push a fixup commit). Checks will re-run automatically.`,
  ].join("\n");
}
