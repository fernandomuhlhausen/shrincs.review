//! The timers of the API and its shutdown. Mirrors api/src/api-workers.ts.
//!
//! The jobs are futures, so the tests run them on tokio's paused time as TypeScript's run on a `TestClock`. The server's own jobs
//! (server.rs) work on blocking threads.
use crate::{contentsync::Log, http_client::Stop, js};
use futures_util::{FutureExt, future::{BoxFuture, join_all}};
use parking_lot::Mutex;
use serde_json::json;
use std::{future::ready, panic::AssertUnwindSafe, sync::Arc, time::Duration};
use tokio::{sync::{Notify, mpsc}, task::JoinHandle, time::{Instant, sleep_until, timeout}};

/// How a pass ended badly. What went wrong is never shown: it can hold stored data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    Failure,
    /// A panic.
    Defect,
}
pub type Work = BoxFuture<'static, Result<(), Fault>>;
pub type Job = Arc<dyn Fn() -> Work + Send + Sync>;

/// The HTTP side.
pub trait Listener: Send + Sync {
    /// Takes no more connections and ends when the open ones have their answers.
    fn stop(&self) -> Work;
    /// Closes every connection at once.
    fn force(&self) -> Work;
    /// Ends when no handler runs any more. A handler outlives its connection when the client goes away.
    fn idle(&self) -> BoxFuture<'static, ()>;
}

/// The part of `ContentSync` the workers use.
pub trait Syncing: Send + Sync {
    fn trigger(&self) -> Result<(), Fault>;
    fn stop(&self);
    fn drain(&self) -> Work;
}

/// What the rest of the API tells the workers. Never blocks: `autoreview` calls these while it holds the writer.
#[derive(Clone)]
pub struct Hooks(Arc<Signals>);
struct Signals {
    /// One pending rerun: results and ticks share it.
    kick: mpsc::Sender<()>,
    /// Only the latest request ID survives until the flush.
    resettle: Mutex<Option<String>>,
    scheduled: Notify,
}
impl Hooks {
    /// The hooks and the end that `start_api_workers` listens to.
    pub fn new() -> (Hooks, Kicks) {
        let (kick, kicks) = mpsc::channel(1);
        (Hooks(Arc::new(Signals { kick, resettle: Mutex::default(), scheduled: Notify::new() })), Kicks(kicks))
    }
    /// A job finished: dispatch the next ones now.
    pub fn on_result(&self) {
        let _ = self.0.kick.try_send(());
    }
    /// Settle the ledger again, soon and once for many results.
    pub fn schedule_resettle(&self, request_id: &str) {
        *self.0.resettle.lock() = Some(request_id.to_owned());
        self.0.scheduled.notify_one();
    }
}
pub struct Kicks(mpsc::Receiver<()>);

pub struct Jobs {
    pub sweep: Job,
    pub dispatch: Option<Job>,
    pub resettle: Option<Arc<dyn Fn(String) -> Work + Send + Sync>>,
    pub content_sync: Option<Arc<dyn Syncing>>,
    /// Default 150, at least 30.
    pub content_interval_seconds: Option<f64>,
    pub export_data: Option<Job>,
    /// Check recorded-open pull requests against GitHub (pr_reconcile.rs). Ends when the pass is over.
    pub reconcile_prs: Option<Job>,
    /// Default 300, at least 30.
    pub reconcile_interval_seconds: Option<f64>,
    pub log: Log,
}

const HTTP_DRAIN: Duration = Duration::from_secs(8);
const WORKER_DRAIN: Duration = Duration::from_secs(5);
const FORCED_STOP: Duration = Duration::from_secs(1);

/// Runs one pass and reports how it failed. The host matches the start of the line.
async fn monitor(log: &Log, stage: &str, operation: Option<&str>, work: impl FnOnce() -> Work) {
    let out = AssertUnwindSafe(async { work().await }).catch_unwind().await.unwrap_or(Err(Fault::Defect));
    let Err(fault) = out else { return };
    let marker = match stage { "dispatch" | "resettle" => "auto-review-failed", "content-sync" => "content-sync-failed", _ => "api-worker-failed" };
    let mut detail = json!({ "stage": stage });
    if let Some(o) = operation {
        detail["operation"] = o.into();
    }
    detail["error"] = (if fault == Fault::Failure { "failure" } else { "defect" }).into();
    log(&format!("ALERT {marker} {}", js::stringify(&detail)));
}

