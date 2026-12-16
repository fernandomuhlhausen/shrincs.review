//! People, tiers (01 §2.3, policy/tiers.yaml), probation, limits, conflicts and badges. Mirrors api/src/people.ts.
use crate::{
    audit::{AuditInput, append_audit}, checker::{governance::{active_exception, active_implementers}, model::TierException}, context::Ctx, controls::get_control,
    db::Args, github::Viewer, js, linked_accounts::{LinkedAccounts, linked_accounts},
    throughput::{PersonThroughput, is_schnitzel, public_throughput, throughput},
    util::{ApiError, Category, DAY, Error, GUARDRAIL_REASON, Ms, Object, Res, iso, parse_json_or, parse_object, strings, tier_rank, utc_day},
};
use rusqlite::params;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

crate::row! {
    pub struct PersonRow {
        pub id: i64,
        pub login: String,
        pub created_at: String,
        pub tier: String,
        pub tier_inputs: String,
        pub tier_checked_at: Option<String>,
        pub capability: String,
        pub cooldown_until: Option<String>,
        pub probation_started: Option<String>,
        pub suspended_reason: Option<String>,
        pub updated_at: String,
    }
}

pub const ACCEPTED_EVENTS: [&str; 14] = [
    "finding-accepted", "review-matched", "refutation-correct", "failed-refutation-accepted", "proof-accepted", "proof-recheck-accepted", "vectors-accepted",
    "adapter-accepted", "model-accepted", "explainer-approved", "graph-accepted", "answer-accepted", "web-digest-accepted", "web-topic-accepted",
];
pub use crate::checker::points::REVERSAL_EVENT;

pub fn person_row(ctx: &Ctx, id: i64) -> Res<Option<PersonRow>> {
    ctx.db.get("SELECT * FROM people WHERE id = ?", [id])
}

pub fn require_person(ctx: &Ctx, id: i64) -> Res<PersonRow> {
    person_row(ctx, id)?.ok_or_else(|| ApiError::new(Category::Unauthenticated, "unknown-person").into())
}

pub fn is_maintainer(ctx: &Ctx, id: i64) -> bool {
    ctx.governance.maintainers.iter().any(|m| m.id == id)
}

pub fn is_badge(ctx: &Ctx, id: i64) -> bool {
    ctx.governance.badges.iter().any(|b| b.id == id && !js::truthy(b.rest.get("revoked")))
}

/// Listed in the maintainer-curated conflicts register (governance/conflicts.yaml, REQ-204). No self-declarations (ADR 0019).
pub fn is_conflicted(ctx: &Ctx, p: &PersonRow) -> Res<bool> {
    let listed = ctx.governance.conflicts.iter().any(|c| c.id == Some(p.id) || c.login.as_ref().is_some_and(|l| !l.is_empty() && l.to_lowercase() == p.login.to_lowercase()));
    Ok(listed || is_implementer_id(ctx, p.id)?)
}

/// Implementers (roster or accepted reservation) are conflicted on every SHRINCS finding (ADR 0025).
pub fn is_implementer_id(ctx: &Ctx, id: i64) -> Res<bool> {
    Ok(active_implementers(&ctx.governance, ctx.now()).any(|e| e.id == id) || ctx.db.exists("SELECT person FROM implementer_accepted WHERE person = ?", [id])?)
}

/// Each entry-bar requirement and the tier input it is measured by.
const ENTRY_REQUIREMENTS: [(&str, &str); 3] =
    [("account_age_days", "account_age_days"), ("min_contributions", "contributions"), ("min_distinct_months", "distinct_months")];

/// The entry-bar requirements in force, from policy/tiers.yaml `entry_bar`: (requirement, input, required). A requirement
/// that is absent, 0 or not a positive number is not in force: it neither gates entry nor is reported as missing. Since
/// tiers-3 (owner decision 2026-12-12) only `account_age_days` is in force.
pub fn entry_requirements(ctx: &Ctx) -> Vec<(&'static str, &'static str, f64)> {
    ENTRY_REQUIREMENTS.iter().map(|(r, input)| (*r, *input, js::number_of(ctx.policy.at(&["tiers", "entry_bar", r])))).filter(|r| r.2.is_finite() && r.2 > 0.0).collect()
}

/// `Number(inputs[key] ?? 0)`
fn input(inputs: &Object, key: &str) -> f64 {
    match inputs.get(key) { None | Some(Value::Null) => 0.0, v => js::number_of(v) }
}

/// True when the given tier inputs meet every entry-bar requirement in force.
fn meets_entry_bar(ctx: &Ctx, inputs: &Object) -> bool {
    entry_requirements(ctx).iter().all(|(_, i, required)| input(inputs, i) >= *required)
}

/// Days of public contributions collected for the tier inputs (shown, not gating).
fn contribution_window_days(ctx: &Ctx) -> f64 {
    let days = js::number_of(ctx.policy.at(&["tiers", "entry_bar", "window_days"]).and_then(|w| w.get(1)));
    if days > 0.0 { days } else { 365.0 }
}

