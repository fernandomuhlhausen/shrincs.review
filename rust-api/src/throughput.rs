//! Throughput profiles at the Task API (ADR 0020 + self-driving reputation & high-clip auto-climb). Mirrors api/src/throughput.ts
//! and the two wrappers of people.ts. Assignments come from:
//!   1. maintainer emergency grant (`control` `throughput:<id>`, at most 7 days),
//!   2. governance/throughput.yaml (loaded at start),
//!   3. automatic earned reputation & dynamic high-clip headroom (`auto_climb` in policy/throughput.yaml, `source: "earned"`).
//!
//! When both a manual grant and earned/high-clip scaling apply, every limit resolves to the more generous value so a
//! productive contributor is never bottlenecked below either their manual grant or their earned velocity.
use crate::{
    audit::{AuditInput, append_audit}, checker::throughput::{THROUGHPUT_KEYS, ThroughputLimits, resolve_throughput, throughput_grant}, context::Ctx,
    controls::get_control, db::params_from_iter, js, people::{PersonRow, effective_tier, limits_key, on_probation}, util::{HOUR, Object, Res, iso, parse_object, tier_rank},
};
use rusqlite::types::Value as Sql;
use serde_json::{Value, json};
use std::collections::HashMap;

/// Longest emergency grant through the admin control; anything longer goes through governance/throughput.yaml.
pub const EMERGENCY_MAX_DAYS: i64 = 7;

/// Trusted contributor Schnitzel (`governance/throughput.yaml`): exempt from rate-limit, cooldown, hoarding and attention
/// brakes, and sole holder of the graveyard cross-check mission while his throughput grant (or an emergency control) is active.
pub const SCHNITZEL_ID: i64 = 750_999;

fn known(ctx: &Ctx, profile: &str) -> bool {
    ctx.policy.at(&["throughput", "profiles", profile]).is_some()
}

struct EmergencyGrant {
    profile: String,
    expires: String,
    data: Object,
}
fn emergency_grant(ctx: &Ctx, person: i64) -> Res<Option<EmergencyGrant>> {
    let Some(c) = get_control(ctx, &format!("throughput:{person}"))? else { return Ok(None) };
    let text = |k: &str| c.value.get(k).and_then(Value::as_str).map(str::to_owned);
    let Some(profile) = text("profile").filter(|p| known(ctx, p)) else { return Ok(None) };
    Ok(Some(EmergencyGrant { profile, expires: text("expires").unwrap_or_default(), data: c.value }))
}

pub fn is_schnitzel(ctx: &Ctx, person: i64) -> Res<bool> {
    if person != SCHNITZEL_ID {
        return Ok(false);
    }
    if emergency_grant(ctx, person)?.is_some_and(|g| ctx.now_iso() < g.expires) {
        return Ok(true);
    }
    Ok(match throughput_grant(&ctx.governance, person, ctx.now()) {
        Some((g, active)) => active && known(ctx, &g.profile),
        None => ctx.governance.throughput.as_ref().is_none_or(Vec::is_empty),
    })
}

#[derive(Clone, Debug)]
pub struct ThroughputProfile {
    pub name: String,
    pub expires: String,
    /// "governance" | "control" | "earned"
    pub source: &'static str,
}

pub struct PersonThroughput {
    /// The profile in force, or None (tier defaults).
    pub profile: Option<ThroughputProfile>,
    pub limits: ThroughputLimits,
}

impl PersonThroughput {
    pub fn to_json(&self) -> Value {
        json!({ "profile": self.profile.as_ref().map(|p| json!({ "name": p.name, "expires": p.expires, "source": p.source })), "limits": self.limits.to_json() })
    }
}

#[derive(Clone, Copy, Default)]
pub struct EarnedActivity {
    open_clean: i64,
    open_failing: i64,
    merged_total: i64,
    merged_window: i64,
    /// PRs closed without merging whose last update is inside the high-clip window; they count against the clean ratio.
    closed_window: i64,
    /// Fulfilled leases in the window tied to an open or merged PR authored by the holder.
    fulfilled_window: i64,
    active_healthy: i64,
}
struct PreloadedActivity(HashMap<i64, EarnedActivity>);

