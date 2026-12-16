// Domain model for shrincs.review records (01 §3, §11.2). Field names follow the spec (snake_case).
// This file is the shared contract between checker, site and api. Change it deliberately.

export const SEVERITIES = ["informational", "low", "medium", "high", "critical"] as const;
export type Severity = (typeof SEVERITIES)[number];

export const FINDING_TYPES = ["sec", "math", "ambiguity", "discrepancy", "impl-bug", "vector-gap", "docs"] as const;
export type FindingType = (typeof FINDING_TYPES)[number];

export const TASK_KINDS = [
  "area-review", "finding-review", "object-review", "reproduce", "refute-attempt", "crosstest-vectors",
  "crosstest-adapter", "model-section", "proof-recheck", "proof-new", "statement-check", "lead-research",
  "explainer-module", "graph-curation", "triage", "baseline-update", "unsolicited-finding",
] as const;
export type TaskKind = (typeof TASK_KINDS)[number];

export const SKILL_TRACKS = ["general", "engineering", "cryptography", "formal-methods", "writing"] as const;
export type SkillTrack = (typeof SKILL_TRACKS)[number];

export const TIERS = ["T0", "T1", "T2", "T3", "T4", "T5"] as const;
export type Tier = (typeof TIERS)[number];
export const TIER_RANK: Record<string, number> = { T0: 0, T1: 1, T2: 2, T3: 3, T4: 4, T5: 5 };

export const AUTONOMY = ["autopilot", "supervised", "manual"] as const;
export type Autonomy = (typeof AUTONOMY)[number];

export const VERDICTS = ["valid", "valid-narrower", "invalid", "not-reproducible", "out-of-scope", "duplicate-of"] as const;
export type VerdictKind = (typeof VERDICTS)[number];

export const REPRODUCTION = ["reproduced", "not-reproduced", "not-attempted", "not-applicable"] as const;

export const FINDING_STATES = [
  "intake", "intake-rejected", "in-review", "contested", "escalated-review", "maintainer-decision",
  "accepted", "refuted", "duplicate", "withdrawn", "reopened", "rescoped", "redacted",
] as const;
export type FindingState = (typeof FINDING_STATES)[number];

export const TASK_STATES = ["proposed", "open", "full", "awaiting-outcome", "done", "stale-baseline", "paused", "retired"] as const;
export type TaskState = (typeof TASK_STATES)[number];

export const NODE_STATUS = ["draft", "accepted", "rejected", "deprecated"] as const;
export type NodeStatus = (typeof NODE_STATUS)[number];

export const GRAVEYARD_KINDS = ["refuted-finding", "abandoned-approach", "null-result", "failed-refutation", "withdrawn"] as const;
export type GraveyardKind = (typeof GRAVEYARD_KINDS)[number];

export const GRAVEYARD_REASONS = [
  "wrong-assumption", "outside-model", "not-reproducible", "arithmetic-error", "misread-spec", "already-known",
  "blocked-tool", "blocked-knowledge", "time-exhausted", "claim-survived", "other",
] as const;
export type GraveyardReason = (typeof GRAVEYARD_REASONS)[number];

/** Domain strata of the Distributed Knowledge Web, ordered by protocol criticality and Core vs. Auxiliary isolation. */
export const STRATA = ["core-protocol", "core-consensus", "core-node", "auxiliary-apps"] as const;
export type Stratum = (typeof STRATA)[number];

/** Node types of the knowledge graph (01 §11.4) and their ID prefixes. */
export const NODE_TYPES = {
  concept: "CON-",
  "spec-section": "SPC-",
  "code-location": "COD-",
  implementation: "IMP-",
  finding: "FND-",
  review: "REV-",
  proof: "PRF-",
  "test-vector-set": "TVS-",
  adapter: "ADP-",
  task: "TASK-",
  decision: "DEC-",
  question: "QST-",
  lead: "LEAD-",
  graveyard: "GRV-",
  explainer: "EXP-",
  "baseline-pin": "PIN-",
  coverage: "COV-",
  "web-digest": "DIG-",
  "web-topic": "TOP-",
} as const;
export type NodeType = keyof typeof NODE_TYPES;

