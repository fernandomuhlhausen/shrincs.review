//! The server: startup, the clients behind `Outbound`, the HTTP listener, the jobs of the workers and the shutdown. Mirrors
//! api/src/server.ts and api/src/server-runtime.ts.
//!
//! # Threads and limits
//!
//! Handlers are synchronous and run on blocking threads. What waits there waits on a thread, so each kind of request has a limit
//! of its own, and above it requests wait without a thread and without a connection to the database:
//!
//! | What | Limit | Above it |
//! |---|---|---|
//! | Open connections | `MAX_CONNECTIONS` (800) | wait in the listen queue |
//! | Reads | one per reader connection | wait |
//! | Reads that wait for an answer another request makes | no reader and no thread, 20 s | the last good snapshot, or 503 with `Retry-After` |
//! | Writes, from their admission to the answer | by class, in all 3 of 4 connections (turns.rs) | 503 with `Retry-After` |
//! | Writes of the class that can call GitHub, with a thread | `WRITES` (128) | wait in that queue |
//! | Request body | 512 KiB on `/internal`, the mission and MCP, else 64 KiB; each handler has its own | 413 |
//! | Headers | 16 KiB, 30 s | 431, or the connection closes |
//! | A connection on which nothing moves | 30 s | it closes, and a request that still waits is dropped |
//!
//! A write that waits for an import or for GitHub can never keep a read from a thread, and all of them together leave a quarter of
//! the connections to the reads. A read that turns out to write (`Lane::Try`) takes its turn among the writes. `/healthz` has a
//! connection of its own.
use crate::{
    api_config::Settings, api_workers::{Fault, Hooks, Job, Jobs, Listener, Syncing, Work, start_api_workers}, app::{self, Call, Lane, Stopped, refusal}, autoreview, aws::{Lambda, system_now}, checker::loader,
    contentsync::{ContentSync, ContentSyncOptions, GitHubContentFetcher, LoadRepo, Log}, context::{App, CallError, Content, Ctx, DiskLoader, Flags, Host, Outbound}, db::{Db, Shared, open_db, open_reader},
    github::{GITHUB_TIMEOUT, HttpGitHubClient}, http_boundary::{self as http, INTERNAL_BODY_LIMIT, PUBLIC_BODY_LIMIT, RawRequest, Reply}, http_client::{Http, Stop},
    issuefiler::{Broker, BrokerIssueFiler, ISSUE_FILER_TIMEOUT, ReadCredential}, js, leases::{apply_worker_outage_grace, sweep}, links, people::record_throughput_changes, pr_reconcile::{self, CheckedAt, GitHubPullReader, reconcile_prs},
    snapshot::export_data, snapshot_service::SnapshotService, tasks::import_repo, prepared, turns::{self, Class, Turns, class_of}, util::{ApiError, Category, Error, Res},
};
use bytes::Bytes;
use futures_util::{FutureExt, future::BoxFuture};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{Request, Response, body::Incoming, header::HeaderMap, server::conn::http1, service::service_fn};
use hyper_util::{rt::{TokioIo, TokioTimer}, server::graceful::GracefulShutdown};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::{
    convert::Infallible, io, net::SocketAddr, path::PathBuf, pin::Pin, sync::{Arc, OnceLock, Weak, atomic::{AtomicUsize, Ordering}}, task::{Context, Poll, ready},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf}, net::{TcpListener, TcpStream}, runtime::Handle, sync::{Semaphore, watch}, task::{JoinHandle, spawn_blocking}, time::{Sleep, sleep, timeout, timeout_at},
};

// ---- the clock and the random source ------------------------------------------------------------------------------------------------

