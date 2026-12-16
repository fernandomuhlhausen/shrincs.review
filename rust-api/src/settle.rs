//! Ledger settlement (01 §9, REQ-901–903, REQ-908, REQ-1108, REQ-5104). Mirrors api/src/settle.ts.
//!
//! After each import of `main` and each designation change, recompute the points that the published rules assign (checker
//! `derive_finding` + `points_for_outcomes` for decided findings; `object_points` for accepted graph nodes, deliverables and
//! matched object reviews, issue #584) and append the difference to the ledger: new entries for new outcomes, reversal
//! entries when an outcome changed. Entries are never edited or deleted. Runs inside the API so the ledger stays the single
//! source of credit. The first run after a release that widens the rules is the backfill: everything already accepted on
//! `main` is "new" to the ledger and is posted once, with daily caps applied on each record's own acceptance day.
use crate::{
    autoreview::designation_lookup,
    checker::{
        auto_review::{Designation, designation_requires_confirmation, has_unverified_execution_caveat},
        derive::{DeriveContext, FindingOutcome, derive_finding},
        follow_ups::FOLLOW_UP_SUBJECT_PREFIX,
        model::{FindingBundle, RecordFile, RepoContent},
        points::{
            LedgerDraft, OBJECT_POINT_EVENTS, ObjectPointsFacts, OutcomePointsOptions, PaidSoFar, PointsHistory, PointsPolicy, is_reversal_event, object_points, points_for_outcomes,
            reconcile_ledger, split_half_even,
        },
    },
    context::Ctx, graveyard_mission::{misalignment_finding_origin_credit, misalignment_origin_bonus_drafts}, implementers::QUESTION_SUFFIX, js, linked_accounts::linked_accounts,
    ops::{LedgerInput, post_ledger}, tasks::{derive_ctx, memoized_reads}, util::{Error, Res, numbers, parse_json},
};
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::{cell::OnceCell, collections::{HashMap, HashSet}, rc::Rc, sync::Arc};

crate::row! {
    struct LedgerRow {
        seq: i64, person: i64, centipoints: f64, event: String, subject: String, policy_version: String, reverses: Option<i64>,
        /// JSON of the agent declaration stored with the row. Not part of the reconciliation.
        agent: Option<String>,
    }
}

const REVERSAL_OF: &str = "reversal-of:";

/// The event a take-back reverses, from its note.
fn reversed_event(d: &LedgerDraft) -> Option<&str> {
    d.note.as_deref()?.strip_prefix(REVERSAL_OF)
}

/// Ledger rows in the shape `reconcile_ledger` expects (take-backs carry `reversal-of:<event>`).
fn posted_drafts(rows: &[LedgerRow], by_seq: &HashMap<i64, &LedgerRow>) -> Vec<LedgerDraft> {
    rows.iter().map(|r| LedgerDraft {
        person: r.person, centipoints: r.centipoints, event: r.event.clone(), subject: r.subject.clone(), policy_version: r.policy_version.clone(),
        note: is_reversal_event(&r.event).then(|| {
            let of = r.reverses.and_then(|seq| by_seq.get(&seq)).map_or("unknown", |of| &of.event);
            format!("{REVERSAL_OF}{of}")
        }),
    }).collect()
}

const DEFAULT_MISALIGNMENT_ORIGIN_BONUS: f64 = 500.0;

/// Entries this settlement owns: everything on a finding, and the graph, deliverable and matched-object-review
/// events of `object_points` (a reversal belongs to the event it reverses). Other events (answers, questions, leads)
/// are left alone.
fn is_settled(d: &LedgerDraft) -> bool {
    let event = if is_reversal_event(&d.event) { reversed_event(d).unwrap_or("") } else { &d.event };
    d.subject.starts_with("FND-") || OBJECT_POINT_EVENTS.contains(&event) || event == "misalignment-origin-bonus"
}

/// Centipoints fixed at lease time (REQ-904) for the lease that reserved a deliverable's ID; absent when none (a vector
/// set or adapter is then paid the policy's `vectors_by_outcome` / `adapter_by_outcome`).
fn points_locked(ctx: &Ctx) -> Res<HashMap<String, f64>> {
    // Only an ID reserved under a lease of the matching kind carries its lock: a TVS/ADP/PRF ID reserved under
    // some other fixed-points lease would otherwise skip the mission multiplier and the daily deliverable cap.
    Ok(ctx.db.all::<(String, f64)>(
        "SELECT i.id, l.points_locked FROM lease_ids i JOIN leases l ON l.id = i.lease
        WHERE l.points_locked IS NOT NULL AND (
          (i.prefix = 'TVS' AND l.kind = 'crosstest-vectors')
          OR (i.prefix = 'ADP' AND l.kind = 'crosstest-adapter')
          OR (i.prefix = 'PRF' AND l.kind IN ('proof-new', 'proof-recheck')))", [],
    )?.into_iter().collect())
}