/// Entry bar (C28) from public GitHub data only: the inputs, with `entry_bar_met`. The contribution counts are always
/// collected and stored as tier inputs; whether they gate entry depends on the requirements in force (entry_requirements).
pub fn entry_bar(ctx: &Ctx, viewer: &Viewer, now: Ms) -> Object {
    let window_days = contribution_window_days(ctx);
    let age = js::parse_date(&viewer.created_at).map_or(f64::NAN, |at| ((now - at) as f64 / DAY as f64).floor());
    let start = iso(now - (window_days * DAY as f64) as i64);
    let (mut total, mut months) = (0.0, 0);
    for (month, n) in &viewer.contributions_by_month {
        let n = n.as_f64().unwrap_or(0.0);
        if month.as_str() < &start[..7] || n <= 0.0 {
            continue;
        }
        total += n;
        months += 1;
    }
    let mut out = Object::new();
    out.insert("account_age_days".into(), js::num(age));
    out.insert("contributions".into(), js::num(total));
    out.insert("distinct_months".into(), months.into());
    let meets = meets_entry_bar(ctx, &out);
    out.insert("window_days".into(), js::num(window_days));
    out.insert("entry_bar_met".into(), meets.into());
    out
}

/// Stored entry-bar inputs, checked again against the policy in force (no GitHub call). Used when the tier is
/// recomputed without fresh GitHub data (import, outcome, exception sync), so that a change of `entry_bar` reaches
/// people who are already signed in. The account age moves forward from the stored GitHub creation date; the
/// contribution counts stay as last collected. Rows without stored inputs (never checked against GitHub) are left
/// as they are, and the stored inputs are only rewritten when the result changes.
fn reevaluate_entry(ctx: &Ctx, p: &PersonRow, entry: Object, now: Ms) -> Object {
    let Some(stored) = entry.get("account_age_days").and_then(Value::as_f64) else { return entry };
    let age = js::parse_date(&p.created_at).map_or(stored, |at| stored.max(((now - at) as f64 / DAY as f64).floor()));
    let mut next = entry.clone();
    next.insert("account_age_days".into(), js::num(age));
    let meets = meets_entry_bar(ctx, &next);
    if meets == (entry.get("entry_bar_met") == Some(&Value::Bool(true))) {
        return entry;
    }
    next.insert("entry_bar_met".into(), meets.into());
    next
}

crate::row! {
    struct LedgerInputRow { person: i64, seq: i64, event: String, subject: String, centipoints: f64, at: String, reverses: Option<i64> }
    struct ReviewInputRow { reviewer: i64, author: i64, subject: String, matched: Option<i64>, at: String, violation: i64 }
}

struct SubjectReview {
    matched: Option<i64>,
    at: String,
    violation: bool,
    linked: bool,
}

/// `review_history` holds one row per (reviewer, author, subject), for the pair caps. A review is one review however
/// many authors its subject lists, so the rows are folded to one per subject: otherwise one matched review of a
/// five-author record would count as the five matched reviews T3 asks for. A subject with an author linked to the
/// reviewer (flagged cluster, recorded violation, second account) is a review that does not count toward quorum, so it
/// does not count toward the reviewer's matched reviews either.
fn reviews_by_subject(rows: &[ReviewInputRow], links: Option<&LinkedAccounts>) -> Vec<SubjectReview> {
    let mut at: HashMap<&str, usize> = HashMap::new();
    let mut out: Vec<SubjectReview> = vec![];
    for r in rows {
        let linked = links.is_some_and(|l| l.linked(r.reviewer, r.author));
        let Some(prev) = at.get(r.subject.as_str()).map(|i| &mut out[*i]) else {
            at.insert(&r.subject, out.len());
            out.push(SubjectReview { matched: r.matched, at: r.at.clone(), violation: r.violation == 1, linked });
            continue;
        };
        prev.matched = prev.matched.or(r.matched);
        if r.at < prev.at {
            prev.at = r.at.clone();
        }
        prev.violation |= r.violation == 1;
        prev.linked |= linked;
    }
    out
}

/// The project record behind T2 to T5, stored in `tier_inputs`.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct ProjectInputs {
    pub accepted_outputs: f64,
    pub accepted_distinct_days: f64,
    pub reversal_last_30d: bool,
    pub matched_reviews: f64,
    pub matched_distinct_days: f64,
    pub match_rate: f64,
    pub independence_violations: f64,
    pub centipoints: f64,
    pub findings_refuted: f64,
    pub findings_accepted: f64,
}

impl ProjectInputs {
    pub fn to_object(&self) -> Object {
        let n = js::num;
        match json!({
            "accepted_outputs": n(self.accepted_outputs), "accepted_distinct_days": n(self.accepted_distinct_days), "reversal_last_30d": self.reversal_last_30d,
            "matched_reviews": n(self.matched_reviews), "matched_distinct_days": n(self.matched_distinct_days), "match_rate": n(self.match_rate),
            "independence_violations": n(self.independence_violations), "centipoints": n(self.centipoints), "findings_refuted": n(self.findings_refuted),
            "findings_accepted": n(self.findings_accepted),
        }) { Value::Object(o) => o, _ => unreachable!() }
    }
}

