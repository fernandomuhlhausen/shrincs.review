//! Points (01 §9.1–9.3, REQ-901–909, policy/points.yaml): outcomes in, ledger entry drafts out. Mirrors checker/src/points.ts.
//! All amounts are integer centipoints. The API assigns seq/time and appends; nothing is edited (REQ-903).
//! Not ported: `answerPoints`, which only the command-line tools use.
use super::{
    derive::{
        CountedReview, DeriveContext, FindingOutcome, acceptance_instant, by_subject, classify_reviews, derive_finding, derive_node_status, is_amnesty_promoted_graveyard,
        latest_round, node_accepted_at, node_decision_outcome, raw_authors, supersessions,
    },
    governance::{active_trusted_reporter, bug_credit_subject},
    locus::{Deprioritization, LocusIndex, MissionClassification, MissionInput, Strata, list}, model::{FindingBundle, RecordFile, Records, RepoContent, SEVERITIES, STRATA},
    text::locale_cmp,
};
use crate::{js::{self, DAY, Folded, HOUR}, util::{Error, Res}};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{cell::RefCell, collections::{BTreeMap, HashMap, HashSet}, rc::Rc, sync::{Arc, LazyLock}};

/// policy/points.yaml as it is: `policy.at(&["points"])`. A caller passes the block and not the policy, as in TypeScript.
pub type PointsPolicy = Value;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LedgerDraft {
    pub person: i64,
    #[serde(serialize_with = "js::serialize_num")]
    pub centipoints: f64,
    pub event: String,
    pub subject: String,
    pub policy_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

type Ask<A, T> = Option<Rc<dyn Fn(A) -> Res<T>>>;

/// Facts from the ledger history the rule needs (REQ-909, §9.2 duplicates and daily caps). None: as if there were none.
/// Override one with `PointsHistory { duplicates_30d: Some(..), ..history.clone() }`.
#[derive(Clone, Default)]
pub struct PointsHistory {
    /// Paid reviews by `reviewer` on `author`'s submissions in the last 30 days, before this computation.
    pub pair_paid: Ask<(i64, i64), f64>,
    /// Maintainer-recorded identity link or one-way review exclusion (REQ-593) between two people.
    pub linked: Ask<(i64, i64), bool>,
    /// Prior non-corroborating duplicates by this person in the last 30 days.
    pub duplicates_30d: Ask<i64, f64>,
    /// Graph points already posted to this person on this UTC day.
    #[allow(clippy::type_complexity)]
    pub graph_points_today: Option<Rc<dyn Fn(i64, &str) -> Res<f64>>>,
    /// Answer points already posted to this person on this UTC day.
    #[allow(clippy::type_complexity)]
    pub answer_points_today: Option<Rc<dyn Fn(i64, &str) -> Res<f64>>>,
}

/// Counters that one settlement shares between finding reviews and object reviews. Pass the same one to both functions.
#[derive(Default)]
pub struct PaidSoFar {
    /// `paidInCall`: payouts by (reviewer, author).
    pub in_call: RefCell<HashMap<(i64, i64), f64>>,
    /// `paidTimestamps`: sliding 30-day payout times by (reviewer, author) (`points-10`).
    pub timestamps: RefCell<HashMap<(i64, i64), Vec<f64>>>,
}

/// `opts` of `pointsForOutcomes`. `paid`, `locusIndex` and `repo` are fields or are derived from them.
#[derive(Clone, Copy)]
pub struct OutcomePointsOptions<'a> {
    pub dctx: &'a DeriveContext,
    pub history: &'a PointsHistory,
    pub repo: Option<&'a RepoContent>,
    /// Built from `repo` when None.
    pub locus_index: Option<&'a LocusIndex>,
    pub paid: &'a PaidSoFar,
}

pub struct ObjectPointsFacts<'a> {
    /// Centipoints fixed at lease time (REQ-904) for the lease that reserved this deliverable's ID. None = none locked.
    #[allow(clippy::type_complexity)]
    pub points_locked: Option<&'a dyn Fn(&str) -> Res<Option<f64>>>,
    /// Pre-derived finding outcomes so settlement does not re-derive findings for breadth milestones.
    pub finding_outcomes: Option<&'a [FindingOutcome]>,
    /// Ledger and link history for pair-cap and linked-account checks on object reviews (`points-9`).
    pub history: &'a PointsHistory,
    pub paid: &'a PaidSoFar,
    /// Accepted REQ-908 `PRF-*` proof IDs settled in the ledger (issue #29120).
    pub accepted_proof_subjects: Option<&'a HashSet<String>>,
}

/// Round half to even (banker's rounding) to an integer.
pub fn round_half_even(x: f64) -> f64 {
    let f = x.floor();
    if ((x - f) - 0.5).abs() < 1e-9 {
        return if f % 2.0 == 0.0 { f } else { f + 1.0 };
    }
    js::round(x)
}

/// Split an integer total by weights. Each share is rounded half-even; any residue from rounding is then
/// assigned ±1 centipoint at a time by largest remainder (ties: earlier index), so the parts always sum
/// exactly to the total (REQ-906: a split never raises the total). ADR-1004.
pub fn split_half_even(total: f64, weights: &[f64]) -> Vec<f64> {
    let sum: f64 = weights.iter().sum();
    if sum <= 0.0 {
        return vec![0.0; weights.len()];
    }
    let raw: Vec<f64> = weights.iter().map(|w| total * w / sum).collect();
    let mut parts: Vec<f64> = raw.iter().map(|r| round_half_even(*r)).collect();
    let mut diff = total - parts.iter().sum::<f64>();
    let rem = |i: usize| raw[i] - raw[i].floor();
    let mut order: Vec<usize> = (0..raw.len()).collect();
    order.sort_by(|a, b| if diff > 0.0 { rem(*b).total_cmp(&rem(*a)) } else { rem(*a).total_cmp(&rem(*b)) }.then(a.cmp(b)));
    for i in order.iter().chain(&order) {
        if diff == 0.0 {
            break;
        }
        let step = if diff > 0.0 { 1.0 } else { -1.0 };
        parts[*i] += step;
        diff -= step;
    }
    parts
}

/// Events `object_points` owns. Settlement reconciles the posted ledger against it for exactly these events, so a
/// hand-posted entry under one of them is treated like any other posted entry of that event.
pub const OBJECT_POINT_EVENTS: [&str; 15] = [
    "graph-accepted", "null-result-accepted", "failed-refutation-accepted", "proof-accepted", "vectors-accepted", "adapter-accepted", "explainer-approved",
    "web-digest-accepted", "web-topic-accepted", "object-review-matched", "object-review-mismatched", "object-rejected",
    "bug-report-accepted", "security-report-accepted", "breadth-bonus",
];

const WINDOW_30D_MS: f64 = 30.0 * DAY as f64;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

// ---- reading the policy ---------------------------------------------------------------------------------------------

/// A number at a path of keys; None for `undefined`, null and anything else.
fn num(pp: &PointsPolicy, path: &[&str]) -> Option<f64> {
    path.iter().try_fold(pp, |v, k| v.get(*k))?.as_f64()
}

/// The same where TypeScript computes with the value as it is: `undefined` gives NaN.
fn raw(pp: &PointsPolicy, path: &[&str]) -> f64 {
    num(pp, path).unwrap_or(f64::NAN)
}

/// `pp[table][severity]` of a table that the rules cannot do without: an error where TypeScript throws.
fn rate(pp: &PointsPolicy, table: &str, severity: &str) -> Res<f64> {
    match pp.get(table) { None | Some(Value::Null) => no_policy(table), Some(_) => Ok(raw(pp, &[table, severity])) }
}

fn no_policy<T>(key: &str) -> Res<T> {
    Err(Error::Internal(format!("TypeError: policy/points.yaml has no {key}")))
}

/// `typeof x === "number" && x > 0 ? x : undefined`.
fn positive(pp: &PointsPolicy, key: &str) -> Option<f64> {
    num(pp, &[key]).filter(|n| *n > 0.0)
}

/// A daily or pair cap: without one there is no limit.
fn cap(pp: &PointsPolicy, key: &str) -> f64 {
    num(pp, &[key]).unwrap_or(MAX_SAFE_INTEGER)
}

/// `SEV_RANK[s]`.
fn sev_rank(s: &str) -> Option<usize> {
    SEVERITIES.iter().position(|x| *x == s)
}

/// Mission-tier priority multiplier from `policy/points.yaml` (1.0 when `mission_multipliers` is absent).
pub fn mission_multiplier(pp: &PointsPolicy, tier: &str) -> f64 {
    num(pp, &["mission_multipliers", tier]).filter(|m| *m > 0.0).unwrap_or(1.0)
}

