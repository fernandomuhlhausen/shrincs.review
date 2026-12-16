//! The timers and the shutdown, on tokio's paused time. The cases are those of api/test/api-workers.test.ts, worker-diagnostics and
//! http-abort's "joins a disconnected handler".
use futures_util::{FutureExt, future::BoxFuture};
use parking_lot::Mutex;
use shrincs_api::{api_workers::{ApiWorkers, Fault, Hooks, Job, Jobs, Listener, Syncing, Work, start_api_workers}, http_client::Stop};
use std::{collections::VecDeque, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};
use tokio::{sync::Notify, task::JoinHandle};

type Events = Arc<Mutex<Vec<String>>>;

/// What the next passes do: their futures, then success.
#[derive(Clone, Default)]
struct Passes(Arc<Mutex<VecDeque<Work>>>);
impl Passes {
    fn then(self, w: Work) -> Passes {
        self.0.lock().push_back(w);
        self
    }
    /// A pass that ends when the test says so.
    fn held(&self) -> Arc<Notify> {
        let go = Arc::new(Notify::new());
        let g = go.clone();
        self.0.lock().push_back(async move { g.notified().await; Ok(()) }.boxed());
        go
    }
    fn job(&self, events: &Events, name: &str) -> Job {
        let (p, events, name) = (self.0.clone(), events.clone(), name.to_owned());
        Arc::new(move || { events.lock().push(name.clone()); p.lock().pop_front().unwrap_or_else(|| async { Ok(()) }.boxed()) })
    }
}
fn fails() -> Work { async { Err(Fault::Failure) }.boxed() }
fn panics() -> Work { async { panic!("private payload") }.boxed() }

/// An HTTP side that stops, goes idle and closes by force when the test says so.
struct Http {
    events: Events,
    stop: Passes,
    force: Passes,
    idle: Mutex<Option<Arc<Notify>>>,
    busy: AtomicBool,
}
impl Listener for Http {
    fn stop(&self) -> Work { self.stop.job(&self.events, "stop")() }
    fn force(&self) -> Work { self.force.job(&self.events, "force")() }
    fn idle(&self) -> BoxFuture<'static, ()> {
        if self.busy.load(Ordering::SeqCst) { return std::future::pending().boxed() }
        match self.idle.lock().take() { Some(n) => async move { n.notified().await }.boxed(), None => async {}.boxed() }
    }
}
struct Sync {
    events: Events,
    trigger: Mutex<VecDeque<Result<(), Fault>>>,
    drain: Passes,
}
impl Syncing for Sync {
    fn trigger(&self) -> Result<(), Fault> { self.events.lock().push("trigger".into()); self.trigger.lock().pop_front().unwrap_or(Ok(())) }
    fn stop(&self) { self.events.lock().push("sync.stop".into()); }
    fn drain(&self) -> Work { self.drain.job(&self.events, "drain")() }
}

/// Which workers a test runs, and what they do.
struct Run {
    events: Events,
    lines: Events,
    sweep: Passes,
    dispatch: Option<Passes>,
    resettle: Option<Passes>,
    sync: Option<Arc<Sync>>,
    export: Option<Passes>,
    reconcile: Option<Passes>,
    http: Arc<Http>,
    content_interval: Option<f64>,
}
impl Run {
    fn new() -> Run {
        let events = Events::default();
        let http = Http { events: events.clone(), stop: Passes::default(), force: Passes::default(), idle: Mutex::default(), busy: AtomicBool::new(false) };
        Run { events, lines: Events::default(), sweep: Passes::default(), dispatch: None, resettle: None, sync: None, export: None, reconcile: None, http: Arc::new(http), content_interval: None }
    }
    fn with_sync(mut self) -> Run {
        self.sync = Some(Arc::new(Sync { events: self.events.clone(), trigger: Mutex::default(), drain: Passes::default() }));
        self
    }
    async fn start(&self) -> (ApiWorkers, Hooks, Stop) {
        let (ends, stop, lines) = (Hooks::new(), Stop::default(), self.lines.clone());
        let hooks = ends.0.clone();
        let resettle = self.resettle.clone().map(|p| { let e = self.events.clone(); Arc::new(move |id: String| p.job(&e, &format!("resettle {id}"))()) as Arc<dyn Fn(String) -> Work + Send + std::marker::Sync> });
        let jobs = Jobs {
            sweep: self.sweep.job(&self.events, "sweep"), dispatch: self.dispatch.as_ref().map(|p| p.job(&self.events, "dispatch")), resettle,
            content_sync: self.sync.clone().map(|s| s as Arc<dyn Syncing>), content_interval_seconds: self.content_interval, export_data: self.export.as_ref().map(|p| p.job(&self.events, "export")),
            reconcile_prs: self.reconcile.as_ref().map(|p| p.job(&self.events, "reconcile")), reconcile_interval_seconds: Some(300.0), log: Arc::new(move |l| lines.lock().push(l.to_owned())),
        };
        let w = start_api_workers(jobs, self.http.clone(), ends, stop.clone());
        settle().await;
        (w, hooks, stop)
    }
    fn count(&self, name: &str) -> usize { self.events.lock().iter().filter(|e| *e == name).count() }
    fn events(&self) -> Vec<String> { self.events.lock().clone() }
    fn lines(&self) -> Vec<String> { self.lines.lock().clone() }
}
async fn settle() { for _ in 0..100 { tokio::task::yield_now().await } }
/// Moves the clock second by second, as each timer needs to run before the next one is set.
async fn advance(time: Duration) {
    let mut left = time;
    while !left.is_zero() {
        let step = left.min(Duration::from_secs(1));
        tokio::time::advance(step).await;
        settle().await;
        left -= step;
    }
}
async fn seconds(n: u64) { advance(Duration::from_secs(n)).await }
async fn ms(n: u64) { advance(Duration::from_millis(n)).await }
async fn shutdown(w: ApiWorkers) -> JoinHandle<bool> {
    let h = tokio::spawn(w.shutdown());
    settle().await;
    h
}

