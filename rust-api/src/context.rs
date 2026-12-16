//! The application and one request's view of it. Mirrors api/src/context.ts.
//!
//! - `App` lives as long as the process: configuration, the content in force, outbound dependencies and everything
//!   TypeScript keeps in module variables or closures.
//! - `Ctx` lives as long as one request (or one background job): the content as it was when the request began, and the
//!   database connection it holds. Handlers take `&Ctx` where TypeScript takes `ctx`.
use crate::{
    app::SnapshotCache, checker::{loader, minisign::MinisignKey, model::{GovernanceRoster, RepoContent}, policy::Policy}, db::Db, http_boundary::WAITS, js, latch::Latch, ratelimit::{RateLimiter, WorkBudget}, snapshot_service::SnapshotService,
    util::{ApiError, Category, Error, Ms, Res, base64url, hex},
};
use parking_lot::{Mutex, RwLock};
use serde::Deserialize;
use serde_json::Value;
use std::{any::{Any, TypeId}, cell::RefCell, collections::HashMap, rc::Rc, sync::{Arc, OnceLock}, time::Instant};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ApiConfig {
    pub site_origin: String,
    pub api_base: String,
    pub protocol_version: String,
    pub content_repo: String,
    /// File name of the eligibility exception issue form in .github/ISSUE_TEMPLATE/ (ADR 0019).
    pub exception_template: String,
    /// Isolated-runner jobs per identity per UTC day (ADR 4006).
    pub job_quota_per_day: i64,
    /// Maintainer browser sign-in freshness for admin mutations (01 §6.1).
    pub maintainer_fresh_minutes: i64,
    /// Lifetime of an orchestrator per-run credential.
    pub orchestrator_run_minutes: i64,
    pub minisign_pubkey: Option<String>,
    /// Protocol signing keys from protocol/signing-keys.json (ADR 0028); minisign_pubkey is added if missing.
    pub minisign_keys: Vec<MinisignKey>,
    /// Serve POST /api/v1/admin/control and GET /api/v1/admin/controls over HTTP (ADR 0030).
    pub admin_http_controls: bool,
}

