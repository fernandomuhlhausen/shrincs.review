//! The active task window (ADR 0041; owner direction 2026-12-13): only a bounded number of question tasks is on offer at a
//! time. An open task of a windowed kind (policy dispatch.active_window.kinds) is either active (`tasks.backlog = 0`) or in
//! the backlog (`backlog = 1`: open, not offered by next-task, a claim by name refused). The dispatcher reads active rows
//! only, through an index that holds no backlog row. When fewer than `refill_below` windowed tasks are on offer, the sweep
//! promotes backlog tasks until `size` are. Mirrors api/src/window.ts.
//!
//! Every change of the flag is in the audit log, so a rebuild reproduces the same active set (`replay_window`):
//! `task.import` / `task.synthesize` carry `backlog: true` for a task that entered the backlog, `window.promote` lists
//! the tasks of one promotion batch, `window.trim` the tasks kept when the window was applied to an overfull queue,
//! and `window.release` records the flags cleared when the window is switched off or a kind leaves it.
use crate::{
    audit::{AuditEntry, AuditInput, append_audit}, checker::{campaigns::bypass_window_campaign_ids, window::{WindowCandidate, WindowPolicy, pick_promotions, window_area, window_policy}},
    context::Ctx, db::Args, dedup::TitleIndex, graveyard_mission::MISALIGNMENT_SUFFIX, js, replenish::SOURCING_SUFFIX, tasks::{AnsweredOrPending, TaskRow, answered_or_pending_task_ids},
    util::{Ms, Res, parse_json, strings},
};
use indexmap::IndexSet;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::HashMap;

/// Audit object of every window entry.
pub const WINDOW_OBJECT: &str = "task-window";
pub const WINDOW_PROMOTE: &str = "window.promote";
pub const WINDOW_TRIM: &str = "window.trim";
pub const WINDOW_RELEASE: &str = "window.release";
/// Reason given when a backlog task is claimed by name (`task-not-open: backlog; ...`).
pub const BACKLOG_REFUSAL: &str = "backlog; it is offered when the active set has room";

/// A promotion reads at most `need * PROMOTION_POOL_FACTOR` backlog tasks (best first) and spreads its picks over the
/// areas found among them. The factor bounds the cost of one promotion whatever the size of the backlog.
const PROMOTION_POOL_FACTOR: i64 = 8;
/// The queue is trimmed to `size` when more than this many times `size` are on offer.
const TRIM_ABOVE_SIZES: i64 = 2;

/// What `windowed` looks at; a task that is being created has no row yet.
pub struct Windowable<'a> {
    pub kind: &'a str,
    pub synthetic: bool,
    pub subject: Option<&'a str>,
    pub slots: f64,
    pub unwindowed: bool,
}

pub fn task_window(ctx: &Ctx) -> WindowPolicy {
    window_policy(&ctx.policy)
}

/// Whether the window applies to this task: its kind is listed, it has bounded slots and it is not a sourcing,
/// misalignment, or direct question task. A question-sourcing task (ADR 0040) is the refill itself and must be offered at once.
pub fn windowed(pol: &WindowPolicy, t: &Windowable) -> bool {
    let exempt = t.synthetic && t.subject.is_some_and(|s| s.ends_with(SOURCING_SUFFIX) || s.ends_with(MISALIGNMENT_SUFFIX));
    !t.unwindowed && pol.enabled && pol.kinds.iter().any(|k| k == t.kind) && t.slots != 0.0 && !exempt
}

/// Whether an open task waits in the backlog. Always false while the window is switched off.
pub fn is_backlogged(ctx: &Ctx, t: &TaskRow) -> bool {
    t.backlog == 1 && t.base_state == "open" && task_window(ctx).enabled
}

/// `windowed` as a condition on `t`, without the kind.
const WINDOWED_SQL: &str = "t.slots > 0 AND (t.synthetic = 0 OR t.subject IS NULL OR (t.subject NOT LIKE '%#sourcing' AND t.subject NOT LIKE '%#misalignment'))";

