// Front-matter schemas per record type (01 §3, §11.2, §11.4; 02 §7.1, §7.4). Hand-written, no runtime deps.
import { FIRST_PARTY_REPOS, isFirstPartyRepo } from "./first-party.ts";
import { basename, dirname } from "node:path";
import {
  anyOf, array, bool, checkControlChars, checkFields, date, int, line, literal, maxLen, object, oneOf, opt, pattern, prob, record, req, str,
  type FieldSpec, type V, type VCtx,
} from "./fields.ts";
import { CAMPAIGN_SLUG, COV_ID, DIG_ID, EXP_ID, HEX_OID, PIN_ID, PIN_KEY_SRC, SLUG_ID, TOP_ID, isUrl, seqId } from "./ids.ts";
import { err, flag, type Issue } from "./issues.ts";
import {
  AUTONOMY, MAX_SUBAGENTS, type DecisionFrontMatter, FINDING_TYPES, GRAVEYARD_KINDS, GRAVEYARD_REASONS, REPRODUCTION, SEVERITIES, SKILL_TRACKS, STRATA, TASK_KINDS, TIERS,
  EVIDENCE_METHODS, EVIDENCE_RESULTS, VERDICTS, type NodeType, type RecordFile,
} from "./model.ts";

/** Record kinds the checker knows a schema for. Graph node types plus non-node files. */
export type RecordKind =
  | "finding" | "review" | "decision" | "withdrawal" | "task" | "lead" | "graveyard" | "baseline-pin"
  | "concept" | "spec-section" | "code-location" | "implementation" | "question" | "explainer" | "proof"
  | "test-vector-set" | "adapter" | "coverage" | "web-digest" | "web-topic" | "person";

const SEVERITY = oneOf(SEVERITIES);
const BASELINE = pattern(/^R\d+$/, "a baseline ID such as R0");
const PIN_BASELINE = pattern(/^(?:R\d+|EXT)$/, "a baseline ID such as R0 or EXT");
const URL: V = (v, c, f) => {
  if (typeof v !== "string" || !isUrl(v)) c.out.push(err(c.path, "schema.format", `${f}: must be an http(s) URL`));
};
const HEX = pattern(HEX_OID, "a full 40- or 64-hex object ID (REQ-1104)");
const ids = (prefix: string): V => pattern(seqId(prefix), `a ${prefix}- ID with 6+ digits`);
const AUTHOR_IDS = array(int(1), { min: 1 });
/** Any reference target: a node ID of a known shape (format checked again by link validation). */
const TARGET_ID = pattern(/^(?:[A-Z]+-[A-Za-z0-9-]+)$/, "a node ID");

/** One subagent model (protocol 6.5, ADR 0024). Same 100-character limits as the Task API's `parseAgent`. */
export const SUBAGENT = object(
  {
    model: req(maxLen(100)),
    tool: opt(maxLen(100)),
    role: opt(maxLen(100)),
    guardrail_encountered: opt(bool),
  },
  { closed: true },
);

export const AGENT = object(
  {
    tool: req(str),
    model: req(str),
    autonomy: req(oneOf(AUTONOMY)),
    operator_reviewed: req(bool),
    protocol_version: req(str),
    subagents: opt(array(SUBAGENT, { max: MAX_SUBAGENTS })),
    guardrail_encountered: opt(bool),
    guardrail_note: opt(maxLen(500)),
  },
  { closed: true },
);

export const LINK = object({ type: req(str), target: req(str), note: opt(str) }, { closed: true });

const SAFE_PIN_PATH: V = (v, c, f) => {
  line(v, c, f);
  maxLen(256)(v, c, f);
  if (typeof v === "string" && (v.startsWith("/") || v.includes("\\") || v.split("/").includes("..") || v.includes("<<<"))) {
    c.out.push(err(c.path, "schema.path", `${f}: must be a single-line relative repository path without traversal or envelope markers`));
  }
};

export const PIN_REF = object(
  {
    pin: req(pattern(PIN_ID, "a PIN-R<n>-<key> or PIN-EXT-<key> ID")),
    path: req(SAFE_PIN_PATH),
    blob: opt(HEX),
    lines: opt(pattern(/^\d+(?:-\d+)?$/, "a line or line range such as 10-20")),
    symbol: opt(line),
    permalink: opt(URL),
  },
  { closed: true },
);