/// A decay list: `field` of the first step that `prior` is below. None when the policy has no such list.
fn decayed(pp: &PointsPolicy, key: &str, field: &str, prior: f64, otherwise: f64) -> Option<f64> {
    let tiers = pp.get(key)?.as_array().filter(|t| !t.is_empty())?;
    for t in tiers {
        if t.get("max_prior").is_some_and(Value::is_null) || num(t, &["max_prior"]).is_some_and(|max| prior < max) {
            return Some(raw(t, &[field]));
        }
    }
    Some(num(tiers.last()?, &[field]).unwrap_or(otherwise))
}

/// Frontier-first base centipoints for an accepted null-result given `prior_on_target` earlier holds on the same anchor.
pub fn null_result_base_amount(prior_on_target: f64, pp: &PointsPolicy) -> f64 {
    let flat = raw(pp, &["null_result_accepted"]);
    decayed(pp, "null_result_target_decay", "centipoints", prior_on_target, flat).unwrap_or(flat)
}

/// Per-author, per-anchor-target multiplier on accepted `informational` and `low` findings (`points-9`).
pub fn low_finding_decay_multiplier(prior_on_target: f64, pp: &PointsPolicy) -> f64 {
    decayed(pp, "low_finding_target_decay", "multiplier", prior_on_target, 1.0).unwrap_or(1.0)
}

// ---- findings -------------------------------------------------------------------------------------------------------

/// Finder shares from co_finder_shares (REQ-907) or equal. Falls back to equal shares if weights degenerate to <= 0.
pub fn finder_shares(finding: &RecordFile) -> Vec<(i64, f64)> {
    let authors = raw_authors(finding);
    let equal = || authors.iter().map(|a| (*a, 1.0)).collect();
    let Some(shares) = finding.get("co_finder_shares").filter(|s| js::truthy(Some(s))) else { return equal() };
    let weighted: Vec<(i64, f64)> = authors.iter().map(|a| (*a, num(shares, &[&a.to_string()]).filter(|w| *w > 0.0).unwrap_or(0.0))).collect();
    if weighted.iter().map(|w| w.1).sum::<f64>() > 0.0 { weighted } else { equal() }
}

fn owned(r: &RecordFile, key: &str) -> Option<String> {
    r.str(key).map(str::to_owned)
}

fn classify_finding(f: &RecordFile, locus: Option<&LocusIndex>, sp: &Strata, pp: &PointsPolicy) -> Res<MissionClassification> {
    sp.classify_record_mission(&MissionInput {
        id: owned(f, "id"), targets: f.strings("targets"), pins: list(f, "pins").to_vec(), links: list(f, "links").to_vec(), finding_type: owned(f, "finding_type"),
        subject: owned(f, "task").filter(|t| t.starts_with("TASK-")), title: owned(f, "title"), summary: owned(f, "summary"), claim: owned(f, "claim"), explicit_stratum: None,
    }, locus, Some(pp))
}

/// Whether an accepted finding directly addresses a Bitcoin SHRINCS upgrade blocker:
/// 1. Spec-vs-Core or consensus ambiguity/discrepancy inside the Core security perimeter;
/// 2. Bitcoin Core P2P/block-propagation, network resource/DoS bounds, or Core reference wallet resilience;
/// 3. Consensus block-validation / Tripwire / CHECKSIGMUX integration hazards;
/// 4. Stateful FXMSS counter/backup/recovery or PSBT state-reuse security hazards.
pub fn is_upgrade_hazard_finding(f: &RecordFile, verified_severity: &str, cls: &MissionClassification, pp: &PointsPolicy) -> bool {
    static STATE_PIN: LazyLock<Folded> = LazyLock::new(|| Folded::new(r"(^|[/_:-])(state|counter|recovery|file[_-]?store)([./_:\s-]|$)"));
    if cls.mission_tier == "deprioritized" || num(pp, &["upgrade_hazard_bonus", "multiplier"]).is_none_or(|m| m <= 1.0) {
        return false;
    }
    let min_severity = match pp["upgrade_hazard_bonus"].get("min_severity") { None | Some(Value::Null) => "medium", Some(s) => s.as_str().unwrap_or("") };
    if sev_rank(verified_severity).unwrap_or(0) < sev_rank(min_severity).unwrap_or(2) {
        return false;
    }
    let (targets, pins) = (f.strings("targets"), list(f, "pins"));
    let is_core_perimeter = matches!(cls.stratum, "core-protocol" | "core-consensus" | "core-node");
    if is_core_perimeter && matches!(f.str("finding_type"), Some("discrepancy" | "ambiguity")) {
        return true;
    }
    if cls.stratum == "core-node" {
        if cls.sublayer == "node-resource-monitoring" {
            return true;
        }
        let nexus = || Deprioritization { targets: &targets, pins, texts: [f.str("title"), f.str("summary"), f.str("claim")], ..Deprioritization::default() }.has_shrincs_upgrade_nexus();
        if cls.sublayer == "node-reference-wallet" && nexus() {
            return true;
        }
    }
    if cls.stratum == "core-consensus" && matches!(cls.sublayer.as_str(), "consensus-validation" | "consensus-csm") {
        return true;
    }
    if targets.iter().any(|t| matches!(t.as_str(), "CON-bitcoin-state-reuse" | "CON-state-counter" | "CON-stateful-hbs" | "CON-p2mr-tripwire" | "CON-checksigmux"
        | "SPC-on-managing-state" | "SPC-statefulness-safety" | "SPC-docs-state-md"))
    {
        return true;
    }
    let text = |p: &Value, key: &str| p.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    cls.mission_tier == "core-libraries"
        && (targets.iter().any(|t| ["-state", "-counter", "-psbt", "-recovery", "-file-store"].iter().any(|s| t.contains(s)))
            || pins.iter().any(|p| STATE_PIN.is_match(&format!("{} {}", text(p, "path"), text(p, "symbol")))))
}

/// `Date.parse(value)` in ms, NaN for anything that is no readable date.
fn date_ms(s: Option<&str>) -> f64 {
    s.and_then(js::parse_date).map_or(f64::NAN, |t| t as f64)
}

/// How many of `times` lie in the 30 days up to `at`.
fn within_30d(times: &[f64], at: f64) -> f64 {
    times.iter().filter(|t| at - **t >= 0.0 && at - **t <= WINDOW_30D_MS).count() as f64
}