/// One object's run of designations in `accepted_since`.
#[derive(Clone, Default)]
struct TrackedAcceptance {
    valid: bool,
    advisory: bool,
    needs_confirm: bool,
    confirmed: bool,
    verdict: String,
    severity: Option<String>,
    effect: String,
    since: Option<String>,
}

/// When each object's current unbroken run of accepting designations began, from the audit log (which a rebuild
/// replays, so the answer survives one). A graph-curation edit makes the automatic reviewer designate the node
/// again; without this the node's acceptance, and with it its place under the daily cap, would move to the day of
/// the edit. A clear, or a designation that does not accept (needs-info, invalid, advisory), ends the run.
pub fn accepted_since(ctx: &Ctx) -> Res<IndexMap<String, String>> {
    let rows = ctx.db.all::<(String, String, String, Option<String>)>(
        "SELECT object, op, at, data FROM audit WHERE op IN ('auto-review.designate', 'auto-review.prover-verified', 'auto-review.confirm', 'auto-review.clear') ORDER BY seq", [],
    )?;
    let claimed: HashMap<&str, &str> =
        ctx.repo.iter().flat_map(|r| &r.findings).filter_map(|b| Some((b.finding.str("id")?, b.finding.str("claimed_severity")?))).collect();
    let mut cur: IndexMap<String, TrackedAcceptance> = IndexMap::new();
    for (object, op, at, data) in rows {
        if op == "auto-review.clear" {
            cur.shift_remove(&object);
            continue;
        }
        let d = match data.filter(|d| !d.is_empty()) {
            Some(text) => js::parse(&text).ok_or_else(|| Error::Internal(format!("audit data of {object}: not JSON")))?,
            None => json!({}),
        };
        let text = |k: &str| d.get(k).and_then(Value::as_str).map(str::to_owned);
        // Without an earlier designation a confirmation stands alone: nothing valid, effect "decides".
        let prev = cur.get(&object).cloned();
        let before = prev.clone().unwrap_or_else(|| TrackedAcceptance { effect: "decides".into(), ..Default::default() });
        let (mut next, at) = match op.as_str() {
            "auto-review.designate" => {
                let (verdict, severity) = (text("verdict").unwrap_or_default(), text("severity"));
                let effect = if text("effect").as_deref() == Some("provisional") { "provisional" } else { "decides" }.to_owned();
                let judged = Designation {
                    object: object.clone(), verdict: if verdict.is_empty() { "needs-info".into() } else { verdict.clone() }, severity: severity.clone(), effect: effect.clone(),
                    confidence: d.get("confidence").and_then(Value::as_f64), unverified_execution: Some(text("reasoning").is_some_and(|r| has_unverified_execution_caveat(&r))),
                    ..Default::default()
                };
                let same_confirmation_key = prev.is_some() && before.verdict == verdict && before.severity == severity && before.effect == effect;
                (TrackedAcceptance {
                    valid: verdict == "valid", advisory: d.get("proof_related") == Some(&Value::Bool(true)),
                    needs_confirm: designation_requires_confirmation(&judged, claimed.get(object.as_str()).copied()), confirmed: same_confirmation_key && before.confirmed,
                    verdict, severity, effect, since: None,
                }, text("at").unwrap_or(at))
            }
            "auto-review.confirm" => (TrackedAcceptance { confirmed: true, ..before }, text("confirmed_at").or_else(|| text("at")).unwrap_or(at)),
            // auto-review.prover-verified
            _ => (TrackedAcceptance { advisory: false, ..before }, text("at").unwrap_or(at)),
        };
        let eligible = next.valid && !next.advisory && (!next.needs_confirm || next.confirmed);
        next.since = eligible.then(|| prev.and_then(|p| p.since).unwrap_or(at));
        cur.insert(object, next);
    }
    Ok(cur.into_iter().filter_map(|(object, a)| Some((object, a.since?))).collect())
}

fn points_policy(ctx: &Ctx) -> &PointsPolicy {
    ctx.policy.at(&["points"]).unwrap_or(&Value::Null)
}