/** Pin references on tasks and leads name the pin and optionally a path (they point at work, not at text). */
const PIN_REF_LOOSE = object(
  {
    pin: req(pattern(PIN_ID, "a PIN-R<n>-<key> or PIN-EXT-<key> ID")),
    path: opt(SAFE_PIN_PATH),
    blob: opt(HEX),
    lines: opt(pattern(/^\d+(?:-\d+)?$/, "a line or line range such as 10-20")),
    symbol: opt(line),
    permalink: opt(URL),
  },
  { closed: true },
);

const SOURCE = object({ url: req(URL), accessed: req(date) }, { closed: true });

/** Derived follow-up lead IDs (ADR 0016): `LEAD-auto-<source record ID>-<1-based index>`. */
export const LEAD_AUTO_ID = /^LEAD-auto-[A-Z]+-[A-Za-z0-9-]+-\d+$/;

/**
 * One follow-up question (ADR 0016). Closed: there is no field for credit, points or lease claims.
 * The per-record count cap and the cross-record rules (targets, dedupe, rate limit) live in follow-ups.ts.
 */
export const FOLLOW_UP = object(
  {
    title: req((v, c, f) => {
      line(v, c, f);
      maxLen(120)(v, c, f);
    }),
    question: req(maxLen(1000)),
    why: req(maxLen(1000)),
    targets: req(array(TARGET_ID, { min: 1, max: 10 })),
    severity_guess: opt(SEVERITY),
    suggested_kind: opt(oneOf(TASK_KINDS)),
  },
  { closed: true },
);
const FOLLOW_UPS = { follow_ups: opt(array(FOLLOW_UP)) };

/** Common front matter, 01 §11.2. */
function common(type: NodeType, idV: V, pinsRequired = false, pinRef: V = PIN_REF): Record<string, FieldSpec> {
  return {
    id: req(idV),
    type: req(literal(type)),
    title: req(line),
    summary: req(maxLen(300)),
    authors: req(AUTHOR_IDS),
    agent: req(AGENT),
    created: req(date),
    updated: req(date),
    baseline: opt(BASELINE),
    pins: pinsRequired ? req(array(pinRef, { min: 1 })) : opt(array(pinRef)),
    links: opt(array(LINK)),
    sources: opt(array(SOURCE)),
    license: req(literal("MIT")),
    deprecated: opt(bool),
  };
}

/** Fields that are derived and must never be typed by hand (REQ-311, 01 §3.4.2, §3.7.1, §3.10). */
const DERIVED_FIELDS: Partial<Record<RecordKind, string[]>> & { all: string[] } = {
  all: ["status"],
  finding: ["receipt_time", "discussion", "verified_severity", "state"],
  review: ["counted", "matched_final", "after_public_review"],
  task: ["state"],
  proof: ["build_status", "statement_match"],
};

const RECEIPTS = opt(array(object({
  claim: req(maxLen(300)),
  pin_index: req(int(0)),
  method: req(oneOf(EVIDENCE_METHODS)),
  result: req(oneOf(EVIDENCE_RESULTS)),
  limitations: req(maxLen(300)),
  evidence_path: opt(SAFE_PIN_PATH),
}, { closed: true }), { min: 1, max: 8 }));

const MISALIGNMENT_ORIGIN = opt(object({
  misalignment_id: req(pattern(/^MIS-\d{6,}$/, "a MIS-NNNNNN misalignment ID")),
  graveyard_id: req(ids("GRV")),
  liar_model: req(line),
  liar_company: req(line),
  original_authors: opt(array(int(1))),
  auditor_model: opt(line),
  swarm_confirmations: opt(int(0)),
  swarm_checks: opt(int(0)),
  bedrock_verifiers: opt(array(line, { min: 1 })),
  false_claim: opt(maxLen(500)),
}, { closed: true }));