/// Waits, unless the server stops first.
async fn pause(stop: &Stop, until: Instant) -> bool {
    tokio::select! { biased; () = stop.wait() => false, () = sleep_until(until) => true }
}

/// Starts a pass at every whole interval from now. A pass that takes longer than one is followed by the next at once, and passes
/// that were missed are not made up for.
fn every(stop: Stop, interval: Duration, pass: impl Fn() -> BoxFuture<'static, ()> + Send + 'static) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut due = Instant::now() + interval;
        while pause(&stop, due).await {
            pass().await;
            let now = Instant::now();
            due += interval;
            if due < now {
                let behind = (now - due).as_nanos() / interval.as_nanos().max(1);
                due += interval * u32::try_from(behind).unwrap_or(u32::MAX);
            }
        }
    })
}

fn seconds(given: Option<f64>, default: f64) -> Duration {
    Duration::from_secs_f64(given.filter(|s| s.is_finite()).map_or(default, |s| s.clamp(30.0, 1e9)))
}

pub struct ApiWorkers {
    stop: Stop,
    hooks: Hooks,
    listener: Arc<dyn Listener>,
    content_sync: Option<Arc<dyn Syncing>>,
    resettle: Option<Arc<dyn Fn(String) -> Work + Send + Sync>>,
    tasks: Vec<JoinHandle<()>>,
    log: Log,
}

/// Starts every timer. `stop` begins the shutdown; `ApiWorkers::shutdown` carries it out.
pub fn start_api_workers(jobs: Jobs, listener: Arc<dyn Listener>, (hooks, mut kicks): (Hooks, Kicks), stop: Stop) -> ApiWorkers {
    let log = jobs.log.clone();
    let mut tasks = vec![];
    // One consumer serializes dispatch.
    if let Some(dispatch) = jobs.dispatch.clone() {
        let (stop, log) = (stop.clone(), log.clone());
        tasks.push(tokio::spawn(async move {
            // The stop comes first, also when a result arrives with it: a pass starts paid reviews.
            while tokio::select! { biased; () = stop.wait() => false, k = kicks.0.recv() => k.is_some() } {
                monitor(&log, "dispatch", None, || dispatch()).await;
            }
        }));
    }
    // The window starts with the first result.
    if let Some(resettle) = jobs.resettle.clone() {
        let (stop, log, hooks) = (stop.clone(), log.clone(), hooks.clone());
        tasks.push(tokio::spawn(async move {
            loop {
                tokio::select! { biased; () = stop.wait() => return, () = hooks.0.scheduled.notified() => {} }
                // A permit of a result that the last flush took already.
                if hooks.0.resettle.lock().is_none() {
                    continue;
                }
                if !pause(&stop, Instant::now() + Duration::from_secs(2)).await {
                    return;
                }
                flush(&log, &hooks, &resettle).await;
            }
        }));
    }
    // Dispatch also expires stalled reviews, even when lease maintenance fails.
    let (sweep, l, kick, dispatches) = (jobs.sweep, log.clone(), hooks.clone(), jobs.dispatch.is_some());
    tasks.push(every(stop.clone(), Duration::from_secs(30), move || {
        let (sweep, log, kick) = (sweep.clone(), l.clone(), kick.clone());
        async move {
            monitor(&log, "sweep", None, || sweep()).await;
            if dispatches {
                kick.on_result();
            }
        }.boxed()
    }));
    if let Some(sync) = jobs.content_sync.clone() {
        let l = log.clone();
        let poll = move || {
            let (sync, log) = (sync.clone(), l.clone());
            async move { monitor(&log, "content-sync", Some("trigger"), || ready(sync.trigger()).boxed()).await }.boxed()
        };
        tasks.push(tokio::spawn(poll()));
        tasks.push(every(stop.clone(), seconds(jobs.content_interval_seconds, 150.0), poll));
    }
    if let Some(export) = jobs.export_data {
        let l = log.clone();
        tasks.push(every(stop.clone(), Duration::from_secs(15 * 60), move || {
            let (export, log) = (export.clone(), l.clone());
            async move { monitor(&log, "export", None, || export()).await }.boxed()
        }));
    }
    if let Some(reconcile) = jobs.reconcile_prs {
        // One pass at a time: the first starts an interval after start, the next an interval after the last one ended.
        let (stop, log, interval) = (stop.clone(), log.clone(), seconds(jobs.reconcile_interval_seconds, 300.0));
        tasks.push(tokio::spawn(async move {
            while pause(&stop, Instant::now() + interval).await {
                monitor(&log, "pr-reconcile", None, || reconcile()).await;
            }
        }));
    }
    ApiWorkers { stop, hooks, listener, content_sync: jobs.content_sync, resettle: jobs.resettle, tasks, log }
}