pub struct System {
    pub fixed_now: Option<js::Ms>,
}
impl Host for System {
    fn now(&self) -> js::Ms {
        self.fixed_now.unwrap_or_else(system_now)
    }
    fn random(&self) -> f64 {
        (u64::from_le_bytes(self.random_bytes(8).try_into().unwrap()) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn random_bytes(&self, n: usize) -> Vec<u8> {
        let mut b = vec![0; n];
        getrandom::fill(&mut b).expect("random source");
        b
    }
}

// ---- the clients ----------------------------------------------------------------------------------------------------------------------

/// Everything outside the process. A handler waits here on its own thread, with the writer released (`Ctx::try_call`).
pub struct Clients {
    runtime: Handle,
    stop: Stop,
    log: Log,
    hooks: Hooks,
    github: Option<HttpGitHubClient>,
    issue_filer: Option<BrokerIssueFiler>,
    pull_reader: Option<GitHubPullReader>,
    reviewer: Option<Arc<Lambda>>,
    /// Set once the app exists. Weak: it holds the app, which holds this.
    content_sync: OnceLock<Weak<ContentSync>>,
}

/// How long the API waits for the invoke of one automatic review.
const INVOKE_TIMEOUT: Duration = Duration::from_secs(10);

impl Clients {
    /// Waits for an answer, but not beyond the begin of a shutdown: an answer that comes then is not used either.
    fn until_stop(&self, work: impl Future<Output = Result<Value, CallError>>, stopped: impl Fn() -> CallError) -> Result<Value, CallError> {
        if self.stop.stopped() {
            return Err(stopped());
        }
        let out = self.runtime.block_on(async { tokio::select! { biased; () = self.stop.wait() => Err(stopped()), out = work => out } });
        if self.stop.stopped() { Err(stopped()) } else { out }
    }

    fn run(&self, dep: &str, function: &str, args: &[Value], deadline: Option<Instant>) -> Result<Value, CallError> {
        const NONE: CallError = CallError::NotPorted("no client is configured");
        match (dep, function) {
            // The hooks and the log return at once: their callers hold the writer.
            ("autoReview", "log") => (self.log)(args.first().and_then(Value::as_str).unwrap_or("")),
            ("autoReview", "onResult") => self.hooks.on_result(),
            ("autoReview", "scheduleResettle") => self.hooks.schedule_resettle(args.first().and_then(Value::as_str).unwrap_or("")),
            ("autoReview", "invoke") => {
                let (Some(reviewer), [function, payload]) = (&self.reviewer, args) else { return Err(NONE) };
                // Not cut by a shutdown: the shutdown waits for the pass, and a cut could not say whether the event was taken.
                let call = timeout(INVOKE_TIMEOUT, async { reviewer.queue(function.as_str().unwrap_or(""), payload).await });
                return self.runtime.block_on(call).map_or(Err(CallError::Pending), |out| out.map(|()| Value::Null).map_err(CallError::Other));
            }
            ("contentSync", "trigger") => {
                let sha = args.first().and_then(Value::as_str).map(str::to_owned);
                let Some(sync) = self.content_sync.get().and_then(Weak::upgrade) else { return Ok(json!({ "scheduled": true, "sha": sha })) };
                let _runtime = self.runtime.enter();
                return Ok(sync.trigger(sha));
            }
            ("github", _) => {
                let Some(client) = &self.github else { return Err(NONE) };
                return self.until_stop(client.call(function, args), || CallError::Api(ApiError::new(Category::Unavailable, "request-aborted")));
            }
            ("issueFiler", _) => {
                let Some(client) = &self.issue_filer else { return Err(NONE) };
                // A report that cannot be filed now is kept, and says so. Also at shutdown.
                return self.until_stop(client.call(function, args, deadline), || CallError::Pending);
            }
            ("pullReader", _) => {
                let Some(client) = &self.pull_reader else { return Err(NONE) };
                return self.until_stop(client.call(function, args), || CallError::Pending);
            }
            _ => return Err(NONE),
        }
        Ok(Value::Null)
    }
}
impl Outbound for Clients {
    fn call(&self, dep: &str, function: &str, args: &[Value]) -> Result<Value, CallError> {
        self.run(dep, function, args, None)
    }
    fn call_until(&self, dep: &str, function: &str, args: &[Value], deadline: Instant) -> Result<Value, CallError> {
        self.run(dep, function, args, Some(deadline))
    }
}

// ---- requests -------------------------------------------------------------------------------------------------------------------------

/// Writes of `Class::Other` that may have begun at once. Each can wait for an outbound call of up to 10 s, on its thread. Of the
/// other classes only the one whose turn it is has a thread.
const WRITES: usize = 128;
/// Threads for handlers and jobs. More than the sum of the limits, so that none of them waits for a thread.
pub const BLOCKING_THREADS: usize = 320;
/// Bun's `idleTimeout` in server.ts. Above two GitHub calls in a row, so that their 503 still reaches the client.
const IDLE: Duration = Duration::from_secs(30);
const BODY_TIME: Duration = Duration::from_secs(60);

/// Counts the handlers, also those whose client is gone.
struct Active(Arc<watch::Sender<usize>>);
impl Active {
    fn enter(count: &Arc<watch::Sender<usize>>) -> Active {
        count.send_modify(|n| *n += 1);
        Active(count.clone())
    }
}
impl Drop for Active {
    fn drop(&mut self) {
        self.0.send_modify(|n| *n -= 1);
    }
}

pub struct Server {
    pub app: Arc<App>,
    pub writer: Shared,
    readers: Vec<Shared>,
    pub health: Shared,
    next: AtomicUsize,
    reads: Semaphore,
    writes: Semaphore,
    pub turns: Arc<Turns>,
    /// One at a time prepares what assignments need.
    preparing: tokio::sync::Mutex<()>,
    active: Arc<watch::Sender<usize>>,
    stop: Stop,
}

struct Body(Arc<[u8]>);
impl AsRef<[u8]> for Body {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

type Answer = Response<Full<Bytes>>;

/// The body is shared, never copied: 150 clients that asked for the 131 MB snapshot at once took 20 GB in TypeScript
/// (2026-12-15).
fn respond(reply: Reply) -> Answer {
    let mut r = Response::builder().status(reply.status);
    for (k, v) in &reply.headers {
        r = r.header(k, v);
    }
    r.body(Full::new(Bytes::from_owner(Body(reply.body)))).unwrap_or_else(|_| bare(503))
}
fn failed() -> Reply {
    Reply::new(503, "application/json", "{\"error\":\"unavailable\",\"reason\":\"internal-error\"}").header("cache-control", "no-store")
}
fn bare(status: u16) -> Answer {
    let mut r = Response::new(Full::default());
    *r.status_mut() = status.try_into().expect("a status");
    r
}

fn headers(h: &HeaderMap) -> Vec<(String, String)> {
    // Header bytes are Latin-1 to `Headers`.
    h.iter().map(|(k, v)| (k.as_str().to_owned(), v.as_bytes().iter().map(|b| char::from(*b)).collect())).collect()
}

/// The largest body a path takes. Each handler checks its own limit too.
fn body_limit(path: &str) -> usize {
    let path = http::request_path(path);
    let large = ["/internal", "/api/v1/missions/", "/api/v1/mcp"].iter().any(|p| path.starts_with(p));
    if large { INTERNAL_BODY_LIMIT } else { PUBLIC_BODY_LIMIT }
}

impl Server {
    pub fn new(app: Arc<App>, writer: Shared, readers: Vec<Shared>, health: Shared, stop: Stop, connections: usize) -> Server {
        let reads = Semaphore::new(readers.len());
        Server { app, writer, readers, health, next: AtomicUsize::new(0), reads, writes: Semaphore::new(WRITES), turns: Turns::new(connections), preparing: Default::default(), active: Arc::new(watch::channel(0).0), stop }
    }

    /// A free reader. There is one for whoever holds a permit of `reads`.
    fn reader(&self) -> Db {
        let (n, turn) = (self.readers.len(), self.next.fetch_add(1, Ordering::Relaxed));
        let free = (0..n).map(|i| &self.readers[(turn + i) % n]).find(|r| !r.is_locked());
        Db::hold_reader(free.unwrap_or(&self.readers[turn % n]))
    }

    /// Probes SQLite outside the app's rate limits (ADR 5013). First with `admit`: the refusal of a probe above its rate, without a
    /// thread and without the database.
    fn healthz(&self, raw: &RawRequest, admit: bool) -> Option<Reply> {
        let xff = raw.header("x-forwarded-for");
        let reply = |status, body: &str| Reply::new(status, "application/json", if raw.method == "HEAD" { "" } else { body })
            .header("cache-control", "no-store").header("x-content-type-options", "nosniff").header("content-length", body.len().to_string());
        if admit {
            return (!app::healthz_allowed(&self.app, xff.as_deref())).then(|| reply(429, "{\"error\":\"rate-limited\"}\n").header("retry-after", "5"));
        }
        let db = Db::hold_reader(&self.health);
        Some(match db.exists("SELECT 1", []) { Ok(true) => reply(200, "{\"ok\":true}\n"), _ => reply(503, "{\"ok\":false}\n") })
    }

    /// The answer to a request that the shutdown found before it could write anything.
    fn aborted(&self, call: &Call, reason: &str) -> Reply {
        refusal(&call.c, ApiError::new(Category::Unavailable, reason).into())
    }

    /// The answer to a write that cannot wait any longer.
    fn busy(&self, call: &Call) -> Reply {
        refusal(&call.c, turns::busy().into())
    }

    /// One of the steps before a request may cost something, on a reader.
    async fn on_reader(self: &Arc<Self>, mut call: Call, active: Active, step: fn(&Ctx, &mut Call) -> Res) -> Result<(Call, Active), Reply> {
        let permit = tokio::select! { biased; () = self.stop.wait() => None, p = self.reads.acquire() => p.ok().map(|p| p.forget()) };
        if permit.is_none() {
            return Err(self.aborted(&call, "request-aborted"));
        }
        let (this, permit) = (self.clone(), Permit(self.clone()));
        let out = spawn_blocking(move || {
            let _held = permit;
            match step(&this.app.ctx(this.reader()), &mut call) { Ok(()) => Ok((call, active)), Err(e) => Err(refusal(&call.c, e)) }
        });
        out.await.unwrap_or_else(|_| Err(failed()))
    }

    /// Answers a request on a reader. What others make for it, it waits for without the reader and without a thread.
    async fn read(self: &Arc<Self>, mut call: Call, mut active: Active) -> Reply {
        let until = tokio::time::Instant::now() + turns::PATIENCE;
        let mut waited_out = false;
        loop {
            // While it waits here, a request whose client goes away is dropped.
            let permit = tokio::select! { biased; () = self.stop.wait() => false, p = self.reads.acquire() => p.map(|p| p.forget()).is_ok() };
            if !permit {
                return self.aborted(&call, "request-aborted");
            }
            let (this, permit) = (self.clone(), Permit(self.clone()));
            let read = spawn_blocking(move || {
                // From here on it runs to its end, whatever the client does, and the shutdown waits for it.
                let _held = permit;
                (this.app.read(call, waited_out, this.reader()), active)
            });
            let latch = match read.await {
                Ok((Ok(reply), _)) => return reply,
                Ok((Err(Stopped::Write(call)), active)) => return self.write(Class::Quick, call, active).await,
                Ok((Err(Stopped::Wait(again, latch)), still)) => { (call, active) = (again, still); latch }
                Err(_) => return failed(),
            };
            waited_out = tokio::select! {
                biased;
                () = self.stop.wait() => return self.aborted(&call, "request-aborted"),
                w = timeout_at(until, latch.wait()) => w.is_err(),
            };
        }
    }

    /// Answers a request on the writer when its turn comes.
    async fn write(self: &Arc<Self>, class: Class, mut call: Call, mut active: Active) -> Reply {
        // Held until the answer, or until the client is gone: it counts whatever the request waits for.
        let Some(admitted) = self.turns.admit(class) else { return self.busy(&call) };
        let admitted = Arc::new(admitted);
        // Content that comes in while it waits has to be prepared again. After the last round the request does that itself.
        for round in 0.. {
            let waited = timeout(turns::PATIENCE, async {
                // The permit comes first: whoever has the turn waits for nothing but the jobs.
                let permit = if class == Class::Other { Some(WritePermit::get(self).await?) } else { None };
                Some((self.turns.enter(class).turn().await?, permit))
            });
            // While it waits here, a request whose client goes away is dropped. The stop comes first, also when the turn arrives with
            // it: nothing has begun. A turn that was sent meanwhile goes on to the next one when `waited` is dropped, and in
            // `timeout` the turn comes before the end of the time.
            let waited = tokio::select! {
                biased;
                () = self.stop.wait() => return self.aborted(&call, "request-aborted"),
                w = waited => w,
            };
            let Ok(Some((turn, permit))) = waited else { return self.busy(&call) };
            let (this, admitted) = (self.clone(), admitted.clone());
            let out = spawn_blocking(move || {
                // From here on it runs to its end, whatever the client does, and the shutdown waits for it.
                let _held = (permit, admitted);
                let mut db = Db::hold_in_turn(&this.writer, &this.turns, turn);
                if class == Class::Assign && round < 3 {
                    let ctx = this.app.ctx(db);
                    let ready = prepared::ready(&ctx);
                    match ctx.into_db() { Some(d) if ready => db = d, _ => return Err((call, active)) }
                }
                let reply = this.app.answer(call, db);
                drop(active);
                Ok(reply)
            });
            match out.await {
                Ok(Ok(reply)) => return reply,
                Ok(Err(unprepared)) => (call, active) = unprepared,
                Err(_) => return failed(),
            }
            self.prepare().await;
        }
        unreachable!()
    }

    /// `prepare` beside everything else, unless the server stops. The shutdown waits for it.
    fn prepare_soon(self: Arc<Self>, runtime: &Handle) {
        let active = Active::enter(&self.active);
        if !self.stop.stopped() {
            runtime.spawn(async move { self.prepare().await; drop(self); drop(active) });
        }
    }

    /// Builds on a reader what assignments and the sweep would build on the writer. A failure shows there.
    async fn prepare(self: &Arc<Self>) {
        let _one = self.preparing.lock().await;
        let Ok(permit) = self.reads.acquire().await.map(|p| p.forget()).map(|()| Permit(self.clone())) else { return };
        let this = self.clone();
        let _ = spawn_blocking(move || {
            let _held = permit;
            let _ = prepared::prepare(&this.app.ctx(this.reader()));
        }).await;
    }

    pub async fn handle(self: Arc<Self>, req: Request<Incoming>) -> Answer {
        if self.stop.stopped() {
            return bare(503);
        }
        let mut active = Active::enter(&self.active);
        let (parts, body) = req.into_parts();
        // Bun refuses these. It also refuses a length given in two ways, as two servers in a row could read it differently; hyper
        // goes by the chunks and closes the connection after the answer.
        if (parts.version == hyper::Version::HTTP_11 && !parts.headers.contains_key("host")) || !parts.uri.path().starts_with('/') {
            let mut r = bare(400);
            r.headers_mut().insert("connection", hyper::header::HeaderValue::from_static("close"));
            return r;
        }
        let has_body = parts.method != hyper::Method::GET && parts.method != hyper::Method::HEAD;
        let raw = RawRequest {
            method: parts.method.as_str().to_owned(), path: parts.uri.path().to_owned(), query: parts.uri.query().unwrap_or("").to_owned(), headers: headers(&parts.headers), body: vec![],
        };
        if raw.path == "/healthz" && !has_body {
            let this = self.clone();
            if let Some(refusal) = self.healthz(&raw, true) {
                return respond(refusal);
            }
            return respond(spawn_blocking(move || this.healthz(&raw, false)).await.ok().flatten().unwrap_or_else(failed));
        }
        let head = raw.method == "HEAD";
        let sent = |reply: Reply| respond(if head && !reply.headers.iter().any(|h| h.0 == "content-length") { reply.header("content-length", "0") } else { reply });
        // What can be refused without the body is refused before it is read, and what can be refused without the writer before it waits
        // for that: see "before a request may cost something" in app.rs.
        let matched = self.app.route(&raw.method, &raw.path);
        let mut call = match self.app.begin(matched, raw) { Ok(call) => call, Err(reply) => return sent(reply) };
        if let Err(e) = app::front_headers(&self.app, &call) {
            return sent(refusal(&call.c, e));
        }
        if app::has_front(call.route) {
            (call, active) = match self.on_reader(call, active, app::front).await { Ok(next) => next, Err(reply) => return sent(reply) };
        }
        if has_body {
            let limit = body_limit(&call.c.raw.path);
            let read = async {
                // A declared length above the limit is refused without reading. One byte more than the limit tells the handler.
                if parts.headers.get("content-length").and_then(|l| l.to_str().ok()?.parse::<u64>().ok()).is_some_and(|l| l > limit as u64) {
                    return Ok(vec![]);
                }
                match Limited::new(body, limit).collect().await {
                    Ok(b) => Ok(b.to_bytes().to_vec()),
                    Err(e) if e.is::<http_body_util::LengthLimitError>() => Ok(vec![b' '; limit + 1]),
                    Err(_) => Err(()), // The client went away.
                }
            };
            call.c.raw.body = tokio::select! {
                biased;
                () = self.stop.wait() => return sent(self.aborted(&call, "shutting-down")),
                out = timeout(BODY_TIME, read) => match out { Ok(Ok(b)) => b, Ok(Err(())) => return bare(400), Err(_) => return bare(408) },
            };
        }
        if app::has_check(call.route) {
            (call, active) = match self.on_reader(call, active, app::check).await { Ok(next) => next, Err(reply) => return sent(reply) };
        }
        sent(if app::lane(&self.app, &call) == Lane::Write {
            self.write(class_of(call.route.method, call.route.path), call, active).await
        } else {
            self.read(call, active).await
        })
    }
}

/// The use of a reader, given back when the handler ends.
struct Permit(Arc<Server>);
impl Drop for Permit {
    fn drop(&mut self) {
        self.0.reads.add_permits(1);
    }
}

/// A place among the writes that can have an outbound call under way.
struct WritePermit(Arc<Server>);
impl WritePermit {
    async fn get(server: &Arc<Server>) -> Option<WritePermit> {
        server.writes.acquire().await.ok()?.forget();
        Some(WritePermit(server.clone()))
    }
}
impl Drop for WritePermit {
    fn drop(&mut self) {
        self.0.writes.add_permits(1);
    }
}

// ---- connections ----------------------------------------------------------------------------------------------------------------------

/// A connection that ends with an error when nothing moved on it for `IDLE`.
struct Watched {
    stream: TcpStream,
    limit: Duration,
    idle: Pin<Box<Sleep>>,
}
impl Watched {
    fn new(stream: TcpStream, limit: Duration) -> Watched {
        Watched { stream, limit, idle: Box::pin(sleep(limit)) }
    }
    fn watch<T>(&mut self, cx: &mut Context<'_>, polled: Poll<io::Result<T>>) -> Poll<io::Result<T>> {
        if polled.is_ready() {
            let limit = self.limit;
            self.idle.as_mut().reset(tokio::time::Instant::now() + limit);
            return polled;
        }
        ready!(self.idle.as_mut().poll(cx));
        Poll::Ready(Err(io::ErrorKind::TimedOut.into()))
    }
}
impl AsyncRead for Watched {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let p = Pin::new(&mut self.stream).poll_read(cx, buf);
        self.watch(cx, p)
    }
}
impl AsyncWrite for Watched {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        let p = Pin::new(&mut self.stream).poll_write(cx, buf);
        self.watch(cx, p)
    }
    fn poll_write_vectored(mut self: Pin<&mut Self>, cx: &mut Context<'_>, bufs: &[io::IoSlice<'_>]) -> Poll<io::Result<usize>> {
        let p = Pin::new(&mut self.stream).poll_write_vectored(cx, bufs);
        self.watch(cx, p)
    }
    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

/// The listening socket and its connections.
pub struct HttpListener {
    pub addr: SocketAddr,
    closing: Stop,
    forced: Stop,
    accepting: Mutex<Option<JoinHandle<()>>>,
    active: Arc<watch::Sender<usize>>,
}

impl HttpListener {
    pub fn start(listener: TcpListener, server: Arc<Server>, max_connections: usize, idle: Duration) -> io::Result<HttpListener> {
        let (closing, forced) = (Stop::default(), Stop::default());
        let out = HttpListener { addr: listener.local_addr()?, closing: closing.clone(), forced: forced.clone(), accepting: Mutex::default(), active: server.active.clone() };
        *out.accepting.lock() = Some(tokio::spawn(async move {
            let (graceful, room) = (GracefulShutdown::new(), Arc::new(Semaphore::new(max_connections)));
            loop {
                let Ok(permit) = (tokio::select! { biased; () = closing.wait() => break, p = room.clone().acquire_owned() => p }) else { break };
                let accepted = tokio::select! { biased; () = closing.wait() => break, a = listener.accept() => a };
                let Ok((stream, _)) = accepted else {
                    // Out of file descriptors, or a connection that ended before it was accepted.
                    sleep(Duration::from_millis(50)).await;
                    continue;
                };
                let _ = stream.set_nodelay(true);
                let server = server.clone();
                let service = service_fn(move |req| { let server = server.clone(); async move { Ok::<_, Infallible>(server.handle(req).await) } });
                let connection = http1::Builder::new().timer(TokioTimer::new()).header_read_timeout(idle).max_buf_size(16 << 10)
                    .serve_connection(TokioIo::new(Watched::new(stream, idle)), service);
                let (connection, forced) = (graceful.watch(connection), forced.clone());
                tokio::spawn(async move {
                    // An error is the client's: it went away, sent no HTTP or did nothing for too long.
                    tokio::select! { biased; () = forced.wait() => {}, _ = connection => {} }
                    drop(permit);
                });
            }
            drop(listener);
            graceful.shutdown().await;
        }));
        Ok(out)
    }
}

impl Listener for HttpListener {
    fn stop(&self) -> Work {
        self.closing.stop();
        let accepting = self.accepting.lock().take();
        async move {
            let Some(accepting) = accepting else { return Ok(()) };
            accepting.await.map_err(|_| Fault::Failure)
        }.boxed()
    }
    fn force(&self) -> Work {
        self.forced.stop();
        async { Ok(()) }.boxed()
    }
    fn idle(&self) -> BoxFuture<'static, ()> {
        let mut active = self.active.subscribe();
        async move { let _ = active.wait_for(|n| *n == 0).await; }.boxed()
    }
}