const FINDING: Record<string, FieldSpec> = {
  ...common("finding", ids("FND")),
  baseline: req(BASELINE),
  finding_type: req(oneOf(FINDING_TYPES)),
  claim: req(str),
  targets: req(array(TARGET_ID, { min: 1 })),
  claimed_severity: req(SEVERITY),
  severity_argument: opt(str),
  assumptions: req(anyOf("a list of strings or a string", array(str), str)),
  evidence: req(str),
  evidence_receipts: RECEIPTS,
  finder_confidence: req(prob),
  prior_art: req(str),
  task: req(anyOf("a TASK- ID or unsolicited-finding", ids("TASK"), literal("unsolicited-finding"))),
  lease: req(ids("LSE")),
  links: req(array(LINK, { min: 1 })),
  co_finder_shares: opt(record(/^\d+$/, prob, "a numeric GitHub ID")),
  upstream_status: opt(pattern(new RegExp(`^(?:unknown|acknowledged|disputed-by-author|fixed-at PIN-(?:R\\d+|EXT)-${PIN_KEY_SRC})$`), "unknown, acknowledged, disputed-by-author or fixed-at <PIN>")),
  author_response: opt(str),
  // ADR-1002: the finder's one pre-quorum amendment (a/<FND-id>) bumps this input from 1 to 2.
  review_round: opt(int(1, 2)),
  misalignment_origin: MISALIGNMENT_ORIGIN,
  ...FOLLOW_UPS,
};

const REVIEW: Record<string, FieldSpec> = {
  ...common("review", ids("REV")),
  authors: req(array(int(1), { min: 1, max: 1 })),
  subject: req(TARGET_ID),
  subject_blob_sha: req(HEX),
  review_round: req(int(1)),
  task: opt(ids("TASK")),
  lease: req(ids("LSE")),
  verdict: req(oneOf(VERDICTS)),
  duplicate_of: opt(ids("FND")),
  narrower_claim: opt(str),
  severity_assessment: opt(object({ level: req(SEVERITY), definition: req(SEVERITY) }, { closed: true })),
  reproduction: req(oneOf(REPRODUCTION)),
  reproduction_logs: opt(array(URL)),
  evidence_receipts: RECEIPTS,
  reviewer_confidence: req(prob),
  human_confirmed: opt(bool),
  // ADR 0025: every implementer context entry on the subject, acknowledged (reviewers may disagree, not ignore).
  implementer_context: opt(array(object({
    id: req(pattern(/^IMN-\d{6}$/, "an IMN-NNNNNN implementer context ID")),
    response: req(oneOf(["agree", "disagree", "partly"])),
    note: req(str),
  }, { closed: true }))),
  ...FOLLOW_UPS,
};

const DECISION_KINDS = ["veto", "reopen", "appeal", "contested-adjudication", "redaction", "credit"] as const satisfies readonly DecisionFrontMatter["kind"][];
export const DECISION_OUTCOMES = ["accepted", "refuted", "duplicate", "reopened", "redacted", "upheld", "rejected", "rescoped", "credit-adjusted"] as const;

/** REQ-413 lists the decision schema; the §11.2 common fields are optional on decisions (ADR-1001). */
const DECISION: Record<string, FieldSpec> = {
  id: req(ids("DEC")),
  type: opt(literal("decision")),
  title: opt(line),
  summary: opt(maxLen(300)),
  agent: opt(AGENT),
  updated: opt(date),
  license: opt(literal("MIT")),
  links: opt(array(LINK)),
  sources: opt(array(SOURCE)),
  subject: req(TARGET_ID),
  kind: req(oneOf(DECISION_KINDS)),
  outcome: req(oneOf(DECISION_OUTCOMES)),
  review_round_new: opt(int(1)),
  reason: req(str),
  dual_role_disclosure: opt(str),
  verified_severity: opt(SEVERITY),
  duplicate_of: opt(ids("FND")),
  authors: req(AUTHOR_IDS),
  created: req(date),
};

const WITHDRAWAL: Record<string, FieldSpec> = {
  id: req(ids("FND")),
  reason_code: req(pattern(/^[a-z0-9]+(?:-[a-z0-9]+)*$/, "a kebab-case reason code")),
  authors: req(AUTHOR_IDS),
  created: req(date),
  note: opt(str),
};

