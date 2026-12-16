// Repo-wide validation: schemas, IDs, pins, typed links, cycles, required links, content and quote lints.
// Used by the CLI (REQ-565) and by the hygiene gate on a PR's merged tree.
import type { Designation } from "./auto-review.ts";
import { campaignById, validateCampaigns } from "./campaigns.ts";
import { recordContentSha256, validateKnowledgeWeb } from "./knowledge-web.ts";
import { checkPlainWriting, checkPlainWritingAll } from "./plain-writing.ts";
import { checkImplementerContext, type ImplementerContextIndex } from "./implementer-context.ts";
import { validateFollowUps } from "./follow-ups.ts";
import { activeException, validateGovernance } from "./governance.ts";
import { validateThroughput } from "./throughput.ts";
import { indexRepo } from "./graph.ts";
import { err, flag, type Issue } from "./issues.ts";
import { lintContent } from "./lint-content.ts";
import { lintQuotes, type QuotesPolicy } from "./lint-quotes.ts";
import { checkCycles, checkLinks, checkRequiredLinks } from "./links.ts";
import { loadRepo } from "./loader.ts";
import type { RecordCache } from "./record-cache.ts";
import type { PinFrontMatter, PinRef, RecordFile, RepoContent, Tier } from "./model.ts";
import { buildPinMap, checkBaselineCurrent, checkNodePinCitations, checkPinCitations } from "./pins.ts";
import { GENERATED_TASK_ID_FLOOR } from "./ids.ts";
import { loadPolicy, validatePointsPolicy, type Policy } from "./policy.ts";
import { nodeKindOf, validateRecord, type RecordKind } from "./schema.ts";

/**
 * Records created on or after this date (or declaring protocol_version >= 0.3.5) must carry `agent.guardrail_encountered`.
 * Uses 2026-12-16 for tree-wide date fallback so UTC+8..+14 contributors' already-queued 0.3.4 PRs submitted on 2026-12-14 UTC
 * with local `created: "2026-12-15"` do not fail merge groups, while `protocol_version >= 0.3.5` and `shrincs-gate` (`pr >= 24600`)
 * enforce disclosure immediately on all new PRs.
 */
export const GUARDRAIL_DISCLOSURE_FROM = "2026-12-16";

/**
 * Records created on or after this date (or declaring protocol_version >= 0.3.7) on a target that already has
 * earlier non-withdrawn findings or graveyard null-results must cite at least one prior record (`FND-*`, `GRV-*`, or
 * `COV-*`) on that target so new swarm work explicitly builds upon existing swarm knowledge.
 */
export const PRIOR_WORK_CITATION_FROM = "2026-12-17";

/** Parse MAJOR.MINOR.PATCH numerically and test whether `version >= min`. */
export function isProtocolAtLeast(version: unknown, min: string): boolean {
  if (typeof version !== "string") return false;
  const parse = (s: string): [number, number, number] | null => {
    const m = /^(\d+)\.(\d+)\.(\d+)$/.exec(s.trim());
    return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
  };
  const a = parse(version);
  const b = parse(min);
  if (!a || !b) return false;
  if (a[0] !== b[0]) return a[0] > b[0];
  if (a[1] !== b[1]) return a[1] > b[1];
  return a[2] >= b[2];
}

/**
 * Whether a record's agent declaration must carry `guardrail_encountered` (true | false): required on every record
 * created on or after `GUARDRAIL_DISCLOSURE_FROM` (`2026-12-15`) or declaring `protocol_version >= 0.3.5`.
 */
export function requiresGuardrailDisclosure(
  agent: { protocol_version?: unknown } | null | undefined,
  created: unknown,
): boolean {
  const futureDate = typeof created === "string" && /^\d{4}-\d{2}-\d{2}/.test(created) && created.slice(0, 10) >= GUARDRAIL_DISCLOSURE_FROM;
  return futureDate || isProtocolAtLeast(agent?.protocol_version, "0.3.5");
}

export function requiresPriorWorkCitation(
  agent: { protocol_version?: unknown } | null | undefined,
  created: unknown,
): boolean {
  const futureDate = typeof created === "string" && /^\d{4}-\d{2}-\d{2}/.test(created) && created.slice(0, 10) >= PRIOR_WORK_CITATION_FROM;
  return futureDate || isProtocolAtLeast(agent?.protocol_version, "0.3.7");
}

const PRIOR_RECORD_ID_RE = /\b(?:FND-\d{4,}|GRV-\d{4,}|COV-[A-Za-z0-9-]+)\b/g;
const SPECIFIC_ANCHOR_RE = /^(?:SPC|COD|CON|PRF)-/;
const FALLBACK_ANCHOR_RE = /^(?:IMP|PIN)-/;

