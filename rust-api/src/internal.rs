//! Public queue snapshot and signed internal reads for hygiene (approver involvement, REQ-813/REQ-755) and the
//! orchestrator (reassignable leases, 01 §8.4). Also the sweeper-driven lease release on `pr.closed` (§7.5).
//! Mirrors api/src/internal.ts.
use crate::{
    audit::{AuditInput, append_audit}, context::Ctx, graveyard_mission::restore_misalignment_slots_for_closed_prs, controls::{clusters, mode}, db::{AnyCell, Args}, js, leases::{LeaseRow, lease_row},
    people::{PersonRow, effective_tier, is_conflicted, is_maintainer},
    tasks::{UNBOUNDED, all_slot_counts, answered_or_pending_task_ids, single_answer_kinds, withheld_sets}, util::{DAY, Object, Res, invalid, iso}, window::task_window,
};
use indexmap::IndexMap;
use regex::Regex;
use rusqlite::params;
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, sync::LazyLock};

// ---- GET /api/v1/queue ----------------------------------------------------------------------------------

#[derive(Default)]
struct QueueKind {
    open_tasks: i64,
    /// Free slots on open bounded tasks. NaN, written as null, once a task has legacy text for `slots`.
    open_slots: f64,
    /// Open tasks with unbounded slots (e.g. unsolicited-finding).
    unbounded_tasks: i64,
}

