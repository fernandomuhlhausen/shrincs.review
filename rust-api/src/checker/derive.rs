//! Derived status (REQ-311, REQ-411, REQ-5101, REQ-1108): rules over merged records and policy. Mirrors checker/src/derive.ts.
use super::{
    auto_review::{Designation, designation_advisory, designation_requires_confirmation, designation_state}, governance::{active_exception, active_implementers}, model::{FindingBundle, RecordFile, RepoContent, SEVERITIES, TIERS},
    policy::Policy, text::locale_cmp,
};
use crate::{js::{self, DAY, Ms}, util::{Error, Object, Res, tier_rank}};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{cmp::Ordering, collections::{HashMap, HashSet}, rc::Rc, sync::Arc};

#[derive(Clone, Debug)]
pub struct ReviewerInfo {
    pub tier: String,
    pub badge: bool,
    /// Listed in the maintainer-curated conflicts register (governance/conflicts.yaml, REQ-204).
    pub conflicted: bool,
}

/// Looks a fact up by review, finding or object ID.
pub type ById<T> = Rc<dyn Fn(&str) -> Res<T>>;
/// The same for one review round of a finding.
pub type ByRound = Rc<dyn Fn(&str, i64) -> Res<bool>>;

/// Everything the rules ask that is not in the records. An absent lookup is None, as `undefined` in TypeScript.
///
/// The lookups read the database, so they can fail, and every function that takes a context returns `Res`. They own what
/// they need (`tasks::derive_ctx` clones the `Ctx` into them). So a context is cheap to clone, and to override:
/// `DeriveContext { require_final_auto_review: false, ..dctx.clone() }`. Never keep one in `ctx.memo`: it would keep itself alive.
#[derive(Clone)]
pub struct DeriveContext {
    pub policy: Arc<Policy>,
    /// Reviewer facts keyed by numeric GitHub ID. Unknown IDs are treated as T1 without badge.
    pub people: Rc<dyn Fn(i64) -> Res<ReviewerInfo>>,
    pub now: Ms,
    /// Count of initial-cohort review leases still active for a finding (wait barrier, §5.11 step 1).
    pub active_review_leases: Option<ById<i64>>,
    /// Whether escalation slots for the round have closed (expired or submitted).
    pub escalation_closed: Option<ByRound>,
    /// Whether escalation slots have been opened for the round. Default true: escalation is immediate (§5.11 step 3).
    pub escalation_opened: Option<ByRound>,
    /// Independence violations discovered after merge (REQ-593 rings/clusters, REQ-596). Returns a reason or None.
    pub not_counted: Option<ById<Option<String>>>,
    /// Reviews flagged `hygiene:echo-review` (REQ-595); each flagged round needs extra independent reviews.
    pub echo_review: Option<ById<bool>>,
    /// Automatic AI designation for a finding or graph object (ADR 0035). Absent = none.
    pub designation: Option<ById<Option<Designation>>>,
    /// Two-stage cumulative classification (owner direction 2026-12-13): when true and `policy.quorum.auto_review_min_swarm_reviews > 0`,
    /// swarm reviews do not finalize a finding before the cumulative automatic Claude review runs; once Claude's designation
    /// lands it makes the final classification (overturnable only by reviews created strictly after the designation or a DEC-).
    pub require_final_auto_review: bool,
    /// Full ISO-8601 timestamp when a review was recorded, by (review, reviewer, subject), allowing post-designation
    /// peer reviews submitted later on the same UTC day as the designation to count toward overturning it.
    #[allow(clippy::type_complexity)]
    pub review_recorded_at: Option<Rc<dyn Fn(&str, i64, &str) -> Res<Option<String>>>>,
    /// Whether the badge holder confirmed this review in the browser (`POST /api/v1/reviews/:id/confirm-human`). The
    /// review's own `human_confirmed: true` is front matter its author writes, so where the confirmations are known (the
    /// Task API) a review counts as the human expert review only with one. Absent: the front matter alone decides.
    #[allow(clippy::type_complexity)]
    pub human_confirmed: Option<Rc<dyn Fn(&str, i64) -> Res<bool>>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CountedReview {
    pub id: String,
    pub verdict: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duplicate_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    pub counted: bool,
    /// Why not counted: wrong-round, self-review, duplicate-reviewer, autopilot-badge, ...
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub reviewer: i64,
    pub tier: String,
    pub badge: bool,
    /// Badge holder reviewing supervised/manual with confirmation (REQ-512).
    pub human_badge: bool,
    /// Review created date (for withdrawal timing and points).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    /// Review round the review was filed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_round: Option<i64>,
}

/// Fields in the order `deriveFinding` writes them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FindingOutcome {
    pub id: String,
    /// A `FindingState`.
    pub state: String,
    pub verified_severity: Option<String>,
    pub claimed_severity: String,
    pub review_round: i64,
    pub reviews: Vec<CountedReview>,
    pub support: i64,
    pub refute: i64,
    /// Canonical finding ID to the number of reviews that name it.
    pub duplicate: Object,
    #[serde(serialize_with = "js::serialize_num")]
    pub quorum_needed: f64,
    pub badge_needed: bool,
    pub badge_met: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duplicate_of: Option<String>,
    pub rescope_proposed: bool,
    pub rule_version: String,
    /// Human-readable explanation of which rule step decided the state.
    pub explanation: String,
    /// DEC- file that set the state, when a decision did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<String>,
    /// Withdrawn after the first refuting review was submitted: full refutation penalty applies (REQ-412).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawn_after_refutation: Option<bool>,
    /// The round went through escalation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escalated: Option<bool>,
    /// ADR 0035: the automatic designation and whether it set the state: `{ verdict, severity, effect, confirmed, at, applied,
    /// overturned, advisory, proof_related, prover_verified }`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub designation: Option<Value>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DerivedGraveyardEntry {
    /// GRV-auto-<subject> for derived entries, GRV-nnnnnn for submitted.
    pub id: String,
    pub kind: String,
    pub subject: String,
    pub reason_code: String,
    pub derived: bool,
    pub authors: Vec<i64>,
    pub summary: String,
    pub at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReleasedLease {
    pub id: String,
    pub task: String,
    pub holder: i64,
    pub release_reason: String,
    pub outcome_note: Option<String>,
    pub at: String,
    pub targets: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DerivedAll {
    pub rule_version: String,
    pub findings: Vec<FindingOutcome>,
    /// Status per curated node, deliverable node and submitted GRV- entry, keyed by ID.
    pub nodes: Object,
    /// How each status of `nodes` was reached. Not in TypeScript, which derives it again for the atlas.
    #[serde(skip)]
    pub assessments: HashMap<String, NodeAssessment>,
    pub graveyard: Vec<DerivedGraveyardEntry>,
}

// ---- rules --------------------------------------------------------------------------------------------------------

/// Supermajority test. Policy ratios are written to two decimals (0.67 means two-thirds, 01 §5.11),
/// so the observed ratio is compared after rounding to two decimals (ADR 0008).
pub fn meets_ratio(part: usize, total: usize, ratio: f64) -> bool {
    total > 0 && js::round(part as f64 / total as f64 * 100.0) / 100.0 >= ratio
}

/// `RANK[s]`: NaN for anything else, so that every comparison with it is false, as with `undefined`.
fn rank(s: &str) -> f64 {
    SEVERITIES.iter().position(|x| *x == s).map_or(f64::NAN, |r| r as f64)
}

fn supports(verdict: &str) -> bool {
    matches!(verdict, "valid" | "valid-narrower")
}
fn refutes(verdict: &str) -> bool {
    matches!(verdict, "invalid" | "not-reproducible" | "out-of-scope")
}
fn terminal(state: &str) -> bool {
    matches!(state, "accepted" | "refuted" | "duplicate" | "rescoped")
}
fn tier_at_least(tier: &str, min: &str) -> bool {
    TIERS.contains(&min) && tier_rank(tier) >= tier_rank(min)
}

/// `record.data.authors ?? []` by position. An entry that is no whole number (the schema refuses it) is -1, which is nobody.
pub fn raw_authors(record: &RecordFile) -> Vec<i64> {
    record.get("authors").and_then(Value::as_array).map(|a| a.iter().map(|x| js::integer(Some(x)).unwrap_or(-1)).collect()).unwrap_or_default()
}

pub fn review_round(r: &RecordFile) -> i64 {
    js::integer(r.get("review_round")).unwrap_or(1)
}

/// `Math.max(...reviews.map((r) => r.data.review_round ?? 1))` of a list that is not empty.
pub fn latest_round<'a>(reviews: impl IntoIterator<Item = &'a Arc<RecordFile>>) -> i64 {
    reviews.into_iter().map(|r| review_round(r)).max().unwrap_or(1)
}

/// Records by `subject`, in their order.
pub fn by_subject(records: &[Arc<RecordFile>]) -> HashMap<&str, Vec<Arc<RecordFile>>> {
    let mut out: HashMap<&str, Vec<Arc<RecordFile>>> = HashMap::new();
    for r in records {
        out.entry(r.str("subject").unwrap_or("")).or_default().push(r.clone());
    }
    out
}

fn with_subject(records: &[Arc<RecordFile>], subject: &str) -> Vec<Arc<RecordFile>> {
    records.iter().filter(|r| r.str("subject") == Some(subject)).cloned().collect()
}

fn in_order(records: &[Arc<RecordFile>]) -> Vec<&Arc<RecordFile>> {
    let mut out: Vec<_> = records.iter().collect();
    out.sort_by(|a, b| by_created(a, b));
    out
}

/// Classify each review: counted or not, with the reason (§5.10, REQ-203, REQ-204, REQ-593, REQ-596).
/// Reviews are considered in (created, id) order so the earliest of a reviewer's duplicates counts.
pub fn classify_reviews(subject: &str, authors: &[i64], reviews: &[Arc<RecordFile>], round: i64, dctx: &DeriveContext) -> Res<Vec<CountedReview>> {
    let mut seen: HashSet<i64> = HashSet::new();
    in_order(reviews).into_iter().map(|r| {
        let text = |key: &str| r.str(key).map(str::to_owned);
        let reviewer = raw_authors(r).first().copied().unwrap_or(0);
        let info = (dctx.people)(reviewer)?;
        let human_badge = info.badge && matches!(r.data.pointer("/agent/autonomy").and_then(Value::as_str), Some("supervised" | "manual"))
            && r.get("human_confirmed") == Some(&Value::Bool(true))
            && match &dctx.human_confirmed { Some(f) => f(r.id(), reviewer)?, None => true };
        let reason = if r.str("subject") != Some(subject) {
            Some("wrong-subject".to_owned())
        } else if review_round(r) != round {
            Some("wrong-round".to_owned())
        } else if authors.first() == Some(&reviewer) {
            Some("self-review".to_owned())
        } else if authors.contains(&reviewer) {
            Some("co-author".to_owned())
        } else if seen.contains(&reviewer) {
            Some("duplicate-reviewer".to_owned())
        } else if info.conflicted {
            Some("conflict-register".to_owned())
        } else {
            match &dctx.not_counted { Some(f) => f(r.id())?, None => None }
        };
        if reason.is_none() {
            seen.insert(reviewer);
        }
        Ok(CountedReview {
            id: r.id().to_owned(),
            verdict: text("verdict").unwrap_or_default(),
            duplicate_of: text("duplicate_of"),
            level: r.data.pointer("/severity_assessment/level").and_then(Value::as_str).map(str::to_owned),
            counted: reason.is_none(),
            reason,
            reviewer,
            tier: info.tier,
            badge: info.badge,
            human_badge,
            created: text("created"),
            review_round: js::integer(r.get("review_round")),
        })
    }).collect()
}

struct Tally<'a> {
    counted: Vec<&'a CountedReview>,
    s: Vec<&'a CountedReview>,
    r: Vec<&'a CountedReview>,
    d: IndexMap<&'a str, Vec<&'a CountedReview>>,
}

