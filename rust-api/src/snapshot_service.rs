//! Cache in front of the snapshot build: one build at a time, and no request waits for a rebuild while a recent enough body
//! exists. Mirrors api/src/snapshot-service.ts, `snapshotResponse` of api/src/app.ts and the snapshot job of api/src/read-worker.ts.
//!
//! TypeScript builds in a worker thread over a read-only connection. Here a thread builds over one of the readers. What the
//! build finds missing in the audit log is written afterwards, over the writer.
use crate::{app::share_large_body, context::{App, Ctx}, db::Db, http_boundary::{Reply, log_failure}, js::{self, Ms}, latch::Latch, people::record_throughput_changes, snapshot::build_snapshot, util::Res};
use flate2::{Compression, write::GzEncoder};
use parking_lot::{Condvar, Mutex};
use std::{io::Write, sync::{Arc, OnceLock}, time::Duration};

/// A body is refreshed once it is this old, as with the in-process cache (REQ-604).
pub const TTL: Ms = 15_000;
/// A body older than this is not served while a build can still replace it. The site build accepts up to 5 minutes.
const MAX_STALE: Ms = 60_000;
const RETRY: Ms = 5_000;

pub struct BuiltSnapshot {
    raw: Arc<[u8]>,
    gzip: Arc<[u8]>,
    built_at: Ms,
}

#[derive(Default)]
struct State {
    good: Option<Arc<BuiltSnapshot>>,
    /// Set while a build runs; opened at its end.
    building: Option<Arc<Latch>>,
    retry_at: Ms,
    /// The server closes the database: no build begins, and one that runs writes nothing.
    stopping: bool,
    /// A build has the writer, or waits for it.
    writing: bool,
}

type Open = Box<dyn Fn() -> Db + Send + Sync>;

/// How long the shutdown waits for a build that has the writer.
const LAST_WRITE: Duration = Duration::from_secs(5);

/// What a build is about to do. Tests hold it up there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Read,
    Compress,
}

pub enum Look {
    Body(Arc<BuiltSnapshot>),
    /// The build that runs, and the body there is meanwhile: too old, but better than none.
    Building(Arc<Latch>, Option<Arc<BuiltSnapshot>>),
    /// There is nothing to serve and building it failed.
    Failed,
}

pub struct SnapshotService {
    state: Mutex<State>,
    written: Condvar,
    pub stage: OnceLock<Box<dyn Fn(Stage) + Send + Sync>>,
    /// A read-only connection for a build.
    pub reader: Open,
    pub writer: Open,
}

impl SnapshotService {
    pub fn new(reader: Open, writer: Open) -> SnapshotService {
        SnapshotService { state: Mutex::default(), written: Condvar::new(), stage: OnceLock::new(), reader, writer }
    }

    /// The current body, or what to wait for. Never waits itself. `waited`: the caller has waited for a build.
    pub fn look(app: &Arc<App>, waited: bool) -> Look {
        let Some(service) = app.snapshots.get() else { return Look::Failed };
        let now = app.host.now();
        let mut s = service.state.lock();
        if let Some(good) = s.good.clone() {
            let age = now - good.built_at;
            if age < TTL || (now < s.retry_at && s.building.is_none()) {
                return Look::Body(good);
            }
            service.refresh(app, &mut s, now);
            if age < MAX_STALE || waited {
                return Look::Body(good);
            }
        } else if !waited || s.building.is_some() {
            service.refresh(app, &mut s, now);
        }
        match (&s.building, &s.good) {
            (Some(latch), good) => Look::Building(latch.clone(), good.clone()),
            (None, Some(good)) => Look::Body(good.clone()),
            (None, None) => Look::Failed,
        }
    }

    /// Before the writer closes. A build that only reads or compresses goes on and is thrown away; what it found missing in the audit
    /// log, the next build finds again.
    pub fn stop(&self) {
        let mut s = self.state.lock();
        s.stopping = true;
        let _ = self.written.wait_while_for(&mut s, |s| s.writing, LAST_WRITE);
    }