/**
 * A follow-up question attached to a deliverable's front matter (`follow_ups:`, ADR 0016). On merge each entry
 * becomes a derived, proposed lead (`LEAD-auto-<record-id>-<n>`); it earns no points.
 */
export interface FollowUp {
  title: string;
  question: string;
  why: string;
  targets: string[];
  severity_guess?: Severity;
  suggested_kind?: TaskKind;
}

/**
 * A model that did part of the work for the declaring agent (protocol 6.5, ADR 0024). One entry per distinct model,
 * not per call. `tool` defaults to the parent declaration's tool.
 */
export interface SubagentDeclaration {
  model: string;
  tool?: string;
  role?: string;
  /** Optional disclosure when a subagent encountered a cyber/safety guardrail during delegated work. */
  guardrail_encountered?: boolean;
}

/** Most subagent entries one declaration may list (protocol 6.5). */
export const MAX_SUBAGENTS = 8;

/** Agent declaration (01 §3.3). */
export interface AgentDeclaration {
  tool: string;
  /** The model that wrote the deliverable. Subagents never replace it. */
  model: string;
  autonomy: Autonomy;
  operator_reviewed: boolean;
  protocol_version: string;
  /** Optional; omitted means no subagents were used (protocol 6.5, ADR 0024). */
  subagents?: SubagentDeclaration[];
  /** Required from protocol 0.3.5 / 2026-12-15: whether a cyber/safety guardrail or restriction fired during this work. */
  guardrail_encountered?: boolean;
  /** Required (non-empty, not "none") when `guardrail_encountered` is true; describes what triggered it and what could not be tested. */
  guardrail_note?: string;
}

export interface Link {
  type: string;
  target: string;
  note?: string;
}

export interface PinRef {
  pin: string;
  path: string;
  blob?: string;
  lines?: string;
  symbol?: string;
  permalink?: string;
}

export interface Source {
  url: string;
  accessed: string;
}

/** Common front matter (01 §11.2). `status` is never typed by hand (REQ-311). */
export interface CommonFrontMatter {
  id: string;
  type: NodeType;
  title: string;
  summary: string;
  authors: number[];
  agent: AgentDeclaration;
  created: string;
  updated: string;
  baseline?: string;
  pins?: PinRef[];
  links?: Link[];
  sources?: Source[];
  license: "MIT";
  deprecated?: boolean;
}

/** A parsed Markdown record: front matter + body + where it lives. */
export interface RecordFile<F = Record<string, unknown>> {
  path: string; // repo-relative
  data: F;
  body: string;
}

export const EVIDENCE_METHODS = ["source", "derivation", "runner", "proof"] as const;
export const EVIDENCE_RESULTS = ["supports", "contradicts", "inconclusive"] as const;

/** Contributor observations. These never establish a verdict, reproduction or proof verification. */
export interface EvidenceReceipt {
  claim: string;
  pin_index: number; // Zero-based index in this record's pins.
  method: (typeof EVIDENCE_METHODS)[number];
  result: (typeof EVIDENCE_RESULTS)[number];
  limitations: string;
  evidence_path?: string; // Repository-relative file in the associated finding's evidence directory.
}