#[tokio::test(start_paused = true)]
async fn polls_content_at_once_delays_the_rest_and_stops_every_timer() {
    let mut r = Run::new().with_sync();
    r.export = Some(Passes::default());
    let (w, ..) = r.start().await;
    assert_eq!(r.events(), ["trigger"]);
    seconds(29).await;
    assert_eq!(r.count("sweep"), 0);
    seconds(1).await;
    assert_eq!((r.count("sweep"), r.count("trigger")), (1, 1));
    seconds(120).await;
    assert_eq!((r.count("trigger"), r.count("export")), (2, 0));
    seconds(750).await;
    assert_eq!(r.count("export"), 1);
    assert!(shutdown(w).await.await.unwrap());
    assert_eq!(r.events()[r.events().len() - 3..], ["sync.stop", "stop", "drain"]);
    seconds(900).await;
    assert_eq!((r.count("sweep"), r.count("trigger"), r.count("export")), (30, 7, 1));
}

#[tokio::test(start_paused = true)]
async fn busy_ticks_share_one_rerun() {
    let mut r = Run::new().with_sync();
    (r.dispatch, r.content_interval) = (Some(Passes::default()), Some(5.0));
    let go = r.dispatch.as_ref().unwrap().held();
    let _w = r.start().await;
    seconds(90).await;
    // The content interval is at least 30 s.
    assert_eq!((r.count("sweep"), r.count("trigger"), r.count("dispatch")), (3, 4, 1));
    go.notify_one();
    seconds(29).await;
    assert_eq!(r.count("dispatch"), 2);
    seconds(1).await;
    assert_eq!(r.count("dispatch"), 3);
}

#[tokio::test(start_paused = true)]
async fn results_dispatch_at_once_and_share_one_rerun_after_a_failure() {
    let mut r = Run::new();
    let go = Arc::new(Notify::new());
    let g = go.clone();
    r.dispatch = Some(Passes::default().then(async move { g.notified().await; Err(Fault::Failure) }.boxed()));
    let (_w, hooks, _) = r.start().await;
    hooks.on_result();
    settle().await;
    hooks.on_result();
    hooks.on_result();
    seconds(1).await;
    assert_eq!(r.count("dispatch"), 1);
    go.notify_one();
    settle().await;
    assert_eq!((r.count("dispatch"), r.count("sweep")), (2, 0));
    assert_eq!(r.lines(), ["ALERT auto-review-failed {\"stage\":\"dispatch\",\"error\":\"failure\"}"]);
}

#[tokio::test(start_paused = true)]
async fn resettles_two_seconds_after_the_first_result_with_the_latest_id() {
    let mut r = Run::new();
    r.resettle = Some(Passes::default().then(fails()));
    let (_w, hooks, _) = r.start().await;
    hooks.schedule_resettle("first");
    settle().await;
    ms(1999).await;
    hooks.schedule_resettle("latest");
    assert_eq!(r.events(), [""; 0]);
    ms(1).await;
    assert_eq!(r.events(), ["resettle latest"]);
    assert_eq!(r.lines(), ["ALERT auto-review-failed {\"stage\":\"resettle\",\"error\":\"failure\"}"]);
    // The permit that "latest" left must not shorten the next window.
    seconds(10).await;
    hooks.schedule_resettle("next");
    settle().await;
    ms(1999).await;
    assert_eq!(r.events().len(), 1);
    ms(1).await;
    assert_eq!(r.events(), ["resettle latest", "resettle next"]);
}