    pub fn is_building(&self) -> bool {
        self.state.lock().building.is_some()
    }

    fn at(&self, stage: Stage) {
        if let Some(f) = self.stage.get() {
            f(stage);
        }
    }

    /// Runs `write` unless the server closes the database.
    pub fn while_open(&self, write: impl FnOnce()) {
        struct Writing<'a>(&'a SnapshotService);
        impl Drop for Writing<'_> {
            fn drop(&mut self) {
                self.0.state.lock().writing = false;
                self.0.written.notify_all();
            }
        }
        {
            let mut s = self.state.lock();
            if s.stopping {
                return;
            }
            s.writing = true;
        }
        let _writing = Writing(self);
        write();
    }

    fn refresh(&self, app: &Arc<App>, s: &mut State, now: Ms) {
        if s.building.is_some() || s.stopping {
            return;
        }
        let latch = Arc::new(Latch::default());
        s.building = Some(latch.clone());
        let app = app.clone();
        // Nested JSON needs more stack than the default.
        let started = std::thread::Builder::new().name("snapshot".into()).stack_size(16 << 20).spawn(move || {
            let Some(service) = app.snapshots.get() else { return };
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(&app, service, now)));
            let mut s = service.state.lock();
            match out {
                Ok(Ok(body)) => s.good = Some(Arc::new(body)),
                failed => {
                    s.retry_at = app.host.now() + RETRY;
                    eprintln!("ALERT api-worker-failed {{\"stage\":\"read-snapshot\"}} {}", failed.err().map_or("build failed", |_| "panic"));
                }
            }
            s.building = None;
            latch.open();
        });
        if started.is_err() {
            (s.building, s.retry_at) = (None, now + RETRY);
        }
    }
}

fn build(app: &Arc<App>, service: &SnapshotService, now: Ms) -> Res<BuiltSnapshot> {
    service.at(Stage::Read);
    let ctx = app.ctx((service.reader)()).deferring_throughput_audit(now);
    // Every table is read from the same committed state: that of the content. The server's readers begin that way; the replay gives
    // an ordinary connection.
    let alone = !ctx.db.is_reader();
    if alone {
        ctx.db.batch("BEGIN")?;
    }
    let out = build_snapshot(&ctx, 500, false);
    if alone {
        ctx.db.batch("COMMIT")?;
    }
    let raw = js::Utf8::into_utf8(js::stringify(&out?));
    let people = ctx.deferred_throughput();
    drop(ctx);
    service.at(Stage::Compress);
    let mut gz = GzEncoder::new(Vec::with_capacity(raw.len() / 6), Compression::new(4));
    let gzip = gz.write_all(&raw).and_then(|()| gz.finish()).map_err(|e| crate::util::Error::Internal(format!("gzip: {e}")))?;
    if !people.is_empty() {
        // The next read that sees the change reports it again.
        service.while_open(|| if let Err(e) = record_throughput_changes(&app.ctx((service.writer)()), &people) {
            if let crate::util::Error::Internal(text) = &e { log_failure("snapshot", text) }
        });
    }
    Ok(BuiltSnapshot { raw: raw.into(), gzip: gzip.into(), built_at: now })
}

/// `snapshotResponse`
pub fn reply(s: &BuiltSnapshot, accept_encoding: Option<&str>, now: Ms) -> Reply {
    let gzip = accepts_gzip(accept_encoding.unwrap_or(""));
    let max_age = (TTL - (now - s.built_at)).div_euclid(1000).max(0);
    let r = Reply { body: if gzip { s.gzip.clone() } else { s.raw.clone() }, ..Reply::new(200, "application/json", "") }
        .header("cache-control", format!("public, max-age={max_age}")).header("vary", "Accept-Encoding");
    share_large_body(if gzip { r.header("content-encoding", "gzip") } else { r })
}

/// Whether an Accept-Encoding header allows gzip.
fn accepts_gzip(header: &str) -> bool {
    let mut any = false;
    for part in header.split(',') {
        let part = part.to_lowercase();
        let mut words = part.split(';').map(js::trim);
        let coding = words.next().unwrap_or("");
        let q = words.find_map(|p| p.strip_prefix("q=").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit() || b == b'.')));
        let ok = q.is_none_or(|q| js::to_number(q) > 0.0);
        match coding { "gzip" => return ok, "*" => any = ok, _ => {} }
    }
    any
}