impl Tally<'_> {
    fn total(&self) -> usize {
        self.counted.len()
    }
    /// A counted refuting or duplicate review.
    fn disputed(&self) -> bool {
        !self.r.is_empty() || self.counted.iter().any(|r| r.verdict == "duplicate-of")
    }
}

fn tally<'a>(reviews: impl IntoIterator<Item = &'a CountedReview>) -> Tally<'a> {
    let counted: Vec<&CountedReview> = reviews.into_iter().filter(|r| r.counted).collect();
    let mut d: IndexMap<&str, Vec<&CountedReview>> = IndexMap::new();
    for r in &counted {
        if r.verdict == "duplicate-of" && let Some(of) = r.duplicate_of.as_deref().filter(|o| !o.is_empty()) {
            d.entry(of).or_default().push(r);
        }
    }
    let of = |side: fn(&str) -> bool| counted.iter().copied().filter(|r| side(&r.verdict)).collect();
    Tally { s: of(supports), r: of(refutes), d, counted }
}

/// Supporting reviews at level ≥ s. A supporting review without a severity assessment supports `informational` only.
fn support_at<'a>(supporting: &[&'a CountedReview], s: &str) -> Vec<&'a CountedReview> {
    supporting.iter().copied().filter(|r| rank(r.level.as_deref().unwrap_or("informational")) >= rank(s)).collect()
}

fn human(reviews: &[&CountedReview]) -> bool {
    reviews.iter().any(|r| r.human_badge)
}

#[derive(Clone, Debug, Default)]
struct Decided {
    state: &'static str,
    verified: Option<String>,
    duplicate_of: Option<String>,
    explanation: String,
    escalated: Option<bool>,
}

/// `policy.quorum` at a path of keys, NaN where TypeScript computes with `undefined`.
fn quorum(dctx: &DeriveContext, path: &[&str]) -> f64 {
    let path: Vec<&str> = std::iter::once("quorum").chain(path.iter().copied()).collect();
    dctx.policy.num(&path).unwrap_or(f64::NAN)
}

