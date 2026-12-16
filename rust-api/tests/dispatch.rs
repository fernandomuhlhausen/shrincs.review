//! Auto-review dispatch while something else happens during the outbound call. The traces hold neither the moment of such an
//! event nor an error whose fields cannot be read, so these cases are in `UNPLAYABLE` of the replay. They mirror the tests of
//! the same names in api/test/auto-review.test.ts and api/test/server-lifecycle.test.ts.
use serde_json::{Value, json};
use shrincs_api::{
    autoreview::{Dispatched, apply_result, dispatch}, checker::loader,
    context::{ApiConfig, ApiSecrets, App, CallError, Content, Ctx, DiskLoader, Flags, Host, Outbound}, db::{Db, Shared, open_db},
};
use std::{path::Path, sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, AtomicUsize, Ordering}}};

const NOW: i64 = 1_765_368_000_000;

struct Clock(AtomicUsize);
impl Host for Clock {
    fn now(&self) -> i64 { NOW }
    fn random(&self) -> f64 { 0.0 }
    fn random_bytes(&self, n: usize) -> Vec<u8> {
        let i = self.0.fetch_add(1, Ordering::Relaxed) as u64;
        i.to_be_bytes().into_iter().cycle().take(n).collect()
    }
}

type Invoke = dyn Fn(&Env, &Value) -> Result<(), Value> + Send + Sync;

/// The reviewer: notes the job and answers with `invoke`.
struct Reviewer {
    env: Arc<OnceLock<Env>>,
    invoke: Box<Invoke>,
}
impl Outbound for Reviewer {
    fn call(&self, dep: &str, function: &str, args: &[Value]) -> Result<Value, CallError> {
        assert_eq!(dep, "autoReview");
        let env = self.env.get().unwrap();
        if function == "log" {
            env.log.lock().unwrap().push(args[0].as_str().unwrap().to_owned());
            return Ok(Value::Null);
        }
        assert_eq!(function, "invoke");
        env.invoked.lock().unwrap().push(args[1]["job_id"].as_str().unwrap().to_owned());
        (self.invoke)(env, &args[1]).map(|()| Value::Null).map_err(CallError::Other)
    }
}

#[derive(Clone)]
struct Env {
    app: Arc<App>,
    db: Shared,
    invoked: Arc<Mutex<Vec<String>>>,
    log: Arc<Mutex<Vec<String>>>,
}

impl Env {
    /// Three versions of one finding wait for a review.
    fn new(invoke: Box<Invoke>) -> Env {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let root = checkout.join("api/test/fixtures/repo");
        let repo = loader::load_repo(&root).unwrap();
        let finding = repo.findings[0].finding.id().to_owned();
        let content = Content {
            policy: loader::load_policy(checkout).unwrap().into(), governance: loader::load_governance(&root).unwrap().into(), repo: Some(repo.into()),
            repo_root: root.to_str().unwrap().into(),
        };
        let cell = Arc::new(OnceLock::new());
        let flags = Flags { auto_review: Some(json!({ "functionName": "reviewer", "model": "m" })), ..Flags::default() };
        let outbound = Reviewer { env: cell.clone(), invoke };
        let app = App::new(Box::new(Clock(AtomicUsize::new(0))), Box::new(outbound), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets::default(), flags, content);
        let env = Env { app: Arc::new(app), db: open_db(None).unwrap(), invoked: Arc::default(), log: Arc::default() };
        assert!(cell.set(env.clone()).is_ok());
        for i in 0..3 {
            env.ctx().db.run(
                "INSERT INTO auto_review_jobs (id, kind, object, content_hash, state, created_at, updated_at) VALUES (?, 'finding', ?, ?, 'queued', ?, ?)",
                [&format!("ARJ-{i}"), &finding, &format!("h{i}"), "2025-12-10T00:00:00.000Z", "2025-12-10T00:00:00.000Z"],
            ).unwrap();
        }
        env
    }
    fn ctx(&self) -> Ctx {
        self.app.ctx(Db::hold(&self.db))
    }
    fn pass(&self, stopped: &dyn Fn() -> bool) -> Dispatched {
        dispatch(&self.ctx(), stopped).unwrap_or_else(|_| panic!("the pass failed"))
    }
    /// `(id, state, reserved, actual, attempts)`.
    fn jobs(&self) -> Vec<(String, String, i64, i64, i64)> {
        self.ctx().db.all("SELECT id, state, reserved_micros, actual_micros, attempts FROM auto_review_jobs ORDER BY id", []).unwrap()
    }
}