impl Default for ApiConfig {
    fn default() -> ApiConfig {
        ApiConfig {
            site_origin: "https://shrincs.review".into(),
            api_base: "https://shrincs.review/api/v1".into(),
            protocol_version: "0.3.9".into(),
            content_repo: "shrincsnet/shrincs.review".into(),
            exception_template: "eligibility-exception.yml".into(),
            job_quota_per_day: 5,
            maintainer_fresh_minutes: 15,
            orchestrator_run_minutes: 60,
            minisign_pubkey: None,
            minisign_keys: vec![],
            admin_http_controls: false,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiSecrets {
    /// Shared HMAC key for /internal/* (03 §2.3 A).
    pub internal_hmac_key: String,
    /// Key for keyed hashes of source addresses (REQ-1318).
    pub address_hash_key: String,
    /// Key signing requests queued for the bot (accept-answer, REQ-1005).
    pub bot_request_key: String,
}

/// Which optional parts are wired, and the settings of automatic review.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Flags {
    /// `{ functionName, model, limits, maxInFlight }`, or None when automatic review is off.
    pub auto_review: Option<Value>,
    pub auto_review_gate: bool,
    /// Why `issue_filer` is off: "disabled" | "unconfigured".
    pub issue_filer_absence: Option<String>,
    pub issue_filer: bool,
    /// Whether the issue filer has the optional `searchOpenIssues`. The real one has; a trace does not say.
    pub issue_filer_searches_labels: bool,
    pub content_sync: bool,
    pub pull_reader: bool,
    /// ISO time of the start of the process.
    pub started_at: String,
}

/// What a content sync replaces as one unit.
#[derive(Clone)]
pub struct Content {
    pub policy: Arc<Policy>,
    pub governance: Arc<GovernanceRoster>,
    /// Last imported checkout of main (work packets embed subject files from it).
    pub repo: Option<Arc<RepoContent>>,
    pub repo_root: Arc<str>,
}

/// The clock and the random sources. The replay answers all three from the trace.
pub trait Host: Send + Sync {
    fn now(&self) -> Ms;
    /// `Math.random()`: dispatch choice and jitter.
    fn random(&self) -> f64;
    /// `crypto.randomBytes(n)`.
    fn random_bytes(&self, n: usize) -> Vec<u8>;
    /// `process.memoryUsage()` for the live status.
    fn memory(&self) -> Memory {
        Memory::of_process()
    }
}

/// Bytes: resident memory, heap in use, and heap. Rust has no JavaScript heap: both heap values are the anonymous resident memory.
#[derive(Clone, Copy, Debug, Default)]
pub struct Memory {
    pub rss: f64,
    pub heap_used: f64,
    pub heap_total: f64,
}

impl Memory {
    fn of_process() -> Memory {
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let field = |name: &str| status.lines().find_map(|l| l.strip_prefix(name)?.trim().strip_suffix(" kB")?.parse::<f64>().ok()).unwrap_or(0.0) * 1024.0;
        Memory { rss: field("VmRSS:"), heap_used: field("RssAnon:"), heap_total: field("RssAnon:") }
    }
}

/// A failed outbound call.
pub enum CallError {
    /// The dependency threw an `ApiError`.
    Api(ApiError),
    /// Any other error, with its own fields: `{ name, message, code, $metadata, ... }`.
    /// Leave out `message` when a field of the error could not be read: the caller must not guess what it means.
    Other(Value),
    /// No answer came while the caller was willing to wait.
    Pending,
    /// The server has no client for this dependency yet.
    NotPorted(&'static str),
}

/// Everything outside the process: `dep` and `function` are the names in the TypeScript interfaces (`github`
/// `fetchViewer`). Arguments and result are JSON as in the traces; dates are ISO strings. Typed wrappers live beside the
/// code that uses them (github.rs).
pub trait Outbound: Send + Sync {
    fn call(&self, dep: &str, function: &str, args: &[Value]) -> Result<Value, CallError>;
    /// The same with a time after which the caller has no use for an answer: the client then gives `CallError::Pending`.
    fn call_until(&self, dep: &str, function: &str, args: &[Value], _deadline: Instant) -> Result<Value, CallError> {
        self.call(dep, function, args)
    }
}

/// Reads a content checkout. The server reads the disk (`DiskLoader`); the replay serves what the recorded step loaded.
pub trait Loader: Send + Sync {
    fn repo(&self, root: &str) -> Res<Arc<RepoContent>>;
    fn governance(&self, root: &str) -> Res<Arc<GovernanceRoster>>;
    fn policy(&self, root: &str) -> Res<Arc<Policy>>;
}

pub struct DiskLoader;
impl Loader for DiskLoader {
    fn repo(&self, root: &str) -> Res<Arc<RepoContent>> {
        loader::load_repo(root.as_ref()).map(Arc::new).map_err(Error::Internal)
    }
    fn governance(&self, root: &str) -> Res<Arc<GovernanceRoster>> {
        loader::load_governance(root.as_ref()).map(Arc::new).map_err(Error::Internal)
    }
    fn policy(&self, root: &str) -> Res<Arc<Policy>> {
        loader::load_policy(root.as_ref()).map(Arc::new).map_err(Error::Internal)
    }
}

/// Values kept per type: the counterpart of the `WeakMap` caches. Wrap `T` in a type of your module, so that two modules
/// never share an entry.
#[derive(Default)]
pub struct Memo(Mutex<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>);

impl Memo {
    /// The value of type `T`, made on first use. `make` runs without the lock, so it may use other entries.
    pub fn get<T: Send + Sync + 'static>(&self, make: impl FnOnce() -> T) -> Arc<T> {
        if let Some(v) = self.0.lock().get(&TypeId::of::<T>()) {
            return v.clone().downcast().unwrap();
        }
        let v = Arc::new(make());
        self.0.lock().entry(TypeId::of::<T>()).or_insert(v).clone().downcast().unwrap()
    }
    /// The value if it was made or set before.
    pub fn peek<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.0.lock().get(&TypeId::of::<T>()).map(|v| v.clone().downcast().unwrap())
    }
    pub fn set<T: Send + Sync + 'static>(&self, v: T) {
        self.0.lock().insert(TypeId::of::<T>(), Arc::new(v));
    }
}