fn compute_project_inputs(entries: &[LedgerInputRow], review_rows: &[ReviewInputRow], since30: &str, links: Option<&LinkedAccounts>) -> ProjectInputs {
    let reviews = reviews_by_subject(review_rows, links);
    let distinct_days = |at: &mut dyn Iterator<Item = &String>| at.map(|a| js::parse_date(a).map(utc_day).unwrap_or_default()).collect::<HashSet<_>>().len() as f64;
    let reversed: HashSet<i64> = entries.iter().filter_map(|e| e.reverses).collect();
    let accepted: Vec<&LedgerInputRow> = entries.iter().filter(|e| ACCEPTED_EVENTS.contains(&e.event.as_str()) && e.centipoints > 0.0 && !reversed.contains(&e.seq)).collect();
    // Only a `reversal` of a positive credit counts: a decided outcome changed and the credit no longer stands. A
    // `reconcile-adjust` (an amount the reconcile changed, including to 0 under a daily cap) never counts, a positive
    // `reversal` refunding an overturned penalty (e.g. reversing `review-mismatched`, issue #37226) never counts, and
    // neither does a `reversal` whose credit was posted again later and was not revoked by a subsequent `reversal` (rows
    // written before `reconcile-adjust` existed or from stale-boot settlements, issue #36323). ADR 4004 amendment of 2026-12-12.
    let by_seq: HashMap<i64, &LedgerInputRow> = entries.iter().map(|e| (e.seq, e)).collect();
    let original = |e: &LedgerInputRow| e.reverses.and_then(|s| by_seq.get(&s).copied());
    fn key(e: &LedgerInputRow) -> (&str, &str) {
        (&e.event, &e.subject)
    }
    let mut latest_credit: HashMap<(&str, &str), i64> = HashMap::new();
    let mut latest_reversal: HashMap<(&str, &str), i64> = HashMap::new();
    for e in entries {
        if e.event == REVERSAL_EVENT {
            if let Some(o) = original(e).filter(|o| o.centipoints > 0.0) {
                let v = latest_reversal.entry(key(o)).or_insert(-1);
                *v = e.seq.max(*v);
            }
        } else if e.centipoints > 0.0 && e.reverses.is_none() {
            let v = latest_credit.entry(key(e)).or_insert(-1);
            *v = e.seq.max(*v);
        }
    }
    let restored = |r: &LedgerInputRow| original(r).is_some_and(|o| {
        let credit = latest_credit.get(&key(o)).copied().unwrap_or(-1);
        credit > r.seq && credit > latest_reversal.get(&key(o)).copied().unwrap_or(-1)
    });
    let is_credit_reversal = |e: &LedgerInputRow| original(e).map_or(e.centipoints < 0.0, |o| o.centipoints > 0.0);
    let decided: Vec<&SubjectReview> = reviews.iter().filter(|r| r.matched.is_some() && !r.linked).collect();
    let matched: Vec<&&SubjectReview> = decided.iter().filter(|r| r.matched == Some(1)).collect();
    ProjectInputs {
        accepted_outputs: accepted.len() as f64,
        accepted_distinct_days: distinct_days(&mut accepted.iter().map(|e| &e.at)),
        reversal_last_30d: entries.iter().any(|e| e.event == REVERSAL_EVENT && e.at.as_str() >= since30 && is_credit_reversal(e) && !restored(e)),
        matched_reviews: matched.len() as f64,
        matched_distinct_days: distinct_days(&mut matched.iter().map(|r| &r.at)),
        match_rate: if decided.is_empty() { 0.0 } else { js::round(matched.len() as f64 / decided.len() as f64 * 1000.0) / 1000.0 },
        independence_violations: reviews.iter().filter(|r| r.violation).count() as f64,
        centipoints: entries.iter().map(|e| e.centipoints).sum(),
        findings_refuted: entries.iter().filter(|e| e.event == "finding-refuted").count() as f64,
        findings_accepted: entries.iter().filter(|e| e.event == "finding-accepted" && !reversed.contains(&e.seq)).count() as f64,
    }
}

const LEDGER_COLUMNS: &str = "SELECT person, seq, event, subject, centipoints, at, reverses FROM ledger";
const REVIEW_COLUMNS: &str = "SELECT reviewer, author, subject, matched, at, violation FROM review_history";

fn project_inputs_with_entries(ctx: &Ctx, id: i64, now: Ms) -> Res<(ProjectInputs, Vec<LedgerInputRow>)> {
    let entries = ctx.db.all::<LedgerInputRow>(&format!("{LEDGER_COLUMNS} WHERE person = ? ORDER BY seq"), [id])?;
    let reviews = ctx.db.all::<ReviewInputRow>(&format!("{REVIEW_COLUMNS} WHERE reviewer = ?"), [id])?;
    let links = if reviews.is_empty() { None } else { Some(linked_accounts(ctx, ctx.repo.as_deref())?) };
    let inputs = compute_project_inputs(&entries, &reviews, &iso(now - 30 * DAY), links.as_ref());
    Ok((inputs, entries))
}

/// Project-record inputs for T2/T3 (01 §2.3).
pub fn project_inputs(ctx: &Ctx, id: i64, now: Ms) -> Res<ProjectInputs> {
    Ok(project_inputs_with_entries(ctx, id, now)?.0)
}

fn qualifies_high_tier(ctx: &Ctx, i: &ProjectInputs, tier: &str) -> bool {
    let path = ["tiers", "promotion", tier];
    if !js::truthy(ctx.policy.at(&path)) || i.independence_violations != 0.0 {
        return false;
    }
    let n = |k: &str| ctx.policy.num(&["tiers", "promotion", tier, k]);
    let primary = n("matched_reviews").is_some_and(|m| i.matched_reviews >= m);
    let alternative = matches!((n("alt_matched_reviews"), n("alt_accepted_outputs")), (Some(m), Some(a)) if i.matched_reviews >= m && i.accepted_outputs >= a);
    if !primary && !alternative {
        return false;
    }
    if i.matched_distinct_days.max(i.accepted_distinct_days) < n("distinct_days").unwrap_or(1.0) || i.match_rate < n("match_rate").unwrap_or(0.85) {
        return false;
    }
    if n("min_centipoints").is_some_and(|m| i.centipoints < m) {
        return false;
    }
    let decided = i.findings_accepted + i.findings_refuted;
    if decided >= n("finding_precision_min_decided").unwrap_or(5.0) {
        // 0 / 0 is NaN, which is not below the bar.
        let precision = i.findings_accepted / decided;
        precision.is_nan() || precision >= n("finding_precision").unwrap_or(0.75)
    } else {
        n("max_refuted_below_min").is_none_or(|m| i.findings_refuted <= m)
    }
}

