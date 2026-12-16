//! State in memory beside the database: what a rollback, an import or a long reader does to it.
mod common;
use common::{Env, Nobody, Temp, fixture};
use shrincs_api::{
    checker::{loader, model::{GovernanceRoster, RepoContent}, policy::Policy}, context::{App, Content, Loader}, db::{Db, open_db, open_reader}, snapshot::export_data, tasks::import_repo, util::Res, window::refill_window,
};
use std::{sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}}, time::Duration};

/// A kind leaves the active window, and the transaction that gives its tasks back fails: the next check does it again.
#[test]
fn a_rollback_of_the_window_is_not_remembered() {
    let env = Env::new();
    env.app.content.write().policy = { let mut p = (*env.app.content.read().policy).clone(); p.0["dispatch"]["active_window"]["kinds"] = serde_json::json!(["lead-research"]); Arc::new(p) };
    let ctx = env.app.ctx(Db::hold(&env.db));
    ctx.db.run("UPDATE tasks SET backlog = 1 WHERE kind = 'graph-curation' AND base_state = 'open'", []).unwrap();
    let flagged = || ctx.db.count("SELECT COUNT(*) FROM tasks WHERE backlog = 1 AND kind = 'graph-curation'", []).unwrap();
    assert!(flagged() > 0);
    let app = &env.app;
    let (before, kinds) = (flagged(), "kinds-changed");
    // As after a start: the kinds were not checked yet.
    app.state.set(shrincs_api::window::LastCheck::default());
    ctx.db.batch("CREATE TEMP TRIGGER no BEFORE INSERT ON main.audit WHEN NEW.op = 'window.release' BEGIN SELECT RAISE(ABORT, 'no'); END").unwrap();
    assert!(refill_window(&ctx, "r1", true).is_err());
    assert_eq!(flagged(), before);
    ctx.db.batch("DROP TRIGGER no").unwrap();
    // Not forced: the failed check does not count as one.
    let out = refill_window(&ctx, "r2", false).unwrap();
    assert_eq!((out.ran, out.released, flagged()), (true, before, 0));
    assert!(ctx.db.exists("SELECT 1 FROM audit WHERE op = 'window.release' AND reason = ?", [kinds]).unwrap());
    // The outermost transaction decides, also after an inner one ended well.
    app.state.set(shrincs_api::window::LastCheck::default());
    let failed: Res = ctx.db.tx(|| { refill_window(&ctx, "r3", false)?; shrincs_api::util::invalid("later") });
    assert!(failed.is_err() && refill_window(&ctx, "r4", false).unwrap().ran && !refill_window(&ctx, "r5", false).unwrap().ran);
}

/// `reimport` and a push without a content sync: no reader pairs the rows of one content with the other.
#[test]
fn readers_during_a_reimport() {
    struct Turns(AtomicUsize, Arc<Policy>, Arc<GovernanceRoster>);
    impl Loader for Turns {
        fn repo(&self, _: &str) -> Res<Arc<RepoContent>> {
            let mut repo = loader::load_repo(&fixture()).unwrap();
            if self.0.fetch_add(1, Ordering::SeqCst) % 2 == 0 { repo.tasks.pop(); }
            Ok(repo.into())
        }
        fn governance(&self, _: &str) -> Res<Arc<GovernanceRoster>> { Ok(self.2.clone()) }
        fn policy(&self, _: &str) -> Res<Arc<Policy>> { Ok(self.1.clone()) }
    }
    let root = fixture();
    let (policy, governance) = (Arc::new(loader::load_policy(common::checkout()).unwrap()), Arc::new(loader::load_governance(&root).unwrap()));
    let full = Arc::new(loader::load_repo(&root).unwrap());
    let content = Content { policy: policy.clone(), governance: governance.clone(), repo: Some(full.clone()), repo_root: root.to_str().unwrap().into() };
    let turns = Turns(AtomicUsize::new(0), policy, governance);
    let app = Arc::new(App::new(Box::new(common::Clock(Arc::new(common::NOW.into()))), Box::new(Nobody), Box::new(turns), Default::default(), Default::default(), Default::default(), content));
    let tmp = Temp::new();
    let file = tmp.join("a.sqlite");
    let writer = open_db(Some(&file)).unwrap();
    import_repo(&app.ctx(Db::hold(&writer)), "startup", "system:import", Some(full), true).unwrap();
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        let readers: Vec<_> = (0..4).map(|_| {
            let (app, done, reader) = (&app, &done, open_reader(&file).unwrap());
            s.spawn(move || {
                let (mut seen, mut n) = (std::collections::HashSet::new(), 0);
                while !done.load(Ordering::SeqCst) {
                    let ctx = app.ctx(Db::hold_reader(&reader));
                    let (tasks, rows) = (ctx.repo.as_ref().unwrap().tasks.len() as i64, ctx.db.count("SELECT COUNT(*) FROM tasks WHERE synthetic = 0 AND base_state != 'retired'", []).unwrap());
                    if tasks != rows { done.store(true, Ordering::SeqCst); panic!("{tasks} tasks with {rows} rows") }
                    seen.insert(tasks);
                    n += 1;
                }
                (seen.len(), n)
            })
        }).collect();
        for n in 0..60 {
            if done.load(Ordering::SeqCst) { break }
            let ctx = app.ctx(Db::hold(&writer));
            ctx.replacing(|ctx| import_repo(ctx, &format!("r{n}"), "u1", None, true)).unwrap();
            drop(ctx);
            std::thread::sleep(Duration::from_millis(2));
        }
        done.store(true, Ordering::SeqCst);
        for r in readers { assert_eq!(r.join().unwrap().0, 2, "both contents were seen") }
    });
}

/// The export reads at one moment and lets go of it before it writes files: the write-ahead log can be emptied meanwhile.
#[test]
fn an_export_keeps_no_transaction_open() {
    let env = Env::new();
    let tmp = Temp::new();
    let file = tmp.join("a.sqlite");
    let writer = open_db(Some(&file)).unwrap();
    let repo = env.app.content.read().repo.clone();
    import_repo(&env.app.ctx(Db::hold(&writer)), "startup", "system:import", repo, true).unwrap();
    let reader = open_reader(&file).unwrap();
    let ctx = env.app.ctx(Db::hold_reader(&reader)).deferring_throughput_audit(common::NOW);
    export_data(&ctx, &tmp.join("data"), 1000).unwrap();
    let db = Db::hold(&writer);
    db.set_meta("later", "1").unwrap();
    db.batch("PRAGMA busy_timeout = 0").unwrap();
    assert_eq!(db.get::<(i64, i64, i64)>("PRAGMA wal_checkpoint(TRUNCATE)", []).unwrap(), Some((0, 0, 0)));
    drop(ctx);
}
