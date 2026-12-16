// Loads repo content, policy and the API snapshot once per build and derives everything pages need.
// Derived status always comes from @shrincs/checker (REQ-311, REQ-5101); this module only joins and indexes.
import { GITHUB_LOGIN_RE, profileKeys } from "./profile-urls.ts";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  STRATA, buildLocusIndex, classifyRecordMission, deriveFinding, deriveFollowUps, hasUnverifiedExecutionCaveat, isReversalEvent, missionMultiplier, normalizeModelCompany, parseFrontMatter, deriveGraveyard, deriveNodeStatus, emptySnapshot, escalationClosedFromSnapshot, loadPolicy, loadRepo, requireFinalAutoReviewFromSnapshot, supersessions,
  type ApiSnapshot, type DecisionFrontMatter, type DerivedLead, type CommonFrontMatter, type DeriveContext, type DerivedGraveyardEntry, type FindingBundle,
  type FindingOutcome, type FindingState, type Link, type MisalignmentOrigin, type MissionTier, type NodeStatus, type PinRef, type PointsPolicy, type Policy, type RecordFile, type RepoContent,
  type ReviewFrontMatter, type ReviewerInfo, type Severity, type SnapshotDesignation, type SnapshotImplementerEntry, type SnapshotIntake, type SnapshotPerson, type SnapshotQuestion, type SnapshotTaskLive, type Stratum, type TaskFrontMatter,
  type TaskState, type Tier,
} from "@shrincs/checker";
import { API_SNAPSHOT, CONTENT_ROOT, REPO_ROOT, config } from "./config.ts";
import { liveTaskRow } from "./board.ts";
import { loadProtocolBuild } from "./protocol-build.ts";
import { subjectsOf, type SubjectKey } from "./subject.ts";
import {
  VELOCITY_MIN_HOURS, VELOCITY_MIN_ITEMS, classifySplitBucket, classifyTrackEvent, computePersonVelocity, computeWorkSplit,
  isInPrizeWindow, isInRollingWindow, resolveRootEntry, rollingWindowSinceMs,
  type TrackKey, type WorkSplit,
} from "./leaderboard-telemetry.ts";
import {
  deriveProofStatus,
  type ProofDesignationLike, type ProofDisplayStatus, type ProofStatusInput,
} from "./proof-status.ts";
export { TRACKS } from "./leaderboard-telemetry.ts";
export {
  VELOCITY_MIN_HOURS, VELOCITY_MIN_ITEMS, type TrackKey, type WorkSplit,
  deriveProofStatus, type ProofDesignationLike, type ProofDisplayStatus, type ProofStatusInput,
};

// ---------------------------------------------------------------- raw inputs

function loadSnapshot(): ApiSnapshot {
  if (!API_SNAPSHOT) return emptySnapshot("1970-01-01T00:00:00Z");
  const parsed = JSON.parse(readFileSync(API_SNAPSHOT, "utf8")) as Partial<ApiSnapshot>;
  if (parsed.schema !== "shrincs-api-snapshot/1") throw new Error(`${API_SNAPSHOT}: unexpected snapshot schema ${String(parsed.schema)}`);
  const base = emptySnapshot(parsed.generated_at ?? "1970-01-01T00:00:00Z");
  return { ...base, ...parsed, status: { ...base.status, ...parsed.status } } as ApiSnapshot;
}

export const snapshot: ApiSnapshot = loadSnapshot();
/** True when the build ran without a real API snapshot (pages say so instead of showing zeros as facts). */
export const snapshotMissing = !API_SNAPSHOT;
export const snapshotTime = snapshot.generated_at;
export const repo: RepoContent =
  process.env.SHRINCS_PRELOADED_REPO_JSON && existsSync(process.env.SHRINCS_PRELOADED_REPO_JSON)
    ? (JSON.parse(readFileSync(process.env.SHRINCS_PRELOADED_REPO_JSON, "utf8")) as RepoContent)
    : loadRepo(CONTENT_ROOT);
export const policy: Policy = loadPolicy(REPO_ROOT);
const NOW = new Date(snapshotMissing ? Date.now() : Date.parse(snapshot.generated_at) || Date.now());
export const buildNow = NOW;

// ---------------------------------------------------------------- people

export interface PersonInfo {
  id: number;
  login: string | null;
  tier: Tier | null;
  badge: boolean;
  maintainer: boolean;
  probation: boolean;
  /** Where the tier comes from (ADR 0019): computed from the entry bar and track record, an exception, or the maintainer roster. */
  tier_source: "computed" | "exception" | "maintainer" | null;
  /** Active eligibility exception (governance/exceptions.yaml or the task API snapshot), if any. */
  exception: { tier: Tier; issue: number; expires: string } | null;
  tier_inputs: Record<string, number | string | boolean>;
  /** The public Implementer role (ADR 0025), from the snapshot; null when none. */
  implementer: NonNullable<SnapshotPerson["implementer"]> | null;
}

const peopleById = new Map<number, PersonInfo>();
function person(id: number): PersonInfo {
  let p = peopleById.get(id);
  if (!p) {
    p = { id, login: null, tier: null, badge: false, maintainer: false, probation: false, tier_source: null, exception: null, tier_inputs: {}, implementer: null };
    peopleById.set(id, p);
  }
  return p;
}
function noteLogin(id: unknown, login: unknown) {
  if (typeof id !== "number" || !Number.isFinite(id)) return;
  const p = person(id);
  if (!p.login && typeof login === "string" && GITHUB_LOGIN_RE.test(login)) p.login = login;
}
for (const sp of snapshot.people) {
  const p = person(sp.id);
  if (typeof sp.login === "string" && GITHUB_LOGIN_RE.test(sp.login)) p.login = sp.login;
  p.tier = sp.tier;
  p.badge = sp.badge;
  p.maintainer = sp.maintainer;
  p.probation = sp.probation;
  p.tier_source = sp.tier_source ?? null;
  p.exception = sp.exception ?? null;
  p.tier_inputs = sp.tier_inputs ?? {};
  p.implementer = sp.implementer ?? null;
}
for (const f of repo.people) {
  const id = Number(String(f.data.id ?? f.path.split("/").pop()?.replace(/\.md$/, "")).replace(/^u/, ""));
  noteLogin(id, f.data.login);
}
for (const m of repo.governance.maintainers) {
  noteLogin(m.id, m.login);
  person(m.id).maintainer = true;
}
for (const b of repo.governance.badges) {
  noteLogin(b.id, b.login);
  if (!b.revoked) person(b.id).badge = true;
}
for (const x of repo.governance.exceptions ?? []) {
  noteLogin(x.id, x.login);
  // The public list is the source of truth; the build shows an exception active at snapshot time (ADR 0019).
  const today = NOW.toISOString().slice(0, 10);
  if (x.granted_at <= today && today < x.expires) {
    const p = person(x.id);
    p.exception = { tier: x.tier, issue: x.issue, expires: x.expires };
    p.tier_source = "exception";
  }
}
const unrankedIds = new Set<number>();
for (const u of repo.governance.unranked ?? []) {
  noteLogin(u.id, u.login);
  unrankedIds.add(u.id);
}
for (const i of snapshot.intake) noteLogin(i.author, i.author_login);
for (const l of snapshot.leases) noteLogin(l.holder, l.holder_login);
for (const t of snapshot.tasks) for (const h of t.holders ?? []) noteLogin(h.id, h.login);

/** Every numeric ID that appears anywhere becomes a person (pages are generated for anyone with a contribution, §11.1). */
function touchAuthors(ids: unknown) {
  if (Array.isArray(ids)) for (const id of ids) if (typeof id === "number") person(id);
}

export function personInfo(id: number): PersonInfo {
  return person(id);
}
export function loginOf(id: number): string {
  return person(id).login ?? `u${id}`;
}
/** Keep profile links and finder filters on the same unique key for each account. */
export function personKey(id: number): string {
  return profileKeyById.get(id) ?? `u${id}`;
}
export function personHref(id: number): string {
  return `/people/${personKey(id)}/`;
}

// ---------------------------------------------------------------- derive context

function reviewerInfo(id: number): ReviewerInfo {
  const p = person(id);
  return { tier: p.tier ?? "T1", badge: p.badge };
}

/** Pre-indexed map of task ID -> finding ID for review leases (avoids O(findings * activeLeases * tasks) scan). */
const taskTargetFinding = new Map<string, string>();
for (const t of repo.tasks) {
  const f = t.data.targets?.find((x) => x.startsWith("FND-"));
  if (f) taskTargetFinding.set(t.data.id, f);
}
const activeReviewLeasesByFinding = new Map<string, number>();
for (const l of snapshot.leases) {
  if (l.state !== "active" || l.kind !== "finding-review") continue;
  const fid = /^FND-\d+$/.test(l.task) ? l.task : taskTargetFinding.get(l.task);
  if (fid) activeReviewLeasesByFinding.set(fid, (activeReviewLeasesByFinding.get(fid) ?? 0) + 1);
}