export function extractMentionedPriorIds(data: Record<string, unknown> | null | undefined, body: string): string[] {
  const found = new Set<string>();
  const scan = (s: unknown) => {
    if (typeof s !== "string" || !s) return;
    for (const m of s.matchAll(PRIOR_RECORD_ID_RE)) found.add(m[0]);
  };
  if (data) {
    if (Array.isArray(data.links)) {
      for (const l of data.links) {
        if (l && typeof l === "object") {
          scan((l as { target?: unknown }).target);
          scan((l as { note?: unknown }).note);
        }
      }
    }
    for (const k of ["prior_art", "summary", "claim", "what_was_tried", "where_it_broke", "reusable_parts", "subject"]) {
      scan(data[k]);
    }
  }
  scan(body);
  return [...found];
}

export function recordTargetAnchors(data: Record<string, unknown> | null | undefined): string[] {
  if (!data) return [];
  const raw: string[] = [];
  if (Array.isArray(data.targets)) {
    for (const t of data.targets) if (typeof t === "string") raw.push(t);
  }
  if (typeof data.subject === "string") raw.push(data.subject);
  if (Array.isArray(data.links)) {
    for (const l of data.links) {
      if (!l || typeof l !== "object") continue;
      const lt = (l as { type?: unknown; target?: unknown }).type;
      const tgt = (l as { target?: unknown }).target;
      if (typeof tgt === "string" && (lt === "about" || lt === "refutes")) raw.push(tgt);
    }
  }
  const specific = [...new Set(raw.filter((t) => SPECIFIC_ANCHOR_RE.test(t)))];
  if (specific.length > 0) return specific;
  return [...new Set(raw.filter((t) => FALLBACK_ANCHOR_RE.test(t)))];
}

/**
 * Pre-cutoff 0.3.4 records already merged on `main` on 2026-12-14 UTC whose author's local-timezone clock wrote
 * `created: "2026-12-15"` (7ebc5ea1 PR #22705 at 2026-12-14T13:14:13Z; 01a679e3 PR #22938 at 2026-12-14T14:02:34Z).
 */
const GUARDRAIL_DISCLOSURE_PRE_CUTOFF_MERGED: ReadonlySet<string> = new Set(["GRV-017986", "GRV-018238"]);

/** Each loaded record with the schema kind it is validated against. */
export function recordsWithKinds(repo: RepoContent): [RecordKind, RecordFile<unknown>][] {
  const out: [RecordKind, RecordFile<unknown>][] = [];
  for (const p of repo.pins) out.push(["baseline-pin", p]);
  for (const t of repo.tasks) out.push(["task", t]);
  for (const b of repo.findings) {
    out.push(["finding", b.finding]);
    for (const r of b.reviews) out.push(["review", r]);
    for (const d of b.decisions) out.push(["decision", d]);
    if (b.withdrawal) out.push(["withdrawal", b.withdrawal]);
  }
  for (const r of repo.reviews) out.push(["review", r]);
  for (const d of repo.decisions) out.push(["decision", d]);
  for (const l of repo.leads) out.push(["lead", l]);
  for (const g of repo.graveyard) out.push(["graveyard", g]);
  for (const n of repo.nodes) {
    const k = nodeKindOf(n.path);
    if (k) out.push([k, n]);
  }
  for (const c of repo.coverage) out.push(["coverage", c]);
  for (const p of repo.people) out.push(["person", p]);
  return out;
}

/** Per-record validation issues already computed while loading (streamChecksWhileLoading). */
export interface PrecheckedRecord {
  schema: Issue[];
  content: Issue[];
  quotes: Issue[];
  subagents: Issue[];
  plainWriting?: Issue[];
  pinCitations?: Issue[];
  sha256?: string;
  webBody?: string;
  mentionedPriorIds?: string[];
}

const EMPTY_ISSUES: Issue[] = [];
const EMPTY_PRECHECKED: PrecheckedRecord = {
  schema: EMPTY_ISSUES,
  content: EMPTY_ISSUES,
  quotes: EMPTY_ISSUES,
  subagents: EMPTY_ISSUES,
  plainWriting: EMPTY_ISSUES,
  pinCitations: EMPTY_ISSUES,
};

/**
 * Strip front-matter fields that are only read by per-record checks (validateRecord, subagentFlags, plainWriting,
 * checkNodePinCitations) so cross-record checks keep only what they actually inspect. Must only be called after
 * per-record checks finish.
 */
