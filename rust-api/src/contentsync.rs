//! Content sync from main (ADR 0031). The release tarball's content/ is fixed at packaging time; this module keeps the API's
//! content current between releases: on a push to main, and on a fallback timer, it fetches the public repo at the pushed (or
//! latest main) commit into a versioned directory outside the release, verifies it, imports it, and only then swaps `current`
//! atomically. Any failure keeps the last good content and is audited and logged with the stable marker
//! "ALERT content-sync-failed". Reads only: GitHub's commits, compare and tarball endpoints. Mirrors api/src/contentsync.ts.
//!
//! **What is held when.** Fetching, unpacking and loading hold no lock and no connection. The import holds the writer, so other
//! writes wait for it, and reads go on with the old content and the old rows: the import works on staged content
//! (`Ctx::staged`), and the new rows and the new content come into force together (`App::publish`).
use crate::{
    audit::{AuditInput, append_audit}, checker::{loader, model::RepoContent, policy::Policy}, context::App, db::{Db, Shared}, http_client::{Base, Fault, Http, Stop, read_json, send, within},
    issuefiler::ReadCredential, js, tasks::{ImportResult, forget_answered_duplicates, import_repo}, util::{Error, Object},
};
use futures_util::{FutureExt, StreamExt, future::{BoxFuture, Shared as SharedFuture}};
use parking_lot::Mutex;
use regex::Regex;
use reqwest::{Method, Response, header};
use serde_json::{Value, json};
use std::{
    fs, io::Write as _, os::unix::fs::{DirBuilderExt, MetadataExt, symlink}, path::{Path, PathBuf}, process::Stdio, sync::{Arc, LazyLock, OnceLock}, time::{Duration, SystemTime},
};
use tokio::{io::AsyncReadExt, sync::mpsc, task::{AbortHandle, spawn_blocking}, time::Instant};

const KEEP: usize = 3;

pub fn is_commit_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Clone, Debug, PartialEq)]
pub struct CommitInfo {
    pub sha: String,
    /// Committer date, ISO 8601.
    pub date: String,
}

/// `message` can hold anything: only `SAFE_FETCH_DETAIL` decides what the alert and the audit show. `code` is that of a file error.
#[derive(Clone, Debug, PartialEq)]
pub struct SyncError {
    pub message: String,
    pub code: Option<&'static str>,
}
impl SyncError {
    pub fn new(message: impl Into<String>) -> SyncError {
        SyncError { message: message.into(), code: None }
    }
    fn io(e: &std::io::Error) -> SyncError {
        SyncError { message: e.to_string(), code: e.raw_os_error().and_then(file_code) }
    }
}
/// The loader gives its errors as text, with the number of the system's error at the end.
impl From<String> for SyncError {
    fn from(message: String) -> SyncError {
        static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(os error ([0-9]+)\)$").unwrap());
        let code = NUMBER.captures(&message).and_then(|m| file_code(m[1].parse().ok()?));
        SyncError { message, code }
    }
}
/// The numbers are Linux's.
fn file_code(n: i32) -> Option<&'static str> {
    Some(match n { 2 => "ENOENT", 5 => "EIO", 13 => "EACCES", 28 => "ENOSPC", 30 => "EROFS", _ => return None })
}

type Fetch<'a, T> = BoxFuture<'a, Result<T, SyncError>>;

/// Read-only access to the public content repo. A request that only asks may be dropped at any time. `tarball_to_file` is not
/// dropped: it returns soon after `stop`, when nothing writes to `dest` any more.
pub trait ContentFetcher: Send + Sync {
    /// The head of main; None when unchanged since the last call (conditional request).
    fn latest(&self) -> Fetch<'_, Option<CommitInfo>>;
    fn commit<'a>(&'a self, sha: &'a str) -> Fetch<'a, CommitInfo>;
    /// A gzip tarball of the repo at `sha` (GitHub's: one top directory `<owner>-<repo>-<short sha>/`).
    fn tarball_to_file<'a>(&'a self, sha: &'a str, dest: &'a Path, stop: &'a Stop) -> Fetch<'a, ()>;
    /// True when `sha` is already contained in `head` (the same commit or an ancestor of it). None: cannot tell.
    fn contains<'a>(&'a self, _head: &'a str, _sha: &'a str) -> Fetch<'a, Option<bool>> {
        async { Ok(None) }.boxed()
    }
    /// Called after every sync. `ok` is true when the commit `latest()` returned (if any) was imported or deliberately skipped.
    /// A fetcher with a conditional main lookup keeps that response's ETag only then, and forgets its ETag when `ok` is false, so
    /// a failed sync is retried by the next poll instead of answered with 304.
    fn settle(&self, _ok: bool) {}
}

/// A `GitHubContentFetcher` error: a request path of commit IDs and a fixed message, nothing foreign.
static SAFE_FETCH_DETAIL: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!(
    r"^(?:commits/(?:main|[0-9a-f]{40})|compare/[0-9a-f]{40}\.\.\.[0-9a-f]{40}|tarball/[0-9a-f]{40}): (?:request timed out|request failed|aborted|",
    r"invalid response(?: body or JSON)?|HTTP [0-9]{3}|no sha or invalid commit metadata|GitHub read credential unavailable|tarball file close failed|",
    r"Transport error(?:: (?:[A-Z_]+|connection refused|DNS lookup failed|TLS failure))?)$",
)).unwrap());