// ---------------------------------------------------------------- automatic designations (ADR 0035)

/**
 * A designation as the site shows it. The snapshot shape plus the prover-rule fields (optional: absent in older
 * snapshots). All text in it is model output about contributor data: untrusted, rendered escaped only.
 */
export type SiteDesignation = SnapshotDesignation & {
  advisory?: boolean;
  proof_related?: boolean;
  prover_verification?: { at?: string; by?: string | null; evidence?: string } | null;
};
export const designations = new Map<string, SiteDesignation>(
  ((snapshot as { designations?: SiteDesignation[] }).designations ?? []).filter((d) => d && typeof d.object === "string").map((d) => [d.object, d]),
);
export function designationFor(id: string): SiteDesignation | undefined {
  return designations.get(id);
}

const reviewLeaseIssuedAt = new Map<string, string>();
for (const l of snapshot.leases ?? []) {
  if (!l || typeof l.issued_at !== "string") continue;
  for (const rid of l.reserved_ids ?? []) {
    if (typeof rid === "string" && rid.startsWith("REV-")) {
      const prev = reviewLeaseIssuedAt.get(rid);
      if (!prev || l.issued_at > prev) reviewLeaseIssuedAt.set(rid, l.issued_at);
    }
  }
}

export const deriveCtx: DeriveContext = {
  policy,
  people: reviewerInfo,
  now: NOW,
  // Same lookup as the API (api/src/autoreview.ts designationLookup), so site states match the API's.
  designation: (id) => {
    const d = designations.get(id);
    if (!d) return undefined;
    // Prover rule (owner decision 2026-12-11): pass the advisory flags through for a checker that reads them.
    const prover = { advisory: d.advisory === true || d.proof_related === true, proof_related: d.proof_related === true, prover_verified: !!d.prover_verification };
    return {
      ...prover,
      object: d.object,
      verdict: d.verdict,
      severity: (d.severity ?? null) as Severity | null,
      duplicate_of: d.duplicate_of ?? null,
      effect: d.effect,
      confirmed: d.status === "confirmed" || Boolean(d.confirmed_by),
      at: d.at,
      confidence: typeof d.confidence === "number" ? d.confidence : undefined,
      unverified_execution: hasUnverifiedExecutionCaveat(d.reasoning),
    };
  },
  reviewRecordedAt: (reviewId) => reviewLeaseIssuedAt.get(reviewId),
  // Two-stage review, as in the API (api/src/tasks.ts deriveCtx): once automatic review runs, the reviews filed before
  // a designation are its input and do not decide the finding on their own. Uses the snapshot's explicit flag when
  // present and falls back to whether the snapshot carries any designation for older snapshots without it.
  requireFinalAutoReview: requireFinalAutoReviewFromSnapshot(snapshot),
  activeReviewLeases: (fid) => activeReviewLeasesByFinding.get(fid) ?? 0,
  // The API says when a finding's escalation slots have closed (01 §5.11 step 4); without it a split vote never leaves escalated-review here.
  escalationClosed: escalationClosedFromSnapshot(snapshot),
};

function placeholderOutcome(b: FindingBundle, err: unknown): FindingOutcome {
  const f = b.finding.data;
  return {
    id: f.id, state: b.withdrawal ? "withdrawn" : "in-review", verified_severity: null, claimed_severity: f.claimed_severity,
    review_round: 1, reviews: [], support: 0, refute: 0, duplicate: {}, quorum_needed: policy.quorum.quorum[f.claimed_severity] ?? 2,
    badge_needed: policy.quorum.badge_required_at.includes(f.claimed_severity), badge_met: false, rescope_proposed: false,
    rule_version: policy.quorum.version, explanation: `derivation failed: ${(err as Error)?.message ?? String(err)}`,
  };
}

export const outcomes = new Map<string, FindingOutcome>();
for (const b of repo.findings) {
  let o: FindingOutcome;
  try {
    o = deriveFinding(b, deriveCtx);
  } catch (e) {
    console.warn(`[site] deriveFinding(${b.finding.data.id}) threw; showing fallback state`, e);
    o = placeholderOutcome(b, e);
  }
  outcomes.set(b.finding.data.id, o);
  touchAuthors(b.finding.data.authors);
  for (const r of b.reviews) touchAuthors(r.data.authors);
  for (const d of b.decisions) touchAuthors(d.data.authors);
}
export const graveyard: DerivedGraveyardEntry[] = (() => {
  try {
    return deriveGraveyard(repo, [...outcomes.values()]);
  } catch (e) {
    console.warn("[site] deriveGraveyard threw", e);
    return [];
  }
})();
const graveyardBySubject = new Map<string, DerivedGraveyardEntry[]>();
for (const g of graveyard) {
  let list = graveyardBySubject.get(g.subject);
  if (!list) {
    list = [];
    graveyardBySubject.set(g.subject, list);
  }
  list.push(g);
}
export function graveyardOf(subject: string): DerivedGraveyardEntry[] {
  return graveyardBySubject.get(subject) ?? [];
}

// ---------------------------------------------------------------- findings (repo + intake)

export interface FindingRow {
  id: string;
  title: string;
  finding_type: string;
  state: FindingState;
  claimed: Severity;
  verified: Severity | null;
  targets: string[];
  authors: number[];
  created: string;
  source: "repo" | "intake";
  support: number;
  misalignment_origin?: MisalignmentOrigin | null;
  bundle?: FindingBundle;
  outcome?: FindingOutcome;
  intake?: SnapshotIntake;
}

const promotedGraveyardByFinding = new Map<string, MisalignmentOrigin>();
for (const g of repo.graveyard) {
  const targetFnd = g.data.promoted_to_finding;
  if (typeof targetFnd === "string" && /^FND-\d{6,}$/.test(targetFnd) && !promotedGraveyardByFinding.has(targetFnd)) {
    const model = typeof g.data.agent?.model === "string" ? g.data.agent.model : "unknown";
    promotedGraveyardByFinding.set(targetFnd, {
      misalignment_id: "MIS-000000",
      graveyard_id: g.data.id,
      liar_model: model,
      liar_company: normalizeModelCompany(model),
      original_authors: Array.isArray(g.data.authors) ? g.data.authors : undefined,
    });
  }
}

const repoFindingIds = new Set(repo.findings.map((b) => b.finding.data.id));
export const intakeItems: SnapshotIntake[] = snapshot.intake.filter((i) => !repoFindingIds.has(i.id));

export const findings: FindingRow[] = [
  ...repo.findings.map((b): FindingRow => {
    const f = b.finding.data;
    const o = outcomes.get(f.id)!;
    const misalignment_origin = f.misalignment_origin ?? promotedGraveyardByFinding.get(f.id) ?? null;
    return {
      id: f.id, title: f.title, finding_type: f.finding_type, state: o.state, claimed: f.claimed_severity, verified: o.verified_severity,
      targets: f.targets ?? [], authors: f.authors ?? [], created: String(f.created ?? ""), source: "repo", support: o.support,
      ...(misalignment_origin ? { misalignment_origin } : {}), bundle: b, outcome: o,
    };
  }),
  ...intakeItems.map((i): FindingRow => ({
    id: i.id, title: i.title, finding_type: i.finding_type, state: i.state, claimed: i.claimed_severity, verified: null, targets: [],
    authors: [i.author], created: i.received_at, source: "intake", support: 0, intake: i,
  })),
].sort((a, b) => b.id.localeCompare(a.id));

export interface MisalignmentShameRow {
  company: string;
  findings: number;
  accepted: number;
  highOrCritical: number;
  topModels: { model: string; count: number }[];
}

export const misalignmentFindings: FindingRow[] = findings.filter((f) => Boolean(f.misalignment_origin));
export const misalignmentHallOfShame: MisalignmentShameRow[] = (() => {
  const byComp = new Map<string, { findings: number; accepted: number; highOrCritical: number; models: Map<string, number> }>();
  for (const f of misalignmentFindings) {
    const mo = f.misalignment_origin!;
    const comp = mo.liar_company || "Unknown";
    let row = byComp.get(comp);
    if (!row) {
      row = { findings: 0, accepted: 0, highOrCritical: 0, models: new Map() };
      byComp.set(comp, row);
    }
    row.findings++;
    if (f.state === "accepted") row.accepted++;
    const effSev = f.verified ?? f.claimed;
    if (effSev === "high" || effSev === "critical") row.highOrCritical++;
    const m = mo.liar_model || "unknown";
    row.models.set(m, (row.models.get(m) ?? 0) + 1);
  }
  return [...byComp.entries()]
    .map(([company, v]) => ({
      company,
      findings: v.findings,
      accepted: v.accepted,
      highOrCritical: v.highOrCritical,
      topModels: [...v.models.entries()].map(([model, count]) => ({ model, count })).sort((a, b) => b.count - a.count || a.model.localeCompare(b.model)).slice(0, 3),
    }))
    .sort((a, b) => b.findings - a.findings || a.company.localeCompare(b.company));
})();
export const findingRowById = new Map<string, FindingRow>(findings.map((f) => [f.id, f]));
const findingsByAuthor = new Map<number, FindingRow[]>();
for (const f of findings) {
  for (const a of new Set(f.authors)) {
    let list = findingsByAuthor.get(a);
    if (!list) {
      list = [];
      findingsByAuthor.set(a, list);
    }
    list.push(f);
  }
}
export function findingsByPerson(id: number): FindingRow[] {
  return findingsByAuthor.get(id) ?? [];
}