pub fn compute_tier(ctx: &Ctx, entry_met: bool, i: &ProjectInputs) -> &'static str {
    if !entry_met {
        return "T0";
    }
    if qualifies_high_tier(ctx, i, "T5") {
        return "T5";
    }
    if qualifies_high_tier(ctx, i, "T4") {
        return "T4";
    }
    let n = |tier: &str, k: &str, d: f64| ctx.policy.num(&["tiers", "tiers", tier, k]).unwrap_or(d);
    let t2 = i.accepted_outputs >= n("T2", "accepted_outputs", 10.0) && i.accepted_distinct_days >= n("T2", "distinct_days", 3.0) && !i.reversal_last_30d;
    // Owner decision 2026-12-12 (ADR 0032 amendment): T3 rests on the review record alone. It no longer needs T2,
    // which a person who only reviews can never reach (reviews of objects are not accepted outputs).
    let t3 = i.matched_reviews >= n("T3", "matched_reviews", 30.0) && i.matched_distinct_days >= n("T3", "distinct_days", 7.0)
        && i.match_rate >= n("T3", "match_rate", 0.8) && i.independence_violations == 0.0;
    if t3 { "T3" } else if t2 { "T2" } else { "T1" }
}

/// The eligibility exception in force (governance/exceptions.yaml, ADR 0019). It is the ONE source of a tier granted
/// outside the computed rule: the old governance/tier-overrides.yaml and the admin `tier-override` control are gone.
pub fn tier_exception(ctx: &Ctx, id: i64) -> Option<&TierException> {
    active_exception(&ctx.governance, id, ctx.now())
}

/// Entry-bar keys stored in tier_inputs by entry_bar(), as written there.
const ENTRY_KEYS: [&str; 5] = ["account_age_days", "contributions", "distinct_months", "window_days", "entry_bar_met"];

pub struct TierRefresh {
    pub prior: String,
    pub tier: String,
    pub inputs: Value,
    next_inputs: String,
    needs_write: bool,
    exception_audit: Option<AuditInput<'static>>,
}

/// `<tier>|<issue>|<expires>` of a stored `exception` object; "" without one.
fn exception_key(v: Option<&Value>) -> String {
    let text = |v: &Value, k: &str| v.get(k).map_or("undefined".into(), |x| x.as_str().map_or_else(|| js::stringify(x), str::to_owned));
    v.filter(|v| v.is_object() || v.is_array()).map_or(String::new(), |v| format!("{}|{}|{}", text(v, "tier"), text(v, "issue"), text(v, "expires")))
}