export function compactFrontMatter(kind: RecordKind, raw: unknown): Record<string, unknown> {
  if (raw === null || typeof raw !== "object" || Array.isArray(raw)) return raw as Record<string, unknown>;
  if (kind === "person" || kind === "withdrawal") return {};
  if (kind === "baseline-pin") return raw as Record<string, unknown>;
  const d = raw as Record<string, unknown>;
  const out: Record<string, unknown> = {};
  const copy = (k: string) => {
    if (d[k] !== undefined) out[k] = d[k];
  };
  copy("id");
  copy("type");
  copy("baseline");
  if (Array.isArray(d.links)) {
    if (d.links.length > 0) {
      out.links = d.links.map((l) =>
        l && typeof l === "object" && !Array.isArray(l)
          ? { type: (l as Record<string, unknown>).type, target: (l as Record<string, unknown>).target }
          : l,
      );
    }
  } else copy("links");
  // checkNodePinCitations already ran during load; only `implementation` still needs `pins.length > 0` in checkRequiredLinks.
  if (kind === "implementation" && Array.isArray(d.pins) && d.pins.some((p) => p && typeof p === "object")) {
    out.pins = [{}];
  }
  // Guardrail disclosure check in validateContent inspects created and agent.{protocol_version,guardrail_encountered}.
  copy("created");
  if (d.agent && typeof d.agent === "object" && !Array.isArray(d.agent)) {
    const ag = d.agent as Record<string, unknown>;
    const ca: Record<string, unknown> = {};
    if (ag.operator_reviewed !== undefined) ca.operator_reviewed = ag.operator_reviewed;
    if (ag.protocol_version !== undefined) ca.protocol_version = ag.protocol_version;
    if (ag.guardrail_encountered !== undefined) ca.guardrail_encountered = ag.guardrail_encountered;
    out.agent = ca;
  }
  // follow-ups.ts inspects follow_ups on every non-withdrawal/non-person record (including disallowed kinds).
  if (d.follow_ups !== undefined) {
    out.follow_ups = d.follow_ups;
    copy("authors");
  }
  switch (kind) {
    case "task":
      copy("retired");
      copy("paused");
      copy("created");
      copy("title");
      copy("targets");
      copy("pins");
      copy("parent");
      copy("campaign");
      copy("follow_up_depth");
      copy("max_follow_up_depth");
      copy("follow_up_min");
      copy("follow_up_max");
      break;
    case "finding":
      copy("evidence_receipts");
      copy("review_round");
      copy("authors");
      copy("claimed_severity");
      copy("finding_type");
      copy("targets");
      copy("pins");
      copy("task");
      copy("lease");
      copy("created");
      copy("title");
      copy("claim");
      copy("misalignment_origin");
      break;
    case "review":
      copy("evidence_receipts");
      copy("subject");
      copy("review_round");
      copy("verdict");
      copy("duplicate_of");
      copy("severity_assessment");
      copy("reproduction");
      copy("authors");
      copy("agent");
      copy("human_confirmed");
      copy("created");
      copy("implementer_context");
      break;
    case "decision":
      copy("subject");
      copy("authors");
      copy("kind");
      copy("outcome");
      copy("verified_severity");
      copy("duplicate_of");
      copy("review_round_new");
      copy("created");
      break;
    case "lead":
      copy("state");
      copy("title");
      copy("hypothesis");
      copy("targets");
      copy("pins");
      copy("from_follow_ups");
      copy("resulting_tasks");
      copy("asker_credit");
      break;
    case "graveyard":
      copy("subject");
      copy("kind");
      copy("reason_code");
      copy("targets");
      copy("pins");
      copy("lease");
      copy("task");
      copy("promoted_to_finding");
      copy("created");
      break;
    case "web-digest":
    case "web-topic":
      copy("stratum");
      copy("targets");
      copy("themes");
      copy("inputs_merkle_root");
      copy("records");
      copy("digests");
      copy("cross_stratum_refs");
      copy("authors");
      copy("created");
      break;
    default:
      copy("pins");
      copy("targets");
      break;
  }
  return out;
}

/**
 * A loader `onRecord` hook that keeps memory bounded on a full validation: it runs every per-record check
 * (schema, content lint, quote lint, subagents, finding plain-writing, pin citations) as soon as each record is
 * parsed, drops its body, and compacts its front matter to only the fields cross-record checks read. Pass `results`
 * to validateContent as `prechecked`; the issues and their order are identical to validating the full loaded tree.
 */
function lintRecordContent(rec: RecordFile<unknown>, contentLint: Policy["contentLint"]): Issue[] {
  const out = lintContent(rec.body, rec.path, contentLint);
  const receipts = (rec.data as { evidence_receipts?: unknown } | undefined)?.evidence_receipts;
  if (Array.isArray(receipts)) {
    receipts.forEach((entry, i) => {
      if (!entry || typeof entry !== "object") return;
      const e = entry as { claim?: unknown; limitations?: unknown };
      const text = [typeof e.claim === "string" ? e.claim : "", typeof e.limitations === "string" ? e.limitations : ""].filter(Boolean).join("\n");
      if (text) out.push(...lintContent(text, rec.path, contentLint).map((x) => ({ ...x, message: `evidence_receipts[${i}]: ${x.message}` })));
    });
  }
  return out;
}