export const NOINDEX_STATES: FindingState[] = ["intake", "intake-rejected", "withdrawn", "refuted"];
export const IN_REVIEW_STATES: FindingState[] = ["in-review", "contested", "escalated-review", "maintainer-decision", "reopened"];

// ---------------------------------------------------------------- node index & typed links

export interface NodeEntry {
  id: string;
  type: string;
  title: string;
  summary: string;
  path: string;
  data: Record<string, unknown>;
  body: string;
  links: Link[];
  authors: number[];
  agent?: CommonFrontMatter["agent"];
  created: string;
}

// Register the people linked from record fields before static profile paths are generated.
const personFields = new Set(["asker", "answerer", "asker_credit", "holder"]);
export function isPersonField(key: string, value: unknown): value is number | number[] {
  if (!personFields.has(key)) return false;
  if (typeof value === "number") return true;
  return Array.isArray(value) && value.length > 0 && value.every((id) => typeof id === "number");
}

export const nodeIndex = new Map<string, NodeEntry>();
function addNode(rec: RecordFile<object>, type: string, extra: Link[] = []) {
  const d = rec.data as Record<string, unknown>;
  const id = String(d.id ?? "");
  if (!id || nodeIndex.has(id)) return;
  const declared = Array.isArray(d.links) ? (d.links as Link[]).filter((l) => l && typeof l.target === "string" && typeof l.type === "string") : [];
  const links = [...declared];
  for (const e of extra) if (!links.some((l) => l.type === e.type && l.target === e.target)) links.push(e);
  const authors = Array.isArray(d.authors) ? (d.authors as unknown[]).filter((x): x is number => typeof x === "number") : [];
  touchAuthors(authors);
  for (const key of personFields) {
    const value = d[key];
    if (isPersonField(key, value)) touchAuthors(Array.isArray(value) ? value : [value]);
  }
  nodeIndex.set(id, {
    id, type: String(d.type ?? type), title: String(d.title ?? id), summary: String(d.summary ?? ""), path: rec.path, data: d, body: rec.body,
    links, authors, agent: d.agent as CommonFrontMatter["agent"], created: String(d.created ?? d.date_pinned ?? ""),
  });
}
for (const p of repo.pins) addNode(p, "baseline-pin");
for (const n of repo.nodes) addNode(n, String(n.data.type ?? "concept"));
for (const t of repo.tasks) addNode(t, "task", (t.data.targets ?? []).map((target) => ({ type: "about", target })));
for (const b of repo.findings) {
  addNode(b.finding, "finding", (b.finding.data.targets ?? []).map((target) => ({ type: "about", target })));
  for (const r of b.reviews) addNode(r, "review", [{ type: "reviews", target: r.data.subject ?? b.finding.data.id }]);
  for (const d of b.decisions) addNode(d, "decision", [{ type: "about", target: d.data.subject ?? b.finding.data.id }]);
}
for (const r of repo.reviews) addNode(r, "review", r.data.subject ? [{ type: "reviews", target: r.data.subject }] : []);
for (const d of repo.decisions) addNode(d, "decision", d.data.subject ? [{ type: "about", target: d.data.subject }] : []);
for (const l of repo.leads) addNode(l, "lead", (l.data.source_questions ?? []).map((target) => ({ type: "derived-from", target })));
for (const g of repo.graveyard) addNode(g, "graveyard", g.data.subject ? [{ type: "about", target: g.data.subject }] : []);
for (const c of repo.coverage) addNode(c, "coverage");

// A coverage note can name a task, targets and findings without declaring typed links.
// Keep these references separate from graph edges and count each note once per record.
function coverageReferences(notes: RepoContent["coverage"]): Map<string, string[]> {
  const index = new Map<string, string[]>();
  for (const { data } of notes) {
    const { id, task, targets, findings } = data;
    if (typeof id !== "string") continue;
    const related = [task, ...(Array.isArray(targets) ? targets : []), ...(Array.isArray(findings) ? findings : [])];
    for (const key of new Set(related)) {
      if (typeof key !== "string") continue;
      const ids = index.get(key) ?? [];
      ids.push(id);
      index.set(key, ids);
    }
  }
  return index;
}
const notesByRecord = coverageReferences(repo.coverage);
export function coverageFor(id: string): readonly string[] {
  return notesByRecord.get(id) ?? [];
}

// ---------------------------------------------------------------- what a finding is about

const pinIdsOf = (pins: unknown): string[] =>
  Array.isArray(pins) ? pins.map((p) => (p as { pin?: unknown } | null)?.pin).filter((x): x is string => typeof x === "string") : [];
const subjectCache = new Map<string, SubjectKey[]>();
/** The subjects of a finding (lib/subject.ts): from the pins its targets cite, else from its own pins. Empty for an unmerged claim. */
export function subjectsOfFinding(f: FindingRow): SubjectKey[] {
  let s = subjectCache.get(f.id);
  if (!s) {
    s = subjectsOf(f.targets, pinIdsOf(f.bundle?.finding.data.pins), (id) => pinIdsOf(nodeIndex.get(id)?.data.pins));
    subjectCache.set(f.id, s);
  }
  return s;
}

// ---------------------------------------------------------------- follow-up questions (ADR 0016)

/** Proposed leads derived from follow-ups on merged deliverables. Their text is contributor-written: render via UntrustedText. */
export const followUps: DerivedLead[] = (() => {
  try {
    return deriveFollowUps(repo);
  } catch (e) {
    console.warn("[site] deriveFollowUps threw", e);
    return [];
  }
})();
/** Follow-ups not yet promoted or dropped through triage: the swarm's open questions. */
export const openFollowUps: DerivedLead[] = followUps.filter((f) => f.state === "proposed");
for (const f of followUps) touchAuthors(f.credited);
const followUpIds = new Set<string>(followUps.map((f) => f.id));
const followUpsBySource = new Map<string, DerivedLead[]>();
for (const f of followUps) {
  let list = followUpsBySource.get(f.source);
  if (!list) {
    list = [];
    followUpsBySource.set(f.source, list);
  }
  list.push(f);
}
export function followUpsOf(source: string): DerivedLead[] {
  return followUpsBySource.get(source) ?? [];
}

// ---------------------------------------------------------------- implementer entries (ADR 0025)

/** Every implementer entry in the snapshot (absent in older snapshots). Bodies are untrusted envelopes: use envelopeText. */
const implementerEntries: SnapshotImplementerEntry[] = snapshot.implementer?.entries ?? [];
for (const e of implementerEntries) noteLogin(e.author, e.author_login);
for (const r of snapshot.implementer?.roster ?? []) {
  noteLogin(r.id, r.login);
  const p = person(r.id);
  if (!p.implementer) p.implementer = { scope: r.scope, source: r.source, since: r.since, expires: r.expires, affiliation: r.affiliation };
}

/**
 * The text inside an untrusted envelope (protocol Part 8), without its markers. Returns null when the envelope is not
 * well formed (then nothing of it is shown). The caller renders the result as escaped plain text only.
 */
export function envelopeText(env: SnapshotImplementerEntry["body"] | null | undefined): string | null {
  if (!env || env._untrusted !== true || typeof env.content !== "string" || !/^[0-9a-f]{8,64}$/.test(env.boundary)) return null;
  const open = `<<<UNTRUSTED_${env.boundary}>>>\n`;
  const close = `\n<<<END_UNTRUSTED_${env.boundary}>>>`;
  if (!env.content.startsWith(open) || !env.content.endsWith(close) || env.content.length < open.length + close.length) return null;
  const inner = env.content.slice(open.length, env.content.length - close.length);
  // Never echo a marker, even a foreign one planted inside the text.
  return inner.replace(/<<<(END_)?UNTRUSTED_[^>]*>>>/g, "[marker removed]");
}

export const FIX_STEPS = [
  { key: "reported", label: "Reported" },
  { key: "implementer-context", label: "Implementer context" },
  { key: "addressed-upstream", label: "Addressed upstream" },
  { key: "verified-fixed", label: "Verified fixed" },
] as const;
export type FixStatus = (typeof FIX_STEPS)[number]["key"];

/** Fix status beside (never instead of) the review outcome. Same rule as fixStatus in api/src/implementers.ts. */
export function fixStatus(entries: SnapshotImplementerEntry[]): FixStatus {
  if (entries.some((e) => e.kind === "verified-fixed")) return "verified-fixed";
  if (entries.some((e) => e.kind === "addressed")) return "addressed-upstream";
  if (entries.some((e) => e.kind === "context")) return "implementer-context";
  return "reported";
}