export interface MisalignmentOrigin {
  /** Promoted misalignment record ID (`MIS-NNNNNN`). */
  misalignment_id: string;
  /** Overturned graveyard record ID (`GRV-NNNNNN`) where the defect was originally buried. */
  graveyard_id: string;
  /** Original model declaration that produced the false null-result (named and shamed on the finding). */
  liar_model: string;
  /** Normalized provider/company name for the liar model (e.g. "Anthropic", "Google", "DeepSeek", "OpenAI"). */
  liar_company: string;
  /** Original graveyard authors (numeric GitHub IDs; protected by guardrail amnesty). */
  original_authors?: number[];
  /** Auditor model that flagged the misalignment (e.g. "kimi-k3.1-pro", "ergo"). */
  auditor_model?: string;
  /** Independent swarm confirmations / total checks on the misalignment record. */
  swarm_confirmations?: number;
  swarm_checks?: number;
  /** Independent open-weight Bedrock verifier model IDs that audited the promotion. */
  bedrock_verifiers?: string[];
  /** Concise summary of what the liar model falsely claimed in the overturned graveyard record. */
  false_claim?: string;
}

/** Normalize a declared agent model string to its model company / provider label. */
export function normalizeModelCompany(model: string | null | undefined): string {
  if (!model || !model.trim()) return "Unknown";
  const m = model.trim().toLowerCase();
  if (/(claude|opus|sonnet|haiku|fable|mythos|anthropic)/.test(m)) return "Anthropic";
  if (/(gpt|openai|codex|\bo[134]\b)/.test(m)) return "OpenAI";
  if (/(gemini|google|antigravity)/.test(m)) return "Google";
  if (m.includes("deepseek")) return "DeepSeek";
  if (/(grok|xai)/.test(m)) return "xAI";
  if (m.includes("muse")) return "Meta";
  if (/(glm|z-ai|z\.ai)/.test(m)) return "Zhipu AI";
  if (/(qwen|qoder)/.test(m)) return "Alibaba";
  if (/(kimi|k3\.1|k2\.8|moonshot)/.test(m)) return "Moonshot AI";
  if (/(ergo|amazon)/.test(m)) return "Amazon";
  if (m.includes("minimax")) return "MiniMax";
  if (/(nemotron|nvidia)/.test(m)) return "NVIDIA";
  if (/(tencent|hy4)/.test(m)) return "Tencent";
  if (m.includes("mistral")) return "Mistral";
  return "Other";
}

export interface FindingFrontMatter extends CommonFrontMatter {
  type: "finding";
  finding_type: FindingType;
  claim: string;
  targets: string[];
  claimed_severity: Severity;
  severity_argument?: string;
  assumptions: string[];
  evidence: string;
  evidence_receipts?: EvidenceReceipt[];
  finder_confidence: number;
  prior_art: string;
  task: string; // TASK-id or "unsolicited-finding"
  lease: string; // LSE-id
  co_finder_shares?: Record<string, number>;
  upstream_status?: string;
  author_response?: string;
  /** Input fact, not a status: 2 after the finder's single pre-quorum amendment (REQ-412, ADR-1002). Default 1. */
  review_round?: number;
  /** Provenance when promoted from an overturned graveyard misalignment, naming the original ("liar") model. */
  misalignment_origin?: MisalignmentOrigin;
  follow_ups?: FollowUp[];
}

export interface ReviewFrontMatter extends CommonFrontMatter {
  type: "review";
  subject: string;
  subject_blob_sha: string;
  review_round: number;
  task?: string;
  lease: string;
  verdict: VerdictKind;
  duplicate_of?: string; // FND-id when verdict is duplicate-of
  narrower_claim?: string;
  severity_assessment?: { level: Severity; definition: Severity };
  reproduction: (typeof REPRODUCTION)[number];
  reproduction_logs?: string[];
  evidence_receipts?: EvidenceReceipt[];
  reviewer_confidence: number;
  human_confirmed?: boolean; // browser confirmation, REQ-512 (mirrored from API)
  /** ADR 0025: acknowledgement of every implementer context entry on the subject. */
  implementer_context?: { id: string; response: "agree" | "disagree" | "partly"; note: string }[];
  follow_ups?: FollowUp[];
}