export function streamChecksWhileLoading(pins: PinFrontMatter[], policy: Policy) {
  const results = new WeakMap<RecordFile<unknown>, PrecheckedRecord>();
  const pinIssuesByPath = new Map<string, Issue[]>();
  const pinMap = buildPinMap(pins);
  const quotes = policy.quotes as unknown as QuotesPolicy;
  const onRecord = (rec: RecordFile<unknown>, kind: RecordKind | undefined) => {
    if (!kind) return;
    const d = rec.data as { created?: unknown; title?: unknown; baseline?: unknown; pins?: unknown } | undefined;
    const schema = validateRecord(kind, rec);
    const content = lintRecordContent(rec, policy.contentLint);
    const quoteIss = lintQuotes(rec.body, rec.path, pins, quotes);
    const subagents = subagentFlags(rec);
    const plainWriting =
      kind === "finding"
        ? checkPlainWriting(rec.path, String(d?.created ?? ""), typeof d?.title === "string" ? d.title : "", rec.body)
        : undefined;
    let pinCitations: Issue[] | undefined;
    if (kind !== "baseline-pin" && kind !== "person" && kind !== "withdrawal" && Array.isArray(d?.pins) && d.pins.length > 0) {
      const refs = d.pins.filter((x) => x && typeof x === "object") as PinRef[];
      pinCitations = checkNodePinCitations(rec.path, typeof d.baseline === "string" ? d.baseline : undefined, refs, pinMap);
      if (pinCitations.length > 0) pinIssuesByPath.set(rec.path, pinCitations);
    }
    const recSha = recordContentSha256(rec);
    const webBody = kind === "web-digest" || kind === "web-topic" ? rec.body : undefined;
    const rawData = rec.data && typeof rec.data === "object" ? (rec.data as Record<string, unknown>) : undefined;
    const agObj = rawData?.agent && typeof rawData.agent === "object" && !Array.isArray(rawData.agent) ? (rawData.agent as { protocol_version?: unknown }) : undefined;
    const mentionedPriorIds =
      (kind === "finding" || kind === "graveyard") && requiresPriorWorkCitation(agObj, rawData?.created)
        ? extractMentionedPriorIds(rawData, rec.body)
        : undefined;
    if (schema.length || content.length || quoteIss.length || subagents.length || (plainWriting && plainWriting.length) || (pinCitations && pinCitations.length) || webBody !== undefined || mentionedPriorIds !== undefined) {
      results.set(rec, {
        schema: schema.length ? schema : EMPTY_ISSUES,
        content: content.length ? content : EMPTY_ISSUES,
        quotes: quoteIss.length ? quoteIss : EMPTY_ISSUES,
        subagents: subagents.length ? subagents : EMPTY_ISSUES,
        plainWriting: plainWriting ? (plainWriting.length ? plainWriting : EMPTY_ISSUES) : undefined,
        pinCitations: pinCitations ? (pinCitations.length ? pinCitations : EMPTY_ISSUES) : EMPTY_ISSUES,
        sha256: recSha,
        webBody,
        mentionedPriorIds,
      });
    } else {
      results.set(rec, { ...EMPTY_PRECHECKED, sha256: recSha });
    }
    rec.body = "";
    rec.data = compactFrontMatter(kind, rec.data);
  };
  return { results, pinIssuesByPath, onRecord };
}

export interface ValidateOptions {
  implementerContext?: ImplementerContextIndex;
  /** Live effective tiers from the Task API (person id → Tier), overriding the governance-only fallback (issue 2890). */
  tiers?: ReadonlyMap<number, Tier>;
  /** Live auto-review designations from the Task API (object id → Designation), used by knowledge-web staleness checks. */
  designations?: ReadonlyMap<string, Designation>;
  /** Reuse parsed records and per-record check results between calls (a warm gate instance). Output is unchanged. */
  cache?: RecordCache;
  /** Per-record checks already run while loading, for records whose body/front matter were compacted (streamChecksWhileLoading). */
  prechecked?: WeakMap<RecordFile<unknown>, PrecheckedRecord>;
  /** Pin-citation issues already computed during streaming load (keyed by repo-relative path). */
  pinIssuesByPath?: ReadonlyMap<string, Issue[]>;
}