fn is_linked(history: &PointsHistory, reviewer: i64, authors: &[i64]) -> Res<bool> {
    if let Some(linked) = &history.linked {
        for a in authors {
            if linked((reviewer, *a))? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

impl PaidSoFar {
    /// Whether a payout to `reviewer` is allowed: not linked to an author, and within the sliding 30-day pair window
    /// (REQ-909). An allowed one is recorded against every co-author pair. Capped or linked shares are simply not paid.
    fn may_pay(&self, history: &PointsHistory, reviewer: i64, authors: &[i64], at: f64, pair_cap: f64) -> Res<bool> {
        if is_linked(history, reviewer, authors)? {
            return Ok(false);
        }
        let authors = if authors.is_empty() { &[0] } else { authors };
        let (mut in_call, mut timestamps) = (self.in_call.borrow_mut(), self.timestamps.borrow_mut());
        for a in authors {
            let key = (reviewer, *a);
            let mut count = in_call.get(&key).copied().unwrap_or(0.0);
            if at.is_finite() {
                let times = timestamps.get(&key).map_or(&[][..], Vec::as_slice);
                count = (count - times.len() as f64).max(0.0) + within_30d(times, at);
            }
            let prior = match &history.pair_paid { Some(f) => f(key)?, None => 0.0 } + count;
            if prior >= pair_cap {
                return Ok(false);
            }
        }
        for a in authors {
            let key = (reviewer, *a);
            *in_call.entry(key).or_default() += 1.0;
            if at.is_finite() {
                timestamps.entry(key).or_default().push(at);
            }
        }
        Ok(true)
    }
}

struct FindingPointsOptions<'a> {
    history: &'a PointsHistory,
    /// Non-corroborating duplicates of each person in the last 30 days, from `history` and from this call.
    duplicates_30d: &'a dyn Fn(i64) -> Res<f64>,
    /// When this finding is a duplicate: whether it arrived within the corroboration window of the canonical one.
    corroborates: bool,
    cls: &'a MissionClassification,
    /// Counter of prior accepted informational/low findings by (author, anchor target) (`points-9`).
    prior_low: &'a mut HashMap<(i64, String), f64>,
    paid: &'a PaidSoFar,
}

/// Anchors of a record, for the decay per target.
fn anchors(cls: &MissionClassification) -> &[String] {
    if cls.anchor_targets.is_empty() { std::slice::from_ref(&cls.anchor_target) } else { &cls.anchor_targets }
}

/// Ledger drafts for one decided finding (§9.2). Non-terminal states yield nothing (REQ-901).
/// Pair cap and linked-people rules (REQ-909) apply to every review/refutation payout; the per-pair counts
/// include payouts made earlier in the same call through `paid`.
fn finding_points(bundle: &FindingBundle, outcome: &FindingOutcome, pp: &PointsPolicy, opts: FindingPointsOptions) -> Res<Vec<LedgerDraft>> {
    let f = &bundle.finding;
    let authors = raw_authors(f);
    let claimed = f.str("claimed_severity").unwrap_or("");
    let m_mult = mission_multiplier(pp, &opts.cls.mission_tier);
    let draft = |person: i64, centipoints: f64, event: &str, note: Option<&CountedReview>| LedgerDraft {
        person, centipoints, event: event.into(), subject: f.id().into(), policy_version: version(pp), note: note.map(|r| r.id.clone()),
    };
    let mut out: Vec<LedgerDraft> = vec![];

    let created: HashMap<&str, &str> = bundle.reviews.iter().filter_map(|r| Some((r.str("id")?, r.str("created")?))).collect();
    let pair_cap = raw(pp, &["pair_cap_per_30d"]);
    let may_pay = |r: &CountedReview| opts.paid.may_pay(opts.history, r.reviewer, &authors, date_ms(created.get(r.id.as_str()).copied().or(f.str("created"))), pair_cap);
    let counted = || outcome.reviews.iter().filter(|r| r.counted);
    let supporters: Vec<&CountedReview> = counted().filter(|r| matches!(r.verdict.as_str(), "valid" | "valid-narrower")).collect();
    let refuters: Vec<&CountedReview> = counted().filter(|r| matches!(r.verdict.as_str(), "invalid" | "not-reproducible" | "out-of-scope")).collect();

    match outcome.state.as_str() {
        "accepted" => {
            let s = outcome.verified_severity.as_deref().unwrap_or(claimed);
            let rank = |s: &str| sev_rank(s).unwrap_or(0);
            let sev_gap = rank(claimed) as i64 - rank(s) as i64;
            let haircut = match sev_gap { 2.. => positive(pp, "overclaim_haircut"), 1 => positive(pp, "overclaim_one_tier_haircut"), _ => None }.filter(|h| *h <= 1.0).unwrap_or(1.0);
            let overclaimed = sev_gap >= 2 || (sev_gap == 1 && haircut < 1.0);
            let hazard_mult = if is_upgrade_hazard_finding(f, s, opts.cls, pp) { raw(pp, &["upgrade_hazard_bonus", "multiplier"]) } else { 1.0 };
            let finder_award = round_half_even(rate(pp, "finding_accepted", s)? * m_mult * hazard_mult * haircut);
            let base_review_award = round_half_even(rate(pp, "review_matched_accept", s)? * m_mult);
            let calib_bonus = if overclaimed { positive(pp, "review_calibration_bonus").map_or(0.0, |b| round_half_even(b * m_mult)) } else { 0.0 };
            let shares = finder_shares(f);
            let weights: Vec<f64> = shares.iter().map(|sh| sh.1).collect();
            for (base, (person, _)) in split_half_even(finder_award, &weights).into_iter().zip(shares) {
                if base == 0.0 {
                    continue;
                }
                let mut cp = base;
                if rank(s) <= 1 {
                    let mut prior = 0.0;
                    for anchor in anchors(opts.cls) {
                        let n = opts.prior_low.entry((person, anchor.clone())).or_default();
                        prior = f64::max(prior, *n);
                        *n += 1.0;
                    }
                    cp = round_half_even(base * low_finding_decay_multiplier(prior, pp));
                }
                if cp != 0.0 {
                    out.push(draft(person, cp, "finding-accepted", None));
                }
            }
            if !supporters.is_empty() {
                let n = supporters.len() as f64;
                let pool_mult = positive(pp, "accept_review_pool_max_multiples").map_or(n, |max| n.min(max));
                let review_shares = split_half_even(pool_mult * base_review_award, &vec![1.0; supporters.len()]);
                for (r, share) in supporters.iter().zip(review_shares) {
                    if may_pay(r)? {
                        let calibrated = overclaimed && (r.verdict == "valid-narrower" || r.level.as_deref() == Some(s));
                        let award = share + if calibrated { calib_bonus } else { 0.0 };
                        if award != 0.0 {
                            out.push(draft(r.reviewer, award, "review-matched", Some(r)));
                        }
                    }
                }
            }
            let wrong_refute_penalty = num(pp, &["review_mismatched_refute", s]).unwrap_or(0.0);
            if wrong_refute_penalty < 0.0 {
                out.extend(refuters.iter().map(|r| draft(r.reviewer, wrong_refute_penalty, "review-mismatched", Some(r))));
            }
        }
        state if state == "refuted" || (state == "withdrawn" && outcome.withdrawn_after_refutation == Some(true)) => {
            let scale = if js::truthy(pp.get("scale_refutation_penalty_by_mission")) { m_mult.max(1.0) } else { 1.0 };
            let penalty = round_half_even(rate(pp, "finding_refuted", claimed)? * scale);
            // The submitter carries the penalty (authors[0], which the gate ties to the PR author). Co-authors are listed by
            // the submitter without their consent, so splitting by co_finder_shares would let a finder hand the whole
            // penalty to someone else.
            if let Some(submitter) = authors.first() && penalty != 0.0 {
                out.push(draft(*submitter, penalty, "finding-refuted", None));
            }
            let wrong_accept_penalty = num(pp, &["review_mismatched_accept", claimed]).unwrap_or(0.0);
            let mut wrong_accept_total = 0.0;
            if wrong_accept_penalty < 0.0 {
                for r in &supporters {
                    out.push(draft(r.reviewer, wrong_accept_penalty, "review-mismatched", Some(r)));
                    wrong_accept_total += wrong_accept_penalty;
                }
            }
            // Q(claimed): for non-accepted outcomes `quorum_needed` is the claimed level's quorum (plus any echo-review extra).
            // Core-perimeter refutations and overturned false "valid" rubber-stamps boost the refutation bounty pool while
            // remaining strictly bounded by |finder penalty| + |wrong-reviewer penalties| so total net sum stays <= 0.
            let per_refuter = round_half_even(rate(pp, "base_refute_rate", claimed)? * m_mult.max(1.0));
            let overturn_bonus = if supporters.is_empty() { 0.0 } else { round_half_even(num(pp, &["fact_check_overturn_bonus", claimed]).unwrap_or(0.0) * m_mult.max(1.0)) };
            let max_zero_sum_pool = penalty.abs() + f64::abs(wrong_accept_total);
            let pool = js::min(max_zero_sum_pool, outcome.quorum_needed * per_refuter + supporters.len() as f64 * overturn_bonus);
            if !refuters.is_empty() && (pool > 0.0 || pool.is_nan()) {
                for (r, part) in refuters.iter().zip(split_half_even(pool, &vec![1.0; refuters.len()])) {
                    // Capped or linked shares are simply not paid: the pool is never redistributed, so the sum stays ≤ 0.
                    if may_pay(r)? {
                        out.push(draft(r.reviewer, part, "refutation-correct", Some(r)));
                    }
                }
            }
        }
        "duplicate" => {
            for r in counted().filter(|r| r.verdict == "duplicate-of" && r.duplicate_of == outcome.duplicate_of) {
                if may_pay(r)? {
                    out.push(draft(r.reviewer, raw(pp, &["review_matched_duplicate"]), "review-matched", Some(r)));
                }
            }
            if let Some(finder) = authors.first() && !opts.corroborates && (opts.duplicates_30d)(*finder)? >= raw(pp, &["duplicate_free_count_30d"]) {
                out.push(draft(*finder, raw(pp, &["duplicate_spam_penalty"]), "finding-duplicate-spam", None));
            }
        }
        _ => {}
    }
    Ok(out)
}

fn version(pp: &PointsPolicy) -> String {
    pp.get("version").and_then(Value::as_str).unwrap_or("").to_owned()
}

/// Drafts for every decided finding, in order of `created` (§9.2), sharing one pair-cap counter (REQ-909) and per-target
/// Low/Info decay (`points-9`).
pub fn points_for_outcomes(bundles: &[FindingBundle], outcomes: &[FindingOutcome], pp: &PointsPolicy, opts: OutcomePointsOptions) -> Res<Vec<LedgerDraft>> {
    let by_id: HashMap<&str, &FindingBundle> = bundles.iter().map(|b| (b.finding.id(), b)).collect();
    let sp = Strata::of(&opts.dctx.policy)?;
    let built;
    let locus = match (opts.locus_index, opts.repo) {
        (None, Some(repo)) => { built = sp.build_locus_index(repo)?; Some(&built) }
        (given, _) => given,
    };
    let mut prior_low = HashMap::new();
    let mut duplicates: HashMap<i64, Vec<f64>> = HashMap::new();
    let created = |id: &str| by_id.get(id).and_then(|b| b.finding.str("created")).unwrap_or("");
    let mut ordered: Vec<&FindingOutcome> = outcomes.iter().collect();
    ordered.sort_by(|a, b| locale_cmp(created(&a.id), created(&b.id)).then_with(|| locale_cmp(&a.id, &b.id)));
    let mut out = vec![];
    for o in ordered {
        let Some(b) = by_id.get(o.id.as_str()) else { continue };
        let at = date_ms(b.finding.str("created"));
        let canon = o.duplicate_of.as_deref().and_then(|id| by_id.get(id)).map_or(f64::NAN, |c| date_ms(c.finding.str("created")));
        let corroborates = (at - canon).abs() <= raw(pp, &["corroboration_window_hours"]) * HOUR as f64;
        let cls = classify_finding(&b.finding, locus, &sp, pp)?;
        out.extend(finding_points(b, o, pp, FindingPointsOptions {
            history: opts.history,
            duplicates_30d: &|person| {
                let base = match &opts.history.duplicates_30d { Some(f) => f(person)?, None => 0.0 };
                let times = duplicates.get(&person).map_or(&[][..], Vec::as_slice);
                Ok(base + if at.is_finite() { within_30d(times, at) } else { times.len() as f64 })
            },
            corroborates,
            cls: &cls,
            prior_low: &mut prior_low,
            paid: opts.paid,
        })?);
        if o.state == "duplicate" && !corroborates && let Some(finder) = raw_authors(&b.finding).first() {
            duplicates.entry(*finder).or_default().push(if at.is_finite() { at } else { 0.0 });
        }
    }
    Ok(out)
}

// ---- objects: graph nodes, deliverables, graveyard records ----------------------------------------------------------

/// Ledger event of a matched object review. Not an accepted output for tiers (it counts for T3 as a matched review).
pub const OBJECT_REVIEW_MATCHED_EVENT: &str = "object-review-matched";
/// Ledger event of a mismatched object review on a decided non-amnesty object (points-8). Not an accepted output for tiers.
pub const OBJECT_REVIEW_MISMATCHED_EVENT: &str = "object-review-mismatched";
/// Ledger event penalizing authors of a quorum-rejected node, deliverable, or non-amnesty graveyard claim (points-8).
pub const OBJECT_REJECTED_EVENT: &str = "object-rejected";
/// Ledger event of a maintainer-confirmed platform bug or feature credit (governance/bug-credits.yaml). Not an accepted output for tiers.
pub const BUG_REPORT_ACCEPTED_EVENT: &str = "bug-report-accepted";
/// Ledger event of a maintainer-confirmed platform security report credit, subject the GHSA advisory ID (points-11). Not an accepted output for tiers.
pub const SECURITY_REPORT_ACCEPTED_EVENT: &str = "security-report-accepted";
/// Ledger event of a cross-stratum breadth milestone bonus (points-8). Not an accepted output for tiers.
pub const BREADTH_BONUS_EVENT: &str = "breadth-bonus";

/// `/^(TVS|ADP|EXP|DIG|TOP)-/`.
fn is_high_effort_deliverable(id: &str) -> bool {
    ["TVS-", "ADP-", "EXP-", "DIG-", "TOP-"].iter().any(|p| id.starts_with(p))
}

struct MatchedObjectReview {
    subject: String,
    reviewer: i64,
    /// The reviewer's earliest matching review record of this object.
    review: String,
    /// Decided status of the reviewed object: accepted, or else rejected.
    accepted: bool,
    /// Review creation timestamp (`YYYY-MM-DD` or ISO-8601) for sliding 30-day pair caps (`points-10`).
    at: Option<String>,
}

/// One accepted object and what `object_points` makes of it.
struct AcceptedObject {
    subject: String,
    event: &'static str,
    authors: Vec<i64>,
    /// Acceptance instant (`node_accepted_at`) and its UTC day; the daily cap is applied on this day.
    at: String,
    day: String,
    /// Graph nodes only: links declared in the node's front matter.
    links: usize,
}

/// Whole numbers among the authors, each once.
fn clean_authors(r: &RecordFile) -> Vec<i64> {
    let authors: IndexSet<i64> = list(r, "authors").iter().filter_map(|a| js::integer(Some(a))).collect();
    authors.into_iter().collect()
}

/// The record without some fields.
fn without(n: &RecordFile, keys: &[&str]) -> RecordFile {
    let mut n = n.clone();
    if let Some(o) = n.data.as_object_mut() {
        keys.iter().for_each(|k| { o.shift_remove(*k); });
    }
    n
}

fn side(accepted: bool, verdict: &str) -> bool {
    if accepted { matches!(verdict, "valid" | "valid-narrower") } else { matches!(verdict, "invalid" | "not-reproducible" | "out-of-scope") }
}

/// The records and lookups that every object rule reads: computed once for a call of `object_points`.
struct Objects<'a> {
    repo: &'a RepoContent,
    dctx: &'a DeriveContext,
    reviews: HashMap<&'a str, Records>,
    decisions: HashMap<&'a str, Records>,
    superseded_by: IndexMap<String, Vec<String>>,
    /// `graveyard_upgrade_guardrail_amnesty`, on unless the policy says false.
    amnesty: bool,
}

impl<'a> Objects<'a> {
    fn new(repo: &'a RepoContent, dctx: &'a DeriveContext) -> Res<Objects<'a>> {
        Ok(Objects {
            repo, dctx, reviews: by_subject(&repo.reviews), decisions: by_subject(&repo.decisions), superseded_by: supersessions(repo, Some(dctx))?,
            amnesty: dctx.policy.at(&["strata", "synthesis", "graveyard_upgrade_guardrail_amnesty"]) != Some(&Value::Bool(false)),
        })
    }
    fn reviews(&self, id: &str) -> &[Arc<RecordFile>] {
        self.reviews.get(id).map_or(&[], Vec::as_slice)
    }
    fn decisions(&self, id: &str) -> &[Arc<RecordFile>] {
        self.decisions.get(id).map_or(&[], Vec::as_slice)
    }
    fn superseded_by(&self, id: &str) -> &[String] {
        self.superseded_by.get(id).map_or(&[], Vec::as_slice)
    }
    fn promoted(&self, n: &RecordFile) -> bool {
        self.amnesty && is_amnesty_promoted_graveyard(n)
    }
    fn status(&self, n: &RecordFile, superseded_by: &[String]) -> Res<&'static str> {
        derive_node_status(n, self.reviews(n.id()), self.dctx, superseded_by, self.decisions(n.id()))
    }

    /// Status for review-side and rejection-side settlement. A deprecated (or superseded) record pays its reviewers
    /// nothing, as before, unless it had been rejected: then it stays rejected, so its authors cannot deprecate or
    /// supersede it to erase the rejection penalty and reverse the refuting reviewers' bounties.
    fn settled_status(&self, n: &RecordFile, superseded_by: &[String]) -> Res<&'static str> {
        let status = self.status(n, superseded_by)?;
        if status == "deprecated" && self.status(&without(n, &["deprecated"]), &[])? == "rejected" { Ok("rejected") } else { Ok(status) }
    }

    /// Nodes on `main` and the graveyard records that get object reviews: the objects whose reviews can be matched. Proofs
    /// are settled another way.
    fn reviewed(&self) -> impl Iterator<Item = &'a Arc<RecordFile>> {
        let paid = |g: &&Arc<RecordFile>| matches!(g.str("kind"), Some("null-result" | "failed-refutation"));
        self.repo.nodes.iter().chain(self.repo.graveyard.iter().filter(paid)).filter(|n| n.str("id").is_some_and(|id| !id.starts_with("PRF-")))
    }

    /// Counted reviews of a decided object, as (accepted, reviews by people).
    fn counted(&self, n: &RecordFile, superseded_by: &[String]) -> Res<Option<(bool, Vec<CountedReview>)>> {
        let (reviews, authors) = (self.reviews(n.id()), clean_authors(n));
        if reviews.is_empty() || authors.is_empty() {
            return Ok(None);
        }
        let accepted = match self.settled_status(n, superseded_by)? { "accepted" => true, "rejected" => false, _ => return Ok(None) };
        let mut counted = classify_reviews(n.id(), &authors, reviews, latest_round(reviews), self.dctx)?;
        counted.retain(|r| r.counted && r.reviewer >= 1);
        Ok(Some((accepted, counted)))
    }

    fn sorted(mut out: Vec<MatchedObjectReview>) -> Vec<MatchedObjectReview> {
        out.sort_by(|a, b| locale_cmp(&a.subject, &b.subject).then(a.reviewer.cmp(&b.reviewer)));
        out
    }

    /// Object reviews whose verdict agrees with the decided outcome of the object they review, one per reviewer and
    /// object (owner decision 2026-12-12).
    fn matched_reviews(&self) -> Res<Vec<MatchedObjectReview>> {
        let mut out = vec![];
        for n in self.reviewed() {
            let decided = if self.promoted(n) { self.counted(&without(n, &["deprecated", "promoted_to_finding"]), &[])? } else { self.counted(n, self.superseded_by(n.id()))? };
            let Some((accepted, counted)) = decided else { continue };
            out.extend(counted.into_iter().filter(|r| side(accepted, &r.verdict))
                .map(|r| MatchedObjectReview { subject: n.id().into(), reviewer: r.reviewer, review: r.id, accepted, at: r.created }));
        }
        Ok(Self::sorted(out))
    }

    /// Object reviews that took the losing side on a decided non-amnesty object (and posted no matching review on the
    /// winning side), one per reviewer and object.
    fn mismatched_reviews(&self) -> Res<Vec<MatchedObjectReview>> {
        let mut out = vec![];
        for n in self.reviewed().filter(|n| !self.promoted(n)) {
            let Some((accepted, counted)) = self.counted(n, self.superseded_by(n.id()))? else { continue };
            let winners: HashSet<i64> = counted.iter().filter(|r| side(accepted, &r.verdict)).map(|r| r.reviewer).collect();
            out.extend(counted.into_iter().filter(|r| !winners.contains(&r.reviewer) && side(!accepted, &r.verdict))
                .map(|r| MatchedObjectReview { subject: n.id().into(), reviewer: r.reviewer, review: r.id, accepted, at: r.created }));
        }
        Ok(Self::sorted(out))
    }

    /// Quorum-rejected non-amnesty objects (curated nodes, deliverables, and graveyard claims) and their authors.
    fn rejected(&self) -> Res<Vec<(&'a str, Vec<i64>)>> {
        let mut out = vec![];
        for n in self.reviewed().filter(|n| !self.promoted(n)) {
            let authors = clean_authors(n);
            // A rejected record stays rejected for settlement even if its author later deprecates or supersedes it: otherwise
            // that edit would erase the rejection penalty and reverse the refuting reviewers' bounties.
            if !authors.is_empty() && self.settled_status(n, self.superseded_by(n.id()))? == "rejected" {
                out.push((n.id(), authors));
            }
        }
        out.sort_by(|a, b| locale_cmp(a.0, b.0));
        Ok(out)
    }

    /// `policy.quorum.quorum[policy.quorum.deliverables.statement_check_quorum ?? "medium"] ?? 2`.
    fn statement_need(&self) -> f64 {
        let policy = &self.dctx.policy;
        let key = match policy.at(&["quorum", "deliverables", "statement_check_quorum"]) { None | Some(Value::Null) => "medium", Some(k) => k.as_str().unwrap_or("") };
        policy.num(&["quorum", "quorum", key]).unwrap_or(2.0)
    }

    /// Counted supporting statement-check reviews of a proof with a recorded prover verification.
    fn proof_support(&self, n: &RecordFile) -> Res<Vec<CountedReview>> {
        let reviews = self.reviews(n.id());
        let mut out = classify_reviews(n.id(), &clean_authors(n), reviews, latest_round(reviews), self.dctx)?;
        out.retain(|r| r.counted && side(true, &r.verdict));
        Ok(out)
    }

    /// When a `PRF-*` proof is accepted under REQ-908: either an accepting maintainer decision or a `prover_verified`
    /// designation paired with `statement_check_quorum` counted supporting statement-check reviews. Deprecated or
    /// superseded proofs are never accepted. Returns the earliest qualifying acceptance instant, or None.
    fn proof_accepted_at(&self, n: &RecordFile) -> Res<Option<String>> {
        let id = n.id();
        if n.get("deprecated") == Some(&Value::Bool(true)) || !self.superseded_by(id).is_empty() {
            return Ok(None);
        }
        let mut candidates = vec![];
        if let Some(d) = node_decision_outcome(id, self.decisions(id)) {
            if d.status != "accepted" {
                return Ok(None);
            }
            candidates.extend(d.at.filter(|at| !at.is_empty()).map(|at| acceptance_instant(&at)));
        }
        if let Some(des) = self.designation(id)?.filter(|d| d.prover_verified) {
            let need = self.statement_need();
            let mut at: Vec<String> = self.proof_support(n)?.iter().map(|r| acceptance_instant(r.created.as_deref().unwrap_or(""))).collect();
            at.sort_by(|a, b| locale_cmp(a, b));
            if at.len() as f64 >= need {
                let nth = if need >= 1.0 && need.fract() == 0.0 { at[need as usize - 1].clone() } else { acceptance_instant("") };
                candidates.push(acceptance_instant(des.accepted_since.as_ref().unwrap_or(&des.at)).max(nth));
            }
        }
        Ok(candidates.into_iter().min())
    }

    fn designation(&self, id: &str) -> Res<Option<super::auto_review::Designation>> {
        match &self.dctx.designation { Some(d) => d(id), None => Ok(None) }
    }

    /// Accepted curated nodes and deliverables in a repo, in settlement order (acceptance instant, then ID). "Accepted"
    /// is the published derived status (`derive_node_status`: counted object reviews and the ADR 0035 designation) for
    /// curated nodes and deliverables, and REQ-908 acceptance (`proof_accepted_at`: accepting decision, or `prover_verified`
    /// designation plus `statement_check_quorum`) for `PRF-*` proofs. Deprecated or superseded nodes are not accepted.
    fn accepted(&self) -> Res<Vec<AcceptedObject>> {
        let mut out = vec![];
        let mut add = |n: &RecordFile, event: &'static str, at: Option<String>, links: usize| {
            let authors = clean_authors(n);
            if let Some(at) = at && !authors.is_empty() {
                out.push(AcceptedObject { subject: n.id().into(), event, authors, day: js::slice(&at, 0, 10).into_owned(), at, links });
            }
        };
        for n in self.repo.nodes.iter().filter(|n| n.str("id").is_some()) {
            let (event, links) = match n.id().split('-').next().unwrap_or("") {
                "CON" | "SPC" | "COD" | "IMP" | "QST" => ("graph-accepted", list(n, "links").len()),
                "PRF" => {
                    add(n, "proof-accepted", self.proof_accepted_at(n)?, 0);
                    continue;
                }
                "TVS" => ("vectors-accepted", 0),
                "ADP" => ("adapter-accepted", 0),
                "EXP" => ("explainer-approved", 0),
                "DIG" => ("web-digest-accepted", 0),
                "TOP" => ("web-topic-accepted", 0),
                _ => continue,
            };
            add(n, event, self.accepted_at(n)?, links);
        }
        for g in self.repo.graveyard.iter().filter(|g| g.str("id").is_some()) {
            let event = match g.str("kind") { Some("null-result") => "null-result-accepted", Some("failed-refutation") => "failed-refutation-accepted", _ => continue };
            add(g, event, self.accepted_at(g)?, 0);
        }
        out.sort_by(|a, b| locale_cmp(&a.at, &b.at).then_with(|| locale_cmp(&a.subject, &b.subject)));
        Ok(out)
    }

    /// When the object was accepted; None unless it is.
    fn accepted_at(&self, n: &RecordFile) -> Res<Option<String>> {
        let stripped;
        let (n, superseded_by): (&RecordFile, &[String]) = if self.promoted(n) {
            stripped = without(n, &["deprecated", "promoted_to_finding"]);
            (&stripped, &[])
        } else {
            (n, self.superseded_by(n.id()))
        };
        if self.status(n, superseded_by)? != "accepted" {
            return Ok(None);
        }
        node_accepted_at(n, self.reviews(n.id()), self.dctx, self.decisions(n.id()))
    }
}