#[derive(Default)]
struct Etags {
    /// ETag of the last main lookup whose commit was dealt with; sent as If-None-Match.
    etag: Option<String>,
    /// ETag of the latest main lookup, held until `settle` says whether its commit was dealt with.
    pending: Option<Option<String>>,
}

/// GitHub REST, unauthenticated or with a read-only token; ETag on the main lookup so the timer costs no rate limit.
pub struct GitHubContentFetcher {
    pub http: Http,
    /// https://api.github.com
    pub api: Base,
    pub repo: String,
    /// Without one the requests are anonymous, and GitHub allows 60 of those an hour per address: on 2026-12-13 a busy merge
    /// queue used them up and every sync failed with HTTP 403.
    pub token: Option<ReadCredential>,
    /// Of one request, its credential and body included; four times as long for the tarball.
    pub timeout: Duration,
    etags: Mutex<Etags>,
}

/// What a request ended with, before it has a text.
enum Failure {
    Fault(Fault),
    Text(&'static str),
    Status(u16),
}
impl From<Fault> for Failure {
    fn from(f: Fault) -> Failure {
        Failure::Fault(f)
    }
}
impl Failure {
    fn text(&self) -> String {
        match self {
            Failure::Fault(Fault::Timeout) => "request timed out".into(),
            Failure::Fault(Fault::Transport("")) => "Transport error".into(),
            Failure::Fault(Fault::Transport("EPROTO")) => "Transport error: TLS failure".into(),
            Failure::Fault(Fault::Transport(code)) => format!("Transport error: {code}"),
            Failure::Fault(Fault::Body) => "invalid response body or JSON".into(),
            Failure::Fault(Fault::Redirect) => "request failed".into(),
            Failure::Text(t) => (*t).into(),
            Failure::Status(s) => format!("HTTP {s}"),
        }
    }
}

async fn read_commit(r: Response) -> Result<CommitInfo, Failure> {
    const INVALID: Failure = Failure::Text("no sha or invalid commit metadata");
    let v = read_json(r).await?;
    let Some(sha) = v.get("sha").and_then(Value::as_str).filter(|s| is_commit_sha(s)) else { return Err(INVALID) };
    // Each level may be absent or null.
    let mut at = Some(&v);
    for key in ["commit", "committer"] {
        at = match at.and_then(|v| v.get(key)) { None | Some(Value::Null) => None, Some(v) if v.is_object() => Some(v), Some(_) => return Err(INVALID) };
    }
    let date = match at.and_then(|v| v.get("date")) { None | Some(Value::Null) => String::new(), Some(Value::String(d)) => d.clone(), Some(_) => return Err(INVALID) };
    Ok(CommitInfo { sha: sha.to_owned(), date })
}

impl GitHubContentFetcher {
    pub fn new(http: Http, api: Base, repo: &str, token: Option<ReadCredential>, timeout: Duration) -> GitHubContentFetcher {
        GitHubContentFetcher { http, api, repo: repo.to_owned(), token, timeout, etags: Mutex::default() }
    }

    async fn open(&self, path: &str, etag: Option<&str>) -> Result<Response, Failure> {
        let token = match &self.token { None => None, Some(t) => Some(t.get().await.map_err(|_| Failure::Text("GitHub read credential unavailable"))?) };
        let mut request = self.http.request(Method::GET, &self.api.at(&format!("/repos/{}/{path}", self.repo))).header(header::ACCEPT, "application/vnd.github+json");
        // Not sent to another host that a redirect leads to (the tarball's).
        if let Some(t) = &token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if let Some(e) = etag {
            request = request.header(header::IF_NONE_MATCH, e);
        }
        let response = send(request).await?;
        if response.status().as_u16() == 401 && let (Some(c), Some(t)) = (&self.token, &token) {
            c.invalidate(t);
        }
        Ok(response)
    }

    async fn get<T>(&self, path: &str, limit: Duration, work: impl Future<Output = Result<T, Failure>>) -> Result<T, SyncError> {
        let out = within(limit, async { Ok(work.await) }).await.unwrap_or_else(|f| Err(f.into()));
        out.map_err(|f| SyncError::new(format!("{path}: {}", f.text())))
    }

    async fn download(&self, path: &str, chunks: mpsc::Sender<bytes::Bytes>) -> Result<(), Failure> {
        let response = self.open(path, None).await?;
        if !response.status().is_success() {
            return Err(Failure::Status(response.status().as_u16()));
        }
        let mut body = response.bytes_stream();
        while let Some(chunk) = body.next().await {
            if chunks.send(chunk.map_err(|_| Failure::Fault(Fault::Body))?).await.is_err() {
                break; // The writer failed and says so.
            }
        }
        Ok(())
    }
}

impl ContentFetcher for GitHubContentFetcher {
    fn latest(&self) -> Fetch<'_, Option<CommitInfo>> {
        let etag = self.etags.lock().etag.clone();
        self.get("commits/main", self.timeout, async move {
            let r = self.open("commits/main", etag.as_deref()).await?;
            match r.status().as_u16() {
                304 => Ok(None),
                200..300 => {
                    let etag = r.headers().get(header::ETAG).and_then(|e| e.to_str().ok()).map(str::to_owned);
                    let commit = read_commit(r).await?;
                    self.etags.lock().pending = Some(etag);
                    Ok(Some(commit))
                }
                s => Err(Failure::Status(s)),
            }
        }).boxed()
    }