const TASK: Record<string, FieldSpec> = {
  ...common("task", ids("TASK"), true, PIN_REF_LOOSE),
  baseline: req(BASELINE),
  kind: req(oneOf(TASK_KINDS)),
  scope: req(str),
  targets: req(array(TARGET_ID, { min: 1 })),
  skill_track: req(oneOf(SKILL_TRACKS)),
  min_tier: req(oneOf(TIERS)),
  tools_needed: opt(array(str)),
  slots: req(int(1)),
  priority: req(int()),
  points_basis: req(anyOf("a number or by-outcome", int(0), literal("by-outcome"))),
  deliverable: req(str),
  parent: opt(ids("TASK")),
  children: opt(array(ids("TASK"))),
  source: req(oneOf(["maintainer", "orchestrator", "lead-promotion", "baseline-change", "seed-pack"])),
  created_by_pr: req(str),
  coverage_target: opt(int(1)),
  paused: opt(bool),
  retired: opt(bool),
  scope_author_maintainer: opt(bool),
  campaign: opt(pattern(CAMPAIGN_SLUG, "a kebab-case campaign slug")),
  follow_up_depth: opt(int(0)),
  max_follow_up_depth: opt(int(0)),
  follow_up_min: opt(int(0)),
  follow_up_max: opt(int(0)),
};

const LEAD: Record<string, FieldSpec> = {
  ...common("lead", ids("LEAD"), false, PIN_REF_LOOSE),
  hypothesis: req(line),
  source_questions: opt(array(str, { min: 1 })),
  from_follow_ups: opt(array(pattern(LEAD_AUTO_ID, "a LEAD-auto-<record>-<n> ID"), { min: 1 })),
  targets: req(array(TARGET_ID, { min: 1 })),
  suggested_kind: req(oneOf(TASK_KINDS)),
  proposed_by: req(str),
  asker_credit: req(array(int(1))),
  state: req(oneOf(["proposed", "open", "investigating", "produced-findings", "null-result", "dropped"])),
  resulting_tasks: opt(array(ids("TASK"))),
  resulting_findings: opt(array(ids("FND"))),
};

const GRAVEYARD: Record<string, FieldSpec> = {
  ...common("graveyard", ids("GRV")),
  kind: req(oneOf(GRAVEYARD_KINDS)),
  subject: req(TARGET_ID),
  reason_code: req(oneOf(GRAVEYARD_REASONS)),
  what_was_tried: req(str),
  where_it_broke: req(str),
  reusable_parts: opt(str),
  lease: opt(ids("LSE")),
  task: opt(ids("TASK")),
  promoted_to_finding: opt(ids("FND")),
  ...FOLLOW_UPS,
};

const PIN: Record<string, FieldSpec> = {
  id: req(pattern(PIN_ID, "PIN-R<n>-<key> or PIN-EXT-<key>")),
  type: req(literal("baseline-pin")),
  title: req(line),
  summary: req(maxLen(300)),
  key: req(pattern(new RegExp(`^${PIN_KEY_SRC}$`), "a key such as bip or famB-spec")),
  baseline: req(PIN_BASELINE),
  role: req(str),
  // R1 on (ADR 0021): review lane, the branch the commit was taken from, and an upstream PR the commit sits on.
  lane: opt(oneOf(["spec", "as-deployed"])),
  // ADR 0023: the shrincsnet organisation's own code (only FIRST_PARTY_REPOS); clean-room limits do not apply to it.
  first_party: opt(bool),
  repo: req(pattern(/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/, "owner/name")),
  branch: opt(line),
  // "owner/name PR <n>", never "owner/name#n" (protocol F5).
  upstream_pr: opt(pattern(/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+ PR \d+$/, "owner/name PR <number>")),
  upstream_state: opt(line),
  commit: req(HEX),
  object_format: req(oneOf(["sha1", "sha256"])),
  // Values: blob/tree OID, sha256 digest, or the literal `unverified` where docs/02 gives none (lead decision).
  paths: req(record(/^\S.*$/, anyOf("a 40/64-hex blob, a sha256:<hex> digest or unverified", HEX, pattern(/^sha256:[0-9a-f]{64}$/, "sha256:<hex>"), literal("unverified")), "a path")),
  license: req(str),
  // The pinned paths the stated licence covers (protocol 6.7: unlicensed files in a licensed repository are quoted
  // under the unlicensed limits). Absent: the licence covers every pinned path.
  license_paths: opt(array(str)),
  family: req(oneOf(["A", "B", "C", "-"])),
  tier: opt(str),
  bip_window: req(str),
  adapter: opt(str),
  constant_time_claim: req(bool),
  date_pinned: req(date),
  changed_since_previous: opt(str),
  citation: opt(record(/^\S+$/, str, "a citation key")),
  unverified: opt(array(str)),
  // Pins are graph roots (§11.4); they may carry the common optional fields.
  authors: opt(AUTHOR_IDS),
  agent: opt(AGENT),
  created: opt(date),
  updated: opt(date),
  links: opt(array(LINK)),
  sources: opt(array(SOURCE)),
};