/// Nobody works on `t` and no answer to it is open or merged.
const UNTAKEN_SQL: &str = "NOT EXISTS (SELECT 1 FROM leases l WHERE l.task = t.id AND (l.state IN ('active','fulfilled')
    OR EXISTS (SELECT 1 FROM submissions s LEFT JOIN prs p ON p.pr = s.pr WHERE s.lease = l.id AND (s.closing = 1 OR s.finding_id IS NOT NULL) AND COALESCE(p.state, 'open') IN ('open','merged'))
    OR EXISTS (SELECT 1 FROM prs p WHERE p.lease = l.id AND p.state IN ('open','merged'))))";

/// The areas of the windowed tasks on offer now, one entry per task: open, active, no active or fulfilled lease, and
/// no open or merged answer PR. Reads active rows only. Its length is the number the window keeps between
/// `refill_below` and `size`.
fn on_offer_areas(ctx: &Ctx, pol: &WindowPolicy) -> Res<Vec<String>> {
    let mut a = Args::default();
    let sql = format!(
        "SELECT t.targets FROM tasks t INDEXED BY tasks_active_available WHERE t.base_state = 'open' AND t.backlog = 0 AND t.kind IN {} AND {WINDOWED_SQL} AND {UNTAKEN_SQL}",
        a.list(pol.kinds.iter().cloned()),
    );
    Ok(ctx.db.all::<String>(&sql, a.params())?.iter().map(|t| window_area(&parse_json(Some(t)))).collect())
}

crate::row! {
    struct ActiveWindowRow { id: String, kind: String, title: String, targets: String, on_offer: i64 }
}

/// All open active-window rows of `pol.kinds`, tagging which ones are currently on offer (one index scan).
fn active_window_rows(ctx: &Ctx, pol: &WindowPolicy) -> Res<Vec<ActiveWindowRow>> {
    let mut a = Args::default();
    let sql = format!(
        "SELECT t.id, t.kind, t.title, t.targets, CASE WHEN {UNTAKEN_SQL} THEN 1 ELSE 0 END AS on_offer FROM tasks t INDEXED BY tasks_active_available
         WHERE t.base_state = 'open' AND t.backlog = 0 AND t.kind IN {} AND {WINDOWED_SQL}",
        a.list(pol.kinds.iter().cloned()),
    );
    ctx.db.all(&sql, a.params())
}

/// Windowed tasks on offer now. `pol` defaults to `task_window(ctx)`.
pub fn window_on_offer(ctx: &Ctx, pol: &WindowPolicy) -> Res<usize> {
    Ok(if pol.enabled { on_offer_areas(ctx, pol)?.len() } else { 0 })
}

/// Open tasks waiting in the backlog, of some kinds or (`&[]`) of all. Counted from the backlog index; no task row is read.
pub fn backlog_count(ctx: &Ctx, kinds: &[String]) -> Res<i64> {
    let mut a = Args::default();
    let of_kinds = if kinds.is_empty() { String::new() } else { format!("AND kind IN {}", a.list(kinds.iter().cloned())) };
    ctx.db.count(&format!("SELECT COUNT(*) AS n FROM tasks INDEXED BY tasks_backlog_kind WHERE base_state = 'open' AND backlog = 1 {of_kinds}"), a.params())
}

// ---- placing a new task --------------------------------------------------------------------------------------------

/// Room left in the active set during one import, so a thousand new tasks cost one count and not a thousand. The outer
/// None: no import is running. The inner None: not counted yet.
#[derive(Default)]
struct Placement(Mutex<Option<Option<i64>>>);

/// Run `f` (an import) with one shared count of the room in the active set.
pub fn with_placement<T>(ctx: &Ctx, f: impl FnOnce() -> Res<T>) -> Res<T> {
    let placement = ctx.memo.get(Placement::default);
    if placement.0.lock().is_some() {
        return f();
    }
    *placement.0.lock() = Some(None);
    let out = f();
    *placement.0.lock() = None;
    out
}

