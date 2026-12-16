//! Pull request state, checked against GitHub (issues 4539, 16785, 17658, 20850). Mirrors api/src/pr-reconcile.ts.
//!
//! The `prs` table is fed by webhook events only. When a `pr.merged` or `pr.closed` event never arrives (the API was
//! restarting, a delivery was dropped), the row stays `open` for good: a pull request that failed a check once stays on its
//! author's attention list and blocks new leases after `attention_block_hours`, and a task whose work merged stays
//! `awaiting-outcome`. Nothing the author can do clears it. This worker asks GitHub for the state of a few recorded-open pull
//! requests on a timer and applies the `pr.merged` or `pr.closed` event that was missed.
//!
//! The reader is the `Outbound` dependency `pullReader`: `pull(pr)` gives a `PullState` or null, and `openPullNumbers()` the
//! numbers of all open pull requests, or null. `GitHubPullReader` at the end is the client behind it.
use crate::{
    http_client::{Base, Fault, Http, read_json, send, within}, issuefiler::ReadCredential,
    audit::{AuditInput, append_audit}, context::{CallError, Ctx}, graveyard_mission::restore_misalignment_slots_for_closed_prs, js, leases::{has_active_lease_room, void_foreign_submissions}, ops::handle_event,
    util::{Error, MIN, Ms, Object, Res, iso},
};
use rusqlite::params;
use serde_json::{Value, json};
use reqwest::{Method, Response, header};
use std::{collections::{HashMap, HashSet}, time::Duration};

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct PullState {
    /// "open" | "closed"
    pub state: String,
    pub merged: bool,
    pub merged_at: Option<String>,
    pub author_id: Option<i64>,
}

/// Pull requests looked up individually per pass when no bulk open-PR set rules them out.
pub const BATCH: usize = 200;
/// A row is left alone this long after its last event, so a webhook on its way is not raced.
const SETTLE: Ms = 3 * MIN;
/// A pull request GitHub reported as still open is not asked about again for this long.
const RECHECK: Ms = 20 * MIN;
/// Seconds between passes.
pub const INTERVAL_SECONDS: u64 = 180;
/// With more candidates than this, the numbers of all open pull requests are listed first.
const LIST_ABOVE: usize = 25;

/// When each pull request was last seen open on GitHub, by this process. Lost on restart: the order starts over.
pub type CheckedAt = HashMap<i64, Ms>;

struct Candidate {
    pr: i64,
    orphan: bool,
}

/// Recorded-open pull requests to ask GitHub about, most urgent first: those on an attention list (`failing_since`),
/// then closing submissions of fulfilled leases (the task waits on them), then the rest; within a class the least
/// recently touched row first. Rows touched in the last `SETTLE` and rows seen open in the last `RECHECK` wait.
fn candidate_rows(ctx: &Ctx, checked: &CheckedAt, limit: usize) -> Res<Vec<Candidate>> {
    let now = ctx.now();
    let rows = ctx.db.all::<(i64, i64)>(
        "SELECT pr, orphan FROM (
          SELECT p.pr AS pr,
            0 AS orphan,
            CASE
              WHEN p.failing_since IS NOT NULL THEN 0
              WHEN EXISTS (SELECT 1 FROM submissions s JOIN leases l ON l.id = s.lease WHERE s.pr = p.pr AND s.closing = 1 AND l.state = 'fulfilled') THEN 1
              ELSE 2
            END AS prio,
            p.updated_at AS updated_at
          FROM prs p WHERE p.state = 'open' AND p.updated_at < ?1
          UNION ALL
          SELECT s.pr AS pr, 1 AS orphan, 1 AS prio, MIN(s.at) AS updated_at
          FROM submissions s
          JOIN leases l ON l.id = s.lease
          LEFT JOIN prs p ON p.pr = s.pr
          WHERE p.pr IS NULL AND s.closing = 1 AND l.state = 'fulfilled' AND s.at < ?1
          GROUP BY s.pr
        )
        ORDER BY prio, updated_at, pr", [iso(now - SETTLE)],
    )?;
    let waits = |pr: &i64| checked.get(pr).is_some_and(|at| (0..RECHECK).contains(&(now - at)));
    // As in TypeScript, the limit is looked at after a row is taken.
    Ok(rows.into_iter().filter(|r| !waits(&r.0)).take(limit.max(1)).map(|(pr, orphan)| Candidate { pr, orphan: orphan == 1 }).collect())
}