/// Centipoints that one person may still earn on one UTC day.
struct DailyCap {
    cap: f64,
    used: HashMap<(i64, String), f64>,
}

impl DailyCap {
    fn new(cap: f64) -> DailyCap {
        DailyCap { cap, used: HashMap::new() }
    }
    /// Splits `total` equally among the authors and pays each up to the cap.
    fn pay(&mut self, a: &AcceptedObject, total: f64, pp: &PointsPolicy, out: &mut Vec<LedgerDraft>) {
        for (cp, person) in split_half_even(total, &vec![1.0; a.authors.len()]).into_iter().zip(&a.authors) {
            if cp <= 0.0 {
                continue;
            }
            let used = self.used.entry((*person, a.day.clone())).or_default();
            let pay = js::max(0.0, js::min(cp, self.cap - *used));
            *used += pay;
            if pay > 0.0 {
                out.push(LedgerDraft { person: *person, centipoints: pay, event: a.event.into(), subject: a.subject.clone(), policy_version: version(pp), note: None });
            }
        }
    }
}

/// Drafts for every accepted curated node and deliverable (§9.2, REQ-908, REQ-1108; issue #584), matched object reviews and
/// bug credits. A pure function of the repo, the derive context (designations) and the lease facts, so re-running it or
/// rebuilding from the same inputs gives the same entries.
pub fn object_points(repo: &RepoContent, dctx: &DeriveContext, pp: &PointsPolicy, facts: ObjectPointsFacts) -> Res<Vec<LedgerDraft>> {
    let sp = Strata::of(&dctx.policy)?;
    let locus = sp.build_locus_index(repo)?;
    let objects = Objects::new(repo, dctx)?;
    let record_by_id: HashMap<&str, &Arc<RecordFile>> = repo.nodes.iter().chain(&repo.graveyard).filter_map(|r| Some((r.str("id")?, r))).collect();
    let classify = |id: &str| {
        let text = |key: &str| owned(record_by_id.get(id)?, key);
        let values = |key: &str| record_by_id.get(id).map(|r| list(r, key).to_vec()).unwrap_or_default();
        sp.classify_record_mission(&MissionInput {
            id: Some(id.into()), targets: record_by_id.get(id).map(|r| r.strings("targets")).unwrap_or_default(), pins: values("pins"), links: values("links"), finding_type: None,
            subject: text("subject"), title: text("title"), summary: text("summary"), claim: text("claim"),
            explicit_stratum: text("stratum").filter(|s| STRATA.contains(&s.as_str())),
        }, Some(&locus), Some(pp))
    };
    let draft = |person: i64, centipoints: f64, event: &str, subject: &str, note: Option<&str>| LedgerDraft {
        person, centipoints, event: event.into(), subject: subject.into(), policy_version: version(pp), note: note.map(str::to_owned),
    };

    let accepted = objects.accepted()?;
    let mut class: HashMap<&str, MissionClassification> = HashMap::new();
    for a in &accepted {
        class.insert(&a.subject, classify(&a.subject)?);
    }
    let multiplier = |id: &str| mission_multiplier(pp, &class[id].mission_tier);

    let mut out = vec![];
    // Graph points: `graph_node` + `links * graph_link` (scaled by the mission multiplier), capped per person/UTC day (§9.2, REQ-1108).
    let mut graph_cap = DailyCap::new(raw(pp, &["graph_daily_cap"]));
    for a in accepted.iter().filter(|a| a.event == "graph-accepted") {
        graph_cap.pay(a, round_half_even((raw(pp, &["graph_node"]) + a.links as f64 * raw(pp, &["graph_link"])) * multiplier(&a.subject)), pp, &mut out);
    }

    let mut prior_null_by_anchor: HashMap<&str, f64> = HashMap::new();
    let [mut null_cap, mut failed_refutation_cap, mut deliverable_cap] =
        ["null_result_daily_cap", "failed_refutation_daily_cap", "deliverable_daily_cap"].map(|key| DailyCap::new(cap(pp, key)));
    // `Math.min(hi, Math.max(lo, cp))`; `cp` is the lowest amount when None.
    let in_range = |cp: Option<f64>| {
        let Some(range) = pp.get("deliverable_range").and_then(Value::as_array) else { return no_policy("deliverable_range") };
        let at = |i: usize| range.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        Ok(js::min(at(1), js::max(at(0), cp.unwrap_or(at(0)))))
    };
    for a in accepted.iter().filter(|a| a.event != "graph-accepted") {
        let base = match a.event {
            "null-result-accepted" => {
                let mut prior = 0.0;
                for anchor in anchors(&class[a.subject.as_str()]) {
                    let n = prior_null_by_anchor.entry(anchor).or_default();
                    prior = f64::max(prior, *n);
                    *n += 1.0;
                }
                null_cap.pay(a, round_half_even(null_result_base_amount(prior, pp) * multiplier(&a.subject)), pp, &mut out);
                continue;
            }
            "failed-refutation-accepted" => {
                failed_refutation_cap.pay(a, round_half_even(raw(pp, &["failed_refutation_accepted"]) * multiplier(&a.subject)), pp, &mut out);
                continue;
            }
            "vectors-accepted" | "adapter-accepted" | "proof-accepted" => {
                // REQ-904: the amount fixed at lease time when the lease locked one. A lease on a `by-outcome` task (or no
                // lease) fixed nothing; then the policy's by-outcome amount (or deliverable_range[0] for proofs) applies,
                // scaled by mission tier and capped at deliverable_daily_cap per contributor per UTC acceptance day (points-9).
                if let Some(locked) = match facts.points_locked { Some(f) => f(&a.subject)?, None => None } {
                    let parts = split_half_even(in_range(Some(locked))?, &vec![1.0; a.authors.len()]);
                    out.extend(parts.into_iter().zip(&a.authors).filter(|(cp, _)| *cp != 0.0).map(|(cp, person)| draft(*person, cp, a.event, &a.subject, None)));
                    continue;
                }
                match a.event {
                    "proof-accepted" => in_range(None)?,
                    event => match num(pp, &[if event == "vectors-accepted" { "vectors_by_outcome" } else { "adapter_by_outcome" }]) { Some(cp) => in_range(Some(cp))?, None => continue },
                }
            }
            "explainer-approved" => raw(pp, &["explainer_module"]),
            "web-digest-accepted" => num(pp, &["web_digest_accepted"]).unwrap_or(200.0),
            _ => num(pp, &["web_topic_accepted"]).unwrap_or(600.0),
        };
        deliverable_cap.pay(a, round_half_even(base * multiplier(&a.subject)), pp, &mut out);
    }

    let pair_cap = cap(pp, "pair_cap_per_30d");
    let may_pay = |m: &MatchedObjectReview| {
        let rec = record_by_id.get(m.subject.as_str());
        let at = date_ms(m.at.as_deref().or_else(|| rec?.str("created")));
        facts.paid.may_pay(facts.history, m.reviewer, &rec.map(|r| clean_authors(r)).unwrap_or_default(), at, pair_cap)
    };
    let class_of = |id: &str| match class.get(id) { Some(c) => Ok(c.clone()), None => classify(id) };

    // Compute rejected-object author penalties and mismatched-review penalties first so refutation bounties on each
    // rejected object can be strictly zero-sum bounded by |authorPenalty| + |mismatchedSupporterPenalties| (points-10).
    let mut rejected_pool: HashMap<String, f64> = HashMap::new();
    let mut rejected_drafts = vec![];
    let rejection_penalty = pp.get("object_rejected_penalty").filter(|p| js::truthy(Some(p)));
    if let Some(penalties) = rejection_penalty {
        for (subject, authors) in objects.rejected()? {
            let kind = if is_high_effort_deliverable(subject) { "deliverable" } else if subject.starts_with("GRV-") { "graveyard" } else { "graph" };
            let scale = if js::truthy(pp.get("scale_refutation_penalty_by_mission")) { mission_multiplier(pp, &class_of(subject)?.mission_tier).max(1.0) } else { 1.0 };
            let penalty = num(penalties, &[kind]).filter(|p| *p < 0.0).map_or(0.0, |p| round_half_even(p * scale));
            // As for refuted findings: only the submitter (authors[0]) carries the penalty, never unconsenting co-authors.
            if penalty < 0.0 {
                rejected_drafts.push(draft(authors[0], penalty, OBJECT_REJECTED_EVENT, subject, None));
            }
            rejected_pool.insert(subject.into(), penalty.abs());
        }
    }

    let mismatch_penalty = num(pp, &["review_mismatched_object"]).unwrap_or(0.0);
    let base_review = num(pp, &["review_matched_object"]).unwrap_or(0.0);
    let mut mismatched_drafts = vec![];
    if mismatch_penalty < 0.0 && base_review > 0.0 {
        for m in objects.mismatched_reviews()? {
            mismatched_drafts.push(draft(m.reviewer, mismatch_penalty, OBJECT_REVIEW_MISMATCHED_EVENT, &m.subject, Some(&m.review)));
            if !m.accepted && rejection_penalty.is_some() {
                *rejected_pool.entry(m.subject).or_default() += mismatch_penalty.abs();
            }
        }
    }

    let deliverable_review = positive(pp, "review_matched_deliverable").unwrap_or(base_review);
    let base_refute = positive(pp, "review_matched_object_refute").unwrap_or(base_review);
    let deliverable_refute = positive(pp, "review_matched_deliverable_refute").or(positive(pp, "review_matched_object_refute")).unwrap_or(deliverable_review);
    if [base_review, deliverable_review, base_refute, deliverable_refute].iter().any(|r| *r > 0.0) {
        let mut rejected_by_subject: IndexMap<String, Vec<MatchedObjectReview>> = IndexMap::new();
        for m in objects.matched_reviews()? {
            if !m.accepted {
                rejected_by_subject.entry(m.subject.clone()).or_default().push(m);
                continue;
            }
            let cp = if base_review == 0.0 && num(pp, &["review_matched_deliverable"]).is_none() {
                0.0
            } else if is_high_effort_deliverable(&m.subject) {
                deliverable_review
            } else {
                base_review
            };
            if cp > 0.0 && may_pay(&m)? {
                out.push(draft(m.reviewer, cp, OBJECT_REVIEW_MATCHED_EVENT, &m.subject, Some(&m.review)));
            }
        }
        for (subject, refuters) in &rejected_by_subject {
            let rate = if is_high_effort_deliverable(subject) { deliverable_refute } else { base_refute };
            let per_refuter = if base_review == 0.0 && num(pp, &["review_matched_object_refute"]).is_none() {
                0.0
            } else {
                round_half_even(rate * mission_multiplier(pp, &class_of(subject)?.mission_tier).max(1.0))
            };
            if per_refuter <= 0.0 {
                continue;
            }
            let uncapped_pool = refuters.len() as f64 * per_refuter;
            let pool = if rejection_penalty.is_some() { uncapped_pool.min(rejected_pool.get(subject).copied().unwrap_or(0.0)) } else { uncapped_pool };
            if pool <= 0.0 {
                continue;
            }
            for (m, cp) in refuters.iter().zip(split_half_even(pool, &vec![1.0; refuters.len()])) {
                if cp > 0.0 && may_pay(m)? {
                    out.push(draft(m.reviewer, cp, OBJECT_REVIEW_MATCHED_EVENT, subject, Some(&m.review)));
                }
            }
        }
    }
    out.extend(mismatched_drafts);
    out.extend(rejected_drafts);
    out.extend(bug_credit_points(&repo.governance.bug_credits, pp, &repo.governance.trusted_reporters));
    out.extend(breadth_bonus_points(&objects, pp, &accepted, &class, &sp, &locus, &facts)?);
    Ok(out)
}

