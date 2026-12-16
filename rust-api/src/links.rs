//! Which tasks are answered or have an answer in review, kept between requests for the writer. Reading it anew joins every
//! submission and pull request ever made with its lease, which next-task, claim and the sweep each did while they held the writer.
//!
//! SQLite reports every row that the writer's connection changes. Only the tasks behind changed submissions, pull requests and new
//! leases are looked at again. `answered_or_pending_task_ids` gives the same from the tables alone: debug builds compare the two.
use crate::{checker::model::RepoContent, context::{App, Ctx}, db::Shared, tasks::{AnsweredOrPending, read_answered_or_pending, repo_answers}, util::Res};
use parking_lot::Mutex;
use rusqlite::hooks::Action;
use std::{collections::{HashMap, HashSet}, sync::{Arc, atomic::{AtomicBool, AtomicU64, Ordering}}};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Row {
    Pr(i64),
    /// By rowid: a deleted one has nothing else left.
    Submission(i64),
    Lease(i64),
}

struct Kept {
    repo: Option<Arc<RepoContent>>,
    /// `PRAGMA data_version`: another process has written when it changes.
    version: i64,
    sets: AnsweredOrPending,
    /// Pull request -> the task of the lease it names.
    pr_task: HashMap<i64, String>,
    /// Rowid of a submission -> its task.
    submission_task: HashMap<i64, String>,
}

#[derive(Default)]
pub struct Links {
    watched: AtomicBool,
    /// Each with the transaction that changed it last.
    changed: Arc<Mutex<HashMap<Row, u64>>>,
    /// Counts the transactions that ended.
    ended: Arc<AtomicU64>,
    kept: Mutex<Option<Kept>>,
}

/// From here on `writer` reports what it changes, to `also` too: a connection has one hook. Without this nothing is kept.
pub fn watch(app: &App, writer: &Shared, also: impl Fn(&str) + Send + 'static) {
    let links = app.state.get(Links::default);
    let (changed, ended) = (links.changed.clone(), links.ended.clone());
    let end = { let ended = ended.clone(); move || { ended.fetch_add(1, Ordering::Relaxed); } };
    let mut writer = writer.lock();
    let hooked = writer.commit_hook(Some({ let end = end.clone(); move || { end(); false } })).and_then(|_| writer.rollback_hook(Some(end)));
    let hooked = hooked.and_then(|_| writer.update_hook(Some(move |action: Action, _: &str, table: &str, rowid: i64| {
        also(table);
        let row = match table {
            "prs" => Row::Pr(rowid),
            "submissions" => Row::Submission(rowid),
            // Nothing that matters here changes in a lease, but for `move_generated_task`, which calls `forget`.
            "leases" if action != Action::SQLITE_UPDATE => Row::Lease(rowid),
            _ => return,
        };
        changed.lock().insert(row, ended.load(Ordering::Relaxed));
    })));
    links.watched.store(hooked.is_ok(), Ordering::Release);
}

/// After a change that the rows do not tell.
pub fn forget(app: &App) {
    *app.state.get(Links::default).kept.lock() = None;
}