    fn commit<'a>(&'a self, sha: &'a str) -> Fetch<'a, CommitInfo> {
        async move {
            let path = format!("commits/{sha}");
            self.get(&path, self.timeout, async {
                let r = self.open(&path, None).await?;
                if r.status().is_success() { read_commit(r).await } else { Err(Failure::Status(r.status().as_u16())) }
            }).await
        }.boxed()
    }

    fn contains<'a>(&'a self, head: &'a str, sha: &'a str) -> Fetch<'a, Option<bool>> {
        async move {
            let path = format!("compare/{sha}...{head}");
            self.get(&path, self.timeout, async {
                let r = self.open(&path, None).await?;
                match r.status().as_u16() {
                    // A release cut from an unreachable commit cannot be shown to contain `sha`.
                    404 => Ok(Some(false)),
                    200..300 => match read_json(r).await?.get("status").and_then(Value::as_str) {
                        Some("ahead" | "identical") => Ok(Some(true)),
                        Some("behind" | "diverged") => Ok(Some(false)),
                        _ => Err(Failure::Text("invalid response")),
                    },
                    s => Err(Failure::Status(s)),
                }
            }).await
        }.boxed()
    }

    fn tarball_to_file<'a>(&'a self, sha: &'a str, dest: &'a Path, stop: &'a Stop) -> Fetch<'a, ()> {
        async move {
            let path = format!("tarball/{sha}");
            // One thread writes while this task reads, at most four chunks ahead: the archive is never in memory. The thread ends
            // when the download does, whole or cut, and is waited for: after this nothing touches the workspace.
            let (chunks, mut written) = mpsc::channel::<bytes::Bytes>(4);
            let file = dest.to_owned();
            let writer = spawn_blocking(move || -> std::io::Result<()> {
                let mut file = fs::File::create(file)?;
                while let Some(chunk) = written.blocking_recv() {
                    file.write_all(&chunk)?;
                }
                Ok(())
            });
            let out = tokio::select! {
                out = self.get(&path, 4 * self.timeout, self.download(&path, chunks)) => out,
                () = stop.wait() => Err(SyncError::new(format!("{path}: aborted"))),
            };
            let written = writer.await;
            out.and_then(|()| if matches!(written, Ok(Ok(()))) { Ok(()) } else { Err(SyncError::new(format!("{path}: request failed"))) })
        }.boxed()
    }

    fn settle(&self, ok: bool) {
        let mut e = self.etags.lock();
        match (ok, e.pending.take()) { (false, _) => e.etag = None, (true, Some(etag)) => e.etag = etag, (true, None) => {} }
    }
}

// ---- the state on disk ------------------------------------------------------------------------------------------------------------

/// Where the content of this process starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Boot {
    pub root: PathBuf,
    /// "release" | "synced"
    pub source: &'static str,
    pub sha: Option<String>,
    pub date: Option<String>,
}

fn json_object(file: &Path) -> Option<Object> {
    match js::parse(&fs::read_to_string(file).ok()?)? { Value::Object(o) => Some(o), _ => None }
}
/// An optional field: `Err` when it is there but no string.
fn optional(o: &Object, key: &str) -> Result<Option<String>, ()> {
    match o.get(key) { None => Ok(None), Some(Value::String(s)) => Ok(Some(s.clone())), Some(_) => Err(()) }
}

/// The release's own commit and date (release.json beside content/, written by scripts/package/host.ts).
pub fn release_info(content_root: &Path) -> (Option<String>, Option<String>) {
    let read = || {
        let o = json_object(&content_root.parent()?.join("release.json"))?;
        let (sha, date) = (optional(&o, "git_commit").ok()?, optional(&o, "git_commit_date").ok()?);
        sha.as_deref().is_none_or(is_commit_sha).then_some((sha, date.filter(|d| !d.is_empty())))
    };
    read().unwrap_or_default()
}

struct SyncState {
    sha: String,
    date: String,
    at: String,
    synced_at: Option<String>,
}

fn read_state(state_dir: &Path) -> Option<SyncState> {
    let o = json_object(&state_dir.join("state.json"))?;
    let text = |k: &str| optional(&o, k).ok()?;
    let s = SyncState { sha: text("sha").filter(|s| is_commit_sha(s))?, date: text("date")?, at: text("at")?, synced_at: optional(&o, "synced_at").ok()? };
    fs::symlink_metadata(state_dir.join(&s.sha)).ok()?.is_dir().then_some(s)
}

/// Boot choice (ADR 0031): the last synced content if it was synced or committed strictly after the release's commit, else the
/// release. Merge-queue commits carry the timestamp when their queue group was built (which can be earlier than an intervening
/// direct push's commit timestamp), so comparing the commit date alone rolled content backward on restart and caused false ledger
/// reversals; taking the later of sync time and commit date keeps `state.json` authoritative whenever content-sync ran after the
/// release commit was made, while a newly packaged release cut after `state.json` was written still wins. A release without a
/// recorded date is treated as newer; the immediate sync after boot then moves to the latest main either way.
pub fn boot_content_root(release_root: &Path, state_dir: &Path) -> Boot {
    let (sha, date) = release_info(release_root);
    if let (Some(st), Some(released)) = (read_state(state_dir).filter(|st| Some(&st.sha) != sha.as_ref()), date.as_deref()) {
        let synced = js::parse_date(st.synced_at.as_deref().unwrap_or(&st.at)).max(js::parse_date(&st.date));
        if js::parse_date(released).zip(synced).is_some_and(|(released, synced)| synced > released) {
            return Boot { root: state_dir.join(&st.sha), source: "synced", sha: Some(st.sha), date: Some(st.date) };
        }
    }
    Boot { root: release_root.to_owned(), source: "release", sha, date }
}