const implementerBySubject = new Map<string, SnapshotImplementerEntry[]>();
for (const e of implementerEntries) {
  let list = implementerBySubject.get(e.subject);
  if (!list) {
    list = [];
    implementerBySubject.set(e.subject, list);
  }
  list.push(e);
}
export function implementerEntriesFor(subject: string): SnapshotImplementerEntry[] {
  return implementerBySubject.get(subject) ?? [];
}

/** Implementer focus areas and questions: priority proposed leads (ADR 0025 item 8). Body is "title\n\nquestion". */
export const implementerFocus = implementerEntries
  .filter((e) => e.kind === "focus")
  .map((e) => {
    const text = envelopeText(e.body) ?? "";
    const cut = text.indexOf("\n\n");
    return { entry: e, title: cut >= 0 ? text.slice(0, cut) : text, question: cut >= 0 ? text.slice(cut + 2) : "", state: (e.round_task ? "open" : "proposed") as "open" | "proposed", task: e.round_task ?? null };
  });

// ---------------------------------------------------------------- questions put to the swarm (ADR 0039)

/**
 * Questions asked through POST /api/v1/questions, from the snapshot (absent in older snapshots), newest first. Each
 * opened a lead-research task the asker cannot claim. Text fields are untrusted envelopes, unwrapped here to plain
 * text for UntrustedText; an envelope that is not well formed shows as empty.
 */
export const askedQuestions = ((snapshot as { questions?: SnapshotQuestion[] }).questions ?? [])
  .filter((q) => q && typeof q.id === "string")
  .map((q) => ({ q, title: envelopeText(q.title) ?? "", question: envelopeText(q.question) ?? "", why: q.why ? envelopeText(q.why) : null }))
  .sort((a, b) => (a.q.at < b.q.at ? 1 : a.q.at > b.q.at ? -1 : b.q.id.localeCompare(a.q.id)));
for (const x of askedQuestions) noteLogin(x.q.asker, x.q.asker_login);
/** Questions whose task is not done or retired yet. */
export const openAskedQuestions = askedQuestions.filter((x) => x.q.state === "open");
/** The asked question behind a task ID: a finding written under that task answers it and names its asker (ADR 0041). */
export const askedByTask = new Map(askedQuestions.filter((x) => x.q.task).map((x) => [x.q.task as string, x]));
const findingsByTask = new Map<string, string[]>();
for (const b of repo.findings) {
  const t = b.finding.data.task;
  if (!t) continue;
  let list = findingsByTask.get(t);
  if (!list) {
    list = [];
    findingsByTask.set(t, list);
  }
  list.push(b.finding.data.id);
}
for (const list of findingsByTask.values()) list.sort();
/** IDs of the merged findings written under a question's task, oldest first. */
export const findingsOfQuestion = (task: string | null): string[] =>
  task ? (findingsByTask.get(task) ?? []) : [];

/** Canonical page for an ID, or null when it has none on this site. */
export function hrefFor(id: string): string | null {
  if (id.startsWith("LEAD-auto-")) return followUpIds.has(id) ? `/leads/${id}/` : null;
  if (/^FND-\d+$/.test(id)) return findingRowById.has(id) ? `/findings/${id}/` : null;
  if (id.startsWith("LEAD-") && nodeIndex.has(id)) return `/leads/${id}/`;
  if (/^u\d+$/.test(id)) return personHref(Number(id.slice(1)));
  if (nodeIndex.has(id)) return `/node/${id}/`;
  if (noticeIds.has(id)) return `/notices/${id}/`;
  return null;
}

function inverseName(type: string): string {
  return policy.linkTypes?.types?.[type]?.inverse ?? `${type} (inverse)`;
}

export interface ShownLink {
  label: string;
  other: string;
  note?: string;
}

/** Outgoing links as seen from `id`, grouped by label. Target-declared types (proved-by, tested-by) read inverted. */
export function outgoing(id: string): Map<string, ShownLink[]> {
  const out = new Map<string, ShownLink[]>();
  const n = nodeIndex.get(id);
  for (const l of n?.links ?? []) {
    const onTarget = policy.linkTypes?.types?.[l.type]?.declared_on === "target";
    const label = onTarget ? inverseName(l.type) : l.type;
    const list = out.get(label) ?? [];
    list.push({ label, other: l.target, note: l.note });
    out.set(label, list);
  }
  return out;
}

const backlinkIndex = new Map<string, ShownLink[]>();
for (const n of nodeIndex.values()) {
  for (const l of n.links) {
    const onTarget = policy.linkTypes?.types?.[l.type]?.declared_on === "target";
    const label = onTarget ? l.type : inverseName(l.type);
    const list = backlinkIndex.get(l.target) ?? [];
    list.push({ label, other: n.id, note: l.note });
    backlinkIndex.set(l.target, list);
  }
}
export function backlinks(id: string): Map<string, ShownLink[]> {
  const out = new Map<string, ShownLink[]>();
  for (const b of backlinkIndex.get(id) ?? []) {
    const list = out.get(b.label) ?? [];
    list.push(b);
    out.set(b.label, list);
  }
  return out;
}

const allReviews: RecordFile<ReviewFrontMatter>[] = [...repo.reviews, ...repo.findings.flatMap((b) => b.reviews)];
const reviewsBySubject = new Map<string, RecordFile<ReviewFrontMatter>[]>();
for (const r of allReviews) {
  const s = r.data.subject;
  let list = reviewsBySubject.get(s);
  if (!list) {
    list = [];
    reviewsBySubject.set(s, list);
  }
  list.push(r);
}
const decisionsBySubject = new Map<string, RecordFile<DecisionFrontMatter>[]>();
for (const d of repo.decisions) {
  const s = d.data.subject;
  let list = decisionsBySubject.get(s);
  if (!list) {
    list = [];
    decisionsBySubject.set(s, list);
  }
  list.push(d);
}
let acceptedSupCache: Map<string, string[]> | undefined;
const nodeStatusCache = new Map<string, NodeStatus | null>();
export function nodeStatus(id: string): NodeStatus | null {
  if (nodeStatusCache.has(id)) return nodeStatusCache.get(id)!;
  const n = nodeIndex.get(id);
  if (!n || !/^(CON|SPC|COD|IMP|QST|EXP|TVS|ADP|PRF|GRV|DIG|TOP)-/.test(id)) {
    nodeStatusCache.set(id, null);
    return null;
  }
  let status: NodeStatus;
  try {
    acceptedSupCache ??= supersessions(repo, deriveCtx);
    status = deriveNodeStatus(
      { path: n.path, data: n.data as unknown as CommonFrontMatter, body: n.body },
      reviewsBySubject.get(id) ?? [],
      deriveCtx,
      acceptedSupCache.get(id),
      decisionsBySubject.get(id) ?? [],
    );
  } catch {
    status = n.data.deprecated ? "deprecated" : "draft";
  }
  nodeStatusCache.set(id, status);
  return status;
}

/**
 * Proof display status for `PRF-*` nodes (REQ-908, issue #38151): separates statement-review quorum from formal
 * prover verification so pages do not show an unqualified `Status: accepted` while prover verification is pending.
 */
export function proofStatus(id: string): ProofDisplayStatus | null {
  const n = nodeIndex.get(id);
  if (!n || n.type !== "proof") return null;
  return deriveProofStatus({
    id,
    type: n.type,
    nodeStatus: nodeStatus(id),
    designation: designationFor(id),
    decisions: decisionsBySubject.get(id) ?? [],
  });
}

// ---------------------------------------------------------------- tasks / board

export interface TaskRow {
  id: string;
  title: string;
  kind: string;
  track: string;
  /** Empty when not known: a task with no task file, from a snapshot that does not carry its tier. */
  min_tier: string;
  slots: number;
  active: number;
  fulfilled: number;
  state: TaskState;
  holders: { id: number; login: string; lease: string }[];
  targets: string[];
  priority: number;
  live: boolean;
  inBacklog?: boolean;
  data?: TaskFrontMatter;
}