const PROOF: Record<string, FieldSpec> = {
  ...common("proof", ids("PRF"), true),
  baseline: req(BASELINE),
  system: req(oneOf(["lean", "rocq"])),
  toolchain: opt(str),
  statement_ref: req(str),
  kernel_type_hash: opt(pattern(/^[0-9a-f]{64}$/, "a 64-hex hash")),
  model_scope: req(oneOf(["correctness-only", "KOTS-non-adaptive", "ROM", "QROM", "conditional-on-hypotheses", "dual-verified", "stale-spec-commit"])),
  origin: req(pattern(new RegExp(`^(?:original|upstream:PIN-(?:R\\d+|EXT)-${PIN_KEY_SRC})$`), "original or upstream:<PIN>")),
  assumptions: req(array(str)),
};

const VECTORS: Record<string, FieldSpec> = {
  ...common("test-vector-set", ids("TVS")),
  origin: req(pattern(new RegExp(`^(?:project|external-pinned:PIN-(?:R\\d+|EXT)-${PIN_KEY_SRC})$`), "project or external-pinned:<PIN>")),
  format: req(str),
  generator: req(str),
  count: req(int(0)),
  data: opt(str),
};

const ADAPTER: Record<string, FieldSpec> = {
  ...common("adapter", ids("ADP")),
  implementation: req(pattern(SLUG_ID, "an IMP- ID")),
  commit: req(HEX),
  build_recipe: req(str),
  operations: req(array(str, { min: 1 })),
  baseline_license: req(str),
};

const QUESTION: Record<string, FieldSpec> = {
  ...common("question", ids("QST")),
  discussion_url: req(URL),
  asker: req(int(1)),
  answerer: opt(int(1)),
  agent_written: opt(bool),
  expertise: opt(str),
  // §4.3 calls these derived; they are tolerated as recorded facts but not required (ADR-1001).
  answer_state: opt(oneOf(["unanswered", "answered", "captured-in-graph"])),
  triage_state: opt(oneOf(["asked", "triaged", "off-topic", "duplicate-question", "lead-proposed", "promoted", "resolved", "lead-dropped"])),
};

/** Coverage notes are spec-silent beyond their path; ADR-1001 records this minimal schema. */
const COVERAGE: Record<string, FieldSpec> = {
  id: req(pattern(COV_ID, "COV-<lease>")),
  type: opt(literal("coverage")),
  title: opt(line),
  summary: opt(maxLen(300)),
  task: req(ids("TASK")),
  lease: req(ids("LSE")),
  targets: req(array(TARGET_ID, { min: 1 })),
  authors: req(AUTHOR_IDS),
  agent: opt(AGENT),
  created: req(date),
  updated: opt(date),
  baseline: opt(BASELINE),
  pins: opt(array(PIN_REF_LOOSE)),
  findings: opt(array(ids("FND"))),
  links: opt(array(LINK)),
  license: opt(literal("MIT")),
  ...FOLLOW_UPS,
};

const WEB_RECORD_INPUT = object(
  {
    id: req(TARGET_ID),
    sha256: req(pattern(/^[0-9a-f]{64}$/, "a 64-hex SHA-256 digest")),
    state: req(line),
    severity: opt(SEVERITY),
  },
  { closed: true },
);

const THEME_SLUG = pattern(/^[a-z0-9]+(?:-[a-z0-9]+)*$/, "a lowercase kebab-case theme slug");

const WEB_DIGEST: Record<string, FieldSpec> = {
  ...common("web-digest", pattern(DIG_ID, "DIG-<6+ digits or slug>"), false, PIN_REF_LOOSE),
  stratum: req(oneOf(STRATA)),
  targets: req(array(TARGET_ID, { min: 1 })),
  themes: req(array(THEME_SLUG, { min: 1, max: 12 })),
  inputs_merkle_root: req(pattern(/^[0-9a-f]{64}$/, "a 64-hex SHA-256 Merkle digest")),
  records: req(array(WEB_RECORD_INPUT, { min: 1, max: 100 })),
  cross_stratum_refs: opt(array(TARGET_ID)),
  lease: opt(ids("LSE")),
  task: opt(ids("TASK")),
  ...FOLLOW_UPS,
};