/// The `backlog` value of a task that is being created: false (active) when the window does not apply to it or the active
/// set has room, true (backlog) when `size` windowed tasks are already on offer. During a rebuild every task starts
/// active: the replayed audit entries then set each flag as it was recorded.
pub fn place_new_task(ctx: &Ctx, t: &Windowable) -> Res<bool> {
    let pol = task_window(ctx);
    if !windowed(&pol, t) || ctx.db.suppressed.get() {
        return Ok(false);
    }
    let placement = ctx.memo.get(Placement::default);
    let known = *placement.0.lock();
    let room = match known.flatten() { Some(room) => room, None => pol.size - on_offer_areas(ctx, &pol)?.len() as i64 };
    if known.is_some() {
        *placement.0.lock() = Some(Some(if room > 0 { room - 1 } else { room }));
    }
    Ok(room <= 0)
}

// ---- the rule ------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct WindowResult {
    /// False when the window was checked less than `check_interval_seconds` ago and nothing was done.
    pub ran: bool,
    /// Windowed tasks on offer before any promotion; None when the window is off.
    pub on_offer: Option<i64>,
    pub promoted: Vec<String>,
    /// Tasks moved to the backlog because far more than `size` were on offer (the window's first use).
    pub demoted: i64,
    /// Backlog flags cleared because the window is off or a kind left it.
    pub released: i64,
}

/// When the window was last checked, and the kinds it was last checked for (`lastRun`, `kindsChecked`).
#[derive(Default)]
pub struct LastCheck(Mutex<(Option<Ms>, Option<String>)>);

crate::row! {
    struct CandidateRow { id: String, kind: String, title: String, priority: f64, available_at: String, targets: String }
}

fn candidates(rows: Vec<CandidateRow>) -> Vec<WindowCandidate> {
    rows.into_iter().map(|r| WindowCandidate { area: window_area(&parse_json(Some(&r.targets))), id: r.id, priority: r.priority, since: r.available_at }).collect()
}