/// `q.quorum[s] ?? 3`.
fn quorum_at(s: &str, dctx: &DeriveContext) -> f64 {
    dctx.policy.num(&["quorum", "quorum", s]).unwrap_or(3.0)
}

/// The reviews an echo-flagged round needs on top of its quorum.
fn extra_for_echo<'a>(reviews: impl IntoIterator<Item = &'a CountedReview>, dctx: &DeriveContext) -> Res<f64> {
    let Some(echo) = &dctx.echo_review else { return Ok(0.0) };
    for r in reviews.into_iter().filter(|r| r.counted) {
        if echo(&r.id)? {
            return Ok(quorum(dctx, &["echo_review_extra_reviews"]));
        }
    }
    Ok(0.0)
}

/// The deterministic outcome rule over one round's classified reviews (§5.11 steps 1–4).
/// `derive_finding` adds decisions and withdrawals.
fn evaluate_round(finding: &str, claimed: &str, round: i64, reviews: &[&CountedReview], dctx: &DeriveContext) -> Res<Decided> {
    let policy = &dctx.policy;
    let extra = extra_for_echo(reviews.iter().copied(), dctx)?;
    let q = |s: &str| quorum_at(s, dctx) + extra;
    let badge_at = |s: &str| policy.lists(&["quorum", "badge_required_at"], s);
    let t = tally(reviews.iter().copied());
    let count = |list: &[&CountedReview]| list.len() as f64;
    let (s_n, r_n) = (t.s.len(), t.r.len());
    let d_total: usize = t.d.values().map(Vec::len).sum();
    // Step 1: wait barrier — no acceptance below the claim while initial-cohort leases are active.
    let barrier = match &dctx.active_review_leases { Some(f) => f(finding)? > 0, None => false };
    let levels = || SEVERITIES.iter().rev().copied().filter(|s| !barrier || rank(s) >= rank(claimed));
    let decided = |state, explanation: String| Decided { state, explanation, ..Decided::default() };

    let (s_any, r_any, d_any) = (s_n > 0, r_n > 0, d_total > 0);
    let conflict = (s_any && (r_any || d_any)) || (r_any && d_any && count(&t.r) < q(claimed)) || (t.d.len() >= 2 && !barrier);
    if !conflict {
        // Step 2: initial-round consensus.
        if r_n == 0 && d_total == 0 {
            for s in levels() {
                let sup = support_at(&t.s, s);
                if count(&sup) >= q(s) && (!badge_at(s) || human(&sup)) {
                    let badge = if badge_at(s) { " incl. a human badge holder" } else { "" };
                    return Ok(Decided { verified: Some(s.into()), ..decided("accepted", format!(
                        "step 2: {} counted supporting review(s) at {s} or above, quorum {}{badge}, no refutations or duplicates", sup.len(), js::number_text(q(s)))) });
                }
            }
        }
        if s_n == 0 {
            let unanimous = |k| quorum(dctx, &["unanimous_t2_refutation", k]);
            if policy.lists(&["quorum", "unanimous_t2_refutation", "applies_to"], claimed) && d_total == 0 {
                let min = policy.str(&["quorum", "unanimous_t2_refutation", "min_tier"]).unwrap_or("undefined");
                let strong = t.r.iter().filter(|r| tier_at_least(&r.tier, min)).count();
                if strong as f64 >= unanimous("count") {
                    return Ok(decided("refuted", format!("step 2: {strong} unanimous counted refutations from {min}+ reviewers on a {claimed} claim")));
                }
            }
            let need_badge = badge_at(claimed);
            if count(&t.r) >= q(claimed) && (!need_badge || human(&t.r)) {
                let badge = if need_badge { " incl. a human badge holder" } else { "" };
                return Ok(decided("refuted", format!("step 2: {r_n} counted refutations, quorum {}{badge}, no support", js::number_text(q(claimed)))));
            }
        }
        if s_n == 0 && r_n == 0 && t.d.len() == 1 {
            let (canon, votes) = t.d.first().unwrap();
            let high = badge_at(claimed);
            let need = quorum(dctx, &["duplicate", if high { "high_critical" } else { "default" }]);
            let requires = policy.strings(&["quorum", "duplicate", "high_critical_requires"]);
            let qualified = !high || votes.iter().any(|r| requires.iter().any(|req| if req == "badge" { r.badge } else { tier_at_least(&r.tier, req) }));
            if count(votes) >= need && qualified {
                return Ok(Decided { duplicate_of: Some((*canon).into()), ..decided("duplicate", format!("step 2: {} counted reviews name {canon}", votes.len())) });
            }
        }
        return Ok(decided("in-review", if barrier { "step 1: waiting for initial-cohort review leases" } else { "step 2: quorum not yet reached" }.into()));
    }

    // Step 3: escalation (at most once per round).
    let opened = match &dctx.escalation_opened { Some(f) => f(finding, round)?, None => true };
    if !opened {
        return Ok(Decided { escalated: Some(false), ..decided("contested", "step 3: counted verdicts conflict; escalation slots not yet opened".into()) });
    }
    let escalated = |state, explanation| Decided { escalated: Some(true), ..decided(state, explanation) };
    let closed = match &dctx.escalation_closed { Some(f) => f(finding, round)?, None => false };
    if !closed {
        return Ok(escalated("escalated-review", "step 3: counted verdicts conflict; waiting for escalation slots to close".into()));
    }

    // Step 4: post-escalation supermajority.
    let sm = |k| quorum(dctx, &["supermajority", k]);
    let total = t.total();
    for s in levels() {
        let sup = support_at(&t.s, s);
        if count(&sup) >= q(s) + sm("accept_extra_over_quorum") && meets_ratio(sup.len(), total, sm("accept_ratio")) && (!badge_at(s) || human(&sup)) {
            return Ok(Decided { verified: Some(s.into()), ..escalated("accepted", format!("step 4: supermajority {}/{total} support at {s} or above", sup.len())) });
        }
    }
    // ADR-1002: "including the badge holder if one participated and opposed acceptance" adds no extra condition here;
    // the badge holder's refutation is simply counted in R. Ratios are rounded to two decimals (ADR 0008), so 2/3 meets 0.67.
    if count(&t.r) >= q(claimed) && meets_ratio(r_n, total, sm("refute_ratio")) {
        return Ok(escalated("refuted", format!("step 4: supermajority {r_n}/{total} refute")));
    }
    let mut best = ("", 0);
    for (id, v) in &t.d {
        if v.len() > best.1 || (v.len() == best.1 && js::cmp(id, best.0).is_lt()) {
            best = (id, v.len());
        }
    }
    if best.1 as f64 >= sm("duplicate_min") && meets_ratio(best.1, total, sm("duplicate_ratio")) {
        return Ok(Decided { duplicate_of: Some(best.0.into()), ..escalated("duplicate", format!("step 4: supermajority {}/{total} name {}", best.1, best.0)) });
    }
    Ok(escalated("maintainer-decision", "step 4: no supermajority after escalation; a maintainer DEC- decides (REQ-208)".into()))
}