// ---- startup and shutdown ---------------------------------------------------------------------------------------------------------------

struct Synced(Arc<ContentSync>);
impl Syncing for Synced {
    fn trigger(&self) -> Result<(), Fault> {
        self.0.trigger(None);
        Ok(())
    }
    fn stop(&self) {
        self.0.stop();
    }
    fn drain(&self) -> Work {
        let sync = self.0.clone();
        async move { sync.drain().await; Ok(()) }.boxed()
    }
}

pub type Listening = Arc<dyn Fn(SocketAddr, &Arc<Server>) + Send + Sync>;

/// What a test replaces.
#[derive(Clone)]
pub struct Parts {
    pub load: LoadRepo,
    pub log: Log,
    /// Called with the address once the server listens.
    pub listening: Listening,
    pub idle: Duration,
}
impl Default for Parts {
    fn default() -> Parts {
        Parts { load: Arc::new(loader::load_repo_after), log: Arc::new(print), listening: Arc::new(|_, _| {}), idle: IDLE }
    }
}

/// A line for the operator. A broken console must not stop anything.
pub fn print(line: &str) {
    use io::Write;
    let _ = writeln!(io::stdout(), "{line}");
}

fn shown(e: Error) -> String {
    match e { Error::Api(e) => e.message(), Error::Internal(text) => text, Error::NotPorted(what) => format!("not ported: {what}") }
}