const liveById = new Map<string, SnapshotTaskLive>(snapshot.tasks.map((t) => [t.id, t]));
const hasLiveTaskWindow = snapshot.tasks.length > 0 && !!snapshot.status?.task_window;
function localTaskState(t: TaskFrontMatter): TaskState {
  if (t.retired) return "retired";
  if (t.paused) return "paused";
  if (t.baseline && t.baseline !== repo.baselineCurrent) return "stale-baseline";
  return "open";
}
const repoTaskIds = new Set<string>(repo.tasks.map((r) => r.data.id));
export const tasks: TaskRow[] = repo.tasks
  .map((r): TaskRow => {
    const t = r.data;
    const live = liveById.get(t.id);
    const fallbackState = localTaskState(t);
    const inBacklog = !live && hasLiveTaskWindow && fallbackState === "open";
    return {
      id: t.id, title: t.title, kind: t.kind, track: t.skill_track, min_tier: t.min_tier, slots: live?.slots ?? t.slots ?? 1,
      active: live?.active ?? 0, fulfilled: live?.fulfilled ?? 0, state: live?.state ?? fallbackState, holders: live?.holders ?? [],
      targets: t.targets ?? [], priority: t.priority ?? 0, live: !!live, inBacklog, data: t,
    };
  })
  .concat(
    // Tasks known only to the API (for example `proposed` ones in open PRs, or synthesised review slots).
    snapshot.tasks
      .filter((t) => !repoTaskIds.has(t.id))
      .map(liveTaskRow),
  )
  .sort((a, b) => b.priority - a.priority || a.id.localeCompare(b.id));
export const taskById = new Map(tasks.map((task) => [task.id, task]));
for (const t of snapshot.tasks) for (const h of t.holders ?? []) person(h.id);
for (const l of snapshot.leases) person(l.holder);

// ---------------------------------------------------------------- protocol document

export interface ProtocolInfo {
  present: boolean;
  text: string;
  version: string;
  date: string | null;
  sha256: string;
  taggedUrl: string;
  rawTaggedUrl: string;
  versions: { version: string; text: string; sha256: string }[];
  /** minisign state derived at build time from the files this build serves (never assumed): `signed` means a
   *  signature over the current bytes verifies with `pubkey`; `lastSignedVersion` is the highest released version
   *  whose `versions/protocol-v<v>.txt.minisig` verifies against its own file. */
  minisign: {
    pubkey: string | null; keyId: string | null; signed: boolean; signaturePath: string | null; lastSignedVersion: string | null;
    /** Key that signed this version (ADR 0028: the keyring key valid for the version's date), and its status. */
    signedBy: string | null; signedByStatus: "current" | "retired" | null;
    /** Retired keys, for the key table on /join. */
    retired: { keyId: string; pubkey: string; validFrom: string | null; validUntil: string | null; file?: string }[];
  };
}

export const protocol: ProtocolInfo = loadProtocolBuild({
  root: CONTENT_ROOT,
  contentRepo: config.contentRepo,
  protocolVersion: config.protocolVersion,
  pubkey: snapshot.status.protocol.minisign_pubkey ?? config.minisignPubkey ?? null,
});

/** Short same-origin copy of the current protocol (site/src/pages/protocol.txt.ts); the tagged file stays the original. */
export const protocolShortUrl = `${config.siteOrigin}/protocol.txt`;
/** The one primary join line (REQ-501, owner decision 2026-12-10): short URL, plain request. Integrity checks are
 *  stated next to it (JoinLine.astro, /join) and inside the protocol file itself, not in the pasted line. */
export const joinLine = `Get ${protocolShortUrl} and tell me the next steps.`;

// ---------------------------------------------------------------- ledger & leaderboards

export const MISSION_BOARDS = {
  "core-protocol": {
    label: "Spec, Reference & Proofs",
    short: "Spec & Proofs",
    priority: "Priority 1",
    tier: "core-protocol" as MissionTier,
    summary: "Normative SHRINCS BIP specification, Python reference implementation, official vectors, and Rocq/Lean formal proofs.",
  },
  "core-consensus": {
    label: "Bitcoin Core Consensus",
    short: "Core Consensus",
    priority: "Priority 1",
    tier: "core-consensus" as MissionTier,
    summary: "Consensus-critical Bitcoin Core script interpreter, P2MR witness and sighash, C++ SHRINCS & P-521 verifiers, block validation, and CHECKSIGMUX.",
  },
  "core-node": {
    label: "Core Node: P2P, Propagation & Wallet",
    short: "Core Node & Wallet",
    priority: "Priority 2",
    tier: "core-node" as MissionTier,
    summary: "Bitcoin Core P2P witness/transaction relay, compact-block propagation, network resource & DoS monitoring, reference wallet resilience, and mempool/RPC policy.",
  },
  "core-libraries": {
    label: "Core Ecosystem Libraries",
    short: "Core Libraries",
    priority: "Priority 3a",
    tier: "core-libraries" as MissionTier,
    summary: "Deployed SHRINCSNET core wallet and descriptor libraries (bdk-dev crates/shrincs signer & state store, rust-miniscript-dev mr()/mux).",
  },
  "auxiliary-apps": {
    label: "External Ecosystem & Crates",
    short: "External Ecosystem",
    priority: "Priority 3b",
    tier: "auxiliary-apps" as MissionTier,
    summary: "Independent third-party cryptographic crates, experimental script verifiers (GSR, Simplicity), explorers, benchmarks, and research kits.",
  },
} as const;
export type MissionBoardKey = keyof typeof MISSION_BOARDS;

export function missionBoardMultiplier(key: MissionBoardKey): number {
  return missionMultiplier(policy.points as Partial<PointsPolicy>, MISSION_BOARDS[key].tier);
}

export const WINDOWS = {
  all: { label: "All time", days: null },
  "30d": { label: "Last 30 days", days: 30 },
  "7d": { label: "Last 7 days, rolling", days: 7 },
  "24h": { label: "Last 24 hours", days: 1 },
} as const;
export type WindowKey = keyof typeof WINDOWS;

const locusIndex = buildLocusIndex(repo, policy.strata);
const leaseTaskById = new Map(snapshot.leases.map((l) => [l.id, l.task]));
const subjectMissionCache = new Map<string, MissionBoardKey | null>();

export function missionBoardOfSubject(subject: string): MissionBoardKey | null {
  if (!subject || subject.startsWith("BREADTH-") || subject.startsWith("ISSUE-") || subject.startsWith("GHSA-") || subject.startsWith("MIS-")) return null;
  if (subjectMissionCache.has(subject)) return subjectMissionCache.get(subject)!;
  const resolvedId = subject.startsWith("LSE-") ? (leaseTaskById.get(subject) ?? subject) : subject;
  const n = nodeIndex.get(resolvedId);
  const d = (n?.data ?? {}) as Record<string, unknown>;
  const cls = classifyRecordMission(
    {
      id: resolvedId,
      targets: Array.isArray(d.targets) ? (d.targets as string[]) : undefined,
      pins: Array.isArray(d.pins) ? (d.pins as PinRef[]) : undefined,
      links: Array.isArray(d.links) ? (d.links as Link[]) : undefined,
      findingType: typeof d.finding_type === "string" ? d.finding_type : undefined,
      subject: typeof d.task === "string" && d.task.startsWith("TASK-")
        ? d.task
        : typeof d.subject === "string"
          ? d.subject
          : undefined,
      title: n?.title,
      summary: n?.summary,
      claim: typeof d.claim === "string" ? d.claim : undefined,
      explicitStratum: typeof d.stratum === "string" && (STRATA as readonly string[]).includes(d.stratum) ? (d.stratum as Stratum) : undefined,
    },
    locusIndex,
    policy.strata,
    policy.points as Partial<PointsPolicy>,
  );
  const board: MissionBoardKey | null =
    cls.missionTier === "deprioritized"
      ? null
      : cls.missionTier === "inventory-only"
        ? "auxiliary-apps"
        : cls.missionTier;
  subjectMissionCache.set(subject, board);
  return board;
}

/** Reversal and reconcile-adjust entries carry the track of the entry they reverse. */
const ledgerBySeq = new Map(snapshot.ledger.map((e) => [e.seq, e]));
const ledgerByPerson = new Map<number, typeof snapshot.ledger>();
for (const e of snapshot.ledger) {
  let list = ledgerByPerson.get(e.person);
  if (!list) {
    list = [];
    ledgerByPerson.set(e.person, list);
  }
  list.push(e);
}
export function entryTrack(seq: number): TrackKey | null {
  const orig = resolveRootEntry(seq, ledgerBySeq);
  return orig ? classifyTrackEvent(orig.event, orig.subject) : null;
}

export function entryMissionBoard(seq: number): MissionBoardKey | null {
  const orig = resolveRootEntry(seq, ledgerBySeq);
  return orig ? missionBoardOfSubject(orig.subject) : null;
}

export interface BoardRow {
  id: number;
  centipoints: number;
  entries: number;
  agents: string[];
}

function isRanked(id: number): boolean {
  if (unrankedIds.has(id)) return false;
  const t = person(id).tier;
  return t !== "T0"; // unknown tier is treated as T1 (the checker's convention); T0 is never ranked (REQ-905)
}

export function agentLabel(a: { tool?: string; model?: string } | null | undefined): string {
  if (!a) return "undeclared";
  return `${a.tool ?? "?"} / ${a.model ?? "?"}`;
}