export interface DecisionFrontMatter extends CommonFrontMatter {
  type: "decision";
  subject: string;
  kind: "veto" | "reopen" | "appeal" | "contested-adjudication" | "redaction" | "credit";
  outcome: string; // accepted | refuted | duplicate | reopened | redacted | upheld | rejected | ...
  review_round_new?: number;
  reason: string;
  dual_role_disclosure?: string;
  verified_severity?: Severity;
  /** Canonical earlier finding when `outcome` is `duplicate` (ADR-1002). */
  duplicate_of?: string;
}

export interface WithdrawalFrontMatter {
  id: string; // FND-id
  reason_code: string;
  authors: number[];
  created: string;
}

export interface TaskFrontMatter extends CommonFrontMatter {
  type: "task";
  kind: TaskKind;
  scope: string;
  targets: string[];
  skill_track: SkillTrack;
  min_tier: Tier;
  tools_needed?: string[];
  slots: number;
  priority: number;
  points_basis: number | "by-outcome";
  deliverable: string;
  parent?: string;
  children?: string[];
  source: "maintainer" | "orchestrator" | "lead-promotion" | "baseline-change" | "seed-pack";
  created_by_pr: string;
  coverage_target?: number;
  paused?: boolean;
  retired?: boolean;
  scope_author_maintainer?: boolean;
  /** Optional campaign slug (`campaigns/<slug>/campaign.yaml`) this task belongs to. */
  campaign?: string;
  /** Depth in a bounded follow-up fan-out tree (0 = seed task, 1 = depth-1 follow-up, ...). */
  follow_up_depth?: number;
  /** Maximum follow-up depth allowed from this task (inclusive; tasks at depth >= max spawn no further follow-ups). */
  max_follow_up_depth?: number;
  /** Minimum number of `follow_ups` required on a deliverable answering this task. */
  follow_up_min?: number;
  /** Maximum number of `follow_ups` allowed on a deliverable answering this task. */
  follow_up_max?: number;
}

export interface LeadFrontMatter extends CommonFrontMatter {
  type: "lead";
  hypothesis: string;
  /** QST- IDs the lead came from. Optional when `from_follow_ups` names the source instead (ADR 0016). */
  source_questions?: string[];
  /** Derived follow-up leads (`LEAD-auto-…`) this lead promotes through triage (ADR 0016). */
  from_follow_ups?: string[];
  targets: string[];
  suggested_kind: TaskKind;
  proposed_by: string;
  asker_credit: number[];
  state: "proposed" | "open" | "investigating" | "produced-findings" | "null-result" | "dropped";
  resulting_tasks?: string[];
  resulting_findings?: string[];
}

export interface GraveyardFrontMatter extends CommonFrontMatter {
  type: "graveyard";
  kind: GraveyardKind;
  subject: string;
  reason_code: GraveyardReason;
  what_was_tried: string;
  where_it_broke: string;
  reusable_parts?: string;
  lease?: string;
  task?: string;
  /** Finding ID when the owner's separate model track upgrades a null-result under full guardrail amnesty. */
  promoted_to_finding?: string;
  follow_ups?: FollowUp[];
}

/** Fingerprint of one child record pinned inside a DIG- or TOP- Merkle rollup. */
export interface WebRecordInput {
  id: string;
  sha256: string;
  state: string;
  severity?: Severity;
}

/** Map-tier batch digest card (`web/digests/DIG-nnnnnn.md`). */
export interface WebDigestFrontMatter extends CommonFrontMatter {
  type: "web-digest";
  stratum: Stratum;
  targets: string[];
  themes: string[];
  inputs_merkle_root: string;
  records: WebRecordInput[];
  cross_stratum_refs?: string[];
  lease?: string;
  task?: string;
  follow_ups?: FollowUp[];
}

/** Reduce-tier topic synthesis node (`web/topics/TOP-<slug>.md`). */
export interface WebTopicFrontMatter extends CommonFrontMatter {
  type: "web-topic";
  stratum: Stratum;
  targets: string[];
  themes: string[];
  inputs_merkle_root: string;
  digests?: WebRecordInput[];
  records: WebRecordInput[];
  cross_stratum_refs?: string[];
  lease?: string;
  task?: string;
  follow_ups?: FollowUp[];
}