/// True when `boot_sha` is an older commit that `content.sync` already moved past in this database: the startup import must not
/// settle the ledger against the older content and post false reversals before the sync catches up.
fn is_superseded_boot_sha(ctx: &Ctx, boot_sha: Option<&str>) -> Res<bool> {
    let Some(sha) = boot_sha.filter(|s| !s.is_empty()) else { return Ok(false) };
    let latest = ctx.db.get::<String>("SELECT object FROM audit WHERE op = 'content.sync' AND new_state = 'imported' ORDER BY seq DESC LIMIT 1", [])?;
    if latest.is_none_or(|l| l == sha) {
        return Ok(false);
    }
    ctx.db.exists("SELECT 1 AS x FROM audit WHERE op = 'content.sync' AND new_state = 'imported' AND (object = ?1 OR prior_state = ?1) LIMIT 1", [sha])
}

fn clients(s: &mut Settings, stop: &Stop, hooks: &Hooks, log: &Log) -> Result<(Clients, Option<Arc<dyn crate::contentsync::ContentFetcher>>), String> {
    let o = &mut s.outside;
    let http = Http::new(o.github_api.iter().chain(&o.github_downloads).cloned().collect(), std::mem::take(&mut o.proxy))?;
    let shown = |b: Option<&crate::http_client::Base>| b.map(|b| b.at(""));
    log(&js::stringify(&json!({
        "msg": "clients", "github_web": shown(o.sign_in.as_ref().map(|s| &s.web)), "github_api": shown(o.github_api.as_ref()), "lambda": shown(o.lambda.as_ref().map(|l| &l.base)),
    })));
    let lambda = o.lambda.take().map(|l| Arc::new(Lambda { http: http.clone(), base: l.base, region: l.region, keys: l.keys }));
    let broker = lambda.as_ref().zip(o.broker.as_ref()).map(|(l, function)| Arc::new(Broker::new(Arc::new(l.clone()), function, ISSUE_FILER_TIMEOUT)));
    let read = o.read_token.take().map(ReadCredential::Fixed).or_else(|| broker.clone().map(ReadCredential::Broker));
    let (repo, api) = (s.config.content_repo.clone(), o.github_api.clone());
    let clients = Clients {
        runtime: Handle::current(), stop: stop.clone(), log: log.clone(), hooks: hooks.clone(), content_sync: OnceLock::new(),
        github: o.sign_in.take().zip(api.clone()).map(|(i, api)| HttpGitHubClient {
            http: http.clone(), web: i.web, api, client_id: i.client_id, client_secret: i.client_secret, callback_url: format!("{}/auth/github/callback", s.config.site_origin),
            app_token: read.clone(), timeout: GITHUB_TIMEOUT,
        }),
        issue_filer: broker.filter(|_| s.issue_filer_absence.is_none()).zip(api.clone()).map(|(broker, api)| BrokerIssueFiler { http: http.clone(), api, repo: repo.clone(), broker, timeout: ISSUE_FILER_TIMEOUT }),
        // Needs a read credential: anonymous reads are too few to spend here.
        pull_reader: read.clone().zip(api.clone()).map(|(credential, api)| GitHubPullReader { http: http.clone(), api, repo: repo.clone(), credential, timeout: GITHUB_TIMEOUT }),
        reviewer: lambda.filter(|_| s.auto_review.is_some()),
    };
    let fetcher = api.map(|api| Arc::new(GitHubContentFetcher::new(http, api, &repo, read, Duration::from_secs(30))) as Arc<dyn crate::contentsync::ContentFetcher>);
    Ok((clients, fetcher))
}