/// The decision starts a new review round.
fn round_changing(d: &RecordFile) -> bool {
    let (kind, outcome) = (d.str("kind"), d.str("outcome"));
    matches!(kind, Some("veto" | "reopen")) || outcome == Some("reopened") || (kind == Some("appeal") && outcome == Some("upheld"))
}

/// The finding's current review round: the amendment input, raised by every veto/reopen/upheld appeal (REQ-412, REQ-413).
pub fn current_round(bundle: &FindingBundle) -> i64 {
    in_order(&bundle.decisions).into_iter().filter(|d| round_changing(d)).fold(review_round(&bundle.finding), next_round)
}
fn next_round(round: i64, d: &Arc<RecordFile>) -> i64 {
    js::integer(d.get("review_round_new")).unwrap_or(round + 1)
}

/// Last UTC day on which counted reviews can overturn a designation. An unreadable time throws in TypeScript.
fn window_end(at: &str, dctx: &DeriveContext) -> Res<String> {
    let days = dctx.policy.number(&["quorum", "appeal_window_days"], 14.0);
    let ms = js::parse_date(at).map_or(f64::NAN, |t| t as f64) + days * DAY as f64;
    if ms.is_nan() || ms.abs() > 8.64e15 {
        return Err(Error::Internal("RangeError: Invalid Date".into()));
    }
    Ok(js::slice(&js::iso(ms as Ms), 0, 10).into_owned())
}

/// `String(value ?? "")` of a date field.
fn text<'a>(r: &'a RecordFile, key: &str) -> &'a str {
    r.str(key).unwrap_or("")
}

/// Compute a finding's state and verified severity from its merged records (§4.2, §5.11).
pub fn derive_finding(bundle: &FindingBundle, dctx: &DeriveContext) -> Res<FindingOutcome> {
    let f = &bundle.finding;
    let claimed = text(f, "claimed_severity");
    let decisions = in_order(&bundle.decisions);
    // Rounds: amendment input, then each round-changing decision (REQ-413 `review_round_new`, default round+1).
    let mut round = review_round(f);
    let mut last_round_decision = None;
    for (i, d) in decisions.iter().enumerate().filter(|(_, d)| round_changing(d)) {
        round = next_round(round, d);
        last_round_decision = Some(i);
    }
    let reviews = classify_reviews(f.id(), &raw_authors(f), &bundle.reviews, round, dctx)?;
    let t = tally(&reviews);
    let all: Vec<&CountedReview> = reviews.iter().collect();
    let mut decided = evaluate_round(f.id(), claimed, round, &all, dctx)?;
    let mut decided_by: Option<String> = None;

    if let Some(i) = last_round_decision && t.total() == 0 {
        let id = decisions[i].id();
        decided = Decided { state: "reopened", explanation: format!("{id} reopened the finding into round {round}"), ..Decided::default() };
        decided_by = Some(id.into());
    }
    // ADR 0035 + 2026-12-13 two-stage cumulative review:
    // When `require_final_auto_review` is active (API with auto-review enabled and auto_review_min_swarm_reviews > 0),
    // swarm peer reviews gather evidence first (at least 2 independent reviews) and do NOT finalize the finding on their
    // own before Claude adjudicates the cumulative reviews. Once Claude's designation lands, only subsequent reviews
    // created strictly after `des.at` (within appeal_window_days) can overturn it. Decisions (DEC-) override both.
    let two_stage = dctx.require_final_auto_review && dctx.policy.number(&["quorum", "auto_review_min_swarm_reviews"], 0.0) > 0.0;
    let des = match &dctx.designation { Some(d) => d(f.id())?, None => None };
    if two_stage && terminal(decided.state) {
        decided = Decided { state: "in-review", escalated: decided.escalated, explanation: format!("awaiting final cumulative automatic review after {} counted swarm review(s)", t.total()), ..Decided::default() };
    }
    let mut designation_info = None;
    let mut applied = false;
    if let Some(des) = &des {
        let needs_confirm = designation_requires_confirmation(des, Some(claimed));
        let dstate = designation_state(des, Some(claimed));
        let des_day = js::slice(&des.at, 0, 10);
        let des_ms = js::parse_date(&des.at);
        let window_end = window_end(&des.at, dctx)?;
        let recorded_at = |r: &CountedReview| match &dctx.review_recorded_at { Some(at) => at(&r.id, r.reviewer, f.id()), None => Ok(None) };
        let after = |at: &str| matches!((js::parse_date(at), des_ms), (Some(r), Some(d)) if r > d);
        // In two-stage cumulative mode, reviews filed on or before `des.at` were the input swarm reviews Claude just
        // adjudicated; only post-designation reviews (strictly after `des.at` and within `appeal_window_days`) overturn it.
        let mut in_window = vec![];
        for r in &reviews {
            // The server's record of when the review arrived wins over the reviewer's own `created`, which the gate lets
            // run up to a few hours ahead: a future date must not turn an input review into a post-designation overturn.
            let server_at = if two_stage { recorded_at(r)? } else { None };
            let keep = if let Some(at) = server_at.filter(|at| at.contains('T')) {
                after(&at) && js::cmp(&js::slice(&at, 0, 10), &window_end).is_le()
            } else {
                let created = r.created.as_deref().unwrap_or("");
                let day = js::slice(created, 0, 10);
                if js::cmp(&day, &window_end).is_gt() {
                    false
                } else if !two_stage {
                    true
                } else {
                    match js::cmp(&day, &des_day) {
                        Ordering::Greater => true,
                        Ordering::Less => false,
                        Ordering::Equal => {
                            let recorded = if created.contains('T') { Some(created.to_owned()) } else { recorded_at(r)? };
                            recorded.is_some_and(|at| at.contains('T') && after(&at))
                        }
                    }
                }
            };
            if keep {
                in_window.push(r);
            }
        }
        let by_reviews = evaluate_round(f.id(), claimed, round, &in_window, dctx)?;
        let reviews_decided = terminal(by_reviews.state);
        let by_reviews_state = by_reviews.state;
        let severity = des.severity.as_deref().filter(|s| !s.is_empty()).map(|s| format!(" ({s})")).unwrap_or_default();
        if reviews_decided {
            decided = by_reviews;
        } else if let Some(state) = dstate {
            decided = Decided {
                state,
                verified: (state == "accepted").then(|| des.severity.clone().unwrap_or_else(|| claimed.into())),
                duplicate_of: if state == "duplicate" { des.duplicate_of.clone() } else { None },
                escalated: decided.escalated,
                explanation: format!("automatic designation {}{severity} on {des_day}{}", des.verdict, if needs_confirm { ", confirmed by a maintainer" } else { "" }),
            };
            applied = true;
        } else if designation_advisory(des) {
            decided.explanation += &format!("; automatic designation {} is advisory: proof-related findings are decided only after a prover verification is recorded", des.verdict);
        } else if needs_confirm && !des.confirmed {
            decided.explanation += &format!("; automatic designation {}{severity} is provisional until a maintainer confirms it", des.verdict);
        }
        designation_info = Some(json!({
            "verdict": des.verdict, "severity": des.severity, "effect": if needs_confirm { "provisional" } else { &des.effect }, "confirmed": des.confirmed, "at": des.at,
            "applied": applied, "overturned": reviews_decided && dstate.is_some_and(|s| s != by_reviews_state), "advisory": designation_advisory(des),
            "proof_related": des.proof_related, "prover_verified": des.prover_verified,
        }));
    }
    // Decisions in the current round override the review tally (maintainer-decision, appeal, rescope).
    for d in &decisions[last_round_decision.map_or(0, |i| i + 1)..] {
        let kind = text(d, "kind");
        if matches!(kind, "credit" | "redaction") {
            continue;
        }
        if let Some(state) = ["accepted", "refuted", "duplicate", "rescoped"].into_iter().find(|s| d.str("outcome") == Some(*s)) {
            decided = Decided {
                state,
                verified: (state == "accepted").then(|| d.str("verified_severity").unwrap_or(claimed).into()),
                duplicate_of: if state == "duplicate" { d.str("duplicate_of").map(str::to_owned) } else { None },
                escalated: decided.escalated,
                explanation: format!("{} ({kind}) decided {state}", d.id()),
            };
            decided_by = Some(d.id().into());
        }
    }
    // Withdrawal (REQ-412): applies unless the finding was already decided before the withdrawal was filed.
    let mut withdrawn_after_refutation = None;
    if let Some(w) = &bundle.withdrawal {
        let at = text(w, "created");
        // Compare instants, not raw strings: a bare date sorts before every ISO time on that day, so a same-day (or
        // backdated) withdrawal would otherwise erase a refutation already decided. A bare date counts as the end of
        // its day, so everything recorded that day stays "before" the withdrawal.
        let at_instant = acceptance_instant(at);
        let is_before = |s: &str| js::cmp(&acceptance_instant(s), &at_instant).is_le();
        let before: Vec<&CountedReview> = reviews.iter().filter(|r| is_before(r.created.as_deref().unwrap_or(""))).collect();
        let prior = evaluate_round(f.id(), claimed, round, &before, dctx)?;
        let prior_decision = decisions.iter().any(|d| is_before(text(d, "created")) && terminal(text(d, "outcome")));
        let prior_designation = applied && terminal(decided.state) && des.as_ref().is_some_and(|d| !d.at.is_empty() && is_before(&d.at));
        if !terminal(prior.state) && !prior_decision && !prior_designation {
            let refuted = before.iter().any(|r| r.counted && refutes(&r.verdict));
            withdrawn_after_refutation = Some(refuted);
            decided = Decided {
                state: "withdrawn",
                explanation: format!("withdrawn by the finder on {at}{}", if refuted { " after a refuting review was submitted" } else { "" }),
                ..Decided::default()
            };
            decided_by = None;
        }
    }
    // Redaction is terminal whatever the round (REQ-413).
    if let Some(d) = decisions.iter().find(|d| d.str("kind") == Some("redaction") || d.str("outcome") == Some("redacted")) {
        decided = Decided { state: "redacted", explanation: format!("{} redacted the record", d.id()), ..Decided::default() };
        decided_by = Some(d.id().into());
    }

    let verified = if decided.state == "accepted" { decided.verified } else { None };
    let sev_for_quorum = verified.as_deref().unwrap_or(claimed);
    let badge_needed = dctx.policy.lists(&["quorum", "badge_required_at"], sev_for_quorum);
    let narrower = t.s.iter().filter(|r| r.verdict == "valid-narrower").count();
    Ok(FindingOutcome {
        id: f.id().into(),
        state: decided.state.into(),
        claimed_severity: claimed.into(),
        review_round: round,
        support: t.s.len() as i64,
        refute: t.r.len() as i64,
        duplicate: t.d.iter().map(|(k, v)| ((*k).to_owned(), v.len().into())).collect(),
        quorum_needed: quorum_at(sev_for_quorum, dctx) + extra_for_echo(&reviews, dctx)?,
        badge_needed,
        badge_met: !badge_needed || human(&support_at(&t.s, sev_for_quorum)),
        duplicate_of: if decided.state == "duplicate" { decided.duplicate_of } else { None },
        rescope_proposed: !t.s.is_empty() && narrower as f64 / t.s.len() as f64 >= quorum(dctx, &["rescope_narrower_ratio"]),
        rule_version: rule_version(dctx),
        explanation: decided.explanation,
        decided_by,
        withdrawn_after_refutation,
        escalated: decided.escalated,
        designation: designation_info,
        verified_severity: verified,
        reviews,
    })
}