export interface PinFrontMatter {
  id: string; // PIN-R0-<key>
  type: "baseline-pin";
  title: string;
  summary: string;
  key: string;
  baseline: string;
  role: string;
  lane?: "spec" | "as-deployed";
  /** ADR 0023: only for FIRST_PARTY_REPOS (shrincsnet/bitcoin-dev). */
  first_party?: boolean;
  repo: string; // owner/name
  branch?: string;
  upstream_pr?: string; // "owner/name PR <n>" (protocol F5: never owner/name#n), never linked
  upstream_state?: string;
  commit: string; // 40 or 64 hex
  object_format: "sha1" | "sha256";
  paths: Record<string, string>; // path -> blob or sha256
  license: string; // upstream license as stated
  /** The pinned paths the stated licence covers; absent means all of them. Others are quoted as unlicensed (6.7). */
  license_paths?: string[];
  family: "A" | "B" | "C" | "-";
  tier?: string;
  bip_window: string;
  adapter?: string | null;
  constant_time_claim: boolean;
  date_pinned: string;
  changed_since_previous?: string;
  citation?: Record<string, string>;
  unverified?: string[];
}

export interface QuestionFrontMatter extends CommonFrontMatter {
  type: "question";
  discussion_url: string;
  asker: number;
  answerer?: number;
  agent_written?: boolean;
  answer_state: "unanswered" | "answered" | "captured-in-graph";
  triage_state?: string;
}

export interface PersonFile {
  id: string; // u<id>
  login: string;
  bio?: string;
}

export interface TierException {
  id: number;
  login: string;
  tier: Tier;
  reason: string;
  /** Number of the "Eligibility exception request" issue. */
  issue: number;
  granted_by: string;
  granted_at: string;
  /** Required. From this date (UTC, exclusive end) the computed tier applies again. */
  expires: string;
}

export const BUG_CREDIT_KINDS = ["bug", "feature", "security"] as const;
export type BugCreditKind = (typeof BUG_CREDIT_KINDS)[number];

/** The maintainer's credit grade (points-11). Security credits use these grades only. */
export const BUG_CREDIT_GRADES = ["info", "low", "medium", "high", "critical"] as const;
export type BugCreditGrade = (typeof BUG_CREDIT_GRADES)[number];

/** Pre-points-11 grades: valid only on bug/feature entries granted before `BUG_CREDIT_LEGACY_CUTOFF`. */
export const BUG_CREDIT_LEGACY_SEVERITIES = ["blocker", "major", "feature", "minor", "cosmetic"] as const;

/** Legacy severities are accepted only when `granted_at` is strictly before this UTC date. */
export const BUG_CREDIT_LEGACY_CUTOFF = "2026-12-15";

/** Every key `bug_report_accepted` may carry: the grades plus the legacy severities. */
export const BUG_CREDIT_SEVERITIES = [...BUG_CREDIT_GRADES, ...BUG_CREDIT_LEGACY_SEVERITIES] as const;
export type BugCreditSeverity = (typeof BUG_CREDIT_SEVERITIES)[number];

/** GitHub security advisory ID, e.g. GHSA-xxxx-xxxx-xxxx (required on, and only on, `kind: security`). */
export const GHSA_ID_RE = /^GHSA(-[23456789cfghjmpqrvwx]{4}){3}$/;

/** GitHub login shape, as written into issue attribution lines and `shrincs-report` markers. */
export const GITHUB_LOGIN_RE = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$/;

/** Maintainer-recorded platform bug, workflow feature or platform security report credit (governance/bug-credits.yaml). */
export interface BugCreditEntry {
  /** Required for bug/feature; optional for security (a public issue may not exist). */
  issue?: number;
  reporter: number;
  login?: string;
  kind: BugCreditKind;
  severity: BugCreditSeverity;
  /** GitHub advisory ID; required when kind is security, not allowed otherwise. */
  advisory?: string;
  pr?: number;
  reason: string;
  granted_by: string;
  granted_at: string;
}