/// `limit` defaults to `BATCH`.
pub fn reconcile_candidates(ctx: &Ctx, checked: &CheckedAt, limit: usize) -> Res<Vec<i64>> {
    Ok(candidate_rows(ctx, checked, limit)?.into_iter().map(|c| c.pr).collect())
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct ReconcileResult {
    pub asked: usize,
    pub merged: Vec<i64>,
    pub closed: Vec<i64>,
    /// Read failures stop the pass; local application failures count only against their row.
    pub failed: usize,
}

/// A fulfilled lease rests on a pull request that GitHub does not know, or that closed before the API heard of it.
/// True when something changed.
fn release_bogus_orphan_submissions(ctx: &Ctx, pr: i64, request_id: &str, exists_and_closed: bool) -> Res<bool> {
    ctx.db.tx(|| {
        let affected = ctx.db.all::<(String, i64, String, Option<String>)>(
            "SELECT DISTINCT l.id, l.holder, l.hard_deadline,
            (SELECT m.id FROM misalignments m WHERE m.task_id = l.task AND m.state = 'verifying' LIMIT 1) AS misalignment_id
          FROM submissions s
          JOIN leases l ON l.id = s.lease
          LEFT JOIN prs p ON p.pr = s.pr
          WHERE s.pr = ?1 AND s.closing = 1 AND l.state = 'fulfilled' AND p.pr IS NULL
            AND NOT EXISTS (
              SELECT 1 FROM submissions s2 LEFT JOIN prs p2 ON p2.pr = s2.pr
              WHERE s2.lease = l.id AND s2.pr != ?1 AND s2.closing = 1 AND COALESCE(p2.state, 'open') IN ('open', 'merged')
            )
            AND NOT (
              EXISTS (SELECT 1 FROM misalignments m WHERE m.task_id = l.task AND m.state = 'verifying')
              AND (
                EXISTS (SELECT 1 FROM misalignment_checks c WHERE c.lease_id = l.id AND c.outcome IN ('confirm', 'refute'))
                OR EXISTS (
                  SELECT 1 FROM submissions s3 LEFT JOIN prs p3 ON p3.pr = s3.pr
                  WHERE s3.lease = l.id AND s3.pr != ?1 AND COALESCE(p3.state, 'open') IN ('open', 'merged')
                )
                OR EXISTS (SELECT 1 FROM prs p4 WHERE p4.lease = l.id AND p4.pr != ?1 AND p4.state IN ('open', 'merged'))
              )
            )", [pr],
        )?;
        // Issue #31493: always drop 404/nonexistent orphan submission rows even when another valid closing
        // submission keeps the lease fulfilled, so reconcile does not re-query the bogus PR forever.
        let dropped = if exists_and_closed { 0 } else {
            ctx.db.run("DELETE FROM submissions WHERE pr = ? AND NOT EXISTS (SELECT 1 FROM prs WHERE prs.pr = submissions.pr)", [pr])?
        };
        if affected.is_empty() {
            return Ok(dropped > 0);
        }
        let now = ctx.now_iso();
        let mut actions = vec![];
        for (id, holder, hard_deadline, misalignment) in affected {
            // Issue #36049: a real PR closed before pr.opened reached the API (e.g. gate auto-close for bad branch)
            // must preserve an unexpired lease as active rather than penalizing the holder with no-progress.
            // 404/nonexistent PRs (SEC-API-H01) and past-deadline leases still release as no-progress. So does a lease
            // whose holder took others while it counted as fulfilled: reopening it would put them over the lease limit,
            // and linking closed PRs would then be a way to hold more leases than a claim allows. A misalignment
            // verification lease with no recorded check releases its slot instead of reopening: five valid checks are
            // still required and another verifier must be able to claim the restored slot.
            let reopen = misalignment.is_none() && exists_and_closed && hard_deadline > now && has_active_lease_room(ctx, holder)?;
            if reopen {
                ctx.db.run("UPDATE leases SET state = 'active', release_reason = NULL, ended_at = NULL WHERE id = ? AND state = 'fulfilled'", [&id])?;
            } else {
                ctx.db.run("UPDATE leases SET state = 'released', release_reason = 'no-progress', ended_at = ? WHERE id = ? AND state = 'fulfilled'", [&now, &id])?;
            }
            ctx.db.run("DELETE FROM submissions WHERE lease = ? AND pr = ?", params![id, pr])?;
            actions.push((id, reopen, misalignment));
        }
        for (id, reopen, misalignment) in actions {
            let (op, next, reason, mut data) = if reopen {
                ("lease.reopen", "active", "orphan-pr-closed", json!({ "pr": pr, "orphan_pr_closed_before_deadline": true }))
            } else {
                ("lease.release", "released", "no-progress", json!({ "pr": pr, "release_reason": "no-progress", "orphan_pr_missing_or_closed": true }))
            };
            if let Some(m) = misalignment.filter(|m| !m.is_empty()) {
                data["misalignment_id"] = m.into();
                data["slot_restored"] = true.into();
            }
            append_audit(ctx, AuditInput {
                at: now.clone(), actor: ACTOR.into(), op, object: id, prior_state: Some("fulfilled".into()), new_state: Some(next.into()), reason: Some(reason.into()),
                request_id: request_id.into(), data,
            })?;
        }
        Ok(true)
    })
}

const ACTOR: &str = "system:pr-reconcile";

/// The event the webhook should have sent.
fn apply_event(ctx: &Ctx, pr: i64, live: &PullState, request_id: &str, res: &mut ReconcileResult) -> Res {
    let mut event = Object::new();
    event.insert("type".into(), if live.merged { "pr.merged" } else { "pr.closed" }.into());
    event.insert("pr".into(), pr.into());
    if let Some(at) = live.merged_at.as_deref().filter(|_| live.merged).and_then(js::parse_date) {
        event.insert("merged_at".into(), iso(at).into());
    }
    handle_event(ctx, &event, request_id)?;
    if live.merged { res.merged.push(pr) } else { res.closed.push(pr) }
    Ok(())
}

/// A webhook may have arrived during the read: the row is read again here, and nothing comes between that and the event.
/// `live`: None when GitHub has no such pull request.
fn apply_pull_state(ctx: &Ctx, checked: &mut CheckedAt, pr: i64, live: Option<&PullState>, request_id: &str, res: &mut ReconcileResult) -> Res {
    let row = ctx.db.get::<String>("SELECT state FROM prs WHERE pr = ?", [pr])?;
    let open = live.filter(|l| l.state == "open");
    if let Some(state) = row {
        let Some(live) = live.filter(|_| open.is_none()) else {
            checked.insert(pr, ctx.now());
            return Ok(());
        };
        checked.remove(&pr);
        return if state == "open" { apply_event(ctx, pr, live, request_id, res) } else { Ok(()) };
    }
    // Orphan submission with no `prs` row: if GitHub reports 404 or closed-unmerged, reconcile the fulfilled slot.
    if let Some(open) = open {
        // Issue #36585: backfill `prs` for confirmed-open orphan submissions so a missed pr.opened webhook
        // during a gate outage does not leave the PR unverified forever.
        let sub = ctx.db.get::<(String, i64)>(
            "SELECT s.lease, l.holder
            FROM submissions s
            JOIN leases l ON l.id = s.lease
            WHERE s.pr = ?
            ORDER BY s.closing DESC, s.at ASC
            LIMIT 1", [pr],
        )?;
        let named = open.author_id.filter(|a| *a > 0);
        if let Some(author) = named.or(sub.as_ref().map(|s| s.1)) {
            let lease = sub.filter(|s| s.1 == author).map(|s| s.0);
            ctx.db.tx(|| {
                ctx.db.run(
                    "INSERT OR IGNORE INTO prs (pr, author, state, failing_since, lease, updated_at)
                VALUES (?, ?, 'open', NULL, ?, ?)", params![pr, author, lease, ctx.now_iso()],
                )?;
                // GitHub named the author: as on `pr.opened`, links from anyone else are void, with what they fulfilled.
                if let Some(author) = named {
                    void_foreign_submissions(ctx, pr, author, request_id, ACTOR)?;
                }
                Ok(())
            })?;
        }
        checked.insert(pr, ctx.now());
        return Ok(());
    }
    checked.remove(&pr);
    match live.filter(|l| l.merged) {
        Some(live) => apply_event(ctx, pr, live, request_id, res),
        None => {
            if release_bogus_orphan_submissions(ctx, pr, request_id, live.is_some())? {
                res.closed.push(pr);
            }
            Ok(())
        }
    }
}

/// One sequential pass. `stopped`: the server is shutting down. `log` gets one line when the pass changed something.
pub fn reconcile_prs(ctx: &Ctx, checked: &mut CheckedAt, stopped: &dyn Fn() -> bool, log: &dyn Fn(&str)) -> Res<ReconcileResult> {
    let mut res = ReconcileResult::default();
    if stopped() {
        return Ok(res);
    }
    // Known closed-unmerged PRs whose verification slot was never freed are repaired locally, without a GitHub call.
    let now = ctx.now();
    for r in restore_misalignment_slots_for_closed_prs(ctx, None, &format!("pr-reconcile-slots-{now}"), ACTOR, now)? {
        if !res.closed.contains(&r.pr) {
            res.closed.push(r.pr);
        }
    }
    let mut candidates = candidate_rows(ctx, checked, usize::MAX)?;
    if candidates.is_empty() || stopped() {
        return Ok(res);
    }
    if candidates.len() > LIST_ABOVE {
        // When the listing is available, recorded-open rows still in it are marked checked without spending one REST call per
        // open PR, reserving per-PR lookups for rows that closed. A failure or null falls back to individual reads.
        let open = match ctx.try_call("pullReader", "openPullNumbers", &[])? {
            Ok(Value::Array(numbers)) => Some(numbers.iter().filter_map(Value::as_i64).collect::<HashSet<i64>>()),
            Ok(_) | Err(CallError::Api(_) | CallError::Other(_) | CallError::Pending) => None,
            Err(CallError::NotPorted(what)) => return Err(Error::NotPorted(what)),
        };
        if stopped() {
            return Ok(res);
        }
        if let Some(open) = open {
            let now = ctx.now();
            let (still_open, rest): (Vec<_>, Vec<_>) = candidates.into_iter().partition(|c| !c.orphan && open.contains(&c.pr));
            checked.extend(still_open.into_iter().map(|c| (c.pr, now)));
            candidates = rest;
        }
    }
    for Candidate { pr, .. } in candidates.into_iter().take(BATCH) {
        if stopped() {
            break;
        }
        res.asked += 1;
        let live = match ctx.try_call("pullReader", "pull", &[pr.into()])? {
            Ok(v) => Ctx::decode::<Option<PullState>>(v)?,
            Err(CallError::NotPorted(what)) => return Err(Error::NotPorted(what)),
            // Any failed read stops the pass, and the next one tries again.
            Err(_) => {
                res.failed += 1;
                break;
            }
        };
        if stopped() {
            break;
        }
        // An import during the read may have replaced the content.
        let ctx = &ctx.current();
        match apply_pull_state(ctx, checked, pr, live.as_ref(), &format!("pr-reconcile-{pr}-{}", ctx.now()), &mut res) {
            Err(e @ Error::NotPorted(_)) => return Err(e),
            Err(_) => res.failed += 1,
            Ok(()) => {}
        }
    }
    if !res.merged.is_empty() || !res.closed.is_empty() || res.failed > 0 {
        log(&js::stringify(&json!({ "msg": "pr-reconcile.pass", "asked": res.asked, "merged": res.merged, "closed": res.closed, "failed": res.failed })));
    }
    Ok(res)
}

// ---- the client -----------------------------------------------------------------------------------------------------------------

/// Maximum 100-row REST pages walked by `open_pull_numbers` (4,000 open PRs).
const MAX_OPEN_PULL_PAGES: usize = 40;

/// GitHub REST with the API's read credential. Each request, credential and body included, is bounded by `timeout`.
pub struct GitHubPullReader {
    pub http: Http,
    /// https://api.github.com
    pub api: Base,
    pub repo: String,
    pub credential: ReadCredential,
    pub timeout: Duration,
}

/// GitHub refuses for now (rate limit, outage): the pass stops and the next one tries again.
fn unavailable(reason: impl Into<String>) -> CallError {
    CallError::Other(json!({ "name": "PullReadUnavailable", "message": reason.into() }))
}

impl GitHubPullReader {
    async fn get<T, F: Future<Output = Result<T, Fault>>>(&self, path: &str, read: impl FnOnce(Response) -> F) -> Result<T, CallError> {
        let answer = within(self.timeout, async {
            let Ok(token) = self.credential.get().await else { return Ok(Err("read credential unavailable")) };
            let request = self.http.request(Method::GET, &self.api.at(&format!("/repos/{}/{path}", self.repo)));
            let response = send(request.header(header::ACCEPT, "application/vnd.github+json").header(header::AUTHORIZATION, format!("Bearer {token}"))).await?;
            // Drop a revoked or expired cached token so the next read mints a fresh one.
            if response.status().as_u16() == 401 {
                self.credential.invalidate(&token);
            }
            read(response).await.map(Ok)
        }).await;
        match answer { Ok(Ok(v)) => Ok(v), Ok(Err(e)) => Err(unavailable(e)), Err(Fault::Timeout) => Err(unavailable("timed out")), Err(_) => Err(unavailable("request failed")) }
    }

    /// A `PullState`, or null when GitHub has no such pull request.
    pub async fn pull(&self, pr: i64) -> Result<Value, CallError> {
        let answer = self.get(&format!("pulls/{pr}"), |r| async move {
            let status = r.status();
            Ok((status.as_u16(), if status.is_success() { read_json(r).await? } else { Value::Null }))
        }).await?;
        let (status, body) = answer;
        if status == 404 {
            return Ok(Value::Null);
        }
        if !(200..300).contains(&status) {
            return Err(unavailable(format!("HTTP {status}")));
        }
        let Some(state) = body.get("state").and_then(Value::as_str).filter(|s| *s == "open" || *s == "closed") else { return Err(unavailable("unexpected pull request state")) };
        let mut out = json!({ "state": state, "merged": body.get("merged") == Some(&Value::Bool(true)), "merged_at": body.get("merged_at").filter(|m| m.is_string()) });
        if let Some(id) = js::integer(body.pointer("/user/id")).filter(|n| *n > 0) {
            out["author_id"] = id.into();
        }
        Ok(out)
    }

    /// Null when a page is refused or there are too many: the caller then reads one by one, rather than take missing for closed.
    pub async fn open_pull_numbers(&self) -> Result<Value, CallError> {
        let mut open = vec![];
        for page in 1..=MAX_OPEN_PULL_PAGES {
            let path = format!("pulls?state=open&sort=created&direction=asc&per_page=100&page={page}");
            let rows = self.get(&path, |r| async move { if r.status().is_success() { read_json(r).await } else { Ok(Value::Null) } }).await?;
            let Value::Array(rows) = rows else { return Ok(Value::Null) };
            open.extend(rows.iter().filter_map(|r| js::integer(r.get("number")).filter(|n| *n > 0)));
            if rows.len() < 100 {
                return Ok(json!(open));
            }
        }
        Ok(Value::Null)
    }

    /// The `pullReader` dependency, as `ctx.call` names it.
    pub async fn call(&self, function: &str, args: &[Value]) -> Result<Value, CallError> {
        match function {
            "pull" => self.pull(js::integer(args.first()).unwrap_or(0)).await,
            "openPullNumbers" => self.open_pull_numbers().await,
            _ => Err(CallError::NotPorted("pull request reader client")),
        }
    }
}