fn rule_version(dctx: &DeriveContext) -> String {
    dctx.policy.str(&["quorum", "version"]).unwrap_or_default().to_owned()
}

/// Whether a record is a null-result graveyard entry auto-accepted on merge because policy requires zero object
/// reviews (`policy.quorum.deliverables.null_result_object_reviews_required === 0`, issue #3980).
fn is_auto_accepted_null_result(node: &RecordFile, dctx: &DeriveContext) -> bool {
    node.str("type") == Some("graveyard") && node.str("kind") == Some("null-result")
        && dctx.policy.num(&["quorum", "deliverables", "null_result_object_reviews_required"]) == Some(0.0)
}

fn designation_of(id: &str, dctx: &DeriveContext) -> Res<Option<Designation>> {
    match &dctx.designation { Some(d) => d(id), None => Ok(None) }
}

/// Accepted by a maintainer decision, an accepting designation or the curated-node quorum, not only by auto-accept.
fn accepted_on_merit(node: &RecordFile, reviews: &[Arc<RecordFile>], decisions: &[Arc<RecordFile>], dctx: &DeriveContext) -> Res<bool> {
    let id = node.id();
    if node_decision_outcome(id, decisions).is_some_and(|d| d.status == "accepted") {
        return Ok(true);
    }
    if designation_of(id, dctx)?.is_some_and(|d| designation_node_status(&d) == Some("accepted")) {
        return Ok(true);
    }
    let mine = with_subject(reviews, id);
    if mine.is_empty() {
        return Ok(false);
    }
    let reviews = classify_reviews(id, &raw_authors(node), &mine, latest_round(&mine), dctx)?;
    Ok(tally(&reviews).s.len() as f64 >= quorum(dctx, &["curated_node", "accept_supporting"]))
}

pub struct NodeDecision {
    /// A `NodeStatus`.
    pub status: &'static str,
    pub at: Option<String>,
}