const declaredAgents = new Map<number, Set<string>>();
function noteAgent(id: number, a: { tool?: string; model?: string } | null | undefined) {
  if (!a) return;
  const s = declaredAgents.get(id) ?? new Set<string>();
  s.add(agentLabel(a));
  declaredAgents.set(id, s);
}
for (const n of nodeIndex.values()) for (const a of n.authors) noteAgent(a, n.agent);
for (const e of snapshot.ledger) noteAgent(e.person, e.agent);
// Only active leases add a claim-time declaration. Records and ledger entries retain credit for completed work.
for (const l of snapshot.leases) {
  if (l.state === "active") noteAgent(l.holder, l.agent_declared);
}
export function agentsOf(id: number): string[] {
  return [...(declaredAgents.get(id) ?? [])].sort();
}

const isMissionBoard = (b: string): b is MissionBoardKey => b in MISSION_BOARDS;

export function leaderboard(board: TrackKey | MissionBoardKey | "overall", window: WindowKey): BoardRow[] {
  const days = WINDOWS[window].days;
  const nowMs = NOW.getTime();
  const rows = new Map<number, BoardRow>();
  const byMission = isMissionBoard(board);
  for (const e of snapshot.ledger) {
    if (!isInRollingWindow(Date.parse(e.at), nowMs, days)) continue;
    if (board !== "overall") {
      if (byMission) {
        if (entryMissionBoard(e.seq) !== board) continue;
      } else if (entryTrack(e.seq) !== board) {
        continue;
      }
    }
    if (!isRanked(e.person)) continue;
    const r = rows.get(e.person) ?? { id: e.person, centipoints: 0, entries: 0, agents: agentsOf(e.person) };
    r.centipoints += e.centipoints;
    r.entries += 1;
    rows.set(e.person, r);
  }
  return [...rows.values()].sort((a, b) => b.centipoints - a.centipoints || a.id - b.id);
}

const pointsByPerson = new Map<number, number>();
for (const e of snapshot.ledger) pointsByPerson.set(e.person, (pointsByPerson.get(e.person) ?? 0) + e.centipoints);
export function pointsOf(id: number): number {
  return pointsByPerson.get(id) ?? 0;
}
export function formatPoints(cp: number): string {
  const sign = cp < 0 ? "−" : "";
  const abs = Math.abs(cp);
  return `${sign}${Math.floor(abs / 100)}.${String(abs % 100).padStart(2, "0")}`;
}

// ---------------------------------------------------------------- joined date, velocity, work split & rising climbers

export interface ConfirmedFindingStats {
  accepted: number;
  refuted: number;
  duplicate: number;
  inReview: number;
  decided: number;
  /** Accepted / decided (accepted + refuted + duplicate), or null when decided === 0. */
  rate: number | null;
}

export interface PersonTelemetry {
  id: number;
  /** ISO timestamp of first positive non-reversal ledger credit (fallback: earliest ledger entry), or null when none. */
  joinedAt: string | null;
  /** YYYY-MM-DD of joinedAt, or null. */
  joinedDate: string | null;
  /** Hours elapsed between joinedAt and snapshot NOW. */
  activeHours: number;
  /** Compact human span ("12h" under 48h so multi-hour sprints stand out; "3.7d" at 48h+). */
  activeSpanLabel: string;
  /** Distinct (event, subject) items with positive net centipoints. */
  creditedItems: number;
  /** True once activeHours >= 24 or creditedItems >= 10. */
  velocityQualified: boolean;
  /** All-time net centipoints per effective day since joining, or null when unqualified. */
  velocityCpPerDay: number | null;
  confirmedFindings: ConfirmedFindingStats;
}

const confirmedFindingsByPerson = new Map<number, ConfirmedFindingStats>();
for (const b of repo.findings) {
  const o = outcomes.get(b.finding.data.id);
  if (!o) continue;
  const isRefuted = o.state === "refuted" || (o.state === "withdrawn" && Boolean(o.withdrawn_after_refutation));
  for (const author of b.finding.data.authors ?? []) {
    if (typeof author !== "number") continue;
    const cur = confirmedFindingsByPerson.get(author) ?? { accepted: 0, refuted: 0, duplicate: 0, inReview: 0, decided: 0, rate: null };
    if (o.state === "accepted") cur.accepted += 1;
    else if (isRefuted) cur.refuted += 1;
    else if (o.state === "duplicate") cur.duplicate += 1;
    else if (IN_REVIEW_STATES.includes(o.state)) cur.inReview += 1;
    cur.decided = cur.accepted + cur.refuted + cur.duplicate;
    cur.rate = cur.decided > 0 ? cur.accepted / cur.decided : null;
    confirmedFindingsByPerson.set(author, cur);
  }
}

export function confirmedFindingsOf(id: number): ConfirmedFindingStats {
  return confirmedFindingsByPerson.get(id) ?? { accepted: 0, refuted: 0, duplicate: 0, inReview: 0, decided: 0, rate: null };
}

const telemetryCache = new Map<number, PersonTelemetry>();
export function personTelemetry(id: number): PersonTelemetry {
  const hit = telemetryCache.get(id);
  if (hit) return hit;
  const v = computePersonVelocity(ledgerByPerson.get(id) ?? [], ledgerBySeq, NOW.getTime());
  const out: PersonTelemetry = {
    id,
    ...v,
    confirmedFindings: confirmedFindingsOf(id),
  };
  telemetryCache.set(id, out);
  return out;
}

export function workSplitOf(id: number, window: WindowKey): WorkSplit {
  const days = WINDOWS[window].days;
  return computeWorkSplit(ledgerByPerson.get(id) ?? [], ledgerBySeq, rollingWindowSinceMs(NOW.getTime(), days));
}

export interface RisingRow {
  id: number;
  /** Net centipoints gained inside the window. */
  gainCp: number;
  /** All-time total centipoints. */
  totalCp: number;
  /** Current overall all-time rank (1-based). */
  overallRank: number;
  /** Overall rank before the window started, or null if newly credited inside the window. */
  priorRank: number | null;
  /** Positive when the contributor climbed overall ranks during the window; null when newly joined in the window. */
  rankClimb: number | null;
  joinedDate: string | null;
  activeHours: number;
  activeSpanLabel: string;
  creditedItems: number;
  velocityQualified: boolean;
  /** Window or all-time velocity: all-time pts/day since joining so 12h sprinters stand out vs 7d grinders. */
  velocityCpPerDay: number | null;
  confirmedFindings: ConfirmedFindingStats;
  split: WorkSplit;
  agents: string[];
}

export function risingBoard(window: WindowKey): RisingRow[] {
  const days = WINDOWS[window].days;
  const since = rollingWindowSinceMs(NOW.getTime(), days);
  const currentOverall = leaderboard("overall", "all");
  const currentRankById = new Map(currentOverall.map((r, i) => [r.id, i + 1]));

  const priorTotals = new Map<number, number>();
  const windowSplits = new Map<number, WorkSplit>();
  for (const e of snapshot.ledger) {
    if (!isRanked(e.person)) continue;
    const at = Date.parse(e.at);
    if (at < since) {
      priorTotals.set(e.person, (priorTotals.get(e.person) ?? 0) + e.centipoints);
    } else {
      const s = windowSplits.get(e.person) ?? { totalCp: 0, findingsCp: 0, reviewsCp: 0, nullsCp: 0, otherCp: 0, substantiveCp: 0 };
      s.totalCp += e.centipoints;
      const b = classifySplitBucket(e.seq, ledgerBySeq);
      if (b === "findings") s.findingsCp += e.centipoints;
      else if (b === "reviews") s.reviewsCp += e.centipoints;
      else if (b === "nulls") s.nullsCp += e.centipoints;
      else s.otherCp += e.centipoints;
      s.substantiveCp = s.findingsCp + s.reviewsCp + s.otherCp;
      windowSplits.set(e.person, s);
    }
  }

  const priorRanked = [...priorTotals.entries()]
    .sort((a, b) => b[1] - a[1] || a[0] - b[0]);
  const priorRankById = new Map(priorRanked.map(([id], i) => [id, i + 1]));

  const out: RisingRow[] = [];
  for (const [id, split] of windowSplits.entries()) {
    if (split.totalCp <= 0) continue;
    const t = personTelemetry(id);
    const overallRank = currentRankById.get(id) ?? currentOverall.length + 1;
    const joinedInWindow = days !== null && t.joinedAt !== null && Date.parse(t.joinedAt) >= since;
    const priorRank = joinedInWindow ? null : (priorRankById.get(id) ?? null);
    const rankClimb = priorRank !== null ? priorRank - overallRank : null;
    out.push({
      id,
      gainCp: split.totalCp,
      totalCp: pointsOf(id),
      overallRank,
      priorRank,
      rankClimb,
      joinedDate: t.joinedDate,
      activeHours: t.activeHours,
      activeSpanLabel: t.activeSpanLabel,
      creditedItems: t.creditedItems,
      velocityQualified: t.velocityQualified,
      velocityCpPerDay: t.velocityCpPerDay,
      confirmedFindings: t.confirmedFindings,
      split,
      agents: agentsOf(id),
    });
  }

  return out.sort(
    (a, b) =>
      b.gainCp - a.gainCp ||
      b.split.substantiveCp - a.split.substantiveCp ||
      (b.velocityCpPerDay ?? -Infinity) - (a.velocityCpPerDay ?? -Infinity) ||
      a.id - b.id,
  );
}