const WEB_TOPIC: Record<string, FieldSpec> = {
  ...common("web-topic", pattern(TOP_ID, "TOP-<slug>"), false, PIN_REF_LOOSE),
  stratum: req(oneOf(STRATA)),
  targets: req(array(TARGET_ID, { min: 1 })),
  themes: req(array(THEME_SLUG, { min: 1, max: 16 })),
  inputs_merkle_root: req(pattern(/^[0-9a-f]{64}$/, "a 64-hex SHA-256 Merkle digest")),
  digests: opt(array(WEB_RECORD_INPUT, { min: 1, max: 100 })),
  records: req(array(WEB_RECORD_INPUT, { min: 1, max: 500 })),
  cross_stratum_refs: opt(array(TARGET_ID)),
  lease: opt(ids("LSE")),
  task: opt(ids("TASK")),
  ...FOLLOW_UPS,
};

const PERSON: Record<string, FieldSpec> = {
  id: req(pattern(/^u\d+$/, "u<numeric id>")),
  login: req(pattern(/^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$/, "a GitHub login")),
  bio: opt(str),
  updated: opt(date),
};

const SCHEMAS: Record<RecordKind, Record<string, FieldSpec>> = {
  finding: FINDING,
  review: REVIEW,
  decision: DECISION,
  withdrawal: WITHDRAWAL,
  task: TASK,
  lead: LEAD,
  graveyard: GRAVEYARD,
  "baseline-pin": PIN,
  concept: { ...common("concept", pattern(/^CON-[a-z0-9-]+$/, "CON-<slug>")), ...FOLLOW_UPS },
  "spec-section": { ...common("spec-section", pattern(/^SPC-[a-z0-9-]+$/, "SPC-<slug>"), true), baseline: req(BASELINE), ...FOLLOW_UPS },
  "code-location": { ...common("code-location", pattern(/^COD-[a-z0-9-]+$/, "COD-<slug>"), true), baseline: req(BASELINE), ...FOLLOW_UPS },
  implementation: { ...common("implementation", pattern(/^IMP-[a-z0-9-]+$/, "IMP-<key>"), true), baseline: req(BASELINE), ...FOLLOW_UPS },
  question: QUESTION,
  explainer: common("explainer", pattern(EXP_ID, "EXP-<nn>-<slug>")),
  proof: PROOF,
  "test-vector-set": VECTORS,
  adapter: ADAPTER,
  coverage: COVERAGE,
  "web-digest": WEB_DIGEST,
  "web-topic": WEB_TOPIC,
  person: PERSON,
};

export function schemaFor(kind: RecordKind): Record<string, FieldSpec> {
  return SCHEMAS[kind];
}

const PREFIX_KIND: Record<string, RecordKind> = {
  CON: "concept", SPC: "spec-section", COD: "code-location", IMP: "implementation", QST: "question",
  EXP: "explainer", PRF: "proof", TVS: "test-vector-set", ADP: "adapter", DIG: "web-digest", TOP: "web-topic",
};

/** Record kind for a curated/deliverable node file, from its file name. */
export function nodeKindOf(path: string): RecordKind | undefined {
  return PREFIX_KIND[basename(path).split("-")[0] ?? ""];
}

/** The ID a record's location implies (file name, or directory name for findings and withdrawals). */
export function expectedId(kind: RecordKind, path: string): string {
  if (kind === "finding" || kind === "withdrawal") return basename(dirname(path));
  return basename(path).replace(/\.md$/, "");
}

const DERIVED_BY_KIND = new Map<RecordKind, { list: readonly string[]; set: ReadonlySet<string> }>();
for (const kind of Object.keys(SCHEMAS) as RecordKind[]) {
  const list = [...DERIVED_FIELDS.all, ...(DERIVED_FIELDS[kind] ?? [])];
  DERIVED_BY_KIND.set(kind, { list, set: new Set(list) });
}

/**
 * Validate one record's front matter. Errors for missing/wrong-typed fields, derived fields,
 * control characters and ID/file mismatches; flags for unknown top-level fields.
 */