/** All checks over loaded content. Pure apart from `checkBaselineCurrent`'s directory probe. */
export function validateContent(repo: RepoContent, policy: Policy, opts: ValidateOptions = {}): Issue[] {
  const issues: Issue[] = [];
  const cache = opts.cache;
  const quotes = policy.quotes as unknown as QuotesPolicy;
  // With a cache, the pin list keeps its identity while every pin record does, so it can key the quote lint.
  const pins = cache ? cache.stableList("pins", repo.pins.map((p) => p.data)) : repo.pins.map((p) => p.data);
  // Policy sections key the cached checks by content, so a reloaded but unchanged policy still hits.
  const contentKey = cache ? JSON.stringify(policy.contentLint ?? null) : "";
  const quotesKey = cache ? JSON.stringify(quotes ?? null) : "";
  const allRecords = recordsWithKinds(repo);
  for (const [kind, rec] of allRecords) {
    const done = opts.prechecked?.get(rec);
    if (done) {
      issues.push(...done.schema, ...done.content, ...done.quotes);
      continue;
    }
    if (cache) {
      // Per-record checks read only the record and these inputs (records from the cache are frozen and shared).
      issues.push(...cache.checksOf(`schema:${kind}`, rec, [], () => validateRecord(kind, rec)));
      issues.push(...cache.checksOf("content", rec, [contentKey], () => lintRecordContent(rec, policy.contentLint)));
      issues.push(...cache.checksOf("quotes", rec, [pins, quotesKey], () => lintQuotes(rec.body, rec.path, pins, quotes)));
      continue;
    }
    issues.push(...validateRecord(kind, rec));
    issues.push(...lintRecordContent(rec, policy.contentLint));
    issues.push(...lintQuotes(rec.body, rec.path, pins, quotes));
  }
  for (const [kind, rec] of allRecords) {
    if (kind === "person" || kind === "withdrawal") continue;
    const d = rec.data as { id?: unknown; created?: unknown; agent?: unknown } | undefined;
    const ag = d?.agent && typeof d.agent === "object" && !Array.isArray(d.agent) ? (d.agent as Record<string, unknown>) : undefined;
    if (!ag) continue;
    if (typeof d?.id === "string" && GUARDRAIL_DISCLOSURE_PRE_CUTOFF_MERGED.has(d.id) && !isProtocolAtLeast(ag.protocol_version, "0.3.5")) {
      continue;
    }
    if (requiresGuardrailDisclosure(ag, d?.created) && typeof ag.guardrail_encountered !== "boolean") {
      issues.push(err(rec.path, "agent.guardrail_encountered.required", "agent.guardrail_encountered (true | false) is required from protocol 0.3.5 / 2026-12-15"));
    }
  }
  const campaignsById = campaignById(repo.campaigns);
  for (const t of repo.tasks) {
    const n = /^TASK-(\d+)$/.exec(String(t.data.id ?? ""));
    if (n && Number(n[1]) > GENERATED_TASK_ID_FLOOR) {
      issues.push(err(t.path, "task.id-range", `task IDs above TASK-${GENERATED_TASK_ID_FLOOR} are reserved for tasks the Task API generates`));
    }
    if (typeof t.data.campaign === "string" && !campaignsById.has(t.data.campaign)) {
      issues.push(err(t.path, "task.campaign-unknown", `campaign "${t.data.campaign}" has no manifest at campaigns/${t.data.campaign}/campaign.yaml`));
    }
    if (typeof t.data.follow_up_min === "number" && typeof t.data.follow_up_max === "number" && t.data.follow_up_min > t.data.follow_up_max) {
      issues.push(err(t.path, "task.follow-up-bounds", `follow_up_min (${t.data.follow_up_min}) exceeds follow_up_max (${t.data.follow_up_max})`));
    }
    if (typeof t.data.follow_up_depth === "number" && typeof t.data.max_follow_up_depth === "number" && t.data.follow_up_depth > t.data.max_follow_up_depth) {
      issues.push(err(t.path, "task.follow-up-depth", `follow_up_depth (${t.data.follow_up_depth}) exceeds max_follow_up_depth (${t.data.max_follow_up_depth})`));
    }
  }
  // Non-finding reviews/decisions must not sit at the top level for findings (§3 REV-, DEC-).
  // Authoritative DEC-* decisions may only be authored by roster maintainers (REQ-701 / governance).
  const maintainerIds = new Set(repo.governance.maintainers.map((m) => m.id));
  const checkDecisionAuthor = (d: RecordFile<{ authors?: unknown }>) => {
    const authors = Array.isArray(d.data.authors) ? d.data.authors : [];
    if (authors.length === 0 || !authors.every((a) => typeof a === "number" && maintainerIds.has(a))) {
      issues.push(err(d.path, "decision.maintainer-author", "decision records must be authored only by maintainers in governance/maintainers.yaml"));
    }
  };
  for (const d of repo.decisions) {
    if (typeof d.data.subject === "string" && d.data.subject.startsWith("FND-")) {
      issues.push(err(d.path, "decision.subject-dir", "finding decisions live in findings/<FND-id>/decisions/"));
    }
    checkDecisionAuthor(d);
  }
  for (const b of repo.findings) {
    for (const d of b.decisions) checkDecisionAuthor(d);
    for (const rec of [b.finding, ...b.reviews]) {
      if (!Array.isArray(rec.data.evidence_receipts)) continue;
      for (const [i, receipt] of rec.data.evidence_receipts.entries()) {
        if (typeof receipt?.evidence_path === "string" && !b.evidence.includes(receipt.evidence_path)) {
          issues.push(err(rec.path, "receipt.missing-file", `evidence_receipts[${i}].evidence_path is missing from this finding`));
        }
      }
    }
  }
  // OQ-15 (§3.4.2): high/critical claims by a T1 finder need operator_reviewed: yes. Live API effective tiers
  // (`opts.tiers`) take precedence so computed T2/T3 finders are not blocked (issue 2890); otherwise maintainers are
  // T3 and active governance eligibility exceptions apply (default T1; expired exceptions fall back, ADR 0019).
  // A live T0 is treated like T1 here: only T2 and above lift the requirement.
  const today = new Date();
  const tierOf = new Map(repo.governance.exceptions.filter((t) => activeException(repo.governance, t.id, today) === t).map((t) => [t.id, t.tier]));
  for (const b of repo.findings) {
    const f = b.finding.data;
    const finder = f.authors?.[0];
    const finderTier = finder === undefined ? undefined : (opts.tiers?.get(finder) ?? (maintainerIds.has(finder) ? "T3" : tierOf.get(finder)) ?? "T1");
    if ((f.claimed_severity === "high" || f.claimed_severity === "critical") && (finderTier === "T1" || finderTier === "T0") && f.agent?.operator_reviewed !== true) {
      issues.push(err(b.finding.path, "finding.operator-review", "high/critical claims by a T1 finder need agent.operator_reviewed: true (OQ-15)"));
    }
  }
  for (const [, rec] of allRecords) issues.push(...(opts.prechecked?.get(rec)?.subagents ?? subagentFlags(rec)));
  if (opts.prechecked) {
    for (const b of repo.findings) {
      const done = opts.prechecked.get(b.finding)?.plainWriting;
      if (done) issues.push(...done);
      else {
        const f = b.finding.data as { created?: unknown; title?: unknown };
        issues.push(...checkPlainWriting(b.finding.path, String(f.created ?? ""), typeof f.title === "string" ? f.title : "", b.finding.body));
      }
    }
  } else {
    issues.push(...checkPlainWritingAll(repo));
  }
  issues.push(...validateGovernance(repo.governance));
  issues.push(...validateCampaigns(repo.campaigns, repo.pins));
  issues.push(...validatePointsPolicy(policy));
  issues.push(...validateThroughput(policy, repo.governance));
  issues.push(...checkBaselineCurrent(repo));
  const index = indexRepo(repo);
  issues.push(...index.issues);
  if (opts.pinIssuesByPath) {
    for (const n of index.nodes.values()) {
      if (n.type === "baseline-pin") continue;
      const pinIss = opts.pinIssuesByPath.get(n.path);
      if (pinIss) issues.push(...pinIss);
    }
  } else {
    issues.push(...checkPinCitations(repo, index));
  }
  {
    const { issues: linkIssues, links } = checkLinks(index, policy);
    issues.push(...linkIssues);
    issues.push(...checkCycles(links, policy, index));
    issues.push(...checkRequiredLinks(index, links));
  }
  issues.push(...validateFollowUps(repo, policy, index, opts.cache, opts.tiers));
  issues.push(...checkImplementerContext(repo, opts.implementerContext));
  const designation = opts.designations ? (id: string) => opts.designations!.get(id) : undefined;
  let streamOpts: {
    shaByPath?: Map<string, string>;
    webBodyByPath?: Map<string, string>;
    designation?: (id: string) => Designation | undefined;
  } | undefined;
  if (opts.prechecked) {
    const shaByPath = new Map<string, string>();
    const webBodyByPath = new Map<string, string>();
    for (const [, rec] of allRecords) {
      const done = opts.prechecked.get(rec);
      if (done?.sha256) shaByPath.set(rec.path, done.sha256);
      if (done?.webBody !== undefined) webBodyByPath.set(rec.path, done.webBody);
    }
    streamOpts = { shaByPath, webBodyByPath, designation };
  } else if (designation) {
    streamOpts = { designation };
  }
  issues.push(...validateKnowledgeWeb(repo, policy, streamOpts));
  issues.push(...checkPriorWorkCitations(repo, opts.prechecked));
  return issues;
}