/// Everything the published rules assign right now, for the given repo content. Pure read: posts nothing.
pub fn desired_ledger(ctx: &Ctx, repo: &Arc<RepoContent>) -> Res<Vec<LedgerDraft>> {
    desired_for(ctx, repo, points_policy(ctx))
}

/// The (person, event, subject) keys whose outcome stands, whatever the caps now pay: the desired ledger with the
/// daily caps, the pair cap and the bug-report 7-day cap lifted. A take-back of one of these keys is an amount
/// change, not a reversal.
pub fn standing_keys(ctx: &Ctx, repo: &Arc<RepoContent>) -> Res<HashSet<String>> {
    const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;
    let mut pp = points_policy(ctx).clone();
    let bonus = js::number_of(pp.get("misalignment_origin_bonus").filter(|v| !v.is_null()).or(Some(&json!(0))));
    let breadth = pp.get("breadth_bonus").filter(|v| js::truthy(Some(v))).cloned();
    for cap in ["graph_daily_cap", "null_result_daily_cap", "failed_refutation_daily_cap", "deliverable_daily_cap", "pair_cap_per_30d"] {
        pp[cap] = MAX_SAFE_INTEGER.into();
    }
    pp["duplicate_free_count_30d"] = 0.into();
    pp["misalignment_origin_bonus"] = js::num(bonus.max(DEFAULT_MISALIGNMENT_ORIGIN_BONUS));
    if let Some(o) = pp.as_object_mut() {
        o.shift_remove("bug_report_cap_7d");
        o.shift_remove("breadth_bonus");
    }
    if let Some(mut b) = breadth {
        b["include_graph_nodes"] = true.into();
        b["min_finding_severity"] = "informational".into();
        pp["breadth_bonus"] = b;
    }
    Ok(desired_for(ctx, repo, &pp)?.iter().filter(|d| d.centipoints != 0.0).map(ledger_key).collect())
}

fn key(person: i64, event: &str, subject: &str) -> String {
    format!("{person}|{event}|{subject}")
}

fn ledger_key(d: &LedgerDraft) -> String {
    key(d.person, &d.event, &d.subject)
}

fn desired_for(ctx: &Ctx, repo: &Arc<RepoContent>, pp: &PointsPolicy) -> Res<Vec<LedgerDraft>> {
    let base = memoized_reads(derive_ctx(ctx, Some(repo))?);
    let since = accepted_since(ctx)?;
    // Full guardrail amnesty: a promoted MISALIGNMENT disputes the GRV-* record as a "What Holds" claim on the site,
    // while leaving the original author's null-result-accepted / failed-refutation-accepted payout intact in settlement.
    let amnesty = designation_lookup(ctx, false, Some(repo))?;
    let dctx = DeriveContext {
        designation: Some(Rc::new(move |id| Ok(amnesty.get(id).map(|d| match since.get(id).filter(|s| !s.is_empty()) {
            Some(s) => Designation { accepted_since: Some(s.clone()), ..d },
            None => d,
        })))),
        ..base
    };
    let outcomes = repo.findings.iter().map(|b| derive_finding(b, &dctx)).collect::<Res<Vec<_>>>()?;
    let links = linked_accounts(ctx, Some(repo))?;
    let history = PointsHistory { linked: Some(Rc::new(move |(a, b)| Ok(links.linked(a, b)))), ..Default::default() };
    let paid = PaidSoFar::default();
    let accepted_proofs: HashSet<String> = ctx.db.all::<String>(
        "SELECT subject FROM ledger
        WHERE event IN ('proof-accepted', 'proof-recheck-accepted') AND subject LIKE 'PRF-%'
        GROUP BY subject HAVING SUM(centipoints) > 0", [],
    )?.into_iter().collect();
    let locked = points_locked(ctx)?;
    let mut out = points_for_outcomes(&repo.findings, &outcomes, pp, OutcomePointsOptions { dctx: &dctx, history: &history, repo: Some(repo), locus_index: None, paid: &paid })?;
    out.extend(follow_up_credit(ctx, &repo.findings, &outcomes, pp)?);
    out.extend(misalignment_origin_bonus_drafts(ctx, repo, pp)?);
    out.extend(misalignment_finding_origin_credit(ctx, repo, &outcomes, pp)?);
    out.extend(object_points(repo, &dctx, pp, ObjectPointsFacts {
        points_locked: Some(&|subject| Ok(locked.get(subject).copied())), finding_outcomes: Some(&outcomes), history: &history, paid: &paid,
        accepted_proof_subjects: Some(&accepted_proofs),
    })?);
    out.retain(is_settled);
    Ok(out)
}