/// A context over the writer, to build without the service after it failed.
pub fn writer_ctx(ctx: &Ctx) -> Option<Ctx> {
    Some(ctx.app.ctx((ctx.app.snapshots.get()?.writer)()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::Stopped, checker::loader, context::{CallError, Content, DiskLoader, Host, Outbound}, db::{open_db, open_reader}, http_boundary::RawRequest};
    use serde_json::Value;
    use std::sync::atomic::{AtomicI64, Ordering::SeqCst};

    /// A build that does not end in time: the last good body if there is one, else 503 with the time to ask again.
    #[test]
    fn waited_out() {
        static NOW: AtomicI64 = AtomicI64::new(1_797_300_000_000);
        struct Nothing;
        impl Host for Nothing {
            fn now(&self) -> i64 { NOW.load(SeqCst) }
            fn random(&self) -> f64 { 0.0 }
            fn random_bytes(&self, n: usize) -> Vec<u8> { vec![0; n] }
        }
        impl Outbound for Nothing {
            fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { unreachable!() }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let content = Content { policy: loader::load_policy(root).unwrap().into(), governance: loader::load_governance(root).unwrap().into(), repo: None, repo_root: "".into() };
        let app = Arc::new(App::new(Box::new(Nothing), Box::new(Nothing), Box::new(DiskLoader), Default::default(), Default::default(), Default::default(), content));
        let file = std::env::temp_dir().join(format!("shrincs-waited-{}", std::process::id()));
        let _writer = open_db(Some(&file)).unwrap();
        let (own, reader) = (open_reader(&file).unwrap(), open_reader(&file).unwrap());
        let service = SnapshotService::new(Box::new(move || Db::hold_reader(&own)), Box::new(|| unreachable!()));
        assert!(app.snapshots.set(service).is_ok());
        let service = app.snapshots.get().unwrap();
        let running = Arc::new(Latch::default());
        service.state.lock().building = Some(running.clone());
        let ask = |n: u8| {
            let raw = RawRequest { method: "GET".into(), path: "/api/v1/snapshot".into(), query: String::new(), headers: vec![("x-forwarded-for".into(), format!("10.0.0.{n}"))], body: vec![] };
            let Ok(call) = app.begin(app.route("GET", "/api/v1/snapshot"), raw) else { panic!("a route") };
            app.read(call, false, Db::hold_reader(&reader))
        };
        let Err(Stopped::Wait(again, latch)) = ask(1) else { panic!("it has to wait") };
        assert!(Arc::ptr_eq(&latch, &running) && !reader.is_locked());
        let Ok(r) = app.read(again, true, Db::hold_reader(&reader)) else { panic!("an answer") };
        assert_eq!((r.status, r.headers.iter().find(|h| h.0 == "retry-after").map(|h| h.1.as_str())), (503, Some("5")));
        service.state.lock().good = Some(Arc::new(BuiltSnapshot { raw: (*b"old").into(), gzip: (*b"zip").into(), built_at: NOW.load(SeqCst) - MAX_STALE }));
        let Err(Stopped::Wait(again, _)) = ask(2) else { panic!("too old to be served at once") };
        let Ok(r) = app.read(again, true, Db::hold_reader(&reader)) else { panic!("an answer") };
        assert_eq!((r.status, &*r.body), (200, &b"old"[..]));
        for end in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{end}", file.display())); }
    }

    #[test]
    fn encodings() {
        for (h, want) in [("", false), ("br, gzip", true), ("GZIP;q=0", false), ("gzip;q=0.1", true), ("*", true), ("*;q=0, gzip", true), ("*, gzip;q=0.0", false), ("gzip; x=1; q=0", false), ("gzip;q=.", false), ("br", false)] {
            assert_eq!(accepts_gzip(h), want, "{h}");
        }
    }
}