// ---- the sync ---------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub enum SyncOutcome {
    Imported { sha: String, result: Value },
    Unchanged { sha: Option<String> },
    Older { sha: String, current: String },
    Failed { sha: Option<String>, error: String },
}
impl SyncOutcome {
    pub fn status(&self) -> &'static str {
        match self { SyncOutcome::Imported { .. } => "imported", SyncOutcome::Unchanged { .. } => "unchanged", SyncOutcome::Older { .. } => "older", SyncOutcome::Failed { .. } => "failed" }
    }
}

/// Loads a checkout, next to the content in force (`loader::load_repo_after`).
pub type LoadRepo = Arc<dyn Fn(&Path, Option<&RepoContent>) -> Result<RepoContent, String> + Send + Sync>;
pub type Validate = Arc<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

pub struct ContentSyncOptions {
    /// Versioned content directories live here: `<stateDir>/<sha>/`, `<stateDir>/current` -> `<sha>`, `state.json`.
    pub state_dir: PathBuf,
    pub fetcher: Arc<dyn ContentFetcher>,
    pub log: Log,
    /// Least time from the end of one run to the start of the next; triggers inside it collapse into one later run.
    pub min_gap: Duration,
    /// The loader; tests hold it up.
    pub load: LoadRepo,
    /// Checks of a checkout that becomes the next boot root: its config/project.json and keyring.
    pub validate: Option<Validate>,
    /// Commit the API's content is at when the process starts.
    pub sha: Option<String>,
    pub date: Option<String>,
}

type Run = SharedFuture<BoxFuture<'static, SyncOutcome>>;

#[derive(Default)]
struct State {
    running: Option<Run>,
    /// None: nothing queued; Some(None): "latest".
    queued: Option<Option<String>>,
    /// When the last run ended, and the timer of a run held back by `min_gap`.
    last_end: Option<Instant>,
    timer: Option<AbortHandle>,
    /// Commit the API's content is at (release commit at boot, then each synced commit).
    sha: Option<String>,
    date: Option<String>,
}

pub struct ContentSync {
    app: Arc<App>,
    writer: Shared,
    opts: ContentSyncOptions,
    stop: Stop,
    state: Mutex<State>,
    /// Called when new content has come into force and the writer is free again.
    pub imported: OnceLock<Box<dyn Fn() + Send + Sync>>,
}

/// Resident set in MiB, logged at each step of an import to show which step adds memory.
pub fn resident_mib() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    status.lines().find_map(|l| l.strip_prefix("VmRSS:")).and_then(|v| v.trim().split(' ').next()?.parse::<u64>().ok()).unwrap_or(0) / 1024
}

/// Blocking work that a stop does not interrupt. A panic is an error like another.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, SyncError> + Send + 'static) -> Result<T, SyncError> {
    spawn_blocking(f).await.unwrap_or_else(|_| Err(SyncError::new("panicked")))
}

struct Verified {
    dir: PathBuf,
    policy: Policy,
    repo: RepoContent,
}

const CANCELLED: &str = "content sync cancelled";

impl ContentSync {
    pub fn new(app: Arc<App>, writer: Shared, opts: ContentSyncOptions) -> Arc<ContentSync> {
        let state = State { sha: opts.sha.clone(), date: opts.date.clone(), ..State::default() };
        Arc::new(ContentSync { app, writer, opts, stop: Stop::default(), state: Mutex::new(state), imported: OnceLock::new() })
    }
    pub fn current_sha(&self) -> Option<String> {
        self.state.lock().sha.clone()
    }
    /// Whether a run is under way or waits.
    pub fn is_busy(&self) -> bool {
        let s = self.state.lock();
        s.running.is_some() || s.queued.is_some() || s.timer.is_some()
    }
    /// Whether a run waits for the gap to pass.
    pub fn is_held(&self) -> bool {
        self.state.lock().timer.is_some()
    }
    fn log(&self, line: &str) {
        (self.opts.log)(line);
    }

    /// Fire and forget (push events, timer). Coalesces: one run at a time, at most one queued behind it. Needs a tokio runtime.
    pub fn trigger(self: &Arc<Self>, sha: Option<String>) -> Value {
        let out = json!({ "scheduled": true, "sha": sha });
        if self.stop.stopped() {
            return out;
        }
        self.schedule(&mut self.state.lock(), sha);
        out
    }

    /// `trigger` under the lock.
    fn schedule(self: &Arc<Self>, s: &mut State, sha: Option<String>) {
        if self.stop.stopped() {
            return;
        }
        if s.running.is_some() {
            s.queued = Some(sha);
        } else if s.timer.is_none() {
            let due = s.last_end.map(|end| end + self.opts.min_gap).filter(|due| *due > Instant::now());
            let Some(due) = due else {
                return drop(self.start(s, sha));
            };
            let sync = self.clone();
            s.timer = Some(tokio::spawn(async move {
                tokio::time::sleep_until(due).await;
                sync.state.lock().timer = None;
                drop(sync.sync(None)); // one latest-main lookup for all pushes inside the gap
            }).abort_handle());
        }
    }