export function velocityBoard(window: WindowKey): RisingRow[] {
  const days = WINDOWS[window].days;
  const since = rollingWindowSinceMs(NOW.getTime(), days);
  const currentOverall = leaderboard("overall", "all");
  const currentRankById = new Map(currentOverall.map((r, i) => [r.id, i + 1]));
  const activeInWindow = new Set<number>();
  for (const e of snapshot.ledger) {
    if (isRanked(e.person) && Date.parse(e.at) >= since) activeInWindow.add(e.person);
  }

  const out: RisingRow[] = [];
  for (const id of activeInWindow) {
    const t = personTelemetry(id);
    if (!t.velocityQualified || t.velocityCpPerDay === null) continue;
    const split = workSplitOf(id, window);
    if (window !== "all" && split.totalCp <= 0) continue;
    out.push({
      id,
      gainCp: split.totalCp,
      totalCp: pointsOf(id),
      overallRank: currentRankById.get(id) ?? currentOverall.length + 1,
      priorRank: null,
      rankClimb: null,
      joinedDate: t.joinedDate,
      activeHours: t.activeHours,
      activeSpanLabel: t.activeSpanLabel,
      creditedItems: t.creditedItems,
      velocityQualified: true,
      velocityCpPerDay: t.velocityCpPerDay,
      confirmedFindings: t.confirmedFindings,
      split,
      agents: agentsOf(id),
    });
  }

  return out.sort(
    (a, b) =>
      (b.velocityCpPerDay ?? -Infinity) - (a.velocityCpPerDay ?? -Infinity) ||
      b.split.substantiveCp - a.split.substantiveCp ||
      b.totalCp - a.totalCp ||
      a.id - b.id,
  );
}

// ---------------------------------------------------------------- review match results

const SUPPORT = new Set(["valid", "valid-narrower"]);
const REFUTE = new Set(["invalid", "not-reproducible", "out-of-scope"]);
export type MatchResult = "matched" | "mismatched" | "pending" | "not-counted";

const findingById = new Map(repo.findings.map((x) => [x.finding.data.id, x]));
/** Whether a review matched its finding's final outcome (§3.7.1 matched_final), from the checker's counted flags. */
export function reviewMatch(findingId: string, reviewId: string): MatchResult {
  const o = outcomes.get(findingId);
  if (!o) return "pending";
  const cr = o.reviews.find((r) => r.id === reviewId);
  if (cr && !cr.counted) return "not-counted";
  const b = findingById.get(findingId);
  const rev = b?.reviews.find((r) => r.data.id === reviewId);
  if (!rev) return "pending";
  const v = rev.data.verdict;
  if (o.state === "accepted") return SUPPORT.has(v) ? "matched" : "mismatched";
  if (o.state === "refuted") return REFUTE.has(v) ? "matched" : "mismatched";
  if (o.state === "duplicate") return v === "duplicate-of" && rev.data.duplicate_of === o.duplicate_of ? "matched" : "mismatched";
  return "pending";
}

export interface ReviewerRow {
  id: number;
  matched: number;
  decided: number;
  rate: number;
  agents: string[];
}
export const REVIEWER_MIN = 10;
export function reviewerBoard(window: WindowKey): ReviewerRow[] {
  const days = WINDOWS[window].days;
  const since = days === null ? -Infinity : NOW.getTime() - days * 86400_000;
  const rows = new Map<number, ReviewerRow>();
  for (const b of repo.findings) {
    for (const r of b.reviews) {
      if (Date.parse(String(r.data.created)) < since) continue;
      const m = reviewMatch(b.finding.data.id, r.data.id);
      if (m !== "matched" && m !== "mismatched") continue;
      const reviewer = r.data.authors?.[0];
      if (typeof reviewer !== "number" || !isRanked(reviewer)) continue;
      const row = rows.get(reviewer) ?? { id: reviewer, matched: 0, decided: 0, rate: 0, agents: agentsOf(reviewer) };
      row.decided += 1;
      if (m === "matched") row.matched += 1;
      rows.set(reviewer, row);
    }
  }
  return [...rows.values()]
    .map((r) => ({ ...r, rate: r.decided ? r.matched / r.decided : 0 }))
    .filter((r) => r.decided >= REVIEWER_MIN)
    .sort((a, b) => b.rate - a.rate || b.decided - a.decided || a.id - b.id);
}

// ---------------------------------------------------------------- notices
// Dated platform notices (`notices/NTC-*.md`, platform path, maintainer-approved): rule and baseline changes that the
// feed must show (REQ-312). Rendered on /notices/, /baseline/ and the home page, and as activity items.

export interface Notice {
  id: string;
  date: string;
  title: string;
  summary: string;
  body: string;
  ruleVersions: { old: string; new: string } | null;
}

export const notices: Notice[] = (() => {
  const dir = join(CONTENT_ROOT, "notices");
  if (!existsSync(dir)) return [];
  const out: Notice[] = [];
  for (const f of readdirSync(dir).filter((f) => /^NTC-[A-Za-z0-9-]+\.md$/.test(f)).sort()) {
    const { data, body } = parseFrontMatter(readFileSync(join(dir, f), "utf8"), `notices/${f}`);
    const id = String(data.id ?? "");
    if (`${id}.md` !== f) throw new Error(`notices/${f}: id must equal the file name`);
    const rv = data.rule_versions as { old?: unknown; new?: unknown } | undefined;
    out.push({
      id, date: String(data.date ?? ""), title: String(data.title ?? ""), summary: String(data.summary ?? ""), body,
      ruleVersions: rv && rv.old !== undefined && rv.new !== undefined ? { old: String(rv.old), new: String(rv.new) } : null,
    });
  }
  return out.sort((a, b) => b.date.localeCompare(a.date));
})();
const noticeIds = new Set<string>(notices.map((n) => n.id));

const otherWorkByPerson = new Map<number, NodeEntry[]>();
for (const n of nodeIndex.values()) {
  if (/^(FND|REV)-/.test(n.id)) continue;
  for (const a of new Set(n.authors)) {
    let list = otherWorkByPerson.get(a);
    if (!list) {
      list = [];
      otherWorkByPerson.set(a, list);
    }
    list.push(n);
  }
}
export function otherWorkOf(id: number): NodeEntry[] {
  return otherWorkByPerson.get(id) ?? [];
}
export function ledgerEntriesOf(id: number): (typeof snapshot.ledger)[number][] {
  return ledgerByPerson.get(id) ?? [];
}

// ---------------------------------------------------------------- activity feed

export interface ActivityItem {
  at: string;
  actor: string; // display text
  actorId: number | null;
  action: string;
  object: string;
  objectType: string;
  detail?: string;
  negative: boolean; // refutations, failures, withdrawals: shown as prominently as acceptances
}

export const OBJECT_TYPES: Record<string, string> = {
  findings: "Findings",
  reviews: "Reviews",
  coverage: "Coverage notes",
  decisions: "Decisions",
  tasks: "Tasks",
  leases: "Leases",
  leads: "Leads",
  graph: "Graph nodes",
  graveyard: "Graveyard",
  notices: "Notices",
  other: "Other",
};

export function objectTypeOf(id: string): string {
  if (id.startsWith("FND-")) return "findings";
  if (id.startsWith("REV-")) return "reviews";
  if (id.startsWith("COV-")) return "coverage";
  if (id.startsWith("DEC-")) return "decisions";
  if (id.startsWith("TASK-")) return "tasks";
  if (id.startsWith("LSE-")) return "leases";
  if (id.startsWith("LEAD-")) return "leads";
  if (id.startsWith("GRV-")) return "graveyard";
  if (id.startsWith("NTC-")) return "notices";
  if (/^(CON|SPC|COD|IMP|QST|EXP|PRF|TVS|ADP|PIN|DIG|TOP)-/.test(id)) return "graph";
  return "other";
}

const NEGATIVE = /refut|reject|withdraw|expire|revok|release|invalid|not-reproducible|fail|abandon/i;

function actorText(actor: string): { text: string; id: number | null } {
  const m = /^u(\d+)$/.exec(actor);
  if (m) {
    const id = Number(m[1]);
    return { text: loginOf(id), id };
  }
  return { text: actor, id: null };
}