fn job(id: &str, state: &str, reserved: i64, actual: i64, attempts: i64) -> (String, String, i64, i64, i64) {
    (id.into(), state.into(), reserved, actual, attempts)
}

#[test]
fn overlapping_sweeps_cannot_invoke_the_same_queued_row_twice() {
    let inner = Arc::new(Mutex::new(None));
    let seen = inner.clone();
    let env = Env::new(Box::new(move |env, payload| {
        if payload["job_id"] == "ARJ-0" {
            let pass = env.pass(&|| false);
            *seen.lock().unwrap() = Some(pass);
        }
        Ok(())
    }));
    let outer = env.pass(&|| false);
    assert_eq!(outer.dispatched, ["ARJ-0"]);
    assert_eq!(inner.lock().unwrap().as_ref().unwrap().dispatched, ["ARJ-1", "ARJ-2"]);
    assert_eq!(*env.invoked.lock().unwrap(), ["ARJ-0", "ARJ-1", "ARJ-2"]);
    assert!(env.jobs().iter().all(|j| j.1 == "dispatched" && j.2 == 2_000_000 && j.4 == 1));
}

#[test]
fn accounts_for_the_current_invoke_on_shutdown_without_reserving_the_next_queued_item() {
    let stopped = Arc::new(AtomicBool::new(false));
    let stop = stopped.clone();
    let env = Env::new(Box::new(move |_, _| {
        stop.store(true, Ordering::Relaxed);
        Ok(())
    }));
    assert_eq!(env.pass(&|| stopped.load(Ordering::Relaxed)).dispatched, ["ARJ-0"]);
    assert_eq!(env.jobs(), [job("ARJ-0", "dispatched", 2_000_000, 0, 1), job("ARJ-1", "queued", 0, 0, 0), job("ARJ-2", "queued", 0, 0, 0)]);
}

#[test]
fn an_early_result_survives_a_late_invoke_error() {
    // The last two are a transient and a permanent rejection: the pass would release or fail a job that still waits.
    for error in [
        json!({ "name": "Error", "message": "service busy" }), json!({ "name": "Error", "message": "413 RequestEntityTooLarge" }),
        json!({ "name": "TooManyRequestsException", "message": "m" }), json!({ "name": "ValidationException", "message": "m" }),
    ] {
        let env = Env::new(Box::new(move |env, payload| {
            let event = json!({ "job_id": payload["job_id"], "ok": false, "error": "settled", "cost_micros": 42 });
            apply_result(&env.ctx(), event.as_object().unwrap(), "first").unwrap_or_else(|_| panic!("the result was refused"));
            Err(error.clone())
        }));
        assert!(env.pass(&|| false).dispatched.is_empty());
        let invoked = env.invoked.lock().unwrap().len();
        for (i, j) in env.jobs().iter().enumerate() {
            let id = format!("ARJ-{i}");
            assert_eq!(*j, if i < invoked { job(&id, "auto-review-failed", 2_000_000, 42, 1) } else { job(&id, "queued", 0, 0, 0) });
        }
        // One entry for the result, and none for the error that came after it.
        assert_eq!(env.ctx().db.count("SELECT COUNT(*) FROM audit WHERE op = 'auto-review.fail'", []).unwrap(), invoked as i64);
    }
}

/// A client that cannot read an error's fields says so by leaving out `message` (see `CallError::Other`).
#[test]
fn holds_the_reservation_for_an_unreadable_invoke_rejection() {
    for error in [json!({}), json!({ "name": "TooManyRequestsException" }), json!({ "message": 5 }), Value::Null] {
        let env = Env::new(Box::new(move |_, _| Err(error.clone())));
        assert!(env.pass(&|| false).dispatched.is_empty());
        assert_eq!(*env.invoked.lock().unwrap(), ["ARJ-0"]);
        assert_eq!(env.jobs()[0], job("ARJ-0", "dispatched", 2_000_000, 0, 1));
        assert!(env.log.lock().unwrap()[0].ends_with("\"stage\":\"invoke\",\"kind\":\"uncertain\"}"));
    }
}