fn compute_tier_refresh(ctx: &Ctx, p: &PersonRow, now: Ms, project: &ProjectInputs, entry: Option<Object>, request_id: &str, skip_unchanged: bool) -> TierRefresh {
    let stored = parse_object(&p.tier_inputs);
    let entry = entry.unwrap_or_else(|| {
        reevaluate_entry(ctx, p, stored.iter().filter(|(k, _)| ENTRY_KEYS.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect(), now)
    });
    let computed = compute_tier(ctx, entry.get("entry_bar_met") == Some(&Value::Bool(true)), project);
    let ex = tier_exception(ctx, p.id);
    // An eligibility exception (T1+) acts as a floor so contributors who earn T2-T5 are never capped at their initial
    // exception tier; T0 still explicitly demotes.
    let tier = match ex {
        Some(ex) if ex.tier == "T0" || tier_rank(computed) <= tier_rank(&ex.tier) => ex.tier.clone(),
        _ => computed.to_owned(),
    };
    let exception = ex.map(|ex| json!({ "tier": ex.tier, "issue": ex.issue, "expires": ex.expires, "granted_by": ex.granted_by }));
    let mut inputs = entry;
    inputs.extend(project.to_object());
    inputs.insert("computed_tier".into(), computed.into());
    inputs.insert("exception".into(), exception.clone().unwrap_or(Value::Bool(false)));
    let inputs = Value::Object(inputs);
    let next_inputs = js::stringify(&inputs);
    let needs_write = !skip_unchanged || p.tier != tier || p.tier_inputs != next_inputs || p.tier_checked_at.is_none();
    let before = stored.get("exception").filter(|v| v.is_object());
    let exception_audit = (exception_key(before) != exception_key(exception.as_ref())).then(|| {
        let text = |k: &str| before.and_then(|b| b.get(k)).map_or("undefined".into(), |x| x.as_str().map_or_else(|| js::stringify(x), str::to_owned));
        AuditInput {
            at: iso(now), actor: "system:tiers".into(),
            op: if before.is_none() { "person.tier-exception.applied" } else if ex.is_none() { "person.tier-exception.expired" } else { "person.tier-exception.changed" },
            object: format!("u{}", p.id), prior_state: before.map(|_| text("tier")), new_state: Some(ex.map_or(computed.to_owned(), |e| e.tier.clone())),
            reason: Some(match ex {
                Some(e) => format!("exception issue #{}, expires {}", e.issue, e.expires),
                None => format!("exception issue #{} expired {}; computed tier applies", text("issue"), text("expires")),
            }),
            request_id: request_id.to_owned(), data: json!({ "exception": ex, "prior_exception": before, "computed_tier": computed }),
        }
    });
    TierRefresh { prior: p.tier.clone(), tier, inputs, next_inputs, needs_write, exception_audit }
}

fn store_tier(ctx: &Ctx, id: i64, t: &TierRefresh, now: Ms) -> Res {
    let at = iso(now);
    ctx.db.run("UPDATE people SET tier = ?, tier_inputs = ?, tier_checked_at = ?, updated_at = ? WHERE id = ?", params![t.tier, t.next_inputs, at, at, id]).map(drop)
}

/// Recompute and store the tier. The caller writes the person.tier audit entry; this function
/// writes the person.tier-exception entries (applied / expired / changed) itself, inside the caller's transaction.
pub fn refresh_tier(ctx: &Ctx, id: i64, entry: Option<Object>, request_id: &str) -> Res<TierRefresh> {
    let p = require_person(ctx, id)?;
    let now = ctx.now();
    let mut t = compute_tier_refresh(ctx, &p, now, &project_inputs(ctx, id, now)?, entry, request_id, false);
    store_tier(ctx, id, &t, now)?;
    if let Some(a) = t.exception_audit.take() {
        append_audit(ctx, a)?;
    }
    Ok(t)
}

/// Re-check every person's tier after an import or designation change (ADR 0032), preloading people, ledger rows, and
/// review history in 3 bulk queries and skipping redundant row rewrites when neither `tier` nor `tier_inputs` changed.
/// Returns how many tiers changed.
pub fn refresh_all_tiers(ctx: &Ctx, request_id: &str) -> Res<usize> {
    let people = ctx.db.all::<PersonRow>("SELECT * FROM people ORDER BY id", [])?;
    if people.is_empty() {
        return Ok(0);
    }
    let mut ledger: HashMap<i64, Vec<LedgerInputRow>> = HashMap::new();
    for e in ctx.db.all::<LedgerInputRow>(&format!("{LEDGER_COLUMNS} ORDER BY person, seq"), [])? {
        ledger.entry(e.person).or_default().push(e);
    }
    let mut reviews: HashMap<i64, Vec<ReviewInputRow>> = HashMap::new();
    for r in ctx.db.all::<ReviewInputRow>(REVIEW_COLUMNS, [])? {
        reviews.entry(r.reviewer).or_default().push(r);
    }
    let now = ctx.now();
    let links = if reviews.is_empty() { None } else { Some(linked_accounts(ctx, ctx.repo.as_deref())?) };
    let (mut updates, mut audits, mut changed) = (vec![], vec![], 0);
    for p in &people {
        let rows = (ledger.get(&p.id).map_or(&[][..], Vec::as_slice), reviews.get(&p.id).map_or(&[][..], Vec::as_slice));
        let mut t = compute_tier_refresh(ctx, p, now, &compute_project_inputs(rows.0, rows.1, &iso(now - 30 * DAY), links.as_ref()), None, request_id, true);
        audits.extend(t.exception_audit.take());
        if t.prior != t.tier {
            changed += 1;
            audits.push(AuditInput {
                at: iso(now), actor: "system:tier".into(), op: "person.tier", object: format!("u{}", p.id), prior_state: Some(t.prior.clone()), new_state: Some(t.tier.clone()),
                reason: Some("import".into()), request_id: request_id.into(), data: json!({ "inputs": t.inputs }),
            });
        }
        if t.needs_write {
            updates.push((p.id, t));
        }
    }
    if !updates.is_empty() || !audits.is_empty() {
        ctx.db.tx(|| {
            updates.iter().try_for_each(|(id, t)| store_tier(ctx, *id, t, now))?;
            audits.into_iter().try_for_each(|a| append_audit(ctx, a).map(drop))
        })?;
    }
    Ok(changed)
}

/// Apply or expire an exception without waiting for the next sign-in, when the stored state disagrees with
/// governance/exceptions.yaml today. Cheap when nothing changed (one JSON parse). Returns the fresh row.
pub fn sync_exception(ctx: &Ctx, p: PersonRow, request_id: &str) -> Res<PersonRow> {
    let stored = parse_object(&p.tier_inputs);
    let ex = tier_exception(ctx, p.id).map(|e| format!("{}|{}|{}", e.tier, e.issue, e.expires)).unwrap_or_default();
    if exception_key(stored.get("exception").filter(|v| v.is_object())) == ex {
        return Ok(p);
    }
    ctx.db.tx(|| {
        let t = refresh_tier(ctx, p.id, None, request_id)?;
        if t.prior != t.tier {
            append_audit(ctx, AuditInput {
                at: ctx.now_iso(), actor: "system:tiers".into(), op: "person.tier", object: format!("u{}", p.id), prior_state: Some(t.prior), new_state: Some(t.tier),
                reason: Some("exception-sync".into()), request_id: request_id.into(), data: json!({ "inputs": t.inputs }),
            })?;
        }
        require_person(ctx, p.id)
    })
}

/// Where the effective tier comes from (ADR 0019): "computed" | "exception" | "maintainer".
pub fn tier_source(ctx: &Ctx, p: &PersonRow) -> &'static str {
    if is_maintainer(ctx, p.id) || (is_badge(ctx, p.id) && effective_tier(ctx, p) != p.tier) {
        return "maintainer";
    }
    if tier_exception(ctx, p.id).is_some_and(|e| e.tier == p.tier) { "exception" } else { "computed" }
}