/// Cross-stratum breadth milestone bonuses (`points-8`). Rewards contributors who land substantive accepted outputs
/// (accepted findings, vectors, adapters, explainers, syntheses, curated graph nodes — excluding routine graveyard holds)
/// across 2, 3, and all 4 architectural strata rather than camping in a single bucket.
fn breadth_bonus_points(
    objects: &Objects, pp: &PointsPolicy, accepted: &[AcceptedObject], class: &HashMap<&str, MissionClassification>, sp: &Strata, locus: &LocusIndex, facts: &ObjectPointsFacts,
) -> Res<Vec<LedgerDraft>> {
    let Some(cfg) = pp.get("breadth_bonus").filter(|c| js::truthy(Some(c))) else { return Ok(vec![]) };
    let mut per_person: BTreeMap<i64, [usize; 4]> = BTreeMap::new();
    let mut add_output = |person: i64, stratum: &str| per_person.entry(person).or_default()[STRATA.iter().position(|s| *s == stratum).unwrap()] += 1;

    let mut counted_subjects: HashSet<&str> = HashSet::new();
    for a in accepted {
        if matches!(a.event, "null-result-accepted" | "failed-refutation-accepted") || (a.event == "graph-accepted" && cfg.get("include_graph_nodes") == Some(&Value::Bool(false))) {
            continue;
        }
        let cls = &class[a.subject.as_str()];
        if cls.mission_tier == "deprioritized" {
            continue;
        }
        counted_subjects.insert(&a.subject);
        a.authors.iter().for_each(|author| add_output(*author, cls.stratum));
    }

    // Accepted REQ-908 `PRF-*` proofs (`policy/points.yaml` lists proofs as eligible breadth outputs, issue #29120).
    // Skip proofs already counted via `accepted` (`proof-accepted`) to avoid double-counting while still honoring
    // pre-existing `accepted_proof_subjects` (e.g. `proof-recheck-accepted` ledger rows).
    for n in &objects.repo.nodes {
        let id = n.id();
        if !id.starts_with("PRF-") || counted_subjects.contains(id) || n.get("deprecated") == Some(&Value::Bool(true)) || !objects.superseded_by(id).is_empty() {
            continue;
        }
        let decided = node_decision_outcome(id, objects.decisions(id));
        if decided.as_ref().is_some_and(|d| d.status != "accepted") {
            continue;
        }
        let is_accepted_proof = decided.is_some() || facts.accepted_proof_subjects.is_some_and(|s| s.contains(id))
            || (objects.designation(id)?.is_some_and(|d| d.prover_verified) && objects.proof_support(n)?.len() as f64 >= objects.statement_need());
        if !is_accepted_proof {
            continue;
        }
        let cls = sp.classify_record_mission(&MissionInput {
            id: Some(id.into()), targets: n.strings("targets"), pins: list(n, "pins").to_vec(), links: list(n, "links").to_vec(),
            subject: owned(n, "subject"), title: owned(n, "title"), summary: owned(n, "summary"), ..MissionInput::default()
        }, Some(locus), Some(pp))?;
        if cls.mission_tier != "deprioritized" {
            clean_authors(n).into_iter().for_each(|author| add_output(author, cls.stratum));
        }
    }

    let min_finding_rank = cfg.get("min_finding_severity").and_then(Value::as_str).and_then(sev_rank).unwrap_or(0);
    let outcomes_by_id: Option<HashMap<&str, &FindingOutcome>> = facts.finding_outcomes.map(|all| all.iter().map(|o| (o.id.as_str(), o)).collect());
    for b in &objects.repo.findings {
        let f = &b.finding;
        let derived;
        let o = match &outcomes_by_id {
            Some(all) => all.get(f.id()).copied(),
            None => { derived = derive_finding(b, objects.dctx)?; Some(&derived) }
        };
        let Some(o) = o.filter(|o| o.state == "accepted") else { continue };
        let verified = o.verified_severity.as_deref().or(f.str("claimed_severity")).unwrap_or("");
        if sev_rank(verified).unwrap_or(0) < min_finding_rank {
            continue;
        }
        let cls = classify_finding(f, Some(locus), sp, pp)?;
        if cls.mission_tier == "deprioritized" {
            continue;
        }
        let shares = finder_shares(f);
        for author in clean_authors(f) {
            if shares.iter().any(|(person, weight)| *person == author && *weight > 0.0) {
                add_output(author, cls.stratum);
            }
        }
    }

    let deep_min = js::max(1.0, match cfg.get("deep_min_per_stratum") { None | Some(Value::Null) => 3.0, n => js::number_of(n) });
    let mut out = vec![];
    for (person, counts) in per_person {
        let active = counts.iter().filter(|n| **n >= 1).count();
        let deep = counts.iter().filter(|n| **n as f64 >= deep_min).count();
        for (reached, subject, key) in [
            (active >= 2, "BREADTH-2-STRATA", "two_strata"), (active >= 3, "BREADTH-3-STRATA", "three_strata"), (active >= 4, "BREADTH-4-STRATA", "four_strata"),
            (deep >= 3, "BREADTH-DEEP-3-STRATA", "deep_three_strata"), (deep >= 4, "BREADTH-DEEP-4-STRATA", "deep_four_strata"),
        ] {
            if reached && let Some(centipoints) = positive(cfg, key) {
                out.push(LedgerDraft { person, centipoints, event: BREADTH_BONUS_EVENT.into(), subject: subject.into(), policy_version: version(pp), note: None });
            }
        }
    }
    Ok(out)
}