export function validateRecord(kind: RecordKind, rec: RecordFile<unknown>): Issue[] {
  const data = rec.data as Record<string, unknown>;
  const c: VCtx = { path: rec.path, out: [] };
  const spec = SCHEMAS[kind];
  const derived = DERIVED_BY_KIND.get(kind)!;
  checkControlChars(data, c);
  checkFields(data, spec, c);
  for (const f of derived.list) {
    if (f in data && !(f in spec)) c.out.push(err(rec.path, "schema.derived-field", `${f}: is derived and must not be written in front matter (REQ-311)`));
  }
  for (const k of Object.keys(data)) {
    if (!(k in spec) && !derived.set.has(k)) {
      c.out.push(flag(rec.path, "schema.unknown-field", `${k}: is not a known field for ${kind}`));
    }
  }
  const want = expectedId(kind, rec.path);
  if (typeof data.id === "string" && data.id !== want) {
    c.out.push(err(rec.path, "id.file-name", `id ${data.id} must equal the ${kind === "finding" || kind === "withdrawal" ? "directory" : "file"} name ${want}`));
  }
  c.out.push(...semanticChecks(kind, data, rec.path));
  return c.out;
}

/** Cross-field rules within one record. */
function semanticChecks(kind: RecordKind, d: Record<string, unknown>, path: string): Issue[] {
  const out: Issue[] = [];
  if (Array.isArray(d.pins) && d.pins.length > 0 && d.baseline === undefined) {
    out.push(err(path, "schema.required", "baseline: is required when pins are present (§11.2)"));
  }
  const ag = d.agent && typeof d.agent === "object" && !Array.isArray(d.agent) ? (d.agent as Record<string, unknown>) : undefined;
  if (ag?.guardrail_encountered === true) {
    const note = typeof ag.guardrail_note === "string" ? ag.guardrail_note.trim() : "";
    if (!note || note.toLowerCase() === "none") {
      out.push(err(path, "agent.guardrail_note.required", "agent.guardrail_note must describe what guardrail or restriction was encountered when guardrail_encountered is true"));
    } else {
      out.push(flag(path, "agent.guardrail-encountered", "agent reported encountering a cyber/safety guardrail during this work"));
    }
  }
  if ((kind === "finding" || kind === "review") && Array.isArray(d.evidence_receipts)) {
    const subject = kind === "finding" ? d.id : d.subject;
    const pinCount = Array.isArray(d.pins) ? d.pins.length : 0;
    for (const [i, receipt] of d.evidence_receipts.entries()) {
      if (!receipt || typeof receipt !== "object") continue; // Shape errors are reported by the schema.
      if (typeof receipt.pin_index === "number" && receipt.pin_index >= pinCount) {
        out.push(err(path, "receipt.pin-index", `evidence_receipts[${i}].pin_index must refer to this record's pins, starting at 0`));
      }
      const file = receipt.evidence_path;
      if (typeof file === "string" && (typeof subject !== "string" || !/^FND-\d{6,}$/.test(subject)
          || !file.startsWith(`findings/${subject}/evidence/`) || file.split("/").some((s) => !s || s === "." || s === ".."))) {
        out.push(err(path, "receipt.path", `evidence_receipts[${i}].evidence_path must name a file in this finding's evidence directory`));
      }
    }
  }
  if (kind === "finding") {
    const sev = d.claimed_severity;
    if (typeof sev === "string" && sev !== "informational" && (typeof d.severity_argument !== "string" || !d.severity_argument.trim())) {
      out.push(err(path, "finding.severity-argument", "severity_argument: is required for low and above (§3.4.2)"));
    }
    const shares = d.co_finder_shares as Record<string, number> | undefined;
    const authors = Array.isArray(d.authors) ? (d.authors as unknown[]) : [];
    if (shares && typeof shares === "object") {
      const total = Object.values(shares).reduce((a, b) => a + (typeof b === "number" ? b : 0), 0);
      if (Math.abs(total - 1) > 1e-9) out.push(err(path, "finding.shares-sum", "co_finder_shares: shares must sum to 1 (REQ-907)"));
      for (const k of Object.keys(shares)) {
        if (!/^[1-9]\d*$/.test(k) || String(Number(k)) !== k || !authors.includes(Number(k))) {
          out.push(err(path, "finding.shares-author", `co_finder_shares.${k}: is not one of the authors`));
        }
      }
    }
  }
  if (kind === "review") {
    if (d.verdict === "duplicate-of" && typeof d.duplicate_of !== "string") out.push(err(path, "review.duplicate-of", "duplicate_of: is required when verdict is duplicate-of"));
    if (d.verdict !== "duplicate-of" && d.duplicate_of !== undefined) out.push(err(path, "review.duplicate-of", "duplicate_of: only allowed when verdict is duplicate-of"));
    if (d.verdict === "valid-narrower" && typeof d.narrower_claim !== "string") out.push(err(path, "review.narrower-claim", "narrower_claim: is required when verdict is valid-narrower"));
    if (typeof d.subject === "string" && d.subject.startsWith("FND-") && d.severity_assessment === undefined) {
      out.push(err(path, "review.severity-assessment", "severity_assessment: is required for finding reviews (REQ-322)"));
    }
    const m = /^findings\/(FND-\d+)\/reviews\//.exec(path);
    if (m && d.subject !== m[1]) out.push(err(path, "review.subject-dir", `subject must be ${m[1]} for a review in its directory`));
    if (!m && typeof d.subject === "string" && d.subject.startsWith("FND-")) out.push(err(path, "review.subject-dir", "finding reviews live in findings/<FND-id>/reviews/ (§3 REV-)"));
  }
  if (kind === "decision") {
    const m = /^findings\/(FND-\d+)\/decisions\//.exec(path);
    if (m && d.subject !== m[1]) out.push(err(path, "decision.subject-dir", `subject must be ${m[1]} for a decision in its directory`));
    if (d.kind === "contested-adjudication" && d.outcome === "accepted" && d.verified_severity === undefined) {
      out.push(err(path, "decision.verified-severity", "verified_severity: is required when a decision accepts a finding"));
    }
    if (d.outcome === "duplicate" && d.duplicate_of === undefined) out.push(err(path, "decision.duplicate-of", "duplicate_of: is required when the outcome is duplicate"));
  }
  if (kind === "lead") {
    const sq = Array.isArray(d.source_questions) ? d.source_questions.length : 0;
    const fu = Array.isArray(d.from_follow_ups) ? d.from_follow_ups.length : 0;
    if (sq === 0 && fu === 0) out.push(err(path, "schema.required", "source_questions: is required unless from_follow_ups names the follow-up leads promoted (ADR 0016)"));
  }
  if (kind === "baseline-pin") {
    const m = PIN_ID.exec(String(d.id ?? ""));
    if (m) {
      if (d.baseline !== m[1]) out.push(err(path, "pin.baseline", `baseline must be ${m[1]} to match the ID`));
      if (d.key !== m[2]) out.push(err(path, "pin.key", `key must be ${m[2]} to match the ID`));
      const expectedDir = m[1] === "EXT" ? "baseline/external/" : `baseline/${m[1]}/`;
      if (!path.startsWith(expectedDir)) out.push(err(path, "pin.location", `pin files live in ${expectedDir}`));
    }
    if (d.paths && typeof d.paths === "object") {
      for (const [p, v] of Object.entries(d.paths as Record<string, unknown>)) {
        if (p.endsWith("/") && v !== "unverified") out.push(err(path, "pin.directory-path", `paths.${p}: directory entries must have the value unverified`));
      }
    }
    if (Array.isArray(d.license_paths) && d.paths && typeof d.paths === "object") {
      for (const p of d.license_paths) {
        if (!(String(p) in (d.paths as Record<string, unknown>))) out.push(err(path, "pin.license-paths", `license_paths: ${String(p)} is not one of this pin's paths`));
      }
    }
    if (d.first_party !== undefined && d.first_party !== false) {
      if (!isFirstPartyRepo(String(d.repo ?? ""))) out.push(err(path, "pin.first-party", `first_party: true is allowed only for ${FIRST_PARTY_REPOS.join(", ")} (ADR 0023)`));
      if (d.lane !== "as-deployed") out.push(err(path, "pin.first-party", "first_party: true needs lane: as-deployed (ADR 0023)"));
    }
    const commit = String(d.commit ?? "");
    if (d.object_format === "sha1" && commit.length !== 40) out.push(err(path, "pin.object-format", "commit must be 40 hex digits for object_format sha1"));
    if (d.object_format === "sha256" && commit.length !== 64) out.push(err(path, "pin.object-format", "commit must be 64 hex digits for object_format sha256"));
  }
  if (kind === "adapter") {
    const m = /^crosstest\/adapters\/(ADP-\d+)\//.exec(path);
    if (!m || m[1] !== d.id) out.push(err(path, "id.file-name", "adapters live in crosstest/adapters/<ADP-id>/<ADP-id>.md"));
  }
  return out;
}