/// True for lease `l` when a PR its holder authored is tied to it (the PR's own lease, or a submission on the lease)
/// and is still open or merged. Both lookups start from the lease: `prs_lease`, then the lease's submissions and each
/// one's PR by primary key. The inner EXISTS fixes that order. Written as a join, SQLite started from every PR of the
/// holder instead (440 ms a snapshot build on production data against 40 ms). One EXISTS with an OR inside took 4 s a
/// build and pinned the API on 2026-12-15.
const LEASE_HAS_HOLDER_PR_SQL: &str = "(
  EXISTS (SELECT 1 FROM prs p WHERE p.lease = l.id AND p.author = l.holder AND p.state IN ('open', 'merged'))
  OR EXISTS (SELECT 1 FROM submissions s WHERE s.lease = l.id AND EXISTS (
    SELECT 1 FROM prs p WHERE p.pr = s.pr AND p.author = l.holder AND p.state IN ('open', 'merged')))
)";

type PrCounts = (i64, i64, i64, i64, i64, i64);

/// Counts of everyone's PRs and leases (`person` None) or of one person's. ?1 is the start of the window, ?2 now.
fn read_activity(ctx: &Ctx, person: Option<i64>) -> Res<HashMap<i64, EarnedActivity>> {
    let now = ctx.now();
    let window = ctx.policy.number(&["throughput", "auto_climb", "high_clip", "window_hours"], 24.0).max(1.0);
    let (since, now_iso) = (iso(now - (window * HOUR as f64) as i64), iso(now));
    // One text for everyone and one for a person, whoever it is: each text is prepared once and kept.
    let one = |condition: &'static str| if person.is_some() { condition } else { "" };
    let person = || person.map(Sql::Integer);
    let prs = ctx.db.all::<PrCounts>(&format!(
        "SELECT author,
          COALESCE(SUM(CASE WHEN state = 'open' AND failing_since IS NULL THEN 1 ELSE 0 END), 0),
          COALESCE(SUM(CASE WHEN state = 'open' AND failing_since IS NOT NULL THEN 1 ELSE 0 END), 0),
          COALESCE(SUM(CASE WHEN state = 'merged' THEN 1 ELSE 0 END), 0),
          COALESCE(SUM(CASE WHEN state = 'merged' AND updated_at >= ?1 THEN 1 ELSE 0 END), 0),
          COALESCE(SUM(CASE WHEN state = 'closed' AND updated_at >= ?1 THEN 1 ELSE 0 END), 0)
        FROM prs WHERE 1{} GROUP BY author", one(" AND author = ?2")), params_from_iter([since.clone().into()].into_iter().chain(person())))?;
    // A lease's state is set by its holder, so a fulfilled lease is velocity only when a PR the holder authored is
    // tied to it (the PR's own lease, or a submission on the lease) and is still open or merged. PRs closed unmerged,
    // and submissions naming PR numbers the gate never recorded, do not count.
    let leases = ctx.db.all::<(i64, i64, i64)>(&format!(
        "SELECT l.holder,
          COALESCE(SUM(CASE WHEN l.state = 'fulfilled' AND l.ended_at >= ?1 AND {LEASE_HAS_HOLDER_PR_SQL} THEN 1 ELSE 0 END), 0),
          COALESCE(SUM(CASE WHEN l.state = 'active' AND l.expires_at > ?2 AND l.hard_deadline > ?2 THEN 1 ELSE 0 END), 0)
        FROM leases l WHERE l.state IN ('active', 'fulfilled'){} GROUP BY l.holder", one(" AND l.holder = ?3")), params_from_iter([since.into(), now_iso.into()].into_iter().chain(person())))?;
    let mut out: HashMap<i64, EarnedActivity> = prs.into_iter().map(|(author, open_clean, open_failing, merged_total, merged_window, closed_window)| {
        (author, EarnedActivity { open_clean, open_failing, merged_total, merged_window, closed_window, ..Default::default() })
    }).collect();
    for (holder, fulfilled_window, active_healthy) in leases {
        let a = out.entry(holder).or_default();
        (a.fulfilled_window, a.active_healthy) = (fulfilled_window, active_healthy);
    }
    Ok(out)
}

/// Bulk-preload PR and lease velocity counters across all contributors in 2 queries for the snapshot and the export,
/// avoiding 2*N per-person queries. Kept in `ctx.memo`: use it on a context of `at_one_instant`.
pub fn preload_earned_activity(ctx: &Ctx) -> Res {
    if auto_climb(ctx).is_some() {
        ctx.memo.set(PreloadedActivity(read_activity(ctx, None)?));
    }
    Ok(())
}

/// `auto_climb`, unless it is absent or switched off.
fn auto_climb(ctx: &Ctx) -> Option<&Value> {
    ctx.policy.at(&["throughput", "auto_climb"]).filter(|a| js::truthy(Some(a)) && a.get("enabled") != Some(&Value::Bool(false)))
}

fn has_throughput_audit(ctx: &Ctx, op: &str, object: &str, label: &str) -> Res<bool> {
    let column = if op == "throughput.apply" { "new_state" } else { "prior_state" };
    ctx.db.exists(&format!("SELECT 1 AS x FROM audit WHERE op = ? AND object = ? AND {column} = ?"), [op, object, label])
}

/// Write `op` for this assignment once (keyed by op, person and "<profile> until <expires>").
fn audit_once(ctx: &Ctx, op: &'static str, id: i64, p: &ThroughputProfile, data: Object) -> Res {
    let label = format!("{} until {}", p.name, p.expires);
    let object = format!("u{id}");
    if has_throughput_audit(ctx, op, &object, &label)? || ctx.defer_throughput_audit(id) {
        return Ok(());
    }
    ctx.db.tx(|| {
        if has_throughput_audit(ctx, op, &object, &label)? {
            return Ok(());
        }
        let apply = op == "throughput.apply";
        // `String(data.by ?? "maintainer")`
        let by = data.get("by").filter(|b| !b.is_null()).map_or("maintainer".into(), |b| js::string_of(Some(b)));
        let mut payload = json!({ "profile": p.name, "expires": p.expires, "source": p.source });
        payload.as_object_mut().unwrap().extend(data.clone());
        append_audit(ctx, AuditInput {
            at: ctx.now_iso(), actor: if p.source == "control" { by } else { "governance".into() }, op, object: object.clone(),
            prior_state: Some(if apply { "default".into() } else { label.clone() }), new_state: Some(if apply { label.clone() } else { "default".into() }),
            reason: data.get("reason").and_then(Value::as_str).map(str::to_owned),
            request_id: format!("throughput-{}-{id}", if apply { "apply" } else { "expire" }), data: payload,
        }).map(drop)
    })
}

/// The keys of `o` that are present, as `{ a: o.a, b: o.b }` is written to JSON.
fn pick(o: &Object, keys: &[&str]) -> Object {
    keys.iter().filter_map(|k| Some(((*k).to_owned(), o.get(*k)?.clone()))).collect()
}

fn merge_limits(a: ThroughputLimits, b: &ThroughputLimits) -> ThroughputLimits {
    let mut out = a;
    for k in THROUGHPUT_KEYS {
        match b.get(k) { Some(v) => out.raise(k, v), None => out.set(k, None) }
    }
    out
}

#[derive(Default)]
struct Earned {
    profile: Option<String>,
    overrides: Vec<(&'static str, f64)>,
}

/// Self-driving reputation & dynamic high-clip ceiling expansion.
/// Never grants eligibility at T0, never applies while on probation or within 30 days of a reversal, and throttles
/// high-clip velocity boosts whenever failing open PRs exceed the clean-quality threshold.
fn earned_throughput_of(ctx: &Ctx, p: &PersonRow, limits_key: &str, earned_tier: &str, on_probation: bool) -> Res<Earned> {
    let mut out = Earned::default();
    let Some(auto) = auto_climb(ctx).filter(|_| limits_key != "T0") else { return Ok(out) };
    if p.suspended_reason.is_some() || on_probation {
        return Ok(out);
    }
    let inputs = parse_object(&p.tier_inputs);
    let input = |k: &str| match inputs.get(k) { None | Some(Value::Null) => 0.0, v => js::number_of(v) };
    if inputs.get("reversal_last_30d") == Some(&Value::Bool(true)) || input("independence_violations") > 0.0 {
        return Ok(out);
    }
    let activity = match ctx.memo.peek::<PreloadedActivity>() {
        Some(all) => all.0.get(&p.id).copied(),
        None => read_activity(ctx, Some(p.id))?.get(&p.id).copied(),
    }.unwrap_or_default();

    let (accepted, matched, match_rate) = (input("accepted_outputs"), input("matched_reviews"), input("match_rate"));
    let (findings_accepted, findings_refuted) = (input("findings_accepted"), input("findings_refuted"));
    let decided = findings_accepted + findings_refuted;
    let refutation_rate = if decided > 0.0 { findings_refuted / decided } else { 0.0 };

    let list = |v: Option<&Value>| v.and_then(Value::as_array).cloned().unwrap_or_default();
    for r in list(auto.get("rungs")) {
        let n = |k: &str| r.get(k).and_then(Value::as_f64);
        let Some(profile) = r.get("profile").and_then(Value::as_str).filter(|p| known(ctx, p)) else { continue };
        let fits = r.get("min_tier").and_then(Value::as_str).is_none_or(|t| tier_rank(earned_tier) >= tier_rank(t))
            && accepted >= n("accepted_outputs").unwrap_or(0.0)
            && matched >= n("matched_reviews").unwrap_or(0.0)
            && (n("matched_reviews").unwrap_or(0.0) <= 0.0 || match_rate >= n("min_match_rate").unwrap_or(0.0))
            && n("max_refutation_rate").is_none_or(|max| decided <= 0.0 || refutation_rate <= max);
        if fits {
            out.profile = Some(profile.to_owned());
        }
    }

    let Some(hc) = auto.get("high_clip").filter(|h| js::truthy(Some(h)) && h.get("enabled") != Some(&Value::Bool(false))) else { return Ok(out) };
    let n = |k: &str, d: f64| hc.get(k).and_then(Value::as_f64).unwrap_or(d);
    let (open_clean, open_failing, merged_total) = (activity.open_clean as f64, activity.open_failing as f64, activity.merged_total as f64);
    // PRs closed unmerged inside the window are tracked but never clean, so closing junk PRs lowers the ratio.
    let tracked = open_clean + open_failing + merged_total + activity.closed_window as f64;
    let clean_ratio = if tracked > 0.0 { (open_clean + merged_total) / tracked } else { 1.0 };
    // Productive-work quality gate: requires at least 1 accepted output or 1 merged PR, and clean passing PR hygiene.
    let productive = accepted >= 1.0 || merged_total >= 1.0;
    if !productive || open_failing > n("max_failing_open_prs", 2.0) || clean_ratio < n("min_clean_pr_ratio", 0.85) {
        return Ok(out);
    }
    let limits = |profile: Option<&str>| resolve_throughput(&ctx.policy, limits_key, profile);
    let clean_24h = activity.fulfilled_window.max(activity.merged_window) as f64;
    for vr in list(hc.get("velocity_rungs")) {
        let Some(profile) = vr.get("profile").and_then(Value::as_str).filter(|p| known(ctx, p)) else { continue };
        if vr.get("clean_24h").and_then(Value::as_f64).is_some_and(|c| clean_24h >= c)
            && limits(Some(profile)).get("leases").unwrap_or(0.0) >= limits(out.profile.as_deref()).get("leases").unwrap_or(0.0) {
            out.profile = Some(profile.to_owned());
        }
    }
    let current = limits(out.profile.as_deref());
    let open_prs = current.get("open_prs").unwrap_or(200.0);
    if open_clean >= (open_prs * n("open_pr_headroom_trigger", 0.70)).ceil() {
        let expanded = n("max_open_prs", 5000.0).min((open_clean * n("open_pr_headroom_multiplier", 2.0) / 100.0).ceil() * 100.0);
        if expanded > open_prs {
            out.overrides.push(("open_prs", expanded));
            out.overrides.push(("submissions_per_day", current.get("submissions_per_day").unwrap_or(expanded).max(expanded)));
            out.overrides.push(("follow_ups_per_window", current.get("follow_ups_per_window").unwrap_or(500.0).max(expanded * 3.0)));
        }
    }
    let leases = current.get("leases").unwrap_or(12.0);
    let healthy = activity.active_healthy as f64;
    // Active leases only push the lease ceiling up when accompanied by matching 24h completed output.
    if healthy >= (leases * n("lease_headroom_trigger", 0.75)).ceil() && clean_24h >= (leases * 0.5).ceil().max(4.0) {
        let expanded = n("max_leases", 240.0).min((healthy * n("lease_headroom_multiplier", 1.5) / 12.0).ceil() * 12.0);
        if expanded > leases {
            out.overrides.push(("leases", expanded));
            out.overrides.push(("contributor_mutations_per_minute", current.get("contributor_mutations_per_minute").unwrap_or(30.0).max(expanded * 3.0)));
            let gap: f64 = if expanded >= 48.0 { 1.0 } else { 2.0 };
            out.overrides.push(("next_task_min_interval_seconds", current.get("next_task_min_interval_seconds").unwrap_or(10.0).min(gap)));
        }
    }
    if out.profile.is_none() && !out.overrides.is_empty() && known(ctx, "earned-proven") {
        out.profile = Some("earned-proven".into());
    }
    Ok(out)
}

/// `throughput(ctx, p)` of people.ts: the person's profile (if any, unexpired) and resolved limits for their limits key.
/// It can write one audit entry per grant and expiry. `probation`: whether the person is on probation; None reads it.
pub fn throughput(ctx: &Ctx, p: &PersonRow, suppress_earned: bool, probation: Option<bool>) -> Res<PersonThroughput> {
    let probation = probation.map_or_else(|| on_probation(ctx, p), Ok)?;
    throughput_of(ctx, p, &limits_key(ctx, p), &EarnedOptions { suppress: suppress_earned, tier: Some(effective_tier(ctx, p)), on_probation: Some(probation) })
}

/// The options of `throughputOf` about earned limits.
#[derive(Default)]
pub struct EarnedOptions<'a> {
    /// `suppressEarned`
    pub suppress: bool,
    /// `earnedTier`, which defaults to the limits key.
    pub tier: Option<&'a str>,
    /// `onProbation`. None: a stored start counts, over or not.
    pub on_probation: Option<bool>,
}

/// `throughputOf`: the same for a given limits key.
pub fn throughput_of(ctx: &Ctx, p: &PersonRow, limits_key: &str, opts: &EarnedOptions) -> Res<PersonThroughput> {
    let id = p.id;
    let now = ctx.now();
    let mut manual: Option<ThroughputProfile> = None;
    if let Some(g) = emergency_grant(ctx, id)? {
        let profile = ThroughputProfile { name: g.profile, expires: g.expires, source: "control" };
        if iso(now) < profile.expires {
            manual = Some(profile);
        } else {
            audit_once(ctx, "throughput.expire", id, &profile, pick(&g.data, &["reason", "by"]))?;
        }
    }
    if let Some((g, active)) = throughput_grant(&ctx.governance, id, now).filter(|(g, _)| known(ctx, &g.profile)) {
        let profile = ThroughputProfile { name: g.profile.clone(), expires: g.expires.clone(), source: "governance" };
        let mut data = json!({ "reason": g.reason, "granted_by": g.granted_by }).as_object().cloned().unwrap();
        if !active {
            audit_once(ctx, "throughput.expire", id, &profile, data)?;
        } else if manual.is_none() && limits_key != "T0" {
            data.insert("granted_at".into(), g.granted_at.as_str().into());
            audit_once(ctx, "throughput.apply", id, &profile, data)?;
            manual = Some(profile);
        }
    }
    // At T0 a profile has no effect (it never grants eligibility); report it as not in force.
    if limits_key == "T0" {
        return Ok(PersonThroughput { profile: None, limits: resolve_throughput(&ctx.policy, limits_key, None) });
    }
    let limits = resolve_throughput(&ctx.policy, limits_key, manual.as_ref().map(|p| p.name.as_str()));
    let earned = if opts.suppress { Earned::default() } else {
        earned_throughput_of(ctx, p, limits_key, opts.tier.unwrap_or(limits_key), opts.on_probation.unwrap_or(p.probation_started.is_some()))?
    };
    if earned.profile.is_none() && earned.overrides.is_empty() {
        return Ok(PersonThroughput { profile: manual, limits });
    }
    let mut more = resolve_throughput(&ctx.policy, limits_key, earned.profile.as_deref());
    for (k, v) in earned.overrides {
        more.raise(k, v);
    }
    let profile = manual.unwrap_or_else(|| ThroughputProfile {
        name: earned.profile.unwrap_or_else(|| "earned-high-clip".into()), expires: iso(now + 24 * HOUR), source: "earned",
    });
    Ok(PersonThroughput { profile: Some(profile), limits: merge_limits(limits, &more) })
}

/// Public view of a throughput profile (ADR 0020): name, expiry and the limits it sets; null when none is in force.
pub fn public_throughput(ctx: &Ctx, p: &PersonRow, probation: Option<bool>) -> Res<Value> {
    let th = throughput(ctx, p, false, probation)?;
    Ok(th.profile.map_or(Value::Null, |f| json!({ "profile": f.name, "expires": f.expires, "source": f.source, "limits": th.limits.to_json() })))
}