interface PriorAnchorEntry {
  id: string;
  kind: "finding" | "graveyard" | "coverage";
  date: string;
  seq: number;
  lease: string | null;
}

export function prefixOfRecordId(id: string): string {
  const idx = id.indexOf("-");
  return idx > 0 ? id.slice(0, idx) : id;
}

export function seqOfRecordId(id: string): number {
  const m = /-(\d+)$/.exec(id);
  return m ? Number(m[1]) : Number.MAX_SAFE_INTEGER;
}

function allAnchorsForIndex(data: Record<string, unknown>): string[] {
  const out = new Set<string>();
  if (Array.isArray(data.targets)) for (const t of data.targets) if (typeof t === "string" && (SPECIFIC_ANCHOR_RE.test(t) || FALLBACK_ANCHOR_RE.test(t))) out.add(t);
  if (typeof data.subject === "string" && (SPECIFIC_ANCHOR_RE.test(data.subject) || FALLBACK_ANCHOR_RE.test(data.subject))) out.add(data.subject);
  if (Array.isArray(data.links)) {
    for (const l of data.links) {
      if (!l || typeof l !== "object") continue;
      const lt = (l as { type?: unknown }).type;
      const tgt = (l as { target?: unknown }).target;
      if (typeof tgt === "string" && (lt === "about" || lt === "refutes") && (SPECIFIC_ANCHOR_RE.test(tgt) || FALLBACK_ANCHOR_RE.test(tgt))) out.add(tgt);
    }
  }
  return [...out];
}