/// Latest non-credit maintainer decision on a node or graveyard record, if any.
pub fn node_decision_outcome(node: &str, decisions: &[Arc<RecordFile>]) -> Option<NodeDecision> {
    let mut decided = None;
    for d in in_order(&with_subject(decisions, node)) {
        let (kind, outcome) = (d.str("kind"), d.str("outcome"));
        let set = |status| Some(NodeDecision { status, at: d.str("created").map(str::to_owned) });
        if kind == Some("credit") {
            continue;
        }
        if kind == Some("redaction") || outcome == Some("redacted") {
            return set("deprecated");
        }
        if matches!(outcome, Some("rejected" | "refuted" | "duplicate")) {
            decided = set("rejected");
        } else if outcome == Some("accepted") {
            decided = set("accepted");
        } else if round_changing(d) {
            decided = set("draft");
        }
    }
    decided
}

/// `Number(policy.quorum.deliverables.explainer_badge_approvals ?? 1) !== 0`, for an explainer.
fn needs_badge(node: &RecordFile, dctx: &DeriveContext) -> bool {
    node.str("type") == Some("explainer") && dctx.policy.number(&["quorum", "deliverables", "explainer_badge_approvals"], 1.0) != 0.0
}

/// Status of a curated node / deliverable from its object-reviews (REQ-1108, §11.2): a `NodeStatus`.
/// 2 supporting counted reviews → accepted; 2 refuting → rejected; `deprecated: true` or a superseding node → deprecated.
/// Explainer modules additionally need one human badge-holder approval (REQ-908, OQ-18).
/// Merged null-result graveyard records auto-accept when `policy.quorum.deliverables.null_result_object_reviews_required === 0`
/// unless disputed by a counted refuting/duplicate review, rejected by a designation, or overridden by a decision (issue #3980).
/// Rounds: only reviews in the latest round present count (a reopened node starts fresh).
/// `superseded_by` and `decisions` default to empty lists.
pub fn derive_node_status(node: &RecordFile, reviews: &[Arc<RecordFile>], dctx: &DeriveContext, superseded_by: &[String], decisions: &[Arc<RecordFile>]) -> Res<&'static str> {
    Ok(derive_node_assessment(node, reviews, dctx, superseded_by, decisions)?.status)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeAssessment {
    /// A `NodeStatus`.
    pub status: &'static str,
    /// "maintainer" | "designation" | "reviews" | "merge" | "none"
    pub basis: &'static str,
    pub counted_reviews: usize,
    pub disputed: bool,
}

/// Preserve how status was reached. A null result merged without review is an author report.
pub fn derive_node_assessment(
    node: &RecordFile, reviews: &[Arc<RecordFile>], dctx: &DeriveContext, superseded_by: &[String], decisions: &[Arc<RecordFile>],
) -> Res<NodeAssessment> {
    let id = node.id();
    let mine = with_subject(reviews, id);
    let round = if mine.is_empty() { 1 } else { latest_round(&mine) };
    let authors = raw_authors(node);
    let classified = if mine.is_empty() { vec![] } else { classify_reviews(id, &authors, &mine, round, dctx)? };
    let t = tally(&classified);
    let disputed = t.disputed();
    let result = |status, basis| Ok(NodeAssessment { status, basis, counted_reviews: t.total(), disputed });
    if js::truthy(node.get("deprecated")) || !superseded_by.is_empty() || is_amnesty_promoted_graveyard(node) {
        return result("deprecated", "none");
    }
    if let Some(d) = node_decision_outcome(id, decisions) {
        return result(d.status, "maintainer");
    }
    let auto_null = is_auto_accepted_null_result(node, dctx);
    let des = designation_of(id, dctx)?;
    let dn = des.as_ref().and_then(designation_node_status);
    if mine.is_empty() {
        return match dn {
            Some(dn) => result(dn, "designation"),
            None if auto_null => result("accepted", "merge"),
            None => result("draft", "none"),
        };
    }
    let (need_accept, need_reject) = (quorum(dctx, &["curated_node", "accept_supporting"]), quorum(dctx, &["curated_node", "reject_refuting"]));
    let accepted = t.s.len() as f64 >= need_accept && (!needs_badge(node, dctx) || human(&t.s));
    let rejected = t.r.len() as f64 >= need_reject;
    // ADR 0035: the designation counts as the accepting or rejecting review; counted reviews that reach the other
    // threshold within the appeal window overturn it.
    if let (Some(des), Some(dn)) = (&des, dn) && !accepted && !rejected {
        let window_end = window_end(&des.at, dctx)?;
        let in_window: Vec<Arc<RecordFile>> = mine.iter().filter(|r| js::cmp(&js::slice(text(r, "created"), 0, 10), &window_end).is_le()).cloned().collect();
        let classified = classify_reviews(id, &authors, &in_window, round, dctx)?;
        let w = tally(&classified);
        return match dn {
            "accepted" if w.r.len() as f64 >= need_reject => result("rejected", "reviews"),
            "rejected" if w.s.len() as f64 >= need_accept => result("accepted", "reviews"),
            _ => result(dn, "designation"),
        };
    }
    match (accepted, rejected) {
        (false, true) => result("rejected", "reviews"),
        (true, false) => result("accepted", "reviews"),
        _ if auto_null && !rejected && !disputed && dn != Some("rejected") => result("accepted", "merge"),
        _ => result("draft", "none"), // Both thresholds met → stays draft for a maintainer decision.
    }
}

/// When an accepted node or deliverable was accepted (issue #584): the earliest of the automatic designation that
/// accepts it (ADR 0035: its `accepted_since` when settlement supplies it, else its `at`), the counted supporting
/// review that completed the threshold (its `created`; for an explainer that needs a badge approval, the later of
/// that and the first human badge-holder support), an accepting maintainer decision, or (for an undisputed
/// auto-accepted null-result graveyard record when `null_result_object_reviews_required === 0`, issue #3980) its
/// `created` date. An edit that is designated again therefore keeps its first date. A date without a time counts as
/// the end of that UTC day, so a review merged later never moves an acceptance that a designation already dated
/// earlier the same day. None when none exists.
pub fn node_accepted_at(node: &RecordFile, reviews: &[Arc<RecordFile>], dctx: &DeriveContext, decisions: &[Arc<RecordFile>]) -> Res<Option<String>> {
    let id = node.id();
    let mut candidates: Vec<String> = vec![];
    if let Some(d) = node_decision_outcome(id, decisions) {
        if d.status != "accepted" {
            return Ok(None);
        }
        candidates.extend(d.at.filter(|at| !at.is_empty()).map(|at| acceptance_instant(&at)));
    }
    let des = designation_of(id, dctx)?;
    let dn = des.as_ref().and_then(designation_node_status);
    if let (Some(des), Some("accepted")) = (&des, dn) {
        candidates.push(acceptance_instant(des.accepted_since.as_ref().unwrap_or(&des.at)));
    }
    let mine = with_subject(reviews, id);
    let mut disputed = false;
    if !mine.is_empty() {
        let classified = classify_reviews(id, &raw_authors(node), &mine, latest_round(&mine), dctx)?;
        let t = tally(&classified);
        disputed = t.disputed();
        let created = |r: &&CountedReview| r.created.clone().filter(|c| !c.is_empty());
        let need = quorum(dctx, &["curated_node", "accept_supporting"]);
        let nth = if need >= 1.0 { t.s.get(need as usize - 1).and_then(created) } else { None };
        let first_badge = t.s.iter().find(|r| r.human_badge).and_then(created);
        if let Some(nth) = nth {
            let at = acceptance_instant(&nth);
            if !needs_badge(node, dctx) {
                candidates.push(at);
            } else if let Some(b) = first_badge {
                candidates.push(acceptance_instant(&b).max(at));
            }
        }
    }
    if is_auto_accepted_null_result(node, dctx) && !disputed && dn != Some("rejected") {
        candidates.extend(["created", "updated"].iter().find_map(|k| node.str(k).filter(|s| !s.is_empty())).map(acceptance_instant));
    }
    Ok(candidates.into_iter().min())
}