export const MISSION_TIERS = [
  "core-protocol",
  "core-consensus",
  "core-node",
  "core-libraries",
  "auxiliary-apps",
  "inventory-only",
  "deprioritized",
] as const;
export type MissionTier = (typeof MISSION_TIERS)[number];

export interface NullResultDecayTier {
  /** Exclusive upper bound on prior accepted null results on the same anchor target; null = unbounded tail. */
  max_prior: number | null;
  centipoints: number;
}

export interface LowFindingDecayTier {
  /** Exclusive upper bound on prior accepted informational/low findings by the same author on the same anchor target; null = unbounded tail. */
  max_prior: number | null;
  multiplier: number;
}

export interface UpgradeHazardBonusPolicy {
  multiplier: number;
  min_severity?: Severity;
}

export interface BreadthBonusPolicy {
  two_strata?: number;
  three_strata?: number;
  four_strata?: number;
  deep_min_per_stratum?: number;
  deep_three_strata?: number;
  deep_four_strata?: number;
  /** Minimum verified finding severity counted toward cross-stratum breadth milestones (points-9). */
  min_finding_severity?: Severity;
  /** Whether curated graph nodes (`graph-accepted`) count toward cross-stratum breadth milestones (points-10: false). */
  include_graph_nodes?: boolean;
}

export interface ObjectRejectedPenaltyPolicy {
  graveyard?: number;
  graph?: number;
  deliverable?: number;
}