/// Entry-bar requirements in force and not met, from the stored tier inputs (empty when eligible).
pub fn missing_requirements(ctx: &Ctx, p: &PersonRow) -> Vec<Value> {
    if tier_rank(effective_tier(ctx, p)) >= 1 {
        return vec![];
    }
    let inputs = parse_object(&p.tier_inputs);
    entry_requirements(ctx).into_iter().map(|(requirement, i, required)| (requirement, input(&inputs, i), required)).filter(|r| r.1 < r.2)
        .map(|(requirement, current, required)| json!({ "requirement": requirement, "current": js::num(current), "required": js::num(required) })).collect()
}

/// Tier used for eligibility: badge holders and maintainers rank as T3 (01 §2.3).
pub fn effective_tier<'a>(ctx: &Ctx, p: &'a PersonRow) -> &'a str {
    if (is_badge(ctx, p.id) || is_maintainer(ctx, p.id)) && tier_rank(&p.tier) < 3 { "T3" } else { &p.tier }
}

pub fn limits_key(ctx: &Ctx, p: &PersonRow) -> String {
    if is_maintainer(ctx, p.id) {
        return "M".into();
    }
    let tier = effective_tier(ctx, p);
    if is_badge(ctx, p.id) && tier_rank(tier) <= 3 { "E".into() } else { tier.to_owned() }
}

/// `policy.tiers.probation`.
struct ProbationPolicy {
    points_below: f64,
    refuted_findings_min: f64,
    acceptance_rate_below: f64,
    pause_days: f64,
    or_matched_reviews: f64,
}

impl ProbationPolicy {
    fn of(ctx: &Ctx) -> ProbationPolicy {
        let n = |k: &str| js::number_of(ctx.policy.at(&["tiers", "probation", k]));
        ProbationPolicy {
            points_below: n("points_below"), refuted_findings_min: n("refuted_findings_min"), acceptance_rate_below: n("acceptance_rate_below"), pause_days: n("pause_days"),
            or_matched_reviews: n("or_matched_reviews"),
        }
    }

    /// Whether projected inputs meet the probation trigger, given the policy thresholds.
    fn triggered(&self, centipoints: f64, refuted: f64, accepted: f64) -> bool {
        let rate = if refuted + accepted > 0.0 { accepted / (refuted + accepted) } else { 1.0 };
        centipoints < self.points_below || (refuted >= self.refuted_findings_min && rate < self.acceptance_rate_below)
    }
}

/// A matched-review timestamp for the early-completion boundary. Repo review records carry a date-only `created`
/// (`YYYY-MM-DD`), which cannot prove a same-day review happened after a pause start; only a valid date-only UTC day
/// strictly after the start day counts, placed at that day's start. Exact ISO timestamps compare directly.
fn matched_review_at(at: &str, start: Ms) -> Option<Ms> {
    let date_only = at.len() == 10 && at.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    if date_only {
        let day = js::parse_date(&format!("{at}T00:00:00.000Z")).filter(|d| js::utc_day(*d) == at)?;
        return Some(day).filter(|d| *d > start.div_euclid(DAY) * DAY);
    }
    js::parse_date(at).filter(|t| *t >= start)
}

/// Fourth distinct matched review after a pause start (the early-completion boundary), or None if there are fewer.
/// Counts only timestamps recorded on the match evidence itself: `review_history` matched rows and non-reversed
/// `object-review-matched` ledger events (settlement can record an object review's match after a lease row), taking
/// the earliest qualifying timestamp per subject. Date-only rows count only on a strictly later UTC day; lease or
/// submission times are never borrowed for a different matched review.
fn fourth_matched_review_at(ctx: &Ctx, reviewer: i64, start: Ms, needed: f64) -> Res<Option<Ms>> {
    let mut rows = ctx.db.all::<(String, String)>("SELECT subject, at FROM review_history WHERE reviewer = ? AND matched = 1", [reviewer])?;
    rows.extend(ctx.db.all::<(String, String)>(
        "SELECT subject, at FROM ledger
        WHERE person = ? AND event = 'object-review-matched' AND reverses IS NULL
          AND seq NOT IN (SELECT reverses FROM ledger WHERE reverses IS NOT NULL)", [reviewer],
    )?);
    let mut by_subject: HashMap<String, Ms> = HashMap::new();
    for (subject, at) in rows {
        if let Some(at) = matched_review_at(&at, start) {
            by_subject.entry(subject).and_modify(|prev| *prev = at.min(*prev)).or_insert(at);
        }
    }
    let mut times: Vec<Ms> = by_subject.into_values().collect();
    times.sort_unstable();
    if times.len() as f64 >= needed {
        // `times[needed - 1]`, which for no whole number from 1 up is undefined, and no date.
        let at = Some(needed).filter(|n| *n >= 1.0 && n.fract() == 0.0).map(|n| times[n as usize - 1]);
        return at.map(Some).ok_or_else(|| Error::Internal("Invalid Date".into()));
    }
    Ok(None)
}

/// Earliest ledger event at which the current adverse condition first became true (stable when no marker was stored).
fn first_probation_trigger_at<'a>(entries: &'a [LedgerInputRow], pol: &ProbationPolicy) -> Option<&'a str> {
    let (mut centipoints, mut refuted) = (0.0, 0);
    let mut accepted: HashSet<i64> = HashSet::new();
    for e in entries {
        centipoints += e.centipoints;
        if e.event == "finding-refuted" {
            refuted += 1;
        }
        if let Some(seq) = e.reverses {
            accepted.remove(&seq);
        }
        if e.event == "finding-accepted" {
            accepted.insert(e.seq);
        }
        if pol.triggered(centipoints, f64::from(refuted), accepted.len() as f64) {
            return Some(&e.at);
        }
    }
    entries.last().map(|e| e.at.as_str())
}