/// ISO instant for a record date: a bare `YYYY-MM-DD` is the end of that UTC day; anything unparseable sorts last.
pub fn acceptance_instant(s: &str) -> String {
    let b = s.as_bytes();
    if b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() }) {
        return format!("{s}T23:59:59.999Z");
    }
    js::parse_date(s).map_or_else(|| "9999-12-31T23:59:59.999Z".into(), js::iso)
}

fn designation_node_status(d: &Designation) -> Option<&'static str> {
    if designation_advisory(d) || (designation_requires_confirmation(d, None) && !d.confirmed) {
        return None;
    }
    match d.verdict.as_str() {
        "valid" => Some("accepted"),
        "invalid" | "out-of-scope" | "duplicate" => Some("rejected"),
        _ => None,
    }
}

// ---- graveyard ----------------------------------------------------------------------------------------------------

const GRAVEYARD_REASONS: [&str; 11] = [
    "wrong-assumption", "outside-model", "not-reproducible", "arithmetic-error", "misread-spec", "already-known", "blocked-tool", "blocked-knowledge", "time-exhausted",
    "claim-survived", "other",
];

fn refutation_reason(o: &FindingOutcome) -> &'static str {
    let mut counts: IndexMap<&str, usize> = IndexMap::new();
    for r in o.reviews.iter().filter(|r| r.counted && refutes(&r.verdict)) {
        *counts.entry(&r.verdict).or_default() += 1;
    }
    match counts.into_iter().min_by(|a, b| b.1.cmp(&a.1).then_with(|| locale_cmp(a.0, b.0))) {
        Some(("not-reproducible", _)) => "not-reproducible",
        Some(("out-of-scope", _)) => "outside-model",
        _ => "other",
    }
}

fn as_reason(s: Option<&str>) -> &'static str {
    GRAVEYARD_REASONS.into_iter().find(|r| Some(*r) == s).unwrap_or("other")
}

/// Derived graveyard entries (REQ-341, REQ-342) plus submitted GRV- files. Entries are never deleted.
/// `released` defaults to an empty list.
pub fn derive_graveyard(repo: &RepoContent, outcomes: &[FindingOutcome], released: &[ReleasedLease]) -> Res<Vec<DerivedGraveyardEntry>> {
    let bundles: HashMap<&str, &FindingBundle> = repo.findings.iter().map(|b| (b.finding.id(), b)).collect();
    let mut out = vec![];
    for o in outcomes {
        let withdrawn = o.state == "withdrawn";
        if !withdrawn && !matches!(o.state.as_str(), "refuted" | "duplicate") {
            continue;
        }
        let b = bundles.get(o.id.as_str());
        let f = b.map(|b| &b.finding);
        let withdrawal = b.and_then(|b| b.withdrawal.as_ref());
        let last_review = o.reviews.iter().map(|r| r.created.as_deref().unwrap_or("")).max_by(|a, b| js::cmp(a, b));
        let at = if withdrawn { withdrawal.and_then(|w| w.str("created")) } else { last_review };
        let field = |k: &str| f.and_then(|f| f.str(k)).unwrap_or("");
        out.push(DerivedGraveyardEntry {
            id: format!("GRV-auto-{}", o.id),
            // ADR-1002: the GRV- kind list has no `duplicate`; duplicates are recorded as refuted findings with `already-known`.
            kind: if withdrawn { "withdrawn" } else { "refuted-finding" }.into(),
            subject: o.id.clone(),
            reason_code: match o.state.as_str() {
                "duplicate" => "already-known",
                "withdrawn" => as_reason(withdrawal.and_then(|w| w.str("reason_code"))),
                _ => refutation_reason(o),
            }.into(),
            derived: true,
            authors: f.map(|f| raw_authors(f)).unwrap_or_default(),
            summary: field("summary").into(),
            at: at.filter(|at| !at.is_empty()).unwrap_or_else(|| field("updated")).into(),
        });
    }
    for l in released {
        let note = js::trim(l.outcome_note.as_deref().unwrap_or(""));
        if l.release_reason == "submitted" || note.is_empty() {
            continue;
        }
        out.push(DerivedGraveyardEntry {
            id: format!("GRV-auto-{}", l.id),
            kind: "abandoned-approach".into(),
            subject: l.task.clone(),
            reason_code: as_reason(Some(&l.release_reason)).into(),
            derived: true,
            authors: vec![l.holder],
            summary: js::slice(note, 0, 300).into_owned(),
            at: l.at.clone(),
        });
    }
    out.extend(repo.graveyard.iter().map(|g| {
        let field = |k: &str| g.str(k).unwrap_or("").to_owned();
        DerivedGraveyardEntry {
            id: field("id"), kind: field("kind"), subject: field("subject"), reason_code: field("reason_code"), derived: false, authors: raw_authors(g), summary: field("summary"),
            at: field("created"),
        }
    }));
    Ok(out)
}

// ---- the whole repo -----------------------------------------------------------------------------------------------

/// The targets of a record's `supersedes` links.
fn supersedes(n: &RecordFile) -> impl Iterator<Item = &str> {
    n.get("links").and_then(Value::as_array).into_iter().flatten().filter(|l| l.get("type").and_then(Value::as_str) == Some("supersedes"))
        .filter_map(|l| l.get("target")?.as_str())
}