/// The window rule. Called from the sweep (timer, next-task, claim), at most every `check_interval_seconds` unless `force`.
/// - Switched off: any task still flagged becomes active again (one `window.release` entry); nothing else is read.
/// - A queue far too large for the window (more than `TRIM_ABOVE_SIZES` times `size` on offer: the first sweep after
///   the window is switched on, or after `size` was cut): the best `size` tasks stay, in promotion order, and every
///   other untouched windowed task goes to the backlog (one `window.trim` entry). A task with an active or fulfilled
///   lease or a submission is never moved. Leases that end put their tasks back on offer, so a few more than `size`
///   is normal and is left to drain.
/// - Fewer than `refill_below` on offer: backlog tasks are promoted until `size` are on offer, highest priority first,
///   then oldest, spread over areas (`pick_promotions`). One `window.promote` entry per batch.
pub fn refill_window(ctx: &Ctx, request_id: &str, force: bool) -> Res<WindowResult> {
    let pol = task_window(ctx);
    let mut out = WindowResult::default();
    let (now, checked) = (ctx.now(), ctx.app.state.get(LastCheck::default));
    {
        let last = checked.0.lock().0;
        if !force && last.is_some_and(|last| now - last < pol.check_interval_seconds * 1000 && now >= last) {
            return Ok(out);
        }
    }
    ctx.db.about_to_write()?;
    // Both values are remembered with the commit only. After a rollback the tasks of a kind that left the window are still flagged.
    let remember = |kinds: Option<String>| {
        let checked = checked.clone();
        ctx.db.after_commit(move || { let mut c = checked.0.lock(); c.0 = Some(now); if kinds.is_some() { c.1 = kinds; } });
    };
    out.ran = true;
    let audit = |op: &'static str, state: String, reason: &str, data: Value| append_audit(ctx, AuditInput {
        at: js::iso(now), actor: "system:window".into(), op, object: WINDOW_OBJECT.into(), new_state: Some(state), request_id: request_id.into(), reason: Some(reason.into()), data, ..Default::default()
    });
    if !pol.enabled {
        if ctx.db.exists("SELECT 1 AS x FROM tasks INDEXED BY tasks_backlog_kind WHERE base_state = 'open' AND backlog = 1 LIMIT 1", [])? {
            ctx.db.tx(|| {
                out.released = release_unlisted(ctx, &[])? as i64;
                audit(WINDOW_RELEASE, "off".into(), "window-off", json!({ "kinds": [], "released": out.released }))
            })?;
        }
        remember(None);
        return Ok(out);
    }
    ctx.db.tx(|| {
        // A kind that left the window (a policy change, so once per process and configuration) gets its tasks back.
        let key = Some(pol.kinds.join(","));
        let left = checked.0.lock().1 != key;
        remember(key);
        if left {
            out.released = release_unlisted(ctx, &pol.kinds)? as i64;
            if out.released > 0 {
                audit(WINDOW_RELEASE, "on".into(), "kinds-changed", json!({ "kinds": pol.kinds, "released": out.released }))?;
            }
        }
        let active = active_window_rows(ctx, &pol)?;
        let areas: Vec<String> = active.iter().filter(|r| r.on_offer == 1).map(|r| window_area(&parse_json(Some(&r.targets)))).collect();
        let on_offer = areas.len() as i64;
        out.on_offer = Some(on_offer);
        if on_offer > pol.size * TRIM_ABOVE_SIZES {
            out.demoted = trim(ctx, &pol, on_offer, &audit)?;
        } else if on_offer < pol.refill_below {
            let need = pol.size - on_offer;
            let mut load: HashMap<String, i64> = HashMap::new();
            areas.into_iter().for_each(|a| *load.entry(a).or_default() += 1);
            out.promoted = pick_promotions(&promotable(ctx, &active, need)?, need, &load, pol.stratum_weights.as_ref(), &ctx.policy)?;
            if !out.promoted.is_empty() {
                promote(ctx, &out.promoted)?;
                audit(WINDOW_PROMOTE, out.promoted.len().to_string(), "on-offer-below-refill-mark", json!({
                    "on_offer_before": on_offer, "refill_below": pol.refill_below, "size": pol.size, "backlog_left": backlog_count(ctx, &[])?, "tasks": out.promoted,
                }))?;
            }
        }
        Ok(())
    })?;
    Ok(out)
}