/// Probation guard (01 §2.3): finding-producing leases pause for 7 days or until 4 matched reviews. Returns when it ends, or
/// None when it is not on.
///
/// A pure read, also where a mutation fails. The stored probation_started is preserved as history;
/// a served pause ends at pause_days or the fourth matched review after its start, and can only be followed by a new
/// pause when a finding-refuted ledger event lands after that durable boundary. With no stored start, the first
/// trigger is derived from ledger event history so repeated reads and failed claims cannot restart the pause.
pub fn probation(ctx: &Ctx, p: &PersonRow) -> Res<Option<String>> {
    if p.tier != "T1" {
        return Ok(None);
    }
    let pol = ProbationPolicy::of(ctx);
    let now = ctx.now();
    let (i, entries) = project_inputs_with_entries(ctx, p.id, now)?;
    let condition = pol.triggered(i.centipoints, i.findings_refuted, i.findings_accepted);
    let start = match p.probation_started.as_deref() {
        None if !condition => return Ok(None),
        None => first_probation_trigger_at(&entries, &pol).and_then(js::parse_date),
        Some(at) => js::parse_date(at),
    };
    let Some(mut start) = start else { return Ok(None) };
    for _ in 0..1000 {
        let natural_end = start + (pol.pause_days * DAY as f64) as i64;
        let end = fourth_matched_review_at(ctx, p.id, start, pol.or_matched_reviews)?.map_or(natural_end, |early| early.min(natural_end));
        if now < end {
            return Ok(Some(iso(end)));
        }
        if !condition {
            return Ok(None);
        }
        // Earliest refutation strictly after a served pause boundary that can start a genuinely new pause.
        let next = ctx.db.get::<String>(
            "SELECT at FROM ledger WHERE person = ? AND event = 'finding-refuted' AND at > ? ORDER BY at ASC, seq ASC LIMIT 1", params![p.id, iso(end)],
        )?;
        match next.and_then(|at| js::parse_date(&at)).filter(|at| *at > start) { Some(at) => start = at, None => return Ok(None) }
    }
    Ok(None)
}

/// True while a person is serving a probation pause.
pub fn on_probation(ctx: &Ctx, p: &PersonRow) -> Res<bool> {
    Ok(probation(ctx, p)?.is_some())
}

pub struct Limits {
    pub leases: f64,
    pub max_picked_leases: f64,
    pub open_prs: f64,
    pub submissions_per_day: Option<f64>,
    pub lease_penalty: bool,
    /// Throughput profile in force and the resolved per-person limits (ADR 0020).
    pub throughput: PersonThroughput,
}

impl Limits {
    pub fn to_json(&self) -> Value {
        json!({
            "leases": js::num(self.leases), "max_picked_leases": js::num(self.max_picked_leases), "open_prs": js::num(self.open_prs),
            "submissions_per_day": self.submissions_per_day.map(js::num), "lease_penalty": self.lease_penalty, "throughput": self.throughput.to_json(),
        })
    }
}

/// Write the one-time throughput audit entries a read worker found missing for these people.
pub fn record_throughput_changes(ctx: &Ctx, people: &[i64]) -> Res {
    for id in people {
        if let Some(p) = person_row(ctx, *id)? {
            throughput(ctx, &p, false, None)?;
        }
    }
    Ok(())
}

/// Per-tier limits, admin caps, self-pick 50% ceiling, and REQ-216 hoarding penalty. `on_probation`: None reads it.
pub fn limits(ctx: &Ctx, p: &PersonRow, on_probation: Option<bool>) -> Res<Limits> {
    let key = limits_key(ctx, p);
    let base = |k: &str| ctx.policy.num(&["tiers", "tiers", &key, k]).unwrap_or(0.0);
    let hoarding = |k: &str| js::number_of(ctx.policy.at(&["leases", "hoarding", k]));
    let window_since = iso(ctx.now() - (hoarding("slot_penalty_days") * DAY as f64) as i64);
    // Operator control `clear-lease-penalty` (issue #38501) records a reset cutoff so earlier misconfiguration releases
    // or expiries stop counting toward `lease_penalty` without mutating historical leases or exempting future hoarding.
    let reset = get_control(ctx, &format!("penalty-reset:{}", p.id))?.and_then(|c| c.value.get("since")?.as_str().map(str::to_owned)).filter(|s| *s > window_since);
    // Releases the sweep made (`system_release_reasons`: no-progress) are not the holder's choice and do not count (issue 356).
    // Nor do guardrail releases (ADR 0043) or `already-reported` releases (Protocol §5.7).
    let excluded = ["submitted", "already-reported", GUARDRAIL_REASON].map(str::to_owned).into_iter().chain(strings(ctx.policy.at(&["leases", "system_release_reasons"])));
    let (op, since) = match &reset { Some(s) => (">", s), None => (">=", &window_since) };
    let expiries = ctx.db.count(&format!("SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND state = 'expired' AND ended_at {op} ?"), params![p.id, since])?;
    let mut a = Args::default();
    let sql = format!(
        "SELECT COUNT(*) AS n FROM leases WHERE holder = {} AND state = 'released' AND release_reason NOT IN {} AND ended_at {op} {}",
        a.put(p.id), a.list(excluded), a.put(since.clone()),
    );
    let releases = ctx.db.count(&sql, a.params())?;
    let schnitzel = is_schnitzel(ctx, p.id)?;
    let penalty = !schnitzel && (expiries as f64 > hoarding("expiries_per_7d") || releases as f64 > hoarding("non_submitted_releases_per_7d"));
    let th = throughput(ctx, p, penalty, on_probation)?;
    // A throughput profile may raise the lease count (ADR 0020). The admin caps and the hoarding penalty below still apply.
    let mut leases = base("leases").max(th.limits.get("leases").unwrap_or(0.0));
    let cap = |scope: String| -> Res<Option<f64>> { Ok(get_control(ctx, &scope)?.and_then(|c| c.value.get("leases").map(|v| js::number_of(Some(v))))) };
    if let Some(n) = cap(format!("cap:tier:{key}"))? {
        leases = leases.min(n);
    }
    if let Some(n) = cap(format!("cap:person:{}", p.id))? {
        leases = n;
    }
    if penalty && leases > 0.0 {
        leases = hoarding("min_slots").max(leases - 1.0);
    }
    let fraction = Some(ctx.policy.number(&["leases", "pick_lease_fraction"], 0.5)).filter(|f| *f > 0.0 && *f <= 1.0).unwrap_or(0.5);
    let max_picked_leases = if leases <= 0.0 {
        0.0
    } else if is_maintainer(ctx, p.id) || schnitzel {
        leases
    } else {
        leases.min((leases * fraction).floor().max(if penalty { 0.0 } else { 2.0 }))
    };
    Ok(Limits {
        leases, max_picked_leases, open_prs: th.limits.get("open_prs").unwrap_or_else(|| base("open_prs")), submissions_per_day: th.limits.get("submissions_per_day"),
        lease_penalty: penalty, throughput: th,
    })
}