/// `readQueue` (the live status reads it) and `queueSnapshot`: open tasks and slots by kind, and the active leases.
/// Active leases include tasks outside the available queue, even when leasing is paused.
pub fn queue_snapshot(ctx: &Ctx) -> Res<Value> {
    let now = ctx.now_iso();
    let counts = all_slot_counts(ctx)?;
    let strict_kinds = single_answer_kinds(ctx);
    let strict = if strict_kinds.is_empty() { None } else { Some(withheld_sets(ctx, answered_or_pending_task_ids(ctx)?)?) };
    let on_offer = if task_window(ctx).enabled { "AND backlog = 0" } else { "" };
    let tasks = ctx.db.all::<(String, String, AnyCell)>(&format!(
        "SELECT id, kind, slots FROM tasks
    WHERE base_state = 'open' {on_offer} AND available_at <= ? ORDER BY id"), [&now])?;
    let mut by_kind: IndexMap<String, QueueKind> = IndexMap::new();
    for (id, kind, slots) in tasks {
        let unbounded = slots.0.as_f64() == Some(UNBOUNDED);
        let taken = counts.get(&id).map_or(0.0, |c| (c.active + c.fulfilled) as f64);
        let free = js::number_of(Some(&slots.0)) - taken;
        if !unbounded && free <= 0.0 {
            continue;
        }
        let is_strict = strict_kinds.contains(&kind);
        if is_strict && strict.as_ref().is_some_and(|s| s.answered.contains(&id) || s.in_review.contains(&id) || s.held.contains(&id)) {
            continue;
        }
        let k = by_kind.entry(kind).or_default();
        k.open_tasks += 1;
        if unbounded { k.unbounded_tasks += 1 } else { k.open_slots += if is_strict { 1.0 } else { free } }
    }
    by_kind.sort_by(|a, _, b, _| js::cmp(a, b));
    Ok(json!({
        "generated_at": now, "mode": mode(ctx)?, "open_tasks": by_kind.values().map(|k| k.open_tasks).sum::<i64>(), "open_slots": js::num(by_kind.values().map(|k| k.open_slots).sum::<f64>()),
        "active_leases": counts.values().map(|c| c.active).sum::<i64>(),
        "kinds": by_kind.iter().map(|(kind, k)| {
            json!({ "kind": kind, "open_tasks": k.open_tasks, "open_slots": js::num(k.open_slots), "unbounded_tasks": k.unbounded_tasks })
        }).collect::<Vec<_>>(),
    }))
}

// ---- POST /internal/approvals/involvement -------------------------------------------------------------

/// A list of `min..=max` positive integers, each once.
fn ints(v: Option<&Value>, field: &str, max: usize, min: usize) -> Res<Vec<i64>> {
    if v.is_none() && min == 0 {
        return Ok(vec![]);
    }
    let list = v.and_then(Value::as_array).filter(|a| (min..=max).contains(&a.len())).and_then(|a| a.iter().map(|x| js::integer(Some(x)).filter(|n| *n > 0)).collect::<Option<Vec<_>>>());
    let Some(list) = list else { return invalid(format!("{field} must be 1..{max} positive integers")) };
    let mut seen = HashSet::new();
    Ok(list.into_iter().filter(|n| seen.insert(*n)).collect())
}

/// Reported for the record; whether it also makes the approver involved follows the per-author cap (see below).
pub const RING_REASON: &str = "reviewed-author-twice-in-30d";

/// For each approver: effective tier and whether they are involved in the PR (REQ-203 own/co-authored work, REQ-593
/// exclusions applied to the PR's authors). Unknown people are T0 and not involved (they cannot count anyway).
///
/// `reviewed-author-twice-in-30d` follows the per-author cap `quorum.independence.reviewed_author_per_30d` (ADR 0032
/// decision 1). While the cap is off (0) the reason is listed as information and does not make the approver involved:
/// with a handful of maintainers who all review each other's work it would otherwise disqualify every one of them.
/// With the cap on, an approver at or over it is involved, as a reviewer at the cap is refused the lease. Every other
/// reason always makes the approver involved.
pub fn approver_involvement(ctx: &Ctx, body: &Object) -> Res<Value> {
    let id = |key: &str| match js::integer(body.get(key)).filter(|n| *n > 0) { Some(n) => Ok(n), None => invalid(key) };
    let (pr, author) = (id("pr")?, id("author")?);
    let approvers = ints(body.get("approvers"), "approvers", 50, 1)?;
    let mut authors = vec![author];
    authors.extend(ints(body.get("co_authors"), "co_authors", 50, 0)?.into_iter().filter(|a| *a != author));
    let flagged = clusters(ctx)?;
    let cap = ctx.policy.number(&["quorum", "independence", "reviewed_author_per_30d"], 0.0);
    let recorded = ctx.db.get::<(i64, Option<String>)>("SELECT author, lease FROM prs WHERE pr = ?", [pr])?;
    if let Some((a, _)) = recorded && !authors.contains(&a) {
        authors.push(a);
    }
    // Holders of leases linked to this PR worked on it (REQ-203 "authored or co-authored").
    let lease = recorded.and_then(|r| r.1).unwrap_or_default();
    let holders: HashSet<i64> = ctx.db.all::<i64>(
        "SELECT DISTINCT l.holder FROM leases l WHERE l.id IN (SELECT lease FROM submissions WHERE pr = ?) OR l.id = ?", params![pr, lease],
    )?.into_iter().collect();
    let mut a = Args::default();
    let sql = format!("SELECT * FROM people WHERE id IN {}", a.list(approvers.iter().copied()));
    let people: HashMap<i64, PersonRow> = ctx.db.all::<PersonRow>(&sql, a.params())?.into_iter().map(|p| (p.id, p)).collect();
    // Most distinct subjects by one of the PR's authors that an approver reviewed in 30 days (2 or more).
    let mut rings: HashMap<i64, i64> = HashMap::new();
    let mut a = Args::default();
    let sql = format!(
        "SELECT reviewer, COUNT(DISTINCT subject) AS n FROM review_history
          WHERE reviewer IN {} AND author IN {} AND reviewer <> author AND at >= {}
          GROUP BY reviewer, author",
        a.list(approvers.iter().copied()), a.list(authors.iter().copied()), a.put(iso(ctx.now() - 30 * DAY)),
    );
    for (reviewer, n) in ctx.db.all::<(i64, i64)>(&sql, a.params())?.into_iter().filter(|r| r.1 >= 2) {
        let most = rings.entry(reviewer).or_default();
        *most = n.max(*most);
    }
    let out = approvers.iter().map(|id| {
        let p = people.get(id);
        let mut reasons = vec![];
        if authors.contains(id) {
            reasons.push("author");
        }
        if holders.contains(id) {
            reasons.push("lease-holder");
        }
        let mut ring = 0;
        if let Some(p) = p {
            if is_conflicted(ctx, p)? {
                reasons.push("conflicts-register");
            }
            if p.suspended_reason.as_ref().is_some_and(|r| !r.is_empty()) {
                reasons.push("suspended");
            }
            ring = rings.get(id).copied().unwrap_or(0);
            if ring > 0 {
                reasons.push(RING_REASON);
            }
            if flagged.iter().any(|m| m.contains(id) && authors.iter().any(|a| a != id && m.contains(a))) {
                reasons.push("flagged-cluster");
            }
        }
        let involved = reasons.iter().any(|r| *r != RING_REASON) || (cap > 0.0 && ring as f64 >= cap);
        Ok(json!({
            "user_id": id, "known": p.is_some(), "tier": p.map_or("T0", |p| effective_tier(ctx, p)), "maintainer": is_maintainer(ctx, *id), "involved": involved, "reasons": reasons,
        }))
    }).collect::<Res<Vec<Value>>>()?;
    Ok(json!({ "pr": pr, "authors": authors, "approvers": out }))
}

// ---- GET /internal/leases/reassignable ----------------------------------------------------------------

const REASSIGNABLE_MAX: f64 = 500.0;

/// `after` and `limit` as sent.
pub fn reassignable_leases(ctx: &Ctx, after: Option<&str>, limit: Option<&str>) -> Res<Value> {
    static AFTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Z]+-[0-9]{1,12}$").unwrap());
    let limit = limit.map_or(100.0, js::to_number);
    if limit.fract() != 0.0 || !(1.0..=REASSIGNABLE_MAX).contains(&limit) {
        return invalid(format!("limit must be 1..{REASSIGNABLE_MAX}"));
    }
    let after = after.unwrap_or("");
    if !after.is_empty() && !AFTER.is_match(after) {
        return invalid("after");
    }
    let limit = limit as usize;
    let rows = ctx.db.all::<LeaseRow>(
        "SELECT * FROM leases WHERE state IN ('expired','released') AND reassigned_at IS NULL AND id > ? ORDER BY id LIMIT ?", params![after, limit as i64 + 1],
    )?;
    let page = &rows[..rows.len().min(limit)];
    Ok(json!({
        "leases": page.iter().map(|l| json!({
            "id": l.id, "task": l.task, "slot": l.slot, "kind": l.kind, "state": l.state, "reassigned": false, "release_reason": l.release_reason, "ended_at": l.ended_at,
        })).collect::<Vec<_>>(),
        "next_after": if rows.len() > limit { page.last().map(|l| &l.id) } else { None },
    }))
}

// ---- pr.closed lease release (sweeper, §7.5) ----------------------------------------------------------

/// Release the lease linked to a closed PR with the sweeper's reason code. Idempotent; no-op when not active.
/// A plain close (no `lease_release`) still restores a misalignment verification slot whose fulfilled closing link
/// was closed unmerged without a recorded check; regular task leases keep the closed-unmerged policy (§4.1).
/// None when nothing was released or asked for.
pub fn release_on_close(ctx: &Ctx, pr: i64, ev: &Object, request_id: &str) -> Res<Option<Value>> {
    let Some(code) = ev.get("lease_release") else {
        let restored = restore_misalignment_slots_for_closed_prs(ctx, Some(pr), request_id, "internal:webhook", ctx.now())?;
        return Ok(restored.first().map(|r| json!({
            "lease": r.lease, "released": true, "release_reason": "no-progress", "slot_restored": true, "misalignment_id": r.misalignment_id,
        })));
    };
    let reasons = ctx.policy.strings(&["leases", "release_reasons"]);
    let Some(code) = code.as_str().filter(|c| reasons.iter().any(|r| r == c)) else { return invalid(format!("lease_release must be one of {}", reasons.join(","))) };
    let close_reason = ev.get("reason").and_then(Value::as_str).map(|r| js::slice(r, 0, 200));
    let set = |id: Option<String>| id.filter(|id| !id.is_empty());
    let id = match set(ev.get("lease").and_then(Value::as_str).map(str::to_owned)) {
        Some(id) => Some(id),
        None => match set(ctx.db.get::<Option<String>>("SELECT lease FROM prs WHERE pr = ?", [pr])?.flatten()) {
            Some(id) => Some(id),
            None => set(ctx.db.get("SELECT lease FROM submissions WHERE pr = ? ORDER BY at DESC LIMIT 1", [pr])?),
        },
    };
    let Some(id) = id else { return Ok(Some(json!({ "lease": null, "released": false, "reason": "no-linked-lease" }))) };
    let kept = |reason: &str| Ok(Some(json!({ "lease": id, "released": false, "reason": reason })));
    let Some(l) = lease_row(ctx, &id)? else { return kept("not-found") };
    // `ev.lease` comes from the closed PR's head branch name. Release only a lease this PR is really tied to: one
    // with a submission for it, or the lease the gate recorded for a PR its holder wrote.
    let tied = ctx.db.exists(
        "SELECT 1 AS x FROM submissions WHERE lease = ?1 AND pr = ?2
        UNION ALL SELECT 1 AS x FROM prs WHERE pr = ?2 AND lease = ?1 AND author = ?3 LIMIT 1", params![l.id, pr, l.holder],
    )?;
    if !tied {
        return kept("lease-not-linked-to-pr");
    }
    if l.state != "active" && l.state != "fulfilled" {
        return kept(&format!("lease-{}", l.state));
    }
    if l.state == "fulfilled" && ctx.db.exists(
        "SELECT 1 AS x FROM submissions s LEFT JOIN prs p ON p.pr = s.pr
          WHERE s.lease = ? AND s.pr != ? AND s.closing = 1 AND COALESCE(p.state, 'open') IN ('open', 'merged') LIMIT 1", params![l.id, pr],
    )? {
        return kept("other-open-or-merged-submission");
    }
    let now = ctx.now_iso();
    ctx.db.run("UPDATE leases SET state = 'released', release_reason = ?, ended_at = ? WHERE id = ?", [code, &now, &id])?;
    append_audit(ctx, AuditInput {
        at: now.clone(), actor: "internal:webhook".into(), op: "lease.release", object: id.clone(), prior_state: Some(l.state), new_state: Some("released".into()), reason: Some(code.into()),
        request_id: request_id.into(), data: json!({ "ended_at": now, "release_reason": code, "pr": pr, "close_reason": close_reason }),
    })?;
    Ok(Some(json!({ "lease": id, "released": true, "release_reason": code, "close_reason": close_reason })))
}