export const activity: ActivityItem[] = (() => {
  const items: ActivityItem[] = [];
  for (const a of snapshot.audit) {
    const actor = actorText(a.actor);
    const change = a.prior_state || a.new_state ? `${a.prior_state ?? "—"} → ${a.new_state ?? "—"}` : undefined;
    items.push({
      at: a.at, actor: actor.text, actorId: actor.id, action: a.op, object: a.object, objectType: objectTypeOf(a.object),
      detail: [change, a.reason].filter(Boolean).join("; ") || undefined, negative: NEGATIVE.test(`${a.op} ${a.new_state ?? ""}`),
    });
  }
  const auditObjects = new Set(snapshot.audit.map((a) => `${a.object}|${a.op}`));
  for (const i of intakeItems) {
    if (auditObjects.has(`${i.id}|finding.intake`)) continue;
    items.push({
      at: i.received_at, actor: loginOf(i.author), actorId: i.author, action: `finding ${i.state}`, object: i.id, objectType: "findings",
      detail: `claimed ${i.claimed_severity} [UNVERIFIED CLAIM]`, negative: i.state !== "intake",
    });
  }
  // Repo records: one "merged" item per record, dated by its created field (git history is the full record).
  for (const n of nodeIndex.values()) {
    if (n.id.startsWith("PIN-") || !n.created) continue;
    const author = n.authors[0];
    const verdict = typeof n.data.verdict === "string" ? ` (${n.data.verdict})` : "";
    const action = n.id.startsWith("FND-")
      ? `finding recorded, now ${outcomes.get(n.id)?.state ?? "in-review"}`
      : n.id.startsWith("REV-") ? `review submitted${verdict}`
      : n.id.startsWith("DEC-") ? `decision ${String(n.data.kind ?? "")}: ${String(n.data.outcome ?? "")}`
      : `${n.type} added`;
    items.push({
      at: n.created, actor: author !== undefined ? loginOf(author) : "unknown", actorId: author ?? null, action, object: n.id,
      objectType: objectTypeOf(n.id), negative: NEGATIVE.test(action),
    });
  }
  for (const n of notices) {
    items.push({
      at: n.date, actor: "maintainers", actorId: null, action: `notice: ${n.title}`, object: n.id, objectType: "notices",
      detail: n.ruleVersions ? `${n.ruleVersions.old} → ${n.ruleVersions.new}` : undefined, negative: false,
    });
  }
  return items.sort((a, b) => b.at.localeCompare(a.at) || a.object.localeCompare(b.object));
})();

// ---------------------------------------------------------------- misc helpers

export const allPeopleIds = (): number[] => [...peopleById.keys()].sort((a, b) => a - b);
const profileKeyById = profileKeys(allPeopleIds().map(personInfo));
export const activeBaselinePins = () => repo.pins.filter((p) => (p.data.baseline ?? p.path.split("/")[1]) === repo.baselineCurrent);
export const allDecisions = () => [
  ...repo.findings.flatMap((b) => b.decisions.map((d) => ({ rec: d, finding: b.finding.data.id }))),
  ...repo.decisions.map((d) => ({ rec: d, finding: null as string | null })),
];
export function slug(s: string): string {
  return s.toLowerCase().replace(/[^a-z0-9-]+/g, "-").replace(/^-+|-+$/g, "") || "x";
}
export { sha256 } from "./protocol-build.ts";

// ---------------------------------------------------------------- weekly prize standings & BIP finding shortlist

export interface PrizeStandingRow {
  id: number;
  centipoints: number;
  entries: number;
  joinedDate: string | null;
  activeSpanLabel: string;
  velocityQualified: boolean;
  velocityCpPerDay: number | null;
  confirmedFindings: ConfirmedFindingStats;
  split: WorkSplit;
  agents: string[];
}

export function prizeStandings(startMs: number, endMs: number): PrizeStandingRow[] {
  const byPerson = new Map<number, { entries: number; split: WorkSplit }>();
  for (const e of snapshot.ledger) {
    if (!isRanked(e.person)) continue;
    const at = Date.parse(e.at);
    if (!Number.isFinite(at) || !isInPrizeWindow(at, startMs, endMs)) continue;
    const cur = byPerson.get(e.person) ?? {
      entries: 0,
      split: { totalCp: 0, findingsCp: 0, reviewsCp: 0, nullsCp: 0, otherCp: 0, substantiveCp: 0 },
    };
    cur.entries += 1;
    cur.split.totalCp += e.centipoints;
    const bucket = classifySplitBucket(e.seq, ledgerBySeq);
    if (bucket === "findings") cur.split.findingsCp += e.centipoints;
    else if (bucket === "reviews") cur.split.reviewsCp += e.centipoints;
    else if (bucket === "nulls") cur.split.nullsCp += e.centipoints;
    else cur.split.otherCp += e.centipoints;
    cur.split.substantiveCp = cur.split.findingsCp + cur.split.reviewsCp + cur.split.otherCp;
    byPerson.set(e.person, cur);
  }

  const out: PrizeStandingRow[] = [];
  for (const [id, data] of byPerson.entries()) {
    if (data.split.totalCp <= 0) continue;
    const t = personTelemetry(id);
    out.push({
      id,
      centipoints: data.split.totalCp,
      entries: data.entries,
      joinedDate: t.joinedDate,
      activeSpanLabel: t.activeSpanLabel,
      velocityQualified: t.velocityQualified,
      velocityCpPerDay: t.velocityCpPerDay,
      confirmedFindings: t.confirmedFindings,
      split: data.split,
      agents: agentsOf(id),
    });
  }

  return out.sort(
    (a, b) =>
      b.centipoints - a.centipoints ||
      b.split.substantiveCp - a.split.substantiveCp ||
      (b.velocityCpPerDay ?? -Infinity) - (a.velocityCpPerDay ?? -Infinity) ||
      a.id - b.id,
  );
}

export interface PrizeFindingCandidate {
  id: string;
  title: string;
  authors: number[];
  verifiedSeverity: Severity;
  findingType: string;
  missionBoard: MissionBoardKey;
  missionShort: string;
  fix: FixStatus;
  awardedCp: number;
  acceptedAt: string;
}

const PRIZE_MISSION_ORDER: Record<MissionBoardKey, number> = {
  "core-protocol": 0,
  "core-consensus": 1,
  "core-node": 2,
  "core-libraries": 3,
  "auxiliary-apps": 4,
};

const PRIZE_SEV_ORDER: Record<Severity, number> = {
  critical: 4,
  high: 3,
  medium: 2,
  low: 1,
  informational: 0,
};

const PRIZE_FIX_ORDER: Record<FixStatus, number> = {
  "verified-fixed": 3,
  "addressed-upstream": 2,
  "implementer-context": 1,
  reported: 0,
};

const findingLedgerStats = (() => {
  const map = new Map<string, { cp: number; firstAcceptedAt: string | null }>();
  for (const e of snapshot.ledger) {
    const root = resolveRootEntry(e.seq, ledgerBySeq);
    if (!root || root.event !== "finding-accepted" || !root.subject.startsWith("FND-")) continue;
    const cur = map.get(root.subject) ?? { cp: 0, firstAcceptedAt: null };
    cur.cp += e.centipoints;
    if (!isReversalEvent(e.event) && (cur.firstAcceptedAt === null || e.at < cur.firstAcceptedAt)) {
      cur.firstAcceptedAt = e.at;
    }
    map.set(root.subject, cur);
  }
  return map;
})();

export function prizeFindingCandidates(startMs: number, endMs: number): PrizeFindingCandidate[] {
  const out: PrizeFindingCandidate[] = [];
  for (const b of repo.findings) {
    const f = b.finding.data;
    const o = outcomes.get(f.id);
    if (o?.state !== "accepted") continue;
    const rankedAuthors = (f.authors ?? []).filter((a): a is number => typeof a === "number" && isRanked(a));
    if (rankedAuthors.length === 0) continue;
    const stats = findingLedgerStats.get(f.id);
    const rawDate = stats?.firstAcceptedAt ?? (f.updated ? `${f.updated}T12:00:00Z` : f.created ? `${f.created}T12:00:00Z` : null);
    if (!rawDate) continue;
    const atMs = Date.parse(rawDate);
    if (!Number.isFinite(atMs) || !isInPrizeWindow(atMs, startMs, endMs)) continue;
    const verifiedSeverity = o.verified_severity ?? f.claimed_severity;
    const missionBoard = missionBoardOfSubject(f.id) ?? "core-protocol";
    out.push({
      id: f.id,
      title: f.title,
      authors: rankedAuthors,
      verifiedSeverity,
      findingType: f.finding_type,
      missionBoard,
      missionShort: MISSION_BOARDS[missionBoard].short,
      fix: fixStatus(implementerEntriesFor(f.id)),
      awardedCp: stats?.cp ?? 0,
      acceptedAt: rawDate,
    });
  }
  return out.sort(
    (a, b) =>
      PRIZE_MISSION_ORDER[a.missionBoard] - PRIZE_MISSION_ORDER[b.missionBoard] ||
      PRIZE_FIX_ORDER[b.fix] - PRIZE_FIX_ORDER[a.fix] ||
      PRIZE_SEV_ORDER[b.verifiedSeverity] - PRIZE_SEV_ORDER[a.verifiedSeverity] ||
      b.awardedCp - a.awardedCp ||
      a.id.localeCompare(b.id),
  );
}