/**
 * Enforce that new findings and graveyard records (protocol >= 0.3.7 or created >= PRIOR_WORK_CITATION_FROM) targeting
 * an anchor that already has strictly earlier non-withdrawn findings or graveyard null-results cite at least one prior
 * record (`FND-*`, `GRV-*`, or `COV-*`) on that target so swarm submissions build on existing known knowledge.
 */
export function checkPriorWorkCitations(
  repo: RepoContent,
  prechecked?: WeakMap<RecordFile<unknown>, PrecheckedRecord>,
): Issue[] {
  const candidates: { kind: "finding" | "graveyard"; rec: RecordFile<unknown> }[] = [];
  for (const b of repo.findings) {
    if (b.withdrawal) continue;
    const d = b.finding.data as unknown as Record<string, unknown>;
    const ag = d.agent && typeof d.agent === "object" && !Array.isArray(d.agent) ? (d.agent as { protocol_version?: unknown }) : undefined;
    if (requiresPriorWorkCitation(ag, d.created)) candidates.push({ kind: "finding", rec: b.finding });
  }
  for (const g of repo.graveyard) {
    const d = g.data as unknown as Record<string, unknown>;
    const ag = d.agent && typeof d.agent === "object" && !Array.isArray(d.agent) ? (d.agent as { protocol_version?: unknown }) : undefined;
    if (requiresPriorWorkCitation(ag, d.created)) candidates.push({ kind: "graveyard", rec: g });
  }
  if (candidates.length === 0) return [];

  const byAnchor = new Map<string, PriorAnchorEntry[]>();
  const addEntry = (data: Record<string, unknown>, kind: PriorAnchorEntry["kind"]) => {
    const id = typeof data.id === "string" ? data.id : "";
    if (!id) return;
    const date = typeof data.created === "string" ? data.created.slice(0, 10) : "";
    const lease = typeof data.lease === "string" && data.lease ? data.lease : null;
    const entry: PriorAnchorEntry = { id, kind, date, seq: seqOfRecordId(id), lease };
    for (const a of allAnchorsForIndex(data)) {
      let arr = byAnchor.get(a);
      if (!arr) {
        arr = [];
        byAnchor.set(a, arr);
      }
      arr.push(entry);
    }
  };
  for (const b of repo.findings) {
    if (!b.withdrawal) addEntry(b.finding.data as unknown as Record<string, unknown>, "finding");
  }
  for (const g of repo.graveyard) addEntry(g.data as unknown as Record<string, unknown>, "graveyard");
  for (const c of repo.coverage) addEntry(c.data as unknown as Record<string, unknown>, "coverage");

  const issues: Issue[] = [];
  for (const { kind, rec } of candidates) {
    const d = rec.data as Record<string, unknown>;
    const id = typeof d.id === "string" ? d.id : "";
    const anchors = recordTargetAnchors(d);
    if (anchors.length === 0) continue;
    const recDate = typeof d.created === "string" ? d.created.slice(0, 10) : "";
    const recPrefix = prefixOfRecordId(id);
    const recSeq = seqOfRecordId(id);
    const recLease = typeof d.lease === "string" && d.lease ? d.lease : null;

    const priorOlderDayIds = new Set<string>();
    const priorSameDayIds = new Set<string>();
    const priorAcceptableIds = new Set<string>();
    let firstOlderAnchor: string | null = null;
    let firstSameDayAnchor: string | null = null;
    for (const a of anchors) {
      for (const e of byAnchor.get(a) ?? []) {
        if (e.id === id) continue;
        if (recLease && e.lease === recLease) continue;
        const isOlderDay = Boolean(e.date && recDate && e.date < recDate);
        const sameDay = Boolean(e.date && recDate && e.date === recDate);
        const samePrefix = prefixOfRecordId(e.id) === recPrefix;
        const isSameDayEarlierSeq = sameDay && samePrefix && e.seq < recSeq;
        const isSameDayCrossPrefix = sameDay && !samePrefix;
        if (!isOlderDay && !isSameDayEarlierSeq && !isSameDayCrossPrefix) continue;
        priorAcceptableIds.add(e.id);
        if (e.kind === "finding" || e.kind === "graveyard") {
          if (isOlderDay) {
            priorOlderDayIds.add(e.id);
            firstOlderAnchor ??= a;
          } else if (isSameDayEarlierSeq) {
            priorSameDayIds.add(e.id);
            firstSameDayAnchor ??= a;
          }
        }
      }
    }
    if (priorOlderDayIds.size === 0 && priorSameDayIds.size === 0) continue;

    const mentioned = prechecked?.get(rec)?.mentionedPriorIds ?? extractMentionedPriorIds(d, rec.body);
    const citedAny = mentioned.some((m) => m !== id && priorAcceptableIds.has(m));
    if (!citedAny) {
      const strictOlder = priorOlderDayIds.size > 0;
      const examples = [...(strictOlder ? priorOlderDayIds : priorSameDayIds)].slice(0, 5);
      const anchor = (strictOlder ? firstOlderAnchor : firstSameDayAnchor) ?? anchors[0];
      const where = kind === "finding" ? "front-matter links (type cites or refines) or prior_art" : "front-matter links (type cites or refines) or the graveyard summary/body";
      const issueFn = strictOlder ? err : flag;
      issues.push(
        issueFn(
          rec.path,
          "prior-work.citation-required",
          `target ${anchor} already has prior swarm records (${examples.join(", ")}); cite at least one in ${where} and state how your check extends or differs from it (keep project IDs out of a finding's first four plain-writing sections)`,
        ),
      );
    }
  }
  return issues;
}