#[tokio::test(start_paused = true)]
async fn flushes_resettlement_around_the_http_stop_and_starts_no_dispatch() {
    let mut r = Run::new();
    (r.dispatch, r.resettle) = (Some(Passes::default()), Some(Passes::default()));
    let (w, hooks, _) = r.start().await;
    hooks.schedule_resettle("first");
    hooks.schedule_resettle("latest");
    seconds(1).await;
    let h = hooks.clone();
    r.http.stop.clone().then(async move { h.schedule_resettle("late"); h.on_result(); Ok(()) }.boxed());
    assert!(shutdown(w).await.await.unwrap());
    assert_eq!(r.events(), ["resettle latest", "stop", "resettle late"]);
}

#[tokio::test(start_paused = true)]
async fn reports_failures_without_their_text_and_goes_on() {
    let mut r = Run::new().with_sync();
    r.sweep = Passes::default().then(fails());
    r.dispatch = Some(Passes::default().then(panics()).then(fails()));
    r.export = Some(Passes::default().then(fails()));
    r.sync.as_ref().unwrap().trigger.lock().extend([Ok(()), Err(Fault::Failure)]);
    let _w = r.start().await;
    seconds(30 * 60).await;
    assert_eq!((r.count("sweep"), r.count("dispatch"), r.count("export"), r.count("trigger")), (60, 60, 2, 13));
    assert_eq!(r.lines(), [
        "ALERT api-worker-failed {\"stage\":\"sweep\",\"error\":\"failure\"}", "ALERT auto-review-failed {\"stage\":\"dispatch\",\"error\":\"defect\"}",
        "ALERT auto-review-failed {\"stage\":\"dispatch\",\"error\":\"failure\"}", "ALERT content-sync-failed {\"stage\":\"content-sync\",\"operation\":\"trigger\",\"error\":\"failure\"}",
        "ALERT api-worker-failed {\"stage\":\"export\",\"error\":\"failure\"}",
    ]);
}

#[tokio::test(start_paused = true)]
async fn waits_for_the_pass_under_way_and_not_for_a_second() {
    let mut r = Run::new();
    r.dispatch = Some(Passes::default());
    let go = r.dispatch.as_ref().unwrap().held();
    let (w, hooks, _) = r.start().await;
    hooks.on_result();
    settle().await;
    hooks.on_result(); // waits
    let end = shutdown(w).await;
    seconds(2).await;
    assert!(!end.is_finished());
    go.notify_one();
    assert!(end.await.unwrap());
    assert_eq!(r.count("dispatch"), 1);
    assert_eq!(r.lines(), [""; 0]);
}

/// Differs from TypeScript, where a sweep cannot be under way when the shutdown begins.
#[tokio::test(start_paused = true)]
async fn waits_for_a_sweep_under_way() {
    let r = Run::new();
    let go = r.sweep.held();
    let (w, ..) = r.start().await;
    seconds(30).await;
    let end = shutdown(w).await;
    seconds(4).await;
    assert!(!end.is_finished());
    go.notify_one();
    assert!(end.await.unwrap());
}

#[tokio::test(start_paused = true)]
async fn the_workers_have_five_seconds_of_their_own_after_a_stuck_request() {
    let mut r = Run::new().with_sync();
    r.dispatch = Some(Passes::default());
    let (dispatch, drain) = (r.dispatch.as_ref().unwrap().held(), r.sync.as_ref().unwrap().drain.held());
    r.http.busy.store(true, Ordering::SeqCst);
    let (w, hooks, _) = r.start().await;
    hooks.on_result();
    settle().await;
    let end = shutdown(w).await;
    seconds(7).await;
    assert_eq!(r.count("drain"), 0);
    seconds(1).await;
    assert_eq!((r.count("stop"), r.count("force"), r.count("drain")), (1, 0, 1));
    seconds(4).await;
    assert!(!end.is_finished());
    dispatch.notify_one();
    drain.notify_one();
    // The handler still runs: what it uses must stay.
    assert!(!end.await.unwrap());
    assert_eq!(r.lines(), ["ALERT api-shutdown-failed: http drain timed out"]);
}