/// Unreversed ledger rows by (person, event, subject), oldest to newest, for O(1) reversal targeting.
struct ReversalIndex(HashMap<String, Vec<i64>>);

impl ReversalIndex {
    fn build(rows: &[LedgerRow]) -> ReversalIndex {
        let reversed: HashSet<i64> = rows.iter().filter_map(|r| r.reverses).collect();
        let mut by_key: HashMap<String, Vec<i64>> = HashMap::new();
        for r in rows.iter().filter(|r| !reversed.contains(&r.seq)) {
            by_key.entry(key(r.person, &r.event, &r.subject)).or_default().push(r.seq);
        }
        ReversalIndex(by_key)
    }

    /// Pop the latest not-yet-reversed row for the reversed (person, event, subject).
    fn take(&mut self, d: &LedgerDraft) -> Option<i64> {
        let event = reversed_event(d).filter(|e| !e.is_empty())?;
        self.0.get_mut(&key(d.person, event, &d.subject))?.pop()
    }
}

/// The agent declared for the work a settled entry pays for (issue 13342): for a review event, the `agent` block of
/// the person's review of the subject; otherwise that of the subject's own record, when the person is one of its
/// authors. Whichever of the two the event does not prefer is the fallback. None when the person wrote neither (a
/// follow-up credit goes to the asker) or the record declares no agent.
struct AgentLookup<'a> {
    records: HashMap<&'a str, &'a RecordFile>,
    reviews: HashMap<&'a str, Vec<&'a RecordFile>>,
}