    /// Stop before HTTP drains so late pushes cannot rearm the timer or publish content.
    pub fn stop(&self) {
        let mut s = self.state.lock();
        s.queued = None;
        if let Some(t) = s.timer.take() {
            t.abort();
        }
        self.stop.stop();
    }

    /// Cancel queued work and wait for the active run and its cleanup.
    pub async fn drain(&self) {
        self.stop();
        loop {
            let Some(run) = self.state.lock().running.clone() else { return };
            run.await;
        }
    }

    /// Runs one sync now, or joins the one that runs.
    pub fn sync(self: &Arc<Self>, sha: Option<String>) -> Run {
        self.start(&mut self.state.lock(), sha)
    }

    /// Under the lock, so that a push is never lost between looking for a run and starting one.
    fn start(self: &Arc<Self>, s: &mut State, sha: Option<String>) -> Run {
        if let Some(t) = s.timer.take() {
            t.abort();
        }
        if let Some(run) = &s.running {
            return run.clone();
        }
        if self.stop.stopped() {
            return async { SyncOutcome::Failed { sha, error: "content sync closed".into() } }.boxed().shared();
        }
        let this = self.clone();
        // In a task of its own: it goes on when nobody waits for it.
        let task = tokio::spawn(async move {
            let failed = |sha: &Option<String>| SyncOutcome::Failed { sha: sha.clone(), error: CANCELLED.into() };
            let out = if this.stop.stopped() { failed(&sha) } else { this.attempt(&sha).await.unwrap_or_else(|Cancelled| failed(&sha)) };
            this.opts.fetcher.settle(out.status() != "failed");
            // What waits is scheduled before anybody else can look: a push that came later would run first, and the older commit would
            // then replace it, unless the newer one contains it. After a force-push it need not.
            let mut s = this.state.lock();
            s.running = None;
            s.last_end = Some(Instant::now());
            if let Some(next) = s.queued.take() {
                this.schedule(&mut s, next);
            }
            drop(s);
            out
        });
        let run = async { task.await.unwrap_or_else(|_| SyncOutcome::Failed { sha: None, error: "content sync panicked".into() }) }.boxed().shared();
        s.running = Some(run.clone());
        run
    }

    /// A request, cut when the server stops.
    async fn asked<T>(&self, request: Fetch<'_, T>) -> Result<Result<T, SyncError>, Cancelled> {
        let out = tokio::select! { out = request => out, () = self.stop.wait() => return Err(Cancelled) };
        self.check()?;
        Ok(out)
    }
    fn check(&self) -> Result<(), Cancelled> {
        if self.stop.stopped() { Err(Cancelled) } else { Ok(()) }
    }

    async fn attempt(self: &Arc<Self>, sha: &Option<String>) -> Result<SyncOutcome, Cancelled> {
        let mut at = Progress { stage: "commit", candidate: sha.clone() };
        let out = self.steps(sha, &mut at).await?;
        let Err(e) = out else { return Ok(out.unwrap()) };
        self.check()?;
        let Progress { stage, candidate } = at;
        let file = e.code.filter(|_| stage == "verify" || stage == "publish");
        let reason = file.map_or(format!("{stage} failed"), |code| format!("{stage} failed: {code}"));
        let error = js::slice(&e.message, 0, 500).into_owned();
        // The caller can see any foreign message; only the GitHub fetcher's fixed messages reach the alert and the audit
        // (2026-12-15: every ALERT said "commit failed" and hid the cause).
        let detail = Some(error.clone()).filter(|e| SAFE_FETCH_DETAIL.is_match(e));
        let mut shown = json!({ "msg": "content-sync.failed", "stage": stage, "reason": reason });
        if let Some(d) = &detail {
            shown["detail"] = d.as_str().into();
        }
        self.log(&format!("ALERT content-sync-failed {}", js::stringify(&shown)));
        let (this, object) = (self.clone(), candidate.clone().filter(|c| is_commit_sha(c)).unwrap_or("main".into()));
        // The audit is best effort.
        let _ = blocking(move || {
            let ctx = this.app.ctx(Db::hold(&this.writer));
            let mut data = json!({ "kept": this.current_sha() });
            if let Some(d) = detail {
                data["detail"] = d.into();
            }
            append_audit(&ctx, AuditInput {
                at: ctx.now_iso(), actor: "system:content-sync".into(), op: "content.sync", object, new_state: Some("failed".into()), reason: Some(reason),
                request_id: "content-sync".into(), data, ..Default::default()
            }).map(drop).map_err(internal)
        }).await;
        Ok(SyncOutcome::Failed { sha: candidate, error })
    }