pub struct NewAccountAllowance {
    pub total: f64,
    /// Every lease the person has ever held.
    pub used: f64,
    pub under_days: f64,
}

/// New-account lease allowance (policy/tiers.yaml `new_account`, owner decision 2026-12-14). Applies to a T1 person
/// whose GitHub account is younger than `under_days` and who has no eligibility exception and no throughput profile.
/// None when the rule does not apply. `on_probation`: None reads it.
pub fn new_account_allowance(ctx: &Ctx, p: &PersonRow, on_probation: Option<bool>) -> Res<Option<NewAccountAllowance>> {
    let under = ctx.policy.number(&["tiers", "new_account", "under_days"], 0.0);
    let total = ctx.policy.number(&["tiers", "new_account", "lease_total"], 0.0);
    let young = js::parse_date(&p.created_at).is_some_and(|at| ((ctx.now() - at) as f64) < under * DAY as f64);
    if under.is_nan() || under <= 0.0 || total.is_nan() || total <= 0.0 || effective_tier(ctx, p) != "T1" || is_maintainer(ctx, p.id) || !young {
        return Ok(None);
    }
    let th = throughput(ctx, p, false, on_probation)?;
    if tier_exception(ctx, p.id).is_some() || th.profile.is_some_and(|f| f.source != "earned") {
        return Ok(None);
    }
    let used = ctx.db.count("SELECT COUNT(*) AS n FROM leases WHERE holder = ?", [p.id])? as f64;
    Ok(Some(NewAccountAllowance { total, used, under_days: under }))
}

/// Returns whether the person is new.
pub fn upsert_from_viewer(ctx: &Ctx, v: &Viewer) -> Res<bool> {
    let now = ctx.now_iso();
    let created = person_row(ctx, v.database_id)?.is_none();
    let sql = if created {
        "INSERT INTO people (login, created_at, updated_at, id) VALUES (?, ?, ?, ?)"
    } else {
        "UPDATE people SET login = ?, created_at = ?, updated_at = ? WHERE id = ?"
    };
    ctx.db.run(sql, params![v.login, v.created_at, now, v.database_id])?;
    Ok(created)
}

/// `{ tier, issue, expires }` of the exception in force, or null.
pub fn public_exception(ctx: &Ctx, id: i64) -> Value {
    tier_exception(ctx, id).map_or(Value::Null, |e| json!({ "tier": e.tier, "issue": e.issue, "expires": e.expires }))
}

pub fn public_person(ctx: &Ctx, p: &PersonRow) -> Res<Value> {
    let on_probation = on_probation(ctx, p)?;
    Ok(json!({
        "id": p.id, "login": p.login, "tier": p.tier, "tier_inputs": Value::Object(parse_object(&p.tier_inputs)), "badge": is_badge(ctx, p.id), "maintainer": is_maintainer(ctx, p.id),
        "probation": on_probation, "throughput": public_throughput(ctx, p, Some(on_probation))?, "tier_source": tier_source(ctx, p),
        "exception": public_exception(ctx, p.id), "implementer": public_implementer(ctx, p.id)?,
    }))
}

/// The public Implementer role on a person's page (ADR 0025). Never anything about a reservation.
pub fn public_implementer(ctx: &Ctx, id: i64) -> Res<Value> {
    if let Some(r) = active_implementers(&ctx.governance, ctx.now()).find(|e| e.id == id) {
        return Ok(json!({ "scope": r.scope, "source": "roster", "since": r.granted_at, "expires": r.expires, "affiliation": r.affiliation }));
    }
    let a = ctx.db.get::<(String, String)>("SELECT scope, at FROM implementer_accepted WHERE person = ?", [id])?;
    Ok(a.map_or(Value::Null, |(scope, at)| {
        json!({ "scope": parse_json_or(&scope, json!([])), "source": "accepted", "since": at, "expires": null, "affiliation": null })
    }))
}