/**
 * Protocol 6.5 (ADR 0024): every model listed in `agent.subagents` gets a Method entry in the body saying what it
 * checked and whether the declaring agent verified or overruled it. Matching free text is fuzzy, so a model name
 * missing from the body only raises a flag (a label), never a CI failure.
 */
export function checkSubagentsDescribed(repo: RepoContent, prechecked?: WeakMap<RecordFile<unknown>, PrecheckedRecord>): Issue[] {
  const out: Issue[] = [];
  for (const [, rec] of recordsWithKinds(repo)) out.push(...(prechecked?.get(rec)?.subagents ?? subagentFlags(rec)));
  return out;
}

/** checkSubagentsDescribed for one record. */
function subagentFlags(rec: RecordFile<unknown>): Issue[] {
  const subs = (rec.data as { agent?: { subagents?: unknown } } | undefined)?.agent?.subagents;
  if (!Array.isArray(subs)) return [];
  const out: Issue[] = [];
  const body = rec.body.toLowerCase();
  for (const s of subs) {
    const model = (s as { model?: unknown } | null)?.model;
    if (typeof model !== "string" || model.trim() === "") continue; // the schema reports it
    // A routed ID (`openai/gpt-6.1-sol`) counts as mentioned when its last segment is.
    const full = model.trim().toLowerCase();
    const last = full.split("/").filter(Boolean).pop() ?? full;
    if (!body.includes(full) && !body.includes(last)) {
      out.push(flag(rec.path, "agent.subagent-undescribed", `subagent model "${model}" is not mentioned in the body: say what it checked and whether you verified or overruled it (protocol 6.5)`));
    }
  }
  return out;
}

/** Load policy and repo from disk and validate. Malformed files are reported, not thrown. */
export function validateRepo(root: string, opts: ValidateOptions = {}): { repo: RepoContent; issues: Issue[] } {
  const issues: Issue[] = [];
  const policy = loadPolicy(root);
  const repo = loadRepo(root, issues);
  issues.push(...validateContent(repo, policy, opts));
  return { repo, issues };
}