/// A job that uses the database, on a blocking thread.
fn job(server: &Arc<Server>, run: impl Fn(&Ctx) -> Res + Send + Sync + 'static) -> Job {
    let (server, run) = (server.clone(), Arc::new(run));
    Arc::new(move || {
        let (server, run) = (server.clone(), run.clone());
        async move {
            let done = spawn_blocking(move || run(&server.app.ctx(Db::hold(&server.writer)))).await;
            done.map_err(|_| Fault::Defect)?.map_err(|_| Fault::Failure)
        }.boxed()
    })
}

/// Writes the export beside the requests: it reads every table and takes seconds. A throughput change that it finds missing in the
/// audit log is written after it, as with the snapshot, and is in the next export.
fn export_job(server: &Arc<Server>, dir: PathBuf, db: PathBuf) -> Job {
    let (server, dir, db) = (server.clone(), Arc::new(dir), Arc::new(db));
    Arc::new(move || {
        let (server, dir, db) = (server.clone(), dir.clone(), db.clone());
        let run = move || -> Res {
            let ctx = server.app.ctx(Db::hold_reader(&open_reader(&db)?));
            let ctx = ctx.deferring_throughput_audit(ctx.now());
            export_data(&ctx, &dir, 1000)?;
            let people = ctx.deferred_throughput();
            drop(ctx);
            if people.is_empty() { Ok(()) } else { record_throughput_changes(&server.app.ctx(Db::hold(&server.writer)), &people).map(drop) }
        };
        async move { spawn_blocking(run).await.map_err(|_| Fault::Defect)?.map_err(|_| Fault::Failure) }.boxed()
    })
}