/// How new content and its rows come into force together for readers, although COMMIT takes the time of a disk write and nobody
/// waits for it: the new content is announced before COMMIT, with a row that only its transaction writes. A reader that begins
/// meanwhile looks for that row.
#[derive(Default)]
struct Publication {
    /// Counts the changes of `App::content` made here.
    generation: u64,
    /// The content whose COMMIT is under way, and the `seq` of its `content.sync` audit entry.
    next: Option<(Content, i64)>,
}

pub struct App {
    pub host: Box<dyn Host>,
    pub outbound: Box<dyn Outbound>,
    pub loader: Box<dyn Loader>,
    pub config: RwLock<Arc<ApiConfig>>,
    pub secrets: RwLock<Arc<ApiSecrets>>,
    pub flags: RwLock<Arc<Flags>>,
    pub content: RwLock<Content>,
    publication: Mutex<Publication>,
    /// Buckets of signed-in people and sign-in, shared by HTTP and MCP.
    pub limiter: Mutex<RateLimiter>,
    /// Buckets of addresses.
    pub ip_limiter: Mutex<RateLimiter>,
    pub mcp_work: Mutex<WorkBudget>,
    pub cache: Mutex<SnapshotCache>,
    /// Set when snapshots are built beside the requests (`readWorkers`), as in production.
    pub snapshots: OnceLock<SnapshotService>,
    /// State of one module, by type: `ctx.app.state.get(|| Mutex::new(Replays::default()))`.
    pub state: Memo,
}

impl App {
    pub fn new(host: Box<dyn Host>, outbound: Box<dyn Outbound>, loader: Box<dyn Loader>, config: ApiConfig, secrets: ApiSecrets, flags: Flags, content: Content) -> App {
        App {
            host, outbound, loader, config: RwLock::new(config.into()), secrets: RwLock::new(secrets.into()), flags: RwLock::new(flags.into()), content: RwLock::new(content), publication: Mutex::default(),
            limiter: Default::default(), ip_limiter: Default::default(), mcp_work: Default::default(), cache: Default::default(), snapshots: OnceLock::new(), state: Memo::default(),
        }
    }

    pub fn ctx(self: &Arc<App>, db: Db) -> Ctx {
        let c = if db.is_reader() { self.begin_read(&db) } else { self.content.read().clone() };
        Ctx {
            db: Rc::new(db), config: self.config.read().clone(), secrets: self.secrets.read().clone(), flags: self.flags.read().clone(),
            policy: c.policy, governance: c.governance, repo: c.repo, repo_root: c.repo_root, app: self.clone(),
            waits_for: None, waited_out: false, memo: Rc::default(), fixed_now: None, staged: None, deferred: None,
        }
    }
}

impl App {
    /// Starts the snapshot of a reader and gives the content that belongs to its rows.
    fn begin_read(&self, db: &Db) -> Content {
        loop {
            let before = self.publication.lock().generation;
            db.begin_snapshot();
            let (now, content, next) = { let p = self.publication.lock(); (p.generation, self.content.read().clone(), p.next.clone()) };
            if now != before {
                db.end_snapshot(); // The content changed around the begin of the snapshot: which side it is on, nobody can tell.
                continue;
            }
            return match next {
                Some((next, seq)) if db.exists("SELECT 1 FROM audit WHERE seq = ?", [seq]).unwrap_or(false) => next,
                _ => content,
            };
        }
    }