/// Supersession: `supersedes` links (declared on the newer node) deprecate their targets (§11.2).
/// When `dctx` is supplied, only nodes whose own unsuperseded derived status is "accepted" can deprecate targets
/// (and mutual/cyclic supersession claims never deprecate an already-accepted node via an unaccepted or cyclic peer).
/// Acceptance is judged on the declaring record itself: if two records share an ID (validate rejects that, `id.duplicate`), an
/// accepted record without the link does not lend its status to an unaccepted one that declares it.
pub fn supersessions(repo: &RepoContent, dctx: Option<&DeriveContext>) -> Res<IndexMap<String, Vec<String>>> {
    // Only a node that declares a `supersedes` link can deprecate anything, so only those are read and need a derived
    // status (the graveyard alone holds ~24k records, almost none with such a link).
    let records = || repo.nodes.iter().chain(&repo.graveyard);
    let declaring: Vec<&Arc<RecordFile>> = records().filter(|n| supersedes(n).any(|t| t != n.id())).collect();
    let mut m: IndexMap<String, Vec<String>> = IndexMap::new();
    if declaring.is_empty() {
        return Ok(m);
    }
    let accepted: Option<HashSet<&str>> = match dctx {
        None => None,
        Some(dctx) => {
            let (reviews, decisions) = (by_subject(&repo.reviews), by_subject(&repo.decisions));
            let of = |m: &HashMap<&str, Vec<Arc<RecordFile>>>, id: &str| m.get(id).cloned().unwrap_or_default();
            let mut accepted = HashSet::new();
            for n in &declaring {
                let Some(id) = n.str("id") else { continue };
                let (mine, decs) = (of(&reviews, id), of(&decisions, id));
                if derive_node_status(n, &mine, dctx, &[], &decs)? != "accepted" {
                    continue;
                }
                // A null-result record is accepted on merge with no review at all. Deprecating other people's records is too
                // much power for that: its `supersedes` links count only once a maintainer decision, an accepting designation
                // or the curated-node quorum of counted supporting reviews has accepted it on its merits.
                if is_auto_accepted_null_result(n, dctx) && !accepted_on_merit(n, &mine, &decs, dctx)? {
                    continue;
                }
                accepted.insert(id);
            }
            Some(accepted)
        }
    };
    // A record may only supersede work its own authors share: otherwise any accepted record could gain a `supersedes`
    // link in a later edit (no re-review) and deprecate other contributors' accepted records, reversing their points.
    let targets: HashSet<&str> = declaring.iter().flat_map(|n| supersedes(n)).collect();
    let authors: HashMap<&str, Vec<i64>> = records().filter_map(|r| Some((r.str("id").filter(|id| targets.contains(id))?, raw_authors(r)))).collect();
    // "Share" means the superseding record's first author, the one the gate ties to the pull request author, is an
    // author of the target. Later entries of `authors` are written by the submitter with no consent from the people
    // named, so listing a target's author there must not unlock deprecating that person's record.
    let shares_author = |n: &RecordFile, target: &str| match authors.get(target) {
        None => true,
        Some(of) => raw_authors(n).first().is_some_and(|submitter| of.contains(submitter)),
    };
    for n in declaring {
        if accepted.as_ref().is_some_and(|a| !a.contains(n.id())) {
            continue;
        }
        for target in supersedes(n).filter(|t| *t != n.id() && shares_author(n, t)) {
            m.entry(target.to_owned()).or_default().push(n.id().to_owned());
        }
    }
    // Guard against mutual A <-> B supersession cycles annihilating both accepted nodes:
    if accepted.is_some() {
        let snapshot = m.clone();
        for (target, by) in &snapshot {
            let acyclic: Vec<String> = by.iter().filter(|src| !(snapshot.get(*src).is_some_and(|s| s.contains(target)) && js::cmp(src, target).is_gt())).cloned().collect();
            if acyclic.is_empty() {
                m.shift_remove(target);
            } else {
                m.insert(target.clone(), acyclic);
            }
        }
    }
    Ok(m)
}

/// Run the whole rule over a repo: every finding outcome, node status and graveyard entry (REQ-5101).
/// `released` defaults to an empty list.
pub fn derive_all(repo: &RepoContent, dctx: &DeriveContext, released: &[ReleasedLease]) -> Res<DerivedAll> {
    let findings = repo.findings.iter().map(|b| derive_finding(b, dctx)).collect::<Res<Vec<_>>>()?;
    let sup = supersessions(repo, Some(dctx))?;
    let (reviews, decisions) = (by_subject(&repo.reviews), by_subject(&repo.decisions));
    let (mut nodes, mut assessments) = (Object::new(), HashMap::new());
    for n in repo.nodes.iter().chain(&repo.graveyard) {
        let id = n.id();
        let of = |m: &'_ HashMap<&str, Vec<Arc<RecordFile>>>| m.get(id).cloned().unwrap_or_default();
        let a = derive_node_assessment(n, &of(&reviews), dctx, sup.get(id).map_or(&[], Vec::as_slice), &of(&decisions))?;
        nodes.insert(id.to_owned(), a.status.into());
        assessments.insert(id.to_owned(), a);
    }
    let graveyard = derive_graveyard(repo, &findings, released)?;
    Ok(DerivedAll { rule_version: rule_version(dctx), findings, nodes, assessments, graveyard })
}

/// Order of records by `created`, then `id`.
pub fn by_created(a: &RecordFile, b: &RecordFile) -> std::cmp::Ordering {
    locale_cmp(a.str("created").unwrap_or(""), b.str("created").unwrap_or("")).then_with(|| locale_cmp(a.id(), b.id()))
}

/// Whether a graveyard record has been upgraded into a finding by the owner's separate model track under full
/// guardrail amnesty (`promoted_to_finding: FND-nnnnnn`). Such a record is superseded as a "What Holds" claim
/// (`derive_node_status` gives "deprecated"), while its original `null-result-accepted` payout stands untouched.
pub fn is_amnesty_promoted_graveyard(node: &RecordFile) -> bool {
    node.str("type") == Some("graveyard") && node.str("promoted_to_finding").is_some_and(is_finding_id)
}

/// `/^FND-\d{6,}$/`
pub fn is_finding_id(id: &str) -> bool {
    id.strip_prefix("FND-").is_some_and(|n| n.len() >= 6 && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A context built from repo records alone: badges and eligibility exceptions from governance/, the conflicts register. Live
/// API facts (leases, escalation slots) default to "none active / not closed". `now` is the real time, not the clock of
/// `ctx`, as in TypeScript.
pub fn default_context(policy: Arc<Policy>, repo: &RepoContent) -> DeriveContext {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as Ms);
    let g = repo.governance.clone();
    let badges: HashSet<i64> = g.badges.iter().filter(|b| !js::truthy(b.rest.get("revoked"))).map(|b| b.id).collect();
    // Tier by exception (ADR 0019), in force on `now`; everyone else defaults to T1.
    // Implementers on the roster are conflicted for every SHRINCS finding (ADR 0025): no quorum, no review slots.
    let conflicted: HashSet<i64> = g.conflicts.iter().filter_map(|c| c.id).chain(active_implementers(&g, now).map(|e| e.id)).collect();
    let people = move |id: i64| Ok(ReviewerInfo {
        tier: active_exception(&g, id, now).map_or("T1", |e| &e.tier).to_owned(), badge: badges.contains(&id), conflicted: conflicted.contains(&id),
    });
    DeriveContext {
        policy, people: Rc::new(people), now, active_review_leases: None, escalation_closed: None, escalation_opened: None, not_counted: None, echo_review: None, designation: None,
        require_final_auto_review: false, review_recorded_at: None, human_confirmed: None,
    }
}