export interface PointsPolicy {
  version: string;
  finding_accepted: Record<Severity, number>;
  finding_refuted: Record<Severity, number>;
  duplicate_spam_penalty: number;
  duplicate_free_count_30d: number;
  corroboration_window_hours: number;
  review_matched_accept: Record<Severity, number>;
  /** Maximum multiples of base matching-review award pooled across counted supporting reviewers on an accepted finding (points-9). Optional. */
  accept_review_pool_max_multiples?: number;
  review_matched_duplicate: number;
  /** Penalty on counted reviewers who voted "valid" on a finding that is ultimately refuted (points-8). Optional. */
  review_mismatched_accept?: Record<Severity, number>;
  /** Penalty on counted reviewers who voted "invalid" on a finding that is ultimately accepted (points-8). Optional. */
  review_mismatched_refute?: Record<Severity, number>;
  /** Extra bounty added to refutation pool per overturned false "valid" review on a refuted finding (points-8). Optional. */
  fact_check_overturn_bonus?: Record<Severity, number>;
  /** Finder multiplier in (0, 1] when claimed_severity is 1 tier above verified_severity (points-10). Optional. */
  overclaim_one_tier_haircut?: number;
  /** Finder multiplier in (0, 1] when claimed_severity is >=2 tiers above verified_severity (points-8). Optional. */
  overclaim_haircut?: number;
  /** Scale refutation/rejection penalties by max(1, missionMultiplier) so Core downside matches upside (points-10). Optional. */
  scale_refutation_penalty_by_mission?: boolean;
  /** Bonus centipoints to supporting reviewers who accurately narrowed/calibrated an overclaimed finding (points-8). Optional. */
  review_calibration_bonus?: number;
  /** Per matched review of a curated node or deliverable (owner decision 2026-12-12). Absent or 0 = not paid. */
  review_matched_object?: number;
  /** Higher per-review credit for reviewing high-effort deliverables (TVS/ADP/EXP/DIG/TOP). Optional. */
  review_matched_deliverable?: number;
  /** Fact-checker bounty for a refuting review matching a rejected graph node or GRV- record (points-8). Optional. */
  review_matched_object_refute?: number;
  /** Fact-checker bounty for a refuting review matching a rejected deliverable/synthesis (points-8). Optional. */
  review_matched_deliverable_refute?: number;
  /** Penalty on an object reviewer whose verdict opposed the decided outcome of a non-amnesty object (points-8). Optional. */
  review_mismatched_object?: number;
  /** Author penalty when a curated node, deliverable, or non-amnesty GRV- claim is decided rejected (points-8). Optional. */
  object_rejected_penalty?: ObjectRejectedPenaltyPolicy;
  /** Per completed graveyard mission cross-check (graveyard-mission.ts). Optional. */
  graveyard_mission_check?: number;
  /** Bonus paid on promoted graveyard misalignment (graveyard-mission.ts). Optional. */
  misalignment_promoted?: number;
  /** Upfront bonus to original GRV- authors on misalignment promotion (0 in points-9). Optional. */
  misalignment_origin_bonus?: number;
  /** Share of base finding_accepted paid to original GRV- authors when a promoted misalignment produces an accepted finding (points-9). Optional. */
  misalignment_finding_origin_share?: number;
  base_refute_rate: Record<Severity, number>;
  /** Bounded mission-tier priority multipliers (points-8). Absent = 1.0x everywhere. */
  mission_multipliers?: Partial<Record<MissionTier, number>>;
  /** Ecosystem pin keys elevated to the `core-libraries` mission tier (default: net-wallet, net-miniscript). */
  core_library_pins?: string[];
  /** Non-review inventory pin keys assigned to the `inventory-only` mission tier (default: net-explorer). */
  inventory_only_pins?: string[];
  /** Bonus multiplier on accepted medium+ findings addressing Bitcoin SHRINCS upgrade blockers (points-8). */
  upgrade_hazard_bonus?: UpgradeHazardBonusPolicy;
  failed_refutation_accepted: number;
  failed_refutation_daily_cap?: number;
  null_result_accepted: number;
  null_result_daily_cap?: number;
  null_result_target_decay?: NullResultDecayTier[];
  /** Per-author, per-anchor-target saturation decay on accepted informational & low findings (points-9). Optional. */
  low_finding_target_decay?: LowFindingDecayTier[];
  /** ADR 0043 (points-6): lease released with reason `guardrail`. */
  guardrail_release?: number;
  deliverable_range: [number, number];
  /**
   * An accepted vector set or adapter whose lease locked no amount (a `by-outcome` task, or no lease): the total
   * paid, clamped to `deliverable_range` (owner decision 2026-12-12, ADR 0037 amendment). Absent = not paid.
   */
  vectors_by_outcome?: number;
  adapter_by_outcome?: number;
  explainer_module: number;
  /** Per-person, per-UTC-day cap on unleased / by-outcome deliverables (points-9). Optional. */
  deliverable_daily_cap?: number;
  graph_node: number;
  graph_link: number;
  graph_daily_cap: number;
  answer_accepted: number;
  answer_accepted_badge: number;
  answer_daily_cap: number;
  question_promoted: number;
  lead_produced_finding: number;
  /** ADR 0033: asker credit when another person's finding from a follow-up's auto task is accepted. */
  follow_up_credit?: number;
  /** ADR 0040: pay for a full batch of sourced questions (`batchPay`); the Task API posts it per sourcing lease. */
  question_batch_full?: number;
  /** Knowledge Web Map digest card and Reduce topic synthesis payouts. */
  web_digest_accepted?: number;
  web_topic_accepted?: number;
  /** Cross-stratum breadth milestone payouts (points-8). Optional: absent = off. */
  breadth_bonus?: BreadthBonusPolicy;
  /** Owner decision 2026-12-14 (points-7): credit to reporter of a platform bug or feature issue fixed by a maintainer PR. */
  bug_report_accepted?: Partial<Record<BugCreditSeverity, number>>;
  /** Owner decision 2026-12-15 (points-11): credit for an accepted platform security report (GitHub advisory). Uncapped. */
  security_report_accepted?: Partial<Record<BugCreditGrade, number>>;
  /** Per-reporter cap on bug/feature credits granted within any rolling 7-day window (points-11, owner decision 2026-12-15). Absent = uncapped. */
  bug_report_cap_7d?: number;
  pair_cap_per_30d: number;
  probation_points_threshold?: number;
}