    async fn steps(self: &Arc<Self>, sha: &Option<String>, at: &mut Progress) -> Result<Result<SyncOutcome, SyncError>, Cancelled> {
        /// `?` for the inner error.
        macro_rules! ok { ($e:expr) => { match $e { Ok(v) => v, Err(e) => return Ok(Err(e)) } } }
        let started = Instant::now();
        let fetcher = &self.opts.fetcher;
        if let Some(s) = sha.as_ref().filter(|s| !is_commit_sha(s)) {
            return Ok(Err(SyncError::new(format!("not a commit sha: {s}"))));
        }
        // Reclaim workspaces even on an unchanged poll after a restart.
        let this = self.clone();
        let _ = blocking(move || { this.reclaim_stale_workspaces(); Ok(()) }).await;
        self.check()?;
        let target = match sha { Some(s) => Some(ok!(self.asked(fetcher.commit(s)).await?)), None => ok!(self.asked(fetcher.latest()).await?) };
        let (current, current_date) = { let s = self.state.lock(); (s.sha.clone(), s.date.clone()) };
        let Some(target) = target else { return Ok(Ok(SyncOutcome::Unchanged { sha: current })) };
        at.candidate = Some(target.sha.clone());
        if !is_commit_sha(&target.sha) {
            return Ok(Err(SyncError::new("invalid commit sha")));
        }
        if let Some(s) = sha.as_ref().filter(|s| **s != target.sha) {
            return Ok(Err(SyncError::new(format!("commit lookup returned {}, expected {s}", target.sha))));
        }
        if Some(&target.sha) == current.as_ref() {
            return Ok(Ok(SyncOutcome::Unchanged { sha: current }));
        }
        // Ancestry decides, not dates: merge-queue commits carry the date their group was built, so a child can be dated before
        // its parent, and a release can be cut from a commit dated after main's head (2026-12-13: syncing stopped for both
        // reasons, and a delayed push could have rolled content back). Skip `target` only when the content in use already
        // contains it; otherwise import it, which includes a current commit that is not on main (a release cut from a branch, or
        // a main that was force-pushed). One compare per candidate import; the unchanged paths above cost none. A fetcher that
        // cannot answer `contains` keeps the date rule.
        at.stage = "compare";
        let contained = match &current { Some(c) => ok!(self.asked(fetcher.contains(c, &target.sha)).await?), None => None };
        let older = contained.unwrap_or_else(|| {
            current_date.and_then(|d| js::parse_date(&d)).zip(js::parse_date(&target.date)).is_some_and(|(current, target)| target < current)
        });
        if older {
            self.log(&js::stringify(&json!({ "msg": "content-sync.older", "sha": target.sha, "current": current })));
            return Ok(Ok(SyncOutcome::Older { sha: target.sha, current: current.unwrap_or_default() }));
        }
        at.stage = "verify";
        let before = resident_mib();
        let verified = ok!(self.fetch_verified(&target.sha).await?);
        let loaded = resident_mib();
        at.stage = "publish";
        let this = self.clone();
        let commit = target.clone();
        let Some(result) = ok!(blocking(move || this.import_and_swap(verified, &commit)).await) else { return Err(Cancelled) };
        if let Some(tell) = self.imported.get() {
            tell();
        }
        let mut line = json!({
            "msg": "content-sync.imported", "sha": target.sha, "duration_ms": started.elapsed().as_millis() as u64,
            "memory_mib": { "before": { "rss": before }, "loaded": { "rss": loaded }, "imported": { "rss": resident_mib() } },
        });
        let result = json!(result);
        line.as_object_mut().unwrap().extend(result.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.clone())));
        self.log(&js::stringify(&line));
        // Keep cleanup inside the single-flight run so a new import cannot reuse a directory being removed.
        let this = self.clone();
        if blocking(move || this.prune()).await.is_err() {
            self.log("{\"msg\":\"content-sync.prune_failed\"}");
        }
        Ok(Ok(SyncOutcome::Imported { sha: target.sha, result }))
    }

    fn remove(&self, path: &Path) {
        if fs::remove_dir_all(path).is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound) {
            self.log("{\"msg\":\"content-sync.cleanup_failed\"}");
        }
    }

    /// Removes the workspaces of processes that are gone.
    fn reclaim_stale_workspaces(&self) {
        static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\.tmp-[0-9a-f]{40}-([1-9][0-9]{0,9})(?:-[a-zA-Z0-9]{6})?$").unwrap());
        for e in fs::read_dir(&self.opts.state_dir).into_iter().flatten().flatten() {
            if self.stop.stopped() {
                return;
            }
            // `file_type` does not follow a link.
            if !e.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let Some(pid) = e.file_name().to_str().and_then(|n| NAME.captures(n)?[1].parse::<u32>().ok()).filter(|p| *p != std::process::id() && *p <= i32::MAX as u32) else { continue };
            // A live or reused PID still owns its workspace. /proc shows every process, whoever owns it.
            if Path::new("/proc/self").exists() && !Path::new(&format!("/proc/{pid}")).exists() {
                self.remove(&e.path());
            }
        }
    }

    /// Download, unpack, check that the top directory names the commit, and load it.
    async fn fetch_verified(self: &Arc<Self>, sha: &str) -> Result<Result<Verified, SyncError>, Cancelled> {
        let final_dir = self.opts.state_dir.join(sha);
        let (state_dir, dir) = (self.opts.state_dir.clone(), final_dir.clone());
        let prefix = format!(".tmp-{sha}-{}-", std::process::id());
        let workspace = blocking(move || {
            fs::create_dir_all(&state_dir).map_err(|e| SyncError::io(&e))?;
            match fs::symlink_metadata(&dir) {
                Ok(m) if m.is_dir() => Ok(None),
                Ok(_) => Err(SyncError::new("cached content is not a directory")),
                Err(_) => temp_dir(&state_dir, &prefix).map(Some).map_err(|e| SyncError::io(&e)),
            }
        }).await;
        let workspace = match workspace { Ok(w) => w, Err(e) => return Ok(Err(e)) };
        let out = self.verify(sha, final_dir, workspace.as_deref()).await;
        if let Some(w) = workspace {
            let this = self.clone();
            let _ = blocking(move || { this.remove(&w); Ok(()) }).await;
        }
        out
    }

    async fn verify(self: &Arc<Self>, sha: &str, final_dir: PathBuf, workspace: Option<&Path>) -> Result<Result<Verified, SyncError>, Cancelled> {
        self.check()?;
        let root = match workspace {
            None => final_dir.clone(),
            Some(w) => match self.extract(sha, w).await? { Ok(root) => root, Err(e) => return Ok(Err(e)) },
        };
        let (this, fresh) = (self.clone(), workspace.is_some());
        // The load is not interrupted; a stop during it is seen after it.
        let loaded = blocking(move || {
            if let Some(validate) = &this.opts.validate {
                validate(&root)?;
            }
            let policy = loader::load_policy(&root)?;
            let now = this.app.content.read().repo.clone();
            let repo = (this.opts.load)(&root, now.as_deref())?;
            Ok((root, policy, repo))
        }).await;
        self.check()?;
        Ok(match loaded {
            Err(e) => Err(e),
            Ok((root, policy, mut repo)) => blocking(move || {
                if fresh {
                    fs::rename(&root, &final_dir).map_err(|e| SyncError::io(&e))?;
                    repo.root = final_dir.to_string_lossy().into_owned();
                }
                Ok(Verified { dir: final_dir, policy, repo })
            }).await,
        })
    }

    async fn extract(&self, sha: &str, workspace: &Path) -> Result<Result<PathBuf, SyncError>, Cancelled> {
        let (file, out) = (workspace.join("content.tar.gz"), workspace.join("x"));
        let fetched = self.opts.fetcher.tarball_to_file(sha, &file, &self.stop).await;
        self.check()?;
        if let Err(e) = fetched {
            return Ok(Err(e));
        }
        if let Err(e) = fs::create_dir(&out) {
            return Ok(Err(SyncError::io(&e)));
        }
        if let Err(e) = self.untar(&file, &out).await? {
            return Ok(Err(e));
        }
        let sha = sha.to_owned();
        Ok(blocking(move || {
            static TOP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-([0-9a-f]{7,40})$").unwrap());
            let tops: Vec<_> = fs::read_dir(&out).map_err(|e| SyncError::io(&e))?.flatten().collect();
            let [top] = &tops[..] else { return Err(SyncError::new(format!("tarball must have one top directory, got {}", tops.len()))) };
            if !top.file_type().is_ok_and(|t| t.is_dir()) {
                return Err(SyncError::new("tarball must have one top directory, got 1"));
            }
            let name = top.file_name().to_string_lossy().into_owned();
            if !TOP.captures(&name).is_some_and(|m| sha.starts_with(&m[1])) {
                return Err(SyncError::new(format!("tarball top directory {name} does not name commit {sha}")));
            }
            let root = out.join(name);
            if root.join("config/project.json").exists() { Ok(root) } else { Err(SyncError::new("content has no config/project.json")) }
        }).await)
    }

    /// Never returns while tar still writes into the workspace.
    async fn untar(&self, file: &Path, out: &Path) -> Result<Result<(), SyncError>, Cancelled> {
        let child = tokio::process::Command::new("tar").arg("-xzf").arg(file).arg("-C").arg(out).args(["--no-same-owner", "--no-same-permissions"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).kill_on_drop(true).spawn();
        let mut child = match child { Ok(c) => c, Err(e) => return Ok(Err(SyncError::new(format!("tar: {e}")))) };
        let mut stderr = child.stderr.take().expect("piped");
        let work = async {
            let (mut text, mut chunk) = (Vec::new(), [0; 1024]);
            // Reads to the end, keeps the beginning.
            while let Ok(n @ 1..) = stderr.read(&mut chunk).await {
                if text.len() < 500 {
                    text.extend_from_slice(&chunk[..n]);
                }
            }
            (child.wait().await, String::from_utf8_lossy(&text).trim().to_owned())
        };
        let ended = tokio::select! { r = work => Some(r), () = self.stop.wait() => None };
        let Some((status, text)) = ended else {
            let _ = child.kill().await; // SIGKILL, then waits.
            return Err(Cancelled);
        };
        Ok(match status {
            Ok(s) if s.success() => Ok(()),
            s => {
                let text = if text.is_empty() { s.map_or_else(|e| e.to_string(), |s| s.code().map_or("killed".into(), |c| format!("exit {c}"))) } else { text };
                Err(SyncError::new(format!("tar: {}", js::slice(&text, 0, 200))))
            }
        })
    }

    /// Import first; swap `current` and state.json only after the import succeeded. None: the server stopped before it began.
    fn import_and_swap(&self, v: Verified, target: &CommitInfo) -> Result<Option<ImportResult>, SyncError> {
        let db = Db::hold(&self.writer);
        // The wait for the writer can be long.
        if self.stop.stopped() {
            return Ok(None);
        }
        let ctx = &self.app.ctx(db).staged();
        let io = |e: std::io::Error| SyncError::io(&e);
        let state_dir = &self.opts.state_dir;
        let (link, state_file) = (state_dir.join("current"), state_dir.join("state.json"));
        let stage = temp_dir(state_dir, ".publish-").map_err(io)?;
        let (next_link, next_state, prior_link, prior_state) = (stage.join("current"), stage.join("state.json"), stage.join("prior-current"), stage.join("prior-state.json"));
        let (mut link_published, mut state_published) = (false, false);
        // A file error inside the transaction keeps its code.
        let mut failed = None;
        let result = (|| {
            if fs::symlink_metadata(&link).is_ok() {
                symlink(fs::read_link(&link).map_err(io)?, &prior_link).map_err(io)?;
            }
            if state_file.exists() {
                fs::copy(&state_file, &prior_state).map_err(io)?;
            }
            symlink(&target.sha, &next_link).map_err(io)?;
            let synced_at = ctx.now_iso();
            let state = json!({ "sha": target.sha, "date": target.date, "at": synced_at, "synced_at": synced_at });
            fs::write(&next_state, format!("{}\n", js::stringify(&state))).map_err(io)?;
            // All nested imports use savepoints; a failed publication also rolls back the ledger and queue.
            self.app.publish(&ctx.db, || {
                let ctx = &ctx.replace_content(|c| (c.policy, c.repo_root) = (Arc::new(v.policy), v.dir.to_string_lossy().into()));
                let imported = import_repo(ctx, "content-sync", "system:content-sync", Some(Arc::new(v.repo)), true)?;
                let mut data = json!(imported);
                data["date"] = target.date.as_str().into();
                let entry = append_audit(ctx, AuditInput {
                    at: ctx.now_iso(), actor: "system:content-sync".into(), op: "content.sync", object: target.sha.clone(), prior_state: self.current_sha(), new_state: Some("imported".into()),
                    request_id: "content-sync".into(), data, ..Default::default()
                })?;
                for (from, to, published) in [(&next_link, &link, &mut link_published), (&next_state, &state_file, &mut state_published)] {
                    fs::rename(from, to).map_err(|e| { failed = Some(SyncError::io(&e)); Error::Internal(e.to_string()) })?;
                    *published = true;
                }
                Ok((imported, ctx.content(), entry.seq))
            }).map_err(internal)
        })();
        let mut rollback_failed = false;
        if result.is_ok() {
            let mut s = self.state.lock();
            s.sha = Some(target.sha.clone());
            if !target.date.is_empty() {
                s.date = Some(target.date.clone());
            }
        } else {
            forget_answered_duplicates(ctx);
            for (published, backup, destination, label) in [(link_published, &prior_link, &link, "current"), (state_published, &prior_state, &state_file, "state.json")] {
                if published && (if fs::symlink_metadata(backup).is_ok() { fs::rename(backup, destination) } else { fs::remove_file(destination) }).is_err() {
                    rollback_failed = true;
                    self.log(&format!("ALERT content-sync-failed {{\"msg\":\"content-sync.rollback_failed\",\"target\":\"{label}\"}}"));
                }
            }
        }
        if !rollback_failed {
            self.remove(&stage);
        }
        result.map(Some).map_err(|e| failed.unwrap_or(e))
    }

    /// Keeps the content in use and the two newest others.
    fn prune(&self) -> Result<(), SyncError> {
        let state_dir = &self.opts.state_dir;
        let Ok(keep) = fs::read_link(state_dir.join("current")) else { return Ok(()) };
        let mut dirs: Vec<(SystemTime, PathBuf)> = vec![];
        for e in fs::read_dir(state_dir).map_err(|e| SyncError::io(&e))?.flatten() {
            if e.file_name().to_str().is_some_and(is_commit_sha) && Path::new(&e.file_name()) != keep {
                dirs.push((e.metadata().and_then(|m| m.modified()).map_err(|e| SyncError::io(&e))?, e.path()));
            }
        }
        dirs.sort_by_key(|d| std::cmp::Reverse(d.0));
        let in_use = PathBuf::from(&*self.app.content.read().repo_root);
        let same = |a: &Path, b: &Path| fs::metadata(a).ok().zip(fs::metadata(b).ok()).is_some_and(|(a, b)| (a.dev(), a.ino()) == (b.dev(), b.ino()));
        for (_, dir) in dirs.iter().skip(KEEP - 1).filter(|d| !same(&d.1, &in_use)) {
            let _ = fs::remove_dir_all(dir);
        }
        Ok(())
    }
}

/// The server stops: no alert and no audit entry.
struct Cancelled;

struct Progress {
    stage: &'static str,
    candidate: Option<String>,
}

fn internal(e: Error) -> SyncError {
    SyncError::from(match e { Error::Api(e) => e.message(), Error::Internal(text) => text, Error::NotPorted(what) => format!("not ported: {what}") })
}

/// `mkdtemp`: a new directory for this process only, `prefix` and six random characters.
fn temp_dir(parent: &Path, prefix: &str) -> std::io::Result<PathBuf> {
    loop {
        let mut b = [0u8; 6];
        getrandom::fill(&mut b).map_err(|_| std::io::Error::other("random source"))?;
        let name: String = b.iter().map(|b| char::from(b"abcdefghijklmnopqrstuvwxyz0123456789"[usize::from(*b) % 36])).collect();
        let dir = parent.join(format!("{prefix}{name}"));
        match fs::DirBuilder::new().mode(0o700).create(&dir) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            out => return out.map(|()| dir),
        }
    }
}