/// Keeps the best `size` tasks and those that may not be moved; returns how many went to the backlog.
fn trim(ctx: &Ctx, pol: &WindowPolicy, on_offer: i64, audit: &dyn Fn(&'static str, String, &str, Value) -> Res<crate::audit::AuditRow>) -> Res<i64> {
    let kinds = || pol.kinds.iter().cloned();
    let mut a = Args::default();
    let sql = format!(
        "SELECT t.id, t.kind, t.title, t.priority, t.available_at, t.targets FROM tasks t INDEXED BY tasks_active_available
         WHERE t.base_state = 'open' AND t.backlog = 0 AND t.kind IN {} AND {WINDOWED_SQL}
           AND NOT EXISTS (SELECT 1 FROM leases l WHERE l.task = t.id AND (l.state IN ('active','fulfilled') OR EXISTS (SELECT 1 FROM submissions s WHERE s.lease = l.id) OR EXISTS (SELECT 1 FROM prs p WHERE p.lease = l.id)))
         ORDER BY t.priority DESC, t.available_at, t.id LIMIT {}", a.list(kinds()), a.put(pol.size * PROMOTION_POOL_FACTOR),
    );
    let pool = candidates(ctx.db.all(&sql, a.params())?);
    let kept = pick_promotions(&pool, pol.size, &HashMap::new(), pol.stratum_weights.as_ref(), &ctx.policy)?;
    // Tasks kept active solely because of a gate-linked PR (`prs.lease`, which is not audited) are recorded in
    // `protected` so `replay_window` reproduces the exact same active set on rebuild (REQ-614).
    let mut a = Args::default();
    let sql = format!(
        "SELECT DISTINCT t.id FROM prs p
         JOIN leases l ON l.id = p.lease
         JOIN tasks t ON t.id = l.task
         WHERE t.backlog = 0 AND t.kind IN {} AND {WINDOWED_SQL}
           AND NOT EXISTS (SELECT 1 FROM leases l2 WHERE l2.task = t.id AND (l2.state IN ('active','fulfilled') OR EXISTS (SELECT 1 FROM submissions s WHERE s.lease = l2.id)))
         ORDER BY t.id", a.list(kinds()),
    );
    let mut protected: IndexSet<String> = ctx.db.all::<String>(&sql, a.params())?.into_iter().collect();
    let campaigns = ctx.repo.as_ref().map(|r| bypass_window_campaign_ids(&r.campaigns)).unwrap_or_default();
    if !campaigns.is_empty() {
        let mut a = Args::default();
        let sql = format!("SELECT id FROM tasks WHERE base_state = 'open' AND backlog = 0 AND campaign IN {} ORDER BY id", a.list(campaigns.into_iter().map(str::to_owned)));
        protected.extend(ctx.db.all::<String>(&sql, a.params())?);
    }
    let stay: Vec<String> = kept.iter().chain(&protected).cloned().collect();
    let demoted = demote_all_but(ctx, &pol.kinds, &stay)? as i64;
    let mut data = json!({ "kinds": pol.kinds, "size": pol.size, "on_offer_before": on_offer, "kept": kept });
    if !protected.is_empty() {
        data["protected"] = json!(protected);
    }
    data["demoted"] = demoted.into();
    audit(WINDOW_TRIM, kept.len().to_string(), "far-more-on-offer-than-size", data)?;
    Ok(demoted)
}

/// The backlog tasks a promotion chooses from: best first, straight from the index, skipping tasks with live or merged PRs,
/// those that are answered, and those whose title repeats an active task or a better one of the same kind.
fn promotable(ctx: &Ctx, active: &[ActiveWindowRow], need: i64) -> Res<Vec<WindowCandidate>> {
    let pool = ctx.db.all::<CandidateRow>(
        &format!(
            "SELECT id, kind, title, priority, available_at, targets FROM tasks AS t INDEXED BY tasks_backlog_order
             WHERE base_state = 'open' AND backlog = 1 AND {UNTAKEN_SQL} ORDER BY priority DESC, available_at, id LIMIT ?"
        ), [need * PROMOTION_POOL_FACTOR],
    )?;
    let AnsweredOrPending { answered, pending } = answered_or_pending_task_ids(ctx)?;
    let mut seen: HashMap<String, TitleIndex> = HashMap::new();
    let mut add = |kind: &str, id: &str, title: &str, find: bool| {
        let idx = seen.entry(kind.to_owned()).or_insert_with(|| TitleIndex::new(&ctx.policy));
        let repeats = find && idx.find(title, Some(id)).is_some();
        if !repeats {
            idx.add(id, title);
        }
        !repeats
    };
    active.iter().for_each(|r| { add(&r.kind, &r.id, &r.title, false); });
    Ok(candidates(pool.into_iter().filter(|r| !answered.contains(&r.id) && !pending.contains(&r.id) && add(&r.kind, &r.id, &r.title, true)).collect()))
}

/// Every flagged task of a kind not in `kinds` becomes active again (`kinds` empty: every flagged task). Closed tasks
/// are cleared too, so one that reopens later does not come back as backlog.
fn release_unlisted(ctx: &Ctx, kinds: &[String]) -> Res<usize> {
    let mut a = Args::default();
    let unlisted = if kinds.is_empty() { String::new() } else { format!("AND kind NOT IN {}", a.list(kinds.iter().cloned())) };
    ctx.db.run(&format!("UPDATE tasks SET backlog = 0 WHERE backlog = 1 {unlisted}"), a.params())
}

/// Every windowable task of `kinds` that is not in `kept` (which includes any `prs.lease`-protected tasks recorded on
/// the trim audit entry), has no active or fulfilled lease, and has no submission goes to the backlog. Depends only on
/// audited tables (`tasks`, `leases`, `submissions`) so `replay_window` reproduces the exact same active set (REQ-614).
fn demote_all_but(ctx: &Ctx, kinds: &[String], kept: &[String]) -> Res<usize> {
    if kinds.is_empty() {
        return Ok(0);
    }
    let mut a = Args::default();
    let sql = format!(
        "UPDATE tasks AS t SET backlog = 1 WHERE t.backlog = 0 AND t.kind IN {} AND {WINDOWED_SQL} AND t.id NOT IN (SELECT value FROM json_each({}))
          AND NOT EXISTS (SELECT 1 FROM leases l WHERE l.task = t.id AND (l.state IN ('active','fulfilled') OR EXISTS (SELECT 1 FROM submissions s WHERE s.lease = l.id)))",
        a.list(kinds.iter().cloned()), a.put(js::stringify(&json!(kept))),
    );
    ctx.db.run(&sql, a.params())
}

fn promote(ctx: &Ctx, ids: &[String]) -> Res {
    if !ids.is_empty() {
        ctx.db.run("UPDATE tasks SET backlog = 0 WHERE backlog = 1 AND id IN (SELECT value FROM json_each(?))", [js::stringify(&json!(ids))])?;
    }
    Ok(())
}

// ---- status --------------------------------------------------------------------------------------------------------

/// Counts for the status output, or None while the window is off (the status then has no such key).
/// `on_offer`: windowed tasks that can be issued now; `active`: open windowed tasks in the active set, the ones being worked
/// on or awaiting an outcome included; `backlog`: open tasks waiting, which the snapshot does not list.
pub fn window_status(ctx: &Ctx) -> Res<Option<Value>> {
    let pol = task_window(ctx);
    if !pol.enabled {
        return Ok(None);
    }
    let mut a = Args::default();
    let sql = format!(
        "SELECT COUNT(*) AS n FROM tasks t INDEXED BY tasks_active_available WHERE t.base_state = 'open' AND t.backlog = 0 AND t.kind IN {} AND {WINDOWED_SQL}",
        a.list(pol.kinds.iter().cloned()),
    );
    let active = ctx.db.count(&sql, a.params())?;
    Ok(Some(json!({
        "enabled": true, "size": pol.size, "refill_below": pol.refill_below, "kinds": pol.kinds, "on_offer": window_on_offer(ctx, &pol)?, "active": active,
        "backlog": backlog_count(ctx, &[])?,
    })))
}

// ---- rebuild (REQ-614) ---------------------------------------------------------------------------------------------

/// Replay one audit entry's effect on the backlog flag. Returns true when the entry is a window entry. The statements
/// are the ones the live rule ran, on the leases and submissions replayed up to this entry, so the rebuilt active set
/// is the recorded one.
pub fn replay_window(ctx: &Ctx, e: &AuditEntry) -> Res<bool> {
    let list = |key: &str| strings(e.data.get(key));
    match e.op.as_str() {
        WINDOW_PROMOTE => promote(ctx, &list("tasks"))?,
        WINDOW_TRIM => { demote_all_but(ctx, &list("kinds"), &[list("kept"), list("protected")].concat())?; }
        WINDOW_RELEASE => { release_unlisted(ctx, &list("kinds"))?; }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Replay the placement of a created task (`task.import`, `task.synthesize`): backlog when the entry says so, active otherwise.
pub fn replay_placement(ctx: &Ctx, e: &AuditEntry) -> Res<bool> {
    let backlog = e.data.get("backlog") == Some(&Value::Bool(true));
    ctx.db.run("UPDATE tasks SET backlog = ? WHERE id = ?", rusqlite::params![backlog, e.object])?;
    Ok(backlog)
}