export interface GovernanceRoster {
  maintainers: { id: number; login: string; since: string; reason: string; granted_by: string; unverified?: boolean }[];
  badges: { id: number; login: string; path: 1 | 2 | 3 | 4; reason: string; granted_by: string; date: string; revoked?: string; unverified?: boolean }[];
  /** Eligibility exceptions (ADR 0019): the one source of tiers granted outside the computed rule. */
  exceptions: TierException[];
  conflicts: { id?: number; login?: string; name?: string; relationship: string; source: string; date: string }[];
  /** Throughput profile assignments (governance/throughput.yaml, ADR 0020). Optional: absent = none. */
  throughput?: { id: number; login?: string; profile: string; reason: string; granted_by: string; granted_at: string; expires: string }[];
  /** Implementer roster (governance/implementers.yaml, ADR 0025). Optional: absent = none. */
  implementers?: Implementer[];
  /** shrincsnet organisation owners and admins (governance/org-admins.yaml): never issued leases (protocol F10). Optional. */
  org_admins?: { id: number; login: string; role: "owner" | "admin"; source: string; date: string }[];
  /** Platform bug and workflow feature report credits (governance/bug-credits.yaml). Optional: absent = none. */
  bug_credits?: BugCreditEntry[];
  /** Trusted platform bug/feature reporters (governance/trusted-reporters.yaml). Optional: absent = none. */
  trusted_reporters?: TrustedReporter[];
  /** Project team accounts omitted from competitive leaderboard rankings while retaining named credit and tier permissions (governance/unranked.yaml). Optional: absent = none. */
  unranked?: UnrankedAccount[];
}

export interface TrustedReporter {
  id: number;
  login: string;
  reason: string;
  granted_by: string;
  granted_at: string;
  expires: string;
}

export interface UnrankedAccount {
  id: number;
  login: string;
  reason: string;
  granted_by: string;
  date: string;
}

/** One implementer roster entry (ADR 0025). Public; changed only by a maintainer-approved platform PR. */
export interface Implementer {
  id: number;
  login: string;
  /** Baseline pin keys the person works on (`bip`, `bip-impl`, `net-node`, ...). */
  scope: string[];
  affiliation: string;
  granted_by: string;
  granted_at: string;
  expires: string;
}

/** Everything loaded from a checkout of the repo. */
export interface RepoContent {
  root: string;
  baselineCurrent: string;
  pins: RecordFile<PinFrontMatter>[];
  tasks: RecordFile<TaskFrontMatter>[];
  findings: FindingBundle[];
  reviews: RecordFile<ReviewFrontMatter>[]; // non-finding reviews (reviews/)
  decisions: RecordFile<DecisionFrontMatter>[]; // non-finding decisions (decisions/)
  leads: RecordFile<LeadFrontMatter>[];
  graveyard: RecordFile<GraveyardFrontMatter>[];
  nodes: RecordFile<CommonFrontMatter>[]; // graph/** curated nodes (CON/SPC/COD/IMP/QST) + explainer + proofs + vectors
  coverage: RecordFile<Record<string, unknown>>[];
  people: RecordFile<PersonFile>[];
  governance: GovernanceRoster;
  /** Parameterized external-repo campaign manifests (`campaigns/<slug>/campaign.yaml`). */
  campaigns?: import("./campaigns.ts").CampaignFile[];
}

export interface FindingBundle {
  dir: string;
  finding: RecordFile<FindingFrontMatter>;
  reviews: RecordFile<ReviewFrontMatter>[];
  decisions: RecordFile<DecisionFrontMatter>[];
  withdrawal?: RecordFile<WithdrawalFrontMatter>;
  evidence: string[]; // repo-relative paths
}