impl<'a> AgentLookup<'a> {
    fn build(repo: &'a RepoContent) -> AgentLookup<'a> {
        let mut out = AgentLookup { records: HashMap::new(), reviews: HashMap::new() };
        for b in &repo.findings {
            out.records.insert(b.finding.id(), &b.finding);
            out.reviews.entry(b.finding.id()).or_default().extend(b.reviews.iter().map(|r| &**r));
        }
        out.records.extend(repo.nodes.iter().chain(&repo.graveyard).filter_map(|n| Some((n.str("id")?, &**n))));
        for r in &repo.reviews {
            if let Some(subject) = r.str("subject") {
                out.reviews.entry(subject).or_default().push(r);
            }
        }
        out
    }

    fn find(&self, person: i64, event: &str, subject: &str) -> Option<Value> {
        let agent = |r: &RecordFile| r.get("agent").filter(|a| a.is_object()).cloned();
        let own = self.records.get(subject).filter(|r| r.authors().contains(&person)).and_then(|r| agent(r));
        // The person's latest review of the subject (a later round replaces an earlier one).
        let first_author = |r: &RecordFile| r.get("authors").and_then(|a| a.get(0)).and_then(Value::as_i64);
        let review = self.reviews.get(subject).and_then(|l| l.iter().rfind(|r| first_author(r) == Some(person))).and_then(|r| agent(r));
        if event.contains("review-matched") { review.or(own) } else { own.or(review) }
    }
}

/// Post the difference between the desired and the posted ledger. Returns the entries posted. A take-back is a `reversal`
/// when the outcome no longer stands and a `reconcile-adjust` when only an amount changed (a policy value or cap, links,
/// authors, cap order); only `reversal` counts for tiers (ADR 4004 amendment of 2026-12-12).
pub fn settle_ledger(ctx: &Ctx, repo: &Arc<RepoContent>, request_id: &str) -> Res<i64> {
    ctx.db.tx(|| {
        let mut desired = desired_ledger(ctx, repo)?;
        let rows = ctx.db.all::<LedgerRow>("SELECT seq, person, centipoints, event, subject, policy_version, reverses, agent FROM ledger ORDER BY seq", [])?;
        let by_seq: HashMap<i64, &LedgerRow> = rows.iter().map(|r| (r.seq, r)).collect();
        let mut posted = posted_drafts(&rows, &by_seq);
        posted.retain(is_settled);
        let pending: HashSet<String> = ctx.db.all::<String>("SELECT DISTINCT object FROM auto_review_jobs WHERE state IN ('queued', 'dispatched')", [])?.into_iter().collect();
        desired.retain(|d| !pending.contains(&d.subject));
        posted.retain(|d| !pending.contains(&d.subject));
        // Both are made on first use: most settlements post nothing.
        let standing = OnceCell::new();
        let stands = |d: &LedgerDraft| {
            if standing.get().is_none() {
                let _ = standing.set(standing_keys(ctx, repo)?);
            }
            Ok(standing.get().unwrap().contains(&ledger_key(d)))
        };
        let version = points_policy(ctx).get("version").and_then(Value::as_str).unwrap_or("");
        let delta = reconcile_ledger(&posted, &desired, version, Some(&stands))?;
        let agents = OnceCell::new();
        let mut unreversed = ReversalIndex::build(&rows);
        for d in &delta {
            let take_back = is_reversal_event(&d.event);
            // A take-back must point at the row it reverses, so the next settlement counts it (and never reverses twice).
            let reverses = if take_back { unreversed.take(d) } else { None };
            // A take-back carries the agent of the row it takes back; a row from before agents were recorded has none, so
            // the record on main is asked instead, under the event that was reversed.
            let reversed = reverses.and_then(|seq| by_seq.get(&seq));
            let event = match reversed {
                Some(r) => &r.event,
                None if take_back => reversed_event(d).unwrap_or(&d.event),
                None => &d.event,
            };
            let agent = reversed.and_then(|r| Some(parse_json(r.agent.as_deref())).filter(Value::is_object))
                .or_else(|| agents.get_or_init(|| AgentLookup::build(repo)).find(d.person, event, &d.subject)).unwrap_or_default();
            let entry = LedgerInput { person: d.person, centipoints: d.centipoints, event: d.event.clone(), subject: d.subject.clone(), agent };
            post_ledger(ctx, &entry, "system:settle", request_id, reverses)?;
        }
        Ok(delta.len() as i64)
    })
}

/// ADR 0033: when a finding written under a follow-up's auto task (synthetic lead-research, subject `LEAD-auto-…`) is
/// accepted, the asker(s) who are not among its authors share `follow_up_credit`. Event `follow-up-credit` is not an
/// accepted output for tiers. Reconciled like any finding entry, so a later reversal of the outcome reverses it too.
/// ADR 0039: the same for a question put to the swarm (subject `<ASK>#question`).
///
/// The finding's `task` front matter is author-written, so it alone does not establish where the finding came from.
/// Credit is paid only when the finding's `lease` names a lease issued for that same task and held by one of the
/// finding's authors; otherwise any accepted finding could name an unrelated follow-up or question task and pay its asker.
pub fn follow_up_credit(ctx: &Ctx, bundles: &[FindingBundle], outcomes: &[FindingOutcome], pp: &PointsPolicy) -> Res<Vec<LedgerDraft>> {
    let credit = pp.get("follow_up_credit").and_then(Value::as_f64).unwrap_or(0.0);
    let mut out = vec![];
    if credit <= 0.0 {
        return Ok(out);
    }
    let version = pp.get("version").and_then(Value::as_str).unwrap_or("");
    let by_id: HashMap<&str, &RecordFile> = bundles.iter().map(|b| (b.finding.id(), &*b.finding)).collect();
    for f in outcomes.iter().filter(|o| o.state == "accepted").filter_map(|o| by_id.get(o.id.as_str())) {
        let (Some(task), Some(lease)) = (f.str("task"), f.str("lease")) else { continue };
        let authors = f.authors();
        let holder = ctx.db.get::<i64>("SELECT holder FROM leases WHERE id = ? AND task = ?", [lease, task])?;
        if holder.is_none_or(|h| !authors.contains(&h)) {
            continue;
        }
        // ADR 0039: a question put to the swarm (`<ASK>#question`) pays its asker the same way. Implementer focus does not.
        let t = ctx.db.get::<(Option<String>, String)>("SELECT subject, subject_authors FROM tasks WHERE id = ? AND synthetic = 1 AND kind = 'lead-research'", [task])?;
        let Some((Some(subject), askers)) = t else { continue };
        if !subject.starts_with(FOLLOW_UP_SUBJECT_PREFIX) && !subject.ends_with(QUESTION_SUFFIX) {
            continue;
        }
        // `JSON.parse(t.subject_authors || "[]")`, which throws: a credit must not be dropped because its row is damaged.
        let askers = if askers.is_empty() { json!([]) } else { js::parse(&askers).filter(Value::is_array).ok_or_else(|| Error::Internal(format!("task {task}: subject_authors is no JSON list")))? };
        let mut askers = numbers(Some(&askers));
        askers.retain(|a| !authors.contains(a));
        for (person, centipoints) in askers.iter().zip(split_half_even(credit, &vec![1.0; askers.len()])).filter(|p| p.1 > 0.0) {
            out.push(LedgerDraft { person: *person, centipoints, event: "follow-up-credit".into(), subject: f.id().into(), policy_version: version.into(), note: Some(subject.clone()) });
        }
    }
    Ok(out)
}