    /// Commits a transaction that replaces the content. `work` gives the new content and the `seq` of an audit entry of its own.
    /// The caller holds the writer until this returns.
    pub fn publish<T>(&self, db: &Db, work: impl FnOnce() -> Res<(T, Content, i64)>) -> Res<T> {
        /// Also when `work` or the COMMIT panics: else readers would take the content for the one in force once another entry has its `seq`.
        struct Announced<'a>(&'a Mutex<Publication>);
        impl Drop for Announced<'_> {
            fn drop(&mut self) {
                self.0.lock().next = None;
            }
        }
        let announced = Announced(&self.publication);
        let mut new = None;
        let out = db.tx(|| {
            let (out, content, seq) = work()?;
            self.publication.lock().next = Some((content.clone(), seq));
            new = Some(content);
            Ok(out)
        });
        if let (Ok(_), Some(new)) = (&out, new) {
            let mut p = self.publication.lock();
            p.next = None;
            p.generation += 1;
            *self.content.write() = new;
        }
        drop(announced);
        out
    }

    /// The same for an import without an audit entry of its own. Readers that begin during the COMMIT wait for its end.
    fn publish_unmarked(&self, db: &Db, work: impl FnOnce() -> Content) -> Res {
        let mut held = None;
        db.tx(|| {
            let content = work();
            held = Some((self.publication.lock(), content));
            Ok(())
        })?;
        if let Some((mut p, content)) = held {
            p.generation += 1;
            *self.content.write() = content;
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct Ctx {
    pub db: Rc<Db>,
    pub config: Arc<ApiConfig>,
    pub secrets: Arc<ApiSecrets>,
    pub flags: Arc<Flags>,
    pub policy: Arc<Policy>,
    pub governance: Arc<GovernanceRoster>,
    pub repo: Option<Arc<RepoContent>>,
    pub repo_root: Arc<str>,
    pub app: Arc<App>,
    /// Where a request of the server says what it waits for: the server waits, with the thread and the reader free, and asks again.
    /// Without it a handler waits itself.
    pub waits_for: Option<Rc<RefCell<Option<Arc<Latch>>>>>,
    /// It has waited as long as a request may.
    pub waited_out: bool,
    /// Values kept for this request only: the counterpart of `WeakMap<Ctx, T>`.
    pub memo: Rc<Memo>,
    fixed_now: Option<Ms>,
    /// Content that an import replaces and nobody else sees yet (`staged`).
    staged: Option<Rc<RefCell<Content>>>,
    /// `deferThroughputAudit`: on a read-only connection, people whose throughput audit entry is missing.
    deferred: Option<Rc<RefCell<Vec<i64>>>>,
}

impl Ctx {
    /// The connection, for another context. None while a clone of this one lives.
    pub fn into_db(self) -> Option<Db> {
        let Ctx { db, .. } = self;
        Rc::into_inner(db)
    }
    /// `snapshotContext(ctx)`: one instant for status, lease cutoffs and time-dependent public profiles.
    pub fn at_one_instant(&self) -> Ctx {
        Ctx { fixed_now: Some(self.now()), memo: Rc::default(), ..self.clone() }
    }
    /// For a build on a read-only connection, at one instant: missing throughput audit entries are collected, not written.
    pub fn deferring_throughput_audit(&self, now: Ms) -> Ctx {
        Ctx { fixed_now: Some(now), memo: Rc::default(), deferred: Some(Rc::default()), ..self.clone() }
    }
    /// True when the entry of `person` is left to another connection.
    pub fn defer_throughput_audit(&self, person: i64) -> bool {
        if let Some(d) = &self.deferred && !d.borrow().contains(&person) {
            d.borrow_mut().push(person);
        }
        self.deferred.is_some()
    }
    pub fn deferred_throughput(&self) -> Vec<i64> {
        self.deferred.as_ref().map(|d| d.borrow().clone()).unwrap_or_default()
    }
    /// `ctx.now().getTime()`.
    pub fn now(&self) -> Ms {
        self.fixed_now.unwrap_or_else(|| self.app.host.now())
    }
    /// `iso(ctx.now())`.
    pub fn now_iso(&self) -> String {
        js::iso(self.now())
    }
    /// `ctx.random()`.
    pub fn random(&self) -> f64 {
        self.app.host.random()
    }
    /// `randomToken(n)`. The order of draws must be the TypeScript order: see PORTING.md.
    pub fn random_token(&self, bytes: usize) -> String {
        base64url(&self.app.host.random_bytes(bytes))
    }
    /// `randomBytes(n).toString("hex")`: 16 bytes make an envelope boundary (`newBoundary`).
    pub fn random_hex(&self, bytes: usize) -> String {
        hex(&self.app.host.random_bytes(bytes))
    }
    pub fn random_uuid(&self) -> String {
        let mut b = self.app.host.random_bytes(16);
        b[6] = b[6] & 0x0f | 0x40;
        b[8] = b[8] & 0x3f | 0x80;
        let h = hex(&b);
        format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
    }
    /// `ctx.governance = ...; ctx.repo = ...` (and `ctx.policy`): puts new content in force for every later request, and returns
    /// this request's context with it. The old `ctx` keeps the old content, so shadow it: `let ctx = &ctx.replace_content(...)`.
    /// A caller further up that goes on after an import takes a fresh one with `ctx.current()`.
    pub fn replace_content(&self, change: impl FnOnce(&mut Content)) -> Ctx {
        match &self.staged {
            Some(s) => change(&mut s.borrow_mut()),
            None => change(&mut self.app.content.write()),
        }
        self.current()
    }
    /// This context with the content that is in force now.
    pub fn current(&self) -> Ctx {
        let c = match &self.staged { Some(s) => s.borrow().clone(), None => self.app.content.read().clone() };
        Ctx { policy: c.policy, governance: c.governance, repo: c.repo, repo_root: c.repo_root, ..self.clone() }
    }
    /// A context whose `replace_content` only it and its clones see. TypeScript has one thread: nobody sees new content before
    /// the import of it ends. Here reads go on meanwhile, so an import works on staged content and puts it in force at its end.
    pub fn staged(&self) -> Ctx {
        let content = self.app.content.read().clone();
        Ctx { staged: Some(Rc::new(RefCell::new(content))), ..self.clone() }
    }
    pub fn is_staged(&self) -> bool {
        self.staged.is_some()
    }
    /// The staged content, or the content in force.
    pub fn content(&self) -> Content {
        match &self.staged { Some(s) => s.borrow().clone(), None => self.app.content.read().clone() }
    }
    /// Runs an import on staged content and puts the result in force, also after a failure: TypeScript leaves what the import
    /// had assigned by then.
    pub fn replacing<T>(&self, import: impl FnOnce(&Ctx) -> Res<T>) -> Res<T> {
        let (ctx, mut out) = (self.staged(), None);
        // One transaction, so that no reader sees its rows with the old content. It commits after an error too: what failed was rolled
        // back by the transaction inside it.
        self.app.publish_unmarked(&self.db, || { out = Some(import(&ctx)); ctx.content() })?;
        out.expect("it ran")
    }
    /// Waits for `latch`, without the connection. An error ends this attempt: `waits_for` says that it is none.
    pub fn wait_for(&self, latch: Arc<Latch>) -> Res {
        if let Some(slot) = &self.waits_for {
            *slot.borrow_mut() = Some(latch);
            return Err(Error::Internal(WAITS.into()));
        }
        self.db.released(|| { latch.block(); Ok(()) })
    }
    /// Tells a dependency something without waiting: `ctx.autoReview.log(line)`. Allowed inside a transaction.
    pub fn tell(&self, dep: &str, function: &str, args: &[Value]) {
        let _ = self.app.outbound.call(dep, function, args);
    }
    /// An outbound call, made without holding the database. An `ApiError` from the dependency passes through; any other
    /// failure is `unavailable: internal-error`, as `authError` makes it. Use `try_call` to look at the failure itself.
    pub fn call(&self, dep: &str, function: &str, args: &[Value]) -> Res<Value> {
        self.try_call(dep, function, args)?.map_err(|e| match e {
            CallError::Api(e) => e.into(),
            CallError::Other(_) | CallError::Pending => ApiError::new(Category::Unavailable, "internal-error").into(),
            CallError::NotPorted(what) => Error::NotPorted(what),
        })
    }
    /// The outer error is ours (a call inside a transaction, or a replay that does not match its trace).
    pub fn try_call(&self, dep: &str, function: &str, args: &[Value]) -> Res<Result<Value, CallError>> {
        self.db.released(|| Ok(self.app.outbound.call(dep, function, args)))
    }
    /// `try_call` for a caller that waits no longer than `deadline`.
    pub fn try_call_until(&self, dep: &str, function: &str, args: &[Value], deadline: Instant) -> Res<Result<Value, CallError>> {
        self.db.released(|| Ok(self.app.outbound.call_until(dep, function, args, deadline)))
    }
    /// A decoded outbound answer. One that does not fit its type is an internal error.
    pub fn decode<T: serde::de::DeserializeOwned>(v: Value) -> Res<T> {
        serde_json::from_value(v).map_err(|e| Error::Internal(format!("outbound answer: {e}")))
    }
}