/// The sets for the caller's view of the database. None when they have to be read.
pub fn kept(ctx: &Ctx) -> Res<Option<AnsweredOrPending>> {
    // An import works on content that may never come into force, and a rebuild on its own order of events.
    if ctx.db.is_reader() || ctx.db.suppressed.get() || ctx.is_staged() {
        return Ok(None);
    }
    let links = ctx.app.state.get(Links::default);
    if !links.watched.load(Ordering::Acquire) {
        return Ok(None);
    }
    let mut slot = links.kept.lock();
    let version = ctx.db.count("PRAGMA data_version", [])?;
    let same = |k: &Kept| k.version == version && match (&k.repo, &ctx.repo) { (Some(a), Some(b)) => Arc::ptr_eq(a, b), (None, None) => true, _ => false };
    let changed: Vec<Row> = links.changed.lock().keys().copied().collect();
    // Taken out while it changes: after an error it is gone.
    let next = match slot.take().filter(same) {
        Some(mut k) => { k.update(ctx, &changed)?; k }
        None => Kept {
            repo: ctx.repo.clone(), version, sets: read_answered_or_pending(ctx)?,
            pr_task: ctx.db.all::<(i64, String)>("SELECT p.pr, l.task FROM prs p JOIN leases l ON l.id = p.lease", [])?.into_iter().collect(),
            submission_task: ctx.db.all::<(i64, String)>("SELECT s.rowid, l.task FROM submissions s JOIN leases l ON l.id = s.lease", [])?.into_iter().collect(),
        },
    };
    // A rollback, also one of a savepoint, reports nothing: a row stays here until it was looked at after the end of the transaction
    // that changed it.
    let ended = links.ended.load(Ordering::Relaxed);
    links.changed.lock().retain(|_, at| *at >= ended);
    let sets = next.sets.clone();
    if cfg!(debug_assertions) {
        let read = read_answered_or_pending(ctx)?;
        assert!(*sets.answered == *read.answered && *sets.pending == *read.pending, "the kept answers differ from the tables");
    }
    *slot = Some(next);
    Ok(Some(sets))
}

impl Kept {
    fn update(&mut self, ctx: &Ctx, changed: &[Row]) -> Res {
        let mut tasks: HashSet<String> = HashSet::new();
        let (mut prs, mut submissions) = (vec![], vec![]);
        for row in changed {
            match *row {
                Row::Pr(pr) => {
                    prs.push(pr);
                    tasks.extend(ctx.db.all::<String>("SELECT l.task FROM submissions s JOIN leases l ON l.id = s.lease WHERE s.pr = ?", [pr])?);
                }
                Row::Submission(id) => submissions.push(id),
                Row::Lease(id) => {
                    let Some((lease, task)) = ctx.db.get::<(String, String)>("SELECT id, task FROM leases WHERE rowid = ?", [id])? else { continue };
                    tasks.insert(task);
                    prs.extend(ctx.db.all::<i64>("SELECT pr FROM prs WHERE lease = ?", [&lease])?);
                    submissions.extend(ctx.db.all::<i64>("SELECT rowid FROM submissions WHERE lease = ?", [&lease])?);
                }
            }
        }
        for (ids, known, sql) in [
            (prs, &mut self.pr_task, "SELECT l.task FROM prs p JOIN leases l ON l.id = p.lease WHERE p.pr = ?"),
            (submissions, &mut self.submission_task, "SELECT l.task FROM submissions s JOIN leases l ON l.id = s.lease WHERE s.rowid = ?"),
        ] {
            for id in ids {
                let now = ctx.db.get::<String>(sql, [id])?;
                tasks.extend(now.iter().cloned());
                tasks.extend(match now { Some(t) => known.insert(id, t), None => known.remove(&id) });
            }
        }
        for task in tasks {
            let states = ctx.db.all::<String>(
                "SELECT COALESCE(p.state, 'open') FROM leases l JOIN submissions s ON s.lease = l.id LEFT JOIN prs p ON p.pr = s.pr WHERE l.task = ?1 AND (s.closing = 1 OR s.finding_id IS NOT NULL)
                 UNION SELECT p.state FROM leases l JOIN prs p ON p.lease = l.id WHERE l.task = ?1", [&task],
            )?;
            let has = |state: &str| states.iter().any(|s| s == state);
            for (set, now) in [(&mut self.sets.answered, has("merged") || repo_answers(ctx, &task)?), (&mut self.sets.pending, has("open"))] {
                if now != set.contains(&task) {
                    let set = Arc::make_mut(set);
                    if now { set.insert(task.clone()); } else { set.shift_remove(&task); }
                }
            }
        }
        Ok(())
    }
}