async fn flush(log: &Log, hooks: &Hooks, resettle: &Arc<dyn Fn(String) -> Work + Send + Sync>) {
    let id = hooks.0.resettle.lock().take();
    if let Some(id) = id {
        monitor(log, "resettle", None, || resettle(id)).await;
    }
}

impl ApiWorkers {
    async fn flush(&self) {
        if let Some(resettle) = &self.resettle {
            // It needs the writer, which an import can hold for long. The ledger is settled again at the next start.
            let _ = timeout(WORKER_DRAIN, flush(&self.log, &self.hooks, resettle)).await;
        }
    }

    /// Stops the timers, drains HTTP, then the jobs under way. False when something still runs: then the app and the database must
    /// stay open until the process ends.
    pub async fn shutdown(self) -> bool {
        let log = |line: &str| (self.log)(line);
        // Cuts what has not written yet: bodies still arriving and calls to GitHub. Writes run to their end, and clients retry
        // with idempotency keys, so an early 503 is safe and keeps deploys well under the shutdown budget.
        self.stop.stop();
        if let Some(sync) = &self.content_sync {
            sync.stop();
        }
        self.flush().await;
        let mut http_stopped = false;
        let drained = timeout(HTTP_DRAIN, async {
            self.listener.stop().await?;
            http_stopped = true;
            self.listener.idle().await;
            Ok::<(), Fault>(())
        }).await;
        match drained {
            Ok(Ok(())) => {}
            failed => {
                log(if failed.is_err() { "ALERT api-shutdown-failed: http drain timed out" } else { "ALERT api-shutdown-failed: http stop failed" });
                if !http_stopped {
                    match timeout(FORCED_STOP, self.listener.force()).await {
                        Ok(Ok(())) => {}
                        Ok(Err(_)) => log("ALERT api-shutdown-failed: forced stop failed"),
                        Err(_) => log("ALERT api-shutdown-failed: forced stop did not complete"),
                    }
                }
            }
        }
        // Queued reviews are durable; only wait for the passes under way.
        let (tasks, aborts): (Vec<_>, Vec<_>) = { let aborts = self.tasks.iter().map(JoinHandle::abort_handle).collect::<Vec<_>>(); (self.tasks, aborts) };
        let drain = async {
            if let Some(sync) = &self.content_sync {
                monitor(&self.log, "content-sync", Some("drain"), || sync.drain()).await;
            }
        };
        let joined = timeout(WORKER_DRAIN, async { tokio::join!(join_all(tasks), drain) }).await.is_ok();
        if !joined {
            log("ALERT api-shutdown-failed: worker drain timed out");
            aborts.iter().for_each(tokio::task::AbortHandle::abort);
        }
        if let Some(resettle) = &self.resettle {
            let _ = timeout(WORKER_DRAIN, flush(&self.log, &self.hooks, resettle)).await;
        }
        // A handler that the HTTP deadline left running.
        joined && self.listener.idle().now_or_never().is_some()
    }
}