/// Runs the API until `signal` gives the name of a signal, and closes the database. `signal` can be answered at any time after
/// the call, also during the startup. True when everything ended in time; false when a handler or job still runs.
pub async fn serve(mut s: Settings, parts: Parts, signal: impl Future<Output = &'static str> + Send + 'static) -> Result<bool, String> {
    let log = parts.log.clone();
    let signalled = Arc::new(watch::channel(None).0);
    let (tell, mut signal_seen) = (signalled.clone(), signalled.subscribe());
    let watching = tokio::spawn(async move { tell.send_replace(Some(signal.await)); });
    let bye = |name: &str| log(&format!("task api shutting down ({name})"));
    let stop = Stop::default();
    let (hooks, kicks) = Hooks::new();
    let (clients, fetcher) = clients(&mut s, &stop, &hooks, &log)?;
    let s = Arc::new(s);

    // The startup blocks for seconds: content, migrations and the import.
    let (settings, load) = (s.clone(), parts.load.clone());
    let (hook, syncs) = (log.clone(), s.content_sync.is_some());
    let server_stop = stop.clone();
    let clients = Arc::new(clients);
    let outbound = clients.clone();
    let server = spawn_blocking(move || -> Result<Arc<Server>, String> {
        let s = settings;
        let root = &s.repo_root;
        if let Some(sync) = &s.content_sync && std::fs::create_dir_all(&sync.state_dir).is_err() {
            hook("ALERT content-sync-failed {\"msg\":\"content-sync.state_dir_unavailable\"}");
        }
        let writer = open_db(Some(&s.db_path)).map_err(shown)?;
        // More than cores: some of them wait while another makes an index that all of them need.
        let readers = 2 * std::thread::available_parallelism().map_or(4, usize::from);
        let reader = || open_reader(&s.db_path).map_err(shown);
        let content = Content { policy: loader::load_policy(root)?.into(), governance: loader::load_governance(root)?.into(), repo: None, repo_root: root.to_string_lossy().into() };
        let host = System { fixed_now: s.fixed_now };
        let flags = Flags {
            auto_review: s.auto_review.as_ref().map(|r| json!({ "functionName": r.function, "model": r.model, "maxInFlight": js::num(r.max_in_flight), "onResult": true, "scheduleResettle": true })),
            auto_review_gate: false, issue_filer: outbound.issue_filer.is_some(), issue_filer_searches_labels: true, issue_filer_absence: s.issue_filer_absence.map(str::to_owned),
            content_sync: syncs, pull_reader: outbound.pull_reader.is_some(), started_at: js::iso(host.now()),
        };
        let app = Arc::new(App::new(Box::new(host), Box::new(Shares(outbound)), Box::new(DiskLoader), s.config.clone(), s.secrets.clone(), flags, content));
        links::watch(&app, &writer, |_| {});
        let repo = load(root, None)?;
        {
            let ctx = app.ctx(Db::hold(&writer));
            let settle = !syncs && !is_superseded_boot_sha(&ctx, s.boot.sha.as_deref()).map_err(shown)?;
            import_repo(&ctx, "startup", "system:import", Some(repo.into()), settle).map_err(shown)?;
        }
        let readers = (0..readers).map(|_| reader()).collect::<Result<_, _>>()?;
        // Unless READ_WORKERS=0: snapshots are built beside the requests, over a reader of their own.
        if s.snapshots_aside {
            let (own, of) = (reader()?, Arc::downgrade(&writer));
            let writer = move || Db::hold(&of.upgrade().expect("the server has closed the database"));
            let _ = app.snapshots.set(SnapshotService::new(Box::new(move || Db::hold_reader(&own)), Box::new(writer)));
        }
        Ok(Arc::new(Server::new(app, writer, readers, reader()?, server_stop, s.max_connections)))
    }).await.map_err(|_| "startup panicked")??;

    // A signal during startup must end it without listening or polling.
    if let Some(name) = *signal_seen.borrow_and_update() {
        bye(name);
        return Ok(true);
    }
    let content_sync = s.content_sync.as_ref().zip(fetcher).map(|(c, fetcher)| {
        let opts = ContentSyncOptions {
            state_dir: c.state_dir.clone(), fetcher, log: log.clone(), min_gap: c.min_gap, load: parts.load.clone(), validate: Some(c.validate.clone()), sha: c.boot.sha.clone(), date: c.boot.date.clone(),
        };
        ContentSync::new(server.app.clone(), server.writer.clone(), opts)
    });
    if let Some(sync) = &content_sync {
        let _ = clients.content_sync.set(Arc::downgrade(sync));
        let (server, runtime) = (Arc::downgrade(&server), Handle::current());
        let _ = sync.imported.set(Box::new(move || if let Some(server) = server.upgrade() { server.prepare_soon(&runtime) }));
    }
    // The worker's first sweep tick comes one interval after start, but next/claim/heartbeat sweep on demand. Extend the leases
    // for the downtime before listening so no request expires them without the grace (#28884). Fail-open on purpose: a failure
    // alerts and the server still listens; the first 30 s tick retries it, and requests in between sweep without the grace.
    let grace = |ctx: &Ctx| apply_worker_outage_grace(ctx, ctx.now()).map(drop);
    if job(&server, grace)().await.is_err() {
        log("ALERT api-worker-failed {\"stage\":\"outage-grace\",\"error\":\"failure\"}");
    }
    let socket = TcpListener::bind((s.hostname.as_str(), s.port)).await.map_err(|e| format!("cannot listen on {}:{}: {e}", s.hostname, s.port))?;
    let listener = Arc::new(HttpListener::start(socket, server.clone(), s.max_connections, parts.idle).map_err(|e| e.to_string())?);
    server.clone().prepare_soon(&Handle::current());
    let reviews = s.auto_review.is_some();
    let (checked, stopping, line) = (Mutex::new(CheckedAt::default()), stop.clone(), log.clone());
    let (dispatch_stop, resettled) = (stop.clone(), server.clone());
    let jobs = Jobs {
        sweep: {
            let (server, sweep) = (server.clone(), job(&server, move |ctx| { grace(ctx)?; sweep(ctx, ctx.now(), None).map(drop) }));
            Arc::new(move || { let (server, sweep) = (server.clone(), sweep.clone()); async move { server.prepare().await; sweep().await }.boxed() })
        },
        dispatch: reviews.then(|| job(&server, move |ctx| autoreview::dispatch(ctx, &|| dispatch_stop.stopped()).map(drop))),
        resettle: reviews.then(|| Arc::new(move |id: String| job(&resettled, move |ctx| autoreview::resettle(ctx, &id).map(drop))()) as Arc<dyn Fn(String) -> Work + Send + Sync>),
        content_sync: content_sync.clone().map(|c| Arc::new(Synced(c)) as Arc<dyn Syncing>),
        content_interval_seconds: s.content_sync.as_ref().and_then(|c| c.interval_seconds),
        export_data: s.export_dir.clone().map(|dir| export_job(&server, dir, s.db_path.clone())),
        reconcile_prs: clients.pull_reader.is_some().then(|| job(&server, move |ctx| reconcile_prs(ctx, &mut checked.lock(), &|| stopping.stopped(), &|l| line(l)).map(drop))),
        reconcile_interval_seconds: Some(pr_reconcile::INTERVAL_SECONDS as f64),
        log: log.clone(),
    };
    let workers = start_api_workers(jobs, listener.clone(), (hooks, kicks), stop);
    log(&format!("task api listening on {}:{}", s.hostname, listener.addr.port()));
    (parts.listening)(listener.addr, &server);
    let name = signal_seen.wait_for(Option::is_some).await.ok().and_then(|s| *s).unwrap_or("closed");
    watching.abort();
    bye(name);
    let clean = workers.shutdown().await;
    if clean {
        drop((content_sync, listener, parts));
        // Closing checkpoints the write-ahead log, as TypeScript's `db.close()` does.
        let closed = spawn_blocking(move || Arc::into_inner(server).is_some_and(|s| {
            let Server { app, writer, readers, health, .. } = s;
            drop((readers, health));
            if let Some(snapshots) = app.snapshots.get() {
                snapshots.stop();
            }
            // Freeing a gigabyte of records takes seconds, and the process ends now.
            std::mem::forget(app);
            // A snapshot that is just being built may have it for a moment.
            for _ in 0..100 {
                if Arc::strong_count(&writer) == 1 { break }
                std::thread::sleep(Duration::from_millis(10));
            }
            Arc::into_inner(writer).is_some_and(|w| w.into_inner().close().is_ok())
        })).await.unwrap_or(false);
        if !closed {
            log("ALERT api-shutdown-failed: database close failed");
        }
    }
    Ok(clean)
}

/// The app owns its outbound dependencies; the server keeps the clients too.
struct Shares(Arc<Clients>);
impl Outbound for Shares {
    fn call(&self, dep: &str, function: &str, args: &[Value]) -> Result<Value, CallError> {
        self.0.call(dep, function, args)
    }
    fn call_until(&self, dep: &str, function: &str, args: &[Value], deadline: Instant) -> Result<Value, CallError> {
        self.0.call_until(dep, function, args, deadline)
    }
}