#[tokio::test(start_paused = true)]
async fn the_worker_deadline_starts_after_http_and_retains_everything() {
    let r = Run::new().with_sync();
    let (http, _stuck) = (r.http.stop.held(), r.sync.as_ref().unwrap().drain.held());
    let (w, ..) = r.start().await;
    let end = shutdown(w).await;
    seconds(6).await;
    http.notify_one();
    settle().await;
    seconds(4).await;
    assert!(!end.is_finished());
    seconds(1).await;
    assert!(!end.await.unwrap());
    assert_eq!((r.count("force"), r.lines()), (0, vec!["ALERT api-shutdown-failed: worker drain timed out".to_owned()]));
}

#[tokio::test(start_paused = true)]
async fn forces_the_connections_closed_and_bounds_even_that() {
    let r = Run::new().with_sync();
    let (_stop, _force) = (r.http.stop.held(), r.http.force.held());
    let (w, ..) = r.start().await;
    let end = shutdown(w).await;
    seconds(7).await;
    assert_eq!(r.events()[1..], ["sync.stop", "stop"]);
    seconds(1).await;
    assert_eq!(r.events()[1..], ["sync.stop", "stop", "force"]);
    seconds(1).await;
    assert!(end.await.unwrap());
    assert_eq!(r.lines(), ["ALERT api-shutdown-failed: http drain timed out", "ALERT api-shutdown-failed: forced stop did not complete"]);
}

#[tokio::test(start_paused = true)]
async fn tells_stop_failures_from_timeouts_and_still_drains() {
    let mut r = Run::new().with_sync();
    r.resettle = Some(Passes::default().then(fails()));
    r.http.stop.clone().then(fails());
    r.http.force.clone().then(fails());
    r.sync.as_ref().unwrap().drain.clone().then(panics());
    let (w, hooks, _) = r.start().await;
    hooks.schedule_resettle("private request");
    shutdown(w).await.await.unwrap();
    assert_eq!(r.lines(), [
        "ALERT auto-review-failed {\"stage\":\"resettle\",\"error\":\"failure\"}", "ALERT api-shutdown-failed: http stop failed", "ALERT api-shutdown-failed: forced stop failed",
        "ALERT content-sync-failed {\"stage\":\"content-sync\",\"operation\":\"drain\",\"error\":\"defect\"}",
    ]);
}

#[tokio::test(start_paused = true)]
async fn a_handler_whose_client_is_gone_ends_before_content_drains() {
    let r = Run::new().with_sync();
    let handler = Arc::new(Notify::new());
    *r.http.idle.lock() = Some(handler.clone());
    let (w, ..) = r.start().await;
    let end = shutdown(w).await;
    seconds(1).await;
    assert_eq!((r.count("stop"), r.count("drain")), (1, 0));
    handler.notify_one();
    assert!(end.await.unwrap());
    assert_eq!((r.count("drain"), r.lines()), (1, vec![]));
}

#[tokio::test(start_paused = true)]
async fn checks_pull_requests_one_pass_at_a_time() {
    let mut r = Run::new();
    r.reconcile = Some(Passes::default());
    let go = r.reconcile.as_ref().unwrap().held();
    let (_w, _, stop) = r.start().await;
    seconds(299).await;
    assert_eq!(r.count("reconcile"), 0);
    seconds(1).await;
    assert_eq!(r.count("reconcile"), 1);
    seconds(20 * 60).await;
    assert_eq!(r.count("reconcile"), 1);
    go.notify_one();
    settle().await;
    seconds(299).await;
    assert_eq!(r.count("reconcile"), 1);
    seconds(2).await;
    assert_eq!(r.count("reconcile"), 2);
    stop.stop();
    seconds(600).await;
    assert_eq!(r.count("reconcile"), 2);
}

/// A sweep of 70 s: the next one follows at once, on the old beat, and the missed one is not made up for.
#[tokio::test(start_paused = true)]
async fn a_slow_pass_keeps_the_beat() {
    let r = Run::new();
    r.sweep.clone().then(async { tokio::time::sleep(Duration::from_secs(70)).await; Ok(()) }.boxed());
    let _w = r.start().await;
    seconds(99).await;
    assert_eq!(r.count("sweep"), 1);
    seconds(1).await;
    assert_eq!(r.count("sweep"), 2);
    seconds(19).await;
    assert_eq!(r.count("sweep"), 2);
    seconds(1).await;
    assert_eq!(r.count("sweep"), 3);
}