/// Length of the rolling window of `bug_report_cap_7d`, in days, both ends included (owner decision 2026-12-15).
pub const BUG_REPORT_CAP_WINDOW_DAYS: i64 = 7;

/// Ledger drafts for governance/bug-credits.yaml (points-11). Bug/feature credits pay `bug_report_accepted[severity]`
/// as `bug-report-accepted` on `ISSUE-<issue>`; security credits pay `security_report_accepted[severity]` as
/// `security-report-accepted` on the advisory ID. Per reporter, bug/feature credits granted within any rolling 7-day
/// window (granted_at, `BUG_REPORT_CAP_WINDOW_DAYS` days inclusive) total at most `bug_report_cap_7d`: entries are processed in
/// (granted_at, issue, reporter) order and each pays min(rate, cap - paid in its trailing window). Security credits are
/// uncapped and do not count toward the cap. Malformed entries (rejected by `validate_bug_credits`) pay nothing.
pub fn bug_credit_points(credits: &[Value], pp: &PointsPolicy, trusted_reporters: &[Value]) -> Vec<LedgerDraft> {
    static DATE: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$").unwrap());
    static GHSA_ID: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^GHSA(-[23456789cfghjmpqrvwx]{4}){3}$").unwrap());
    struct Credit<'a> {
        c: &'a Value,
        reporter: i64,
        day: &'a str,
        at: i64,
    }
    let text = |c: &Value, key: &str| c.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    let cap = js::integer(pp.get("bug_report_cap_7d")).filter(|c| *c >= 0).map(|c| c as f64);
    let mut ordered: Vec<Credit> = credits.iter().filter_map(|c| {
        let day = c.get("granted_at")?.as_str().filter(|d| DATE.is_match(d))?;
        Some(Credit { c, reporter: js::integer(c.get("reporter")).filter(|r| *r >= 1)?, day, at: js::parse_date(&format!("{day}T00:00:00Z"))? })
    }).collect();
    let issue = |c: &Credit| match c.c.get("issue") { None | Some(Value::Null) => 0.0, v => js::number_of(v) };
    // An issue that is no number comes last. In TypeScript its place depends on the sorting algorithm; it is paid nothing
    // unless the entry is a security credit, which no other entry can change.
    ordered.sort_by(|a, b| {
        a.day.cmp(b.day).then(issue(a).total_cmp(&issue(b))).then_with(|| locale_cmp(&text(a.c, "advisory"), &text(b.c, "advisory")))
            .then(a.reporter.cmp(&b.reporter))
    });
    let mut paid_by_reporter: HashMap<i64, Vec<(i64, f64)>> = HashMap::new();
    let mut out = vec![];
    for Credit { c, reporter, day, at } in ordered {
        let rate = |table: &str| pp.get(table).filter(|t| t.is_object()).and_then(|t| positive(t, &text(c, "severity")));
        let draft = |centipoints: f64, event: &str| LedgerDraft { person: reporter, centipoints, event: event.into(), subject: bug_credit_subject(c), policy_version: version(pp), note: None };
        match text(c, "kind").as_str() {
            "security" if GHSA_ID.is_match(&text(c, "advisory")) => out.extend(rate("security_report_accepted").map(|cp| draft(cp, SECURITY_REPORT_ACCEPTED_EVENT))),
            "bug" | "feature" if js::integer(c.get("issue")).is_some_and(|i| i >= 1) => {
                let Some(rate) = rate("bug_report_accepted") else { continue };
                // Entries come in granted_at order, so everything already paid is at or before `at`.
                // Active trusted reporters (governance/trusted-reporters.yaml) are exempt from the 7-day bug/feature credit cap.
                let trusted = active_trusted_reporter(trusted_reporters, reporter, day).is_some();
                let history = paid_by_reporter.entry(reporter).or_default();
                let used: f64 = history.iter().filter(|h| h.0 >= at - (BUG_REPORT_CAP_WINDOW_DAYS - 1) * DAY).map(|h| h.1).sum();
                let pay = match cap { Some(cap) if !trusted => rate.min(cap - used).max(0.0), _ => rate };
                if pay <= 0.0 {
                    continue;
                }
                if !trusted {
                    history.push((at, pay));
                }
                out.push(draft(pay, BUG_REPORT_ACCEPTED_EVENT));
            }
            _ => {}
        }
    }
    out
}

pub const REVERSAL_EVENT: &str = "reversal";
/// A take-back whose outcome still stands and only its amount changed; never counts against a person.
pub const RECONCILE_ADJUST_EVENT: &str = "reconcile-adjust";
const REVERSAL_OF: &str = "reversal-of:";

pub fn is_reversal_event(event: &str) -> bool {
    event == REVERSAL_EVENT || event == RECONCILE_ADJUST_EVENT
}

/// Bring a posted ledger in line with a recomputed one without editing history (REQ-312, REQ-903, REQ-5104):
/// for each (person, event, subject) whose posted sum differs, append a take-back of the posted sum and,
/// when the new amount is non-zero, a fresh entry. The take-back is a `reversal` when the outcome no longer stands,
/// and a `reconcile-adjust` when only the amount changed.
///
/// `stands`: whether the outcome behind an entry still stands, whatever amount the rules now pay for it (for example a
/// node still accepted but paid 0 under a daily cap). Without it, only a take-back followed by a fresh entry of the same
/// key is an adjustment.
#[allow(clippy::type_complexity)]
pub fn reconcile_ledger(posted: &[LedgerDraft], desired: &[LedgerDraft], policy_version: &str, stands: Option<&dyn Fn(&LedgerDraft) -> Res<bool>>) -> Res<Vec<LedgerDraft>> {
    type Sums<'a> = IndexMap<String, (&'a LedgerDraft, f64)>;
    let key = |person: i64, event: &str, subject: &str| format!("{person}|{event}|{subject}");
    let sum = |list: &'_ [LedgerDraft]| {
        let mut m: IndexMap<String, (usize, f64)> = IndexMap::new();
        for (i, e) in list.iter().enumerate().filter(|(_, e)| !is_reversal_event(&e.event)) {
            let at = m.entry(key(e.person, &e.event, &e.subject)).or_insert((i, 0.0));
            *at = (i, at.1 + e.centipoints);
        }
        m
    };
    let with_entries = |m: IndexMap<String, (usize, f64)>, list| -> Sums { let list: &[LedgerDraft] = list; m.into_iter().map(|(k, (i, cp))| (k, (&list[i], cp))).collect() };
    let mut p = with_entries(sum(posted), posted);
    // Take-backs in the posted ledger carry the reversed event in `note` as "reversal-of:<event>".
    for e in posted.iter().filter(|e| is_reversal_event(&e.event)) {
        if let Some(event) = e.note.as_deref().and_then(|n| n.strip_prefix(REVERSAL_OF))
            && let Some(cur) = p.get_mut(&key(e.person, event, &e.subject))
        {
            cur.1 += e.centipoints;
        }
    }
    let d = with_entries(sum(desired), desired);
    let mut keys: Vec<&String> = p.keys().chain(d.keys()).collect();
    keys.sort_by(|a, b| js::cmp(a, b));
    keys.dedup();
    let mut out = vec![];
    for k in keys {
        let have = p.get(k).map_or(0.0, |e| e.1);
        let want = d.get(k).filter(|w| w.1 != 0.0);
        if have == want.map_or(0.0, |w| w.1) {
            continue;
        }
        let base = d.get(k).or_else(|| p.get(k)).unwrap().0;
        if have != 0.0 {
            let adjust = want.is_some() || match stands { Some(f) => f(base)?, None => false };
            out.push(LedgerDraft {
                person: base.person, centipoints: -have, event: if adjust { RECONCILE_ADJUST_EVENT } else { REVERSAL_EVENT }.into(), subject: base.subject.clone(),
                policy_version: policy_version.into(), note: Some(format!("{REVERSAL_OF}{}", base.event)),
            });
        }
        if let Some((e, cp)) = want {
            out.push(LedgerDraft { centipoints: *cp, policy_version: policy_version.into(), ..(*e).clone() });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitting() {
        assert_eq!([0.5, 1.5, 2.5, 2.4, -0.5].map(round_half_even), [0.0, 2.0, 2.0, 2.0, 0.0]);
        assert_eq!(split_half_even(100.0, &[1.0, 1.0, 1.0]), [34.0, 33.0, 33.0]);
        assert_eq!(split_half_even(5.0, &[1.0, 1.0]), [3.0, 2.0]);
        assert_eq!(split_half_even(5.0, &[0.0, 0.0]), [0.0, 0.0]);
    }

    #[test]
    fn reconciling() {
        let e = |event: &str, centipoints: f64, note: Option<&str>| LedgerDraft { person: 1, centipoints, event: event.into(), subject: "S".into(), policy_version: "a".into(), note: note.map(str::to_owned) };
        let run = |posted: &[LedgerDraft], desired: &[LedgerDraft], stands: bool| {
            reconcile_ledger(posted, desired, "b", Some(&|_| Ok(stands))).unwrap().into_iter().map(|d| (d.event, d.centipoints, d.note)).collect::<Vec<_>>()
        };
        let note = Some("reversal-of:x".to_owned());
        assert!(run(&[e("x", 5.0, None)], &[e("x", 2.0, None), e("x", 3.0, None)], false).is_empty());
        assert_eq!(run(&[e("x", 5.0, None)], &[e("x", 7.0, None)], false), [("reconcile-adjust".into(), -5.0, note.clone()), ("x".into(), 7.0, None)]);
        assert_eq!(run(&[e("x", 5.0, None)], &[], false), [("reversal".into(), -5.0, note.clone())]);
        assert_eq!(run(&[e("x", 5.0, None)], &[e("x", 0.0, None)], true), [("reconcile-adjust".into(), -5.0, note)]);
        assert!(run(&[e("x", 5.0, None), e("reversal", -5.0, Some("reversal-of:x"))], &[], false).is_empty());
    }
}
