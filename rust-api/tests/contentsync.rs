//! Content sync (ADR 0031): fetch, verify, import, swap; keep the last good content on any failure. The cases are those of
//! api/test/contentsync.test.ts, contentsync-effect and contentsync-errors.
mod common;
use common::{Answer, Env, Fake, Temp, content_tree, failed, fixture, ok, status, tar_of, tarball, wait};
use futures_util::{FutureExt, future::BoxFuture};
use serde_json::{Value, json};
use shrincs_api::{
    checker::loader, contentsync::{Boot, CommitInfo, ContentFetcher, ContentSync, ContentSyncOptions, GitHubContentFetcher, SyncError, SyncOutcome, Validate, boot_content_root}, db::Db, http_client::Stop, js,
};
use std::{
    collections::HashMap, fs, os::unix::fs::symlink, path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicBool, AtomicUsize, Ordering}}, time::Duration,
};
use tokio::sync::Notify;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const DATE: &str = "2026-12-11T03:00:00Z";

type Held = Mutex<Option<BoxFuture<'static, ()>>>;

/// A fetcher of commits that the test names.
#[derive(Default)]
struct Stub {
    head: Mutex<Option<CommitInfo>>,
    tars: Mutex<HashMap<String, Vec<u8>>>,
    dates: Mutex<HashMap<String, String>>,
    /// Commits with what they contain. None: the fetcher cannot tell.
    contained: Mutex<Option<Vec<(String, String)>>>,
    calls: Mutex<Vec<String>>,
    settled: Mutex<Vec<bool>>,
    /// The next lookup of main waits for this.
    hold: Held,
    /// So does the next download.
    hold_tar: Held,
    lookup_fails: Mutex<Option<SyncError>>,
}
impl Stub {
    fn head(&self, sha: &str, date: &str) {
        *self.head.lock().unwrap() = Some(CommitInfo { sha: sha.into(), date: date.into() });
    }
    fn tar(&self, sha: &str, bytes: Vec<u8>) {
        self.tars.lock().unwrap().insert(sha.into(), bytes);
    }
    fn calls(&self) -> usize {
        self.calls.lock().unwrap().iter().filter(|c| !c.starts_with("tarball") && !c.starts_with("contains")).count()
    }
    fn hold(slot: &Held) -> Arc<Notify> {
        let go = Arc::new(Notify::new());
        let g = go.clone();
        *slot.lock().unwrap() = Some(async move { g.notified().await }.boxed());
        go
    }
}
impl ContentFetcher for Stub {
    fn latest(&self) -> BoxFuture<'_, Result<Option<CommitInfo>, SyncError>> {
        self.calls.lock().unwrap().push("latest".into());
        async move {
            let hold = self.hold.lock().unwrap().take();
            if let Some(h) = hold { h.await }
            if let Some(e) = self.lookup_fails.lock().unwrap().clone() { return Err(e) }
            Ok(self.head.lock().unwrap().clone())
        }.boxed()
    }
    fn commit<'a>(&'a self, sha: &'a str) -> BoxFuture<'a, Result<CommitInfo, SyncError>> {
        self.calls.lock().unwrap().push(format!("commit {sha}"));
        async move { Ok(CommitInfo { sha: sha.into(), date: self.dates.lock().unwrap().get(sha).map_or(DATE, String::as_str).into() }) }.boxed()
    }
    fn tarball_to_file<'a>(&'a self, sha: &'a str, dest: &'a Path, stop: &'a Stop) -> BoxFuture<'a, Result<(), SyncError>> {
        self.calls.lock().unwrap().push(format!("tarball {sha}"));
        async move {
            let hold = self.hold_tar.lock().unwrap().take();
            if let Some(h) = hold {
                tokio::select! { () = h => {}, () = stop.wait() => return Err(SyncError::new("tarball aborted")) }
            }
            let tar = self.tars.lock().unwrap().get(sha).cloned().ok_or(SyncError::new("HTTP 404"))?;
            fs::write(dest, tar).map_err(|e| SyncError::new(e.to_string()))
        }.boxed()
    }
    fn contains<'a>(&'a self, head: &'a str, sha: &'a str) -> BoxFuture<'a, Result<Option<bool>, SyncError>> {
        self.calls.lock().unwrap().push(format!("contains {head} {sha}"));
        let out = self.contained.lock().unwrap().as_ref().map(|c| head == sha || c.contains(&(head.to_owned(), sha.to_owned())));
        async move { Ok(out) }.boxed()
    }
    fn settle(&self, ok: bool) {
        self.settled.lock().unwrap().push(ok);
    }
}

struct Setup {
    env: Env,
    tmp: Temp,
    f: Arc<Stub>,
    sync: Arc<ContentSync>,
    lines: Arc<Mutex<Vec<String>>>,
}
#[derive(Default)]
struct With {
    gap: Duration,
    validate: Option<Validate>,
    /// Called before the content is loaded.
    before_load: Option<Arc<dyn Fn() + Send + Sync>>,
    fetcher: Option<Arc<dyn ContentFetcher>>,
}
fn setup() -> Setup {
    setup_with(With::default())
}
fn setup_with(w: With) -> Setup {
    let (env, tmp, f, lines) = (Env::new(), Temp::new(), Arc::new(Stub::default()), Arc::new(Mutex::new(vec![])));
    let (log, before) = (lines.clone(), w.before_load);
    let opts = ContentSyncOptions {
        state_dir: tmp.join("content"), fetcher: w.fetcher.unwrap_or(f.clone()), log: Arc::new(move |l| log.lock().unwrap().push(l.to_owned())), min_gap: w.gap,
        load: Arc::new(move |root, now| { if let Some(b) = &before { b() } loader::load_repo_after(root, now) }), validate: w.validate, sha: Some(A.into()), date: Some("2026-12-10T16:00:00Z".into()),
    };
    let sync = ContentSync::new(env.app.clone(), env.db.clone(), opts);
    Setup { env, tmp, f, sync, lines }
}
impl Setup {
    fn state(&self, p: &str) -> PathBuf {
        self.tmp.join("content").join(p)
    }
    fn names(&self) -> Vec<String> {
        names(&self.tmp.join("content"))
    }
    fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }
    fn untouched(&self) {
        assert_eq!((self.sync.current_sha().as_deref(), self.env.root()), (Some(A), fixture().to_string_lossy().into_owned()));
    }
    /// The run ended because the server stops: no alert, no audit entry, nothing left behind.
    fn cancelled(&self, out: &SyncOutcome, left: &[&str]) {
        assert_eq!(error(out), "content sync cancelled");
        self.untouched();
        assert_eq!(self.names(), left);
        assert_eq!((self.lines(), self.env.syncs()), (vec![], vec![]));
    }
}
fn names(dir: &Path) -> Vec<String> {
    let mut n: Vec<String> = fs::read_dir(dir).into_iter().flatten().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    n.sort();
    n
}
fn error(o: &SyncOutcome) -> &str {
    match o { SyncOutcome::Failed { error, .. } => error, o => panic!("{o:?}") }
}

// ---- what a good run does ---------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn imports_the_latest_main_then_swaps_current() {
    let s = setup();
    s.f.head(B, DATE);
    s.f.tar(B, tarball(Some("TASK-000900"), B));
    let before = s.env.rows("SELECT imported_at FROM tasks WHERE id = 'TASK-000001'");
    s.env.clock.fetch_add(60_000, Ordering::SeqCst);
    assert_eq!(s.sync.sync(None).await.status(), "imported");
    assert_eq!(s.env.task_title("TASK-000900").as_deref(), Some("Synced task"));
    // An unchanged task is not written again.
    assert_eq!(s.env.rows("SELECT imported_at FROM tasks WHERE id = 'TASK-000001'"), before);
    assert_eq!(fs::read_link(s.state("current")).unwrap(), Path::new(B));
    let (root, content) = (s.state(B).to_string_lossy().into_owned(), s.env.app.content.read().clone());
    assert_eq!((s.env.root(), content.repo.unwrap().root.clone()), (root.clone(), root));
    let state = js::parse(&fs::read_to_string(s.state("state.json")).unwrap()).unwrap();
    assert_eq!((state["sha"].as_str(), state["date"].as_str(), state["at"] == state["synced_at"]), (Some(B), Some(DATE), true));
    assert_eq!(s.names(), [B, "current", "state.json"]);
    // The same commit again, by poll and by push.
    assert_eq!(s.sync.sync(None).await.status(), "unchanged");
    assert_eq!(s.sync.sync(Some(B.into())).await.status(), "unchanged");
    assert_eq!(s.f.settled.lock().unwrap()[..], [true, true, true]);
    assert_eq!(s.env.syncs(), [json!({ "object": B, "new_state": "imported", "reason": null, "detail": null })]);
    let entry = &s.env.rows("SELECT prior_state, data, request_id, actor FROM audit WHERE op = 'content.sync'")[0];
    assert_eq!((entry["prior_state"].as_str(), entry["request_id"].as_str(), entry["actor"].as_str()), (Some(A), Some("content-sync"), Some("system:content-sync")));
    let line = js::parse(&s.lines()[0]).unwrap();
    assert_eq!((line["msg"].as_str(), line["imported"].as_i64()), (Some("content-sync.imported"), Some(1)));
    assert!(line["duration_ms"].is_number() && line["memory_mib"]["loaded"]["rss"].as_u64().unwrap() > 0);
}

#[tokio::test]
async fn keeps_the_three_newest_directories_and_the_one_in_use() {
    let s = setup();
    // The date rule, for a fetcher that cannot tell what a commit contains.
    s.f.head(C, "2026-12-01T00:00:00Z");
    assert_eq!(s.sync.sync(None).await.status(), "older");
    *s.f.contained.lock().unwrap() = Some(vec![]);
    let shas: Vec<String> = ["b", "c", "d", "e", "f"].iter().map(|c| c.repeat(40)).collect();
    for sha in &shas {
        s.f.head(sha, DATE);
        s.f.tar(sha, tarball(None, sha));
        assert_eq!(s.sync.sync(None).await.status(), "imported");
        // tar sets the time of the archive, which for GitHub's is that of the commit. Here: one day after the other.
        let n = shas.iter().position(|s| s == sha).unwrap() as u64;
        fs::File::open(s.state(sha)).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_secs(86_400 * (n + 1))).unwrap();
    }
    assert_eq!(s.names(), ["current", &shas[2][..], &shas[3], &shas[4], "state.json"]);
}

#[tokio::test]
async fn ancestry_decides_not_dates() {
    // Merge queue: the child C was built in a group dated before its parent B was committed, so dates run backwards.
    let s = setup();
    *s.f.contained.lock().unwrap() = Some(vec![(C.into(), B.into()), (C.into(), A.into()), (B.into(), A.into())]);
    s.f.dates.lock().unwrap().extend([(B.into(), "2026-12-11T05:00:00Z".into()), (C.into(), "2026-12-01T04:00:00Z".into())]);
    s.f.tar(B, tarball(Some("TASK-000905"), B));
    s.f.tar(C, tarball(Some("TASK-000906"), C));
    assert_eq!(s.sync.sync(Some(C.into())).await.status(), "imported"); // C's push arrives first
    assert_eq!(s.sync.sync(Some(B.into())).await.status(), "older"); // B's delayed push: C already contains it
    assert_eq!((s.sync.current_sha().as_deref(), fs::read_link(s.state("current")).unwrap().to_str()), (Some(C), Some(C)));
    assert!(s.env.task_title("TASK-000906").is_some() && s.env.task_title("TASK-000905").is_none());
    assert!(s.lines()[1].contains("content-sync.older"));
    // A force-push: main is now a commit that does not contain C, and C does not contain it.
    let d = "d".repeat(40);
    s.f.head(&d, "2026-11-01T00:00:00Z");
    s.f.tar(&d, tarball(Some("TASK-000907"), &d));
    assert_eq!(s.sync.sync(None).await.status(), "imported");
    assert!(s.env.task_title("TASK-000907").is_some());
    assert_eq!(s.env.rows("SELECT base_state FROM tasks WHERE id = 'TASK-000906'"), [json!({ "base_state": "retired" })]);
    // A force-push back to a commit that the content in use contains stays where it is, as in TypeScript.
    s.f.contained.lock().unwrap().as_mut().unwrap().push((d.clone(), B.into()));
    s.f.head(B, DATE);
    assert_eq!(s.sync.sync(None).await.status(), "older");
    assert_eq!(s.sync.current_sha(), Some(d));
}

// ---- failures keep the last good content --------------------------------------------------------------------------------------------------

#[tokio::test]
async fn refuses_bad_content() {
    let tree = |change: &dyn Fn(&Path)| { let t = Temp::new(); content_tree(&t.join("t"), None); change(&t.join("t")); tar_of(&t.join("t"), &format!("o-r-{}", &B[..7])) };
    let many = { let t = Temp::new(); fs::create_dir_all(t.join("a")).unwrap(); fs::write(t.join("b"), "x").unwrap(); tar_two(&t.0) };
    let good = tarball(None, B);
    let cases: Vec<(&str, Vec<u8>, &str, &str)> = vec![
        ("another commit", tarball(None, C), "tarball top directory shrincsnet-shrincs.review-ccccccc does not name commit", "verify failed"),
        ("malformed front matter", tree(&|t| fs::write(t.join("tasks/TASK-000902.md"), "---\nid: [unclosed\n---\n").unwrap()), "", "verify failed"),
        ("no project file", tree(&|t| fs::remove_file(t.join("config/project.json")).unwrap()), "content has no config/project.json", "verify failed"),
        ("no policy", tree(&|t| fs::remove_file(t.join("policy/tiers.yaml")).unwrap()), "", "verify failed: ENOENT"),
        ("interrupted", good[..good.len() / 2].to_vec(), "tar: ", "verify failed"),
        ("no archive", b"<html>rate limited</html>".to_vec(), "tar: ", "verify failed"),
        ("two entries", many, "tarball must have one top directory, got 2", "verify failed"),
        ("nothing", vec![], "tar: ", "verify failed"),
    ];
    let s = setup();
    s.f.head(B, DATE);
    for (name, tar, message, reason) in cases {
        s.f.tar(B, tar);
        let out = s.sync.sync(None).await;
        assert!(error(&out).starts_with(message), "{name}: {out:?}");
        s.untouched();
        assert_eq!(s.names(), [""; 0], "{name}");
        assert_eq!(s.env.syncs().last(), Some(&failed(B, reason, None)), "{name}");
        assert_eq!(s.lines().pop().unwrap(), format!("ALERT content-sync-failed {{\"msg\":\"content-sync.failed\",\"stage\":\"verify\",\"reason\":\"{reason}\"}}"));
    }
    assert!(s.f.settled.lock().unwrap().iter().all(|ok| !ok));
    // The same commit, good at last.
    s.f.tar(B, good);
    assert_eq!(s.sync.sync(None).await.status(), "imported");
}
fn tar_two(dir: &Path) -> Vec<u8> {
    let t = Temp::new();
    assert!(std::process::Command::new("tar").arg("-czf").arg(t.join("c")).arg("-C").arg(dir).args(["a", "b"]).status().unwrap().success());
    fs::read(t.join("c")).unwrap()
}

/// The text of a foreign error reaches the caller and neither the alert nor the audit.
#[tokio::test]
async fn failures_show_only_fixed_texts() {
    let private = "https://private.invalid/path?token=secret";
    let s = setup();
    *s.f.lookup_fails.lock().unwrap() = Some(SyncError::new(private));
    assert_eq!(error(&s.sync.sync(None).await), private);
    *s.f.lookup_fails.lock().unwrap() = None;
    s.f.head(private, "");
    assert_eq!(error(&s.sync.sync(None).await), "invalid commit sha");
    assert_eq!(error(&s.sync.sync(Some(private.into())).await), format!("not a commit sha: {private}"));
    for n in 0..3 {
        assert_eq!(s.lines()[n], "ALERT content-sync-failed {\"msg\":\"content-sync.failed\",\"stage\":\"commit\",\"reason\":\"commit failed\"}");
        assert_eq!(s.env.syncs()[n], failed("main", "commit failed", None));
    }
    // A fixed message of the GitHub client does.
    let detail = "commits/main: HTTP 403";
    *s.f.lookup_fails.lock().unwrap() = Some(SyncError::new(detail));
    s.sync.sync(None).await;
    assert!(s.lines()[3].ends_with(&format!("\"reason\":\"commit failed\",\"detail\":\"{detail}\"}}")));
    assert_eq!(s.env.syncs()[3], failed("main", "commit failed", Some(detail)));
    assert_eq!(s.env.rows("SELECT data FROM audit WHERE op = 'content.sync' ORDER BY seq DESC LIMIT 1")[0]["data"], format!("{{\"kept\":\"{A}\",\"detail\":\"{detail}\"}}"));
}

#[tokio::test]
async fn refuses_a_cached_link_and_uses_a_cached_directory() {
    let s = setup();
    fs::create_dir_all(s.state("")).unwrap();
    content_tree(&s.tmp.join("elsewhere"), None);
    symlink(s.tmp.join("elsewhere"), s.state(B)).unwrap();
    s.f.head(B, DATE);
    assert_eq!(error(&s.sync.sync(None).await), "cached content is not a directory");
    fs::remove_file(s.state(B)).unwrap();
    content_tree(&s.state(B), Some("TASK-000908"));
    assert_eq!(s.sync.sync(None).await.status(), "imported");
    assert!(s.env.task_title("TASK-000908").is_some());
    assert!(!s.f.calls.lock().unwrap().iter().any(|c| c.starts_with("tarball")));
}

#[tokio::test]
async fn validates_a_fresh_and_a_cached_project_before_the_import() {
    for cached in [false, true] {
        let asked = Arc::new(AtomicUsize::new(0));
        let a = asked.clone();
        let s = setup_with(With { validate: Some(Arc::new(move |root| { assert!(root.join("config/project.json").exists()); a.fetch_add(1, Ordering::SeqCst); Err("invalid project".into()) })), ..With::default() });
        if cached { content_tree(&s.state(B), Some("TASK-000900")) } else { s.f.tar(B, tarball(Some("TASK-000900"), B)) }
        assert_eq!(error(&s.sync.sync(Some(B.into())).await), "invalid project");
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        s.untouched();
        assert!(s.env.task_title("TASK-000900").is_none());
        assert_eq!(s.names(), if cached { vec![B] } else { vec![] });
    }
}

#[tokio::test]
async fn a_failed_publication_rolls_everything_back() {
    let s = setup();
    let before = s.env.app.content.read().repo.clone().unwrap();
    Db::hold(&s.env.db).batch("CREATE TRIGGER refuse BEFORE INSERT ON audit WHEN NEW.op = 'content.sync' AND NEW.new_state = 'imported' BEGIN SELECT RAISE(ABORT, 'publication failed'); END").unwrap();
    s.f.head(B, "");
    s.f.tar(B, tarball(Some("TASK-000912"), B));
    assert!(error(&s.sync.sync(None).await).contains("publication failed"));
    assert!(s.env.task_title("TASK-000912").is_none());
    s.untouched();
    assert!(Arc::ptr_eq(&before, s.env.app.content.read().repo.as_ref().unwrap()));
    assert_eq!(s.names(), [B]); // Kept for the next try.
    assert_eq!(s.env.syncs(), [failed(B, "publish failed", None)]);
}

#[tokio::test]
async fn a_failed_commit_restores_the_link_and_the_state() {
    let s = setup();
    fs::create_dir_all(s.state("")).unwrap();
    symlink(A, s.state("current")).unwrap();
    fs::write(s.state("state.json"), "prior").unwrap();
    s.f.head(B, "");
    s.f.tar(B, tarball(None, B));
    // The second file cannot be published: a directory is in its place.
    fs::rename(s.state("state.json"), s.tmp.join("prior")).unwrap();
    fs::create_dir(s.state("state.json")).unwrap();
    fs::write(s.state("state.json/x"), "").unwrap();
    s.sync.sync(None).await;
    s.untouched();
    assert_eq!(fs::read_link(s.state("current")).unwrap(), Path::new(A));
    assert_eq!(s.names(), [B, "current", "state.json"]);
    assert!(s.env.syncs()[0]["reason"].as_str().unwrap().starts_with("publish failed"));
    // COMMIT itself fails, after both files are published.
    fs::remove_dir_all(s.state("state.json")).unwrap();
    fs::rename(s.tmp.join("prior"), s.state("state.json")).unwrap();
    let refuse = Arc::new(AtomicBool::new(true));
    let r = refuse.clone();
    s.env.db.lock().commit_hook(Some(move || r.load(Ordering::SeqCst))).unwrap();
    assert_eq!(s.sync.sync(None).await.status(), "failed");
    s.env.db.lock().commit_hook(None::<fn() -> bool>).unwrap();
    s.untouched();
    assert_eq!((fs::read_link(s.state("current")).unwrap().as_path(), fs::read_to_string(s.state("state.json")).unwrap().as_str()), (Path::new(A), "prior"));
    assert_eq!(s.sync.sync(None).await.status(), "imported");
}

#[tokio::test]
async fn a_rollback_that_fails_keeps_the_backup_and_says_so() {
    let s = setup();
    fs::create_dir_all(s.state("")).unwrap();
    symlink(A, s.state("current")).unwrap();
    fs::write(s.state("state.json"), "prior").unwrap();
    s.f.head(B, "");
    s.f.tar(B, tarball(None, B));
    let current = s.state("current");
    // While it commits, a directory takes the place of the link: the old link cannot be moved back.
    s.env.db.lock().commit_hook(Some(move || {
        if fs::read_link(&current).is_ok_and(|l| l == Path::new(B)) {
            fs::remove_file(&current).unwrap();
            fs::create_dir(&current).unwrap();
            return true;
        }
        false
    })).unwrap();
    assert_eq!(s.sync.sync(None).await.status(), "failed");
    assert_eq!(fs::read_to_string(s.state("state.json")).unwrap(), "prior");
    let backup = s.names().into_iter().find(|n| n.starts_with(".publish-")).unwrap();
    assert_eq!(fs::read_link(s.state(&backup).join("prior-current")).unwrap(), Path::new(A));
    assert_eq!(s.lines()[0], "ALERT content-sync-failed {\"msg\":\"content-sync.rollback_failed\",\"target\":\"current\"}");
    s.untouched();
}

/// GitHub's client and the sync together: main stays at B with one ETag throughout, and every request fails once.
#[tokio::test]
async fn a_failed_sync_is_tried_again_by_the_next_poll() {
    let (compare, tar) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let tgz = tarball(Some("TASK-000907"), B);
    let f = Fake::new(move |r| {
        let path = r.path.strip_prefix("/repos/o/r/").unwrap();
        if path == "commits/main" {
            return if r.header("if-none-match") == Some("\"e-b\"") { Answer::Http(304, vec![], vec![]) }
                else { Answer::Http(200, vec![("etag", "\"e-b\"".into())], json!({ "sha": B, "commit": { "committer": { "date": DATE } } }).to_string().into()) };
        }
        if path == format!("compare/{B}...{A}") {
            return if compare.fetch_add(1, Ordering::SeqCst) == 0 { status(502) } else { ok(json!({ "status": "diverged" })) };
        }
        assert_eq!(path, format!("tarball/{B}"));
        match tar.fetch_add(1, Ordering::SeqCst) {
            0 => status(502),
            // Interrupted: the connection ends in the middle.
            1 => Answer::Raw([b"HTTP/1.1 200 OK\r\ncontent-length: 1000000\r\n\r\n", &tgz[..5000]].concat()),
            _ => Answer::Http(200, vec![], tgz.clone()),
        }
    }).await;
    let fetcher = Arc::new(GitHubContentFetcher::new(f.http(), f.at(), "o/r", None, Duration::from_secs(10)));
    let s = setup_with(With { fetcher: Some(fetcher), ..With::default() });
    for want in [format!("compare/{B}...{A}: HTTP 502"), format!("tarball/{B}: HTTP 502"), format!("tarball/{B}: invalid response body or JSON")] {
        assert_eq!(error(&s.sync.sync(None).await), want);
        assert_eq!(s.env.syncs().pop().unwrap()["detail"], want);
        s.untouched();
        assert_eq!(s.names(), [""; 0]);
    }
    assert_eq!(s.sync.sync(None).await.status(), "imported");
    assert!(s.env.task_title("TASK-000907").is_some());
    // Dealt with: an unchanged main costs one conditional request and no compare.
    let n = f.requests().len();
    assert_eq!(s.sync.sync(None).await.status(), "unchanged");
    assert_eq!(f.requests()[n..].iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["/repos/o/r/commits/main"]);
}

// ---- one at a time ----------------------------------------------------------------------------------------------------------------------

/// Lets every task go as far as it can without the clock moving. The blocking pool needs real time.
async fn settle() {
    for _ in 0..20 {
        tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(1))).await.unwrap();
        tokio::task::yield_now().await;
    }
}
async fn advance(ms: u64) {
    tokio::time::advance(Duration::from_millis(ms)).await;
    settle().await;
}

#[tokio::test(start_paused = true)]
async fn triggers_inside_the_gap_collapse_into_one_later_run() {
    let s = setup_with(With { gap: Duration::from_millis(300), ..With::default() });
    s.sync.trigger(None);
    assert!(!s.sync.is_held()); // The first one runs at once.
    let first = s.sync.sync(None);
    s.sync.trigger(Some(B.into()));
    first.await;
    settle().await;
    for _ in 0..20 { s.sync.trigger(Some(C.into())); }
    advance(299).await;
    assert_eq!(s.f.calls(), 1);
    advance(1).await;
    assert_eq!(*s.f.calls.lock().unwrap(), ["latest", "latest"]);
    // A run longer than the gap: the gap counts from its end.
    let go = Stub::hold(&s.f.hold);
    advance(300).await;
    let run = s.sync.sync(None);
    advance(1000).await;
    s.sync.trigger(Some(B.into()));
    go.notify_one();
    run.await;
    settle().await;
    advance(299).await;
    assert_eq!(s.f.calls(), 3);
    advance(1).await;
    assert_eq!(s.f.calls(), 4);
}

#[tokio::test(start_paused = true)]
async fn a_direct_sync_takes_the_place_of_a_held_one_and_stop_cancels_it() {
    let s = setup_with(With { gap: Duration::from_millis(300), ..With::default() });
    s.sync.sync(None).await;
    settle().await;
    s.sync.trigger(Some(B.into()));
    assert!(s.sync.is_held());
    advance(200).await;
    s.sync.sync(None).await;
    settle().await;
    assert!(!s.sync.is_held());
    advance(500).await;
    assert_eq!(s.f.calls(), 2);
    s.sync.sync(None).await;
    settle().await;
    s.sync.trigger(Some(B.into()));
    assert!(s.sync.is_held());
    s.sync.drain().await;
    assert!(!s.sync.is_held());
    s.sync.trigger(Some(C.into()));
    advance(1000).await;
    assert_eq!(s.f.calls(), 3);
    assert_eq!(error(&s.sync.sync(None).await), "content sync closed");
}

#[tokio::test]
async fn a_second_sync_joins_the_first_and_only_the_last_push_waits() {
    let s = setup();
    let go = Stub::hold(&s.f.hold);
    let first = s.sync.sync(None);
    wait(|| s.f.calls() == 1).await;
    let joined = s.sync.sync(Some(C.into()));
    s.sync.trigger(Some(C.into()));
    s.sync.trigger(Some(B.into()));
    s.f.tar(B, tarball(Some("TASK-000903"), B));
    go.notify_one();
    assert_eq!((first.await.status(), joined.await.status()), ("unchanged", "unchanged"));
    wait(|| s.sync.current_sha().as_deref() == Some(B)).await;
    assert_eq!(*s.f.calls.lock().unwrap(), ["latest".to_owned(), format!("commit {B}"), format!("contains {A} {B}"), format!("tarball {B}")]);
}

// ---- the server stops ---------------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn stop_cancels_a_lookup_and_drops_late_pushes() {
    let s = setup();
    let _go = Stub::hold(&s.f.hold);
    let run = s.sync.sync(None);
    wait(|| s.f.calls() == 1).await;
    s.sync.trigger(Some(B.into()));
    s.sync.drain().await;
    s.sync.trigger(Some(C.into()));
    s.cancelled(&run.await, &[]);
    assert_eq!((s.f.calls(), s.f.settled.lock().unwrap().clone()), (1, vec![false]));
}

#[tokio::test]
async fn stop_cuts_a_download_and_removes_its_workspace() {
    let f = Fake::new(|r| if r.path.contains("/tarball/") { Answer::Stall(vec![0; 10_000]) } else if r.path.contains("/compare/") { ok(json!({ "status": "behind" })) } else { ok(json!({ "sha": B })) }).await;
    let fetcher = Arc::new(GitHubContentFetcher::new(f.http(), f.at(), "o/r", None, Duration::from_secs(30)));
    let s = setup_with(With { fetcher: Some(fetcher), ..With::default() });
    let run = s.sync.sync(None);
    wait(|| f.requests().len() == 3 && s.names().iter().any(|n| n.starts_with(".tmp-"))).await;
    tokio::time::timeout(Duration::from_secs(2), s.sync.drain()).await.expect("drains at once");
    f.wait_cut(1).await;
    s.cancelled(&run.await, &[]);
}

/// Content that is being read is read to the end, and not published.
#[tokio::test]
async fn stop_during_the_load_waits_and_publishes_nothing() {
    for cached in [false, true] {
        let (reading, go) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let (r, g) = (reading.clone(), go.clone());
        let s = setup_with(With { before_load: Some(Arc::new(move || { r.store(true, Ordering::SeqCst); while !g.load(Ordering::SeqCst) { std::thread::sleep(Duration::from_millis(2)) } })), ..With::default() });
        if cached { content_tree(&s.state(B), Some("TASK-000912")) } else { s.f.tar(B, tarball(Some("TASK-000912"), B)) }
        let run = s.sync.sync(Some(B.into()));
        wait(|| reading.load(Ordering::SeqCst)).await;
        let drain = tokio::spawn({ let s = s.sync.clone(); async move { s.drain().await } });
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(!drain.is_finished());
        go.store(true, Ordering::SeqCst);
        drain.await.unwrap();
        s.cancelled(&run.await, if cached { &[B] } else { &[] });
        assert!(s.env.task_title("TASK-000912").is_none());
    }
}

/// A stop while the import waits for the writer: it does not begin.
#[tokio::test]
async fn stop_while_the_writer_is_busy() {
    let s = setup();
    s.f.tar(B, tarball(Some("TASK-000912"), B));
    let busy = Db::hold(&s.env.db);
    let run = s.sync.sync(Some(B.into()));
    wait(|| s.state(B).exists()).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    s.sync.stop();
    drop(busy);
    s.cancelled(&run.await, &[B]);
}

#[tokio::test]
async fn stop_kills_tar() {
    let s = setup();
    // An archive that never ends: tar reads from a pipe that nobody closes.
    struct Pipe;
    impl ContentFetcher for Pipe {
        fn latest(&self) -> BoxFuture<'_, Result<Option<CommitInfo>, SyncError>> { async { Ok(Some(CommitInfo { sha: B.into(), date: DATE.into() })) }.boxed() }
        fn commit<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<CommitInfo, SyncError>> { unreachable!() }
        fn tarball_to_file<'a>(&'a self, _: &'a str, dest: &'a Path, _: &'a Stop) -> BoxFuture<'a, Result<(), SyncError>> {
            assert!(std::process::Command::new("mkfifo").arg(dest).status().unwrap().success());
            async { Ok(()) }.boxed()
        }
    }
    let s = Setup { sync: setup_with(With { fetcher: Some(Arc::new(Pipe)), ..With::default() }).sync, ..s };
    let run = s.sync.sync(None);
    tokio::time::sleep(Duration::from_millis(300)).await;
    tokio::time::timeout(Duration::from_secs(2), s.sync.drain()).await.expect("tar is killed");
    assert_eq!(error(&run.await), "content sync cancelled");
}

// ---- the state directory ------------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn reclaims_only_the_workspaces_of_dead_processes() {
    let s = setup();
    let dead = { let mut c = std::process::Command::new("true").spawn().unwrap(); let id = c.id(); c.wait().unwrap(); id };
    let (me, live) = (std::process::id(), std::os::unix::process::parent_id());
    let p = format!(".tmp-{B}-");
    let stale = [format!("{p}{dead}"), format!("{p}{dead}-abc123")];
    let mut keep = vec![format!("{p}{me}"), format!("{p}{live}"), format!("{p}1"), format!("{p}0"), format!("{p}0{dead}"), format!("{p}2147483648"), format!("{p}{dead}.old"), format!(".tmp-abc-{dead}")];
    for n in stale.iter().chain(&keep) { fs::create_dir_all(s.state(n)).unwrap(); }
    fs::create_dir(s.tmp.join("target")).unwrap();
    fs::write(s.tmp.join("target/keep"), "untouched").unwrap();
    symlink(s.tmp.join("target"), s.state(&stale[0]).join("nested")).unwrap();
    keep.extend([format!(".tmp-{A}-{dead}"), format!(".tmp-{C}-{dead}")]);
    symlink(s.tmp.join("target"), s.state(&keep[8])).unwrap();
    fs::write(s.state(&keep[9]), "keep").unwrap();
    assert_eq!(s.sync.sync(None).await.status(), "unchanged");
    keep.sort();
    assert_eq!(s.names(), keep);
    assert_eq!(fs::read_to_string(s.tmp.join("target/keep")).unwrap(), "untouched");
}

#[test]
fn boot_uses_synced_content_only_when_it_is_newer() {
    let t = Temp::new();
    let (rel, state) = (t.join("rel/content"), t.join("state"));
    fs::create_dir_all(&rel).unwrap();
    fs::create_dir_all(state.join(B)).unwrap();
    let write = |release: Value, synced: Value| {
        fs::write(t.join("rel/release.json"), release.to_string()).unwrap();
        fs::write(state.join("state.json"), synced.to_string()).unwrap();
        boot_content_root(&rel, &state).source
    };
    let release = |date: &str| json!({ "git_commit": A, "git_commit_date": date });
    assert_eq!(write(release("2026-12-11T02:50:00Z"), json!({ "sha": B, "date": "2026-12-11T03:10:00Z", "at": "x" })), "synced");
    assert_eq!(write(release("2026-12-11T02:50:00Z"), json!({ "sha": B, "date": "2026-12-11T01:00:00Z", "at": "x" })), "release");
    assert_eq!(write(json!({ "git_commit": A }), json!({ "sha": B, "date": "2026-12-11T03:10:00Z", "at": "x" })), "release");
    // A merge-queue commit dated before the release, synced after it.
    let synced = json!({ "sha": B, "date": "2026-12-14T14:34:00Z", "at": "2026-12-14T15:30:00Z", "synced_at": "2026-12-14T15:30:00Z" });
    assert_eq!(write(release("2026-12-14T15:24:00Z"), synced.clone()), "synced");
    assert_eq!(boot_content_root(&rel, &state), Boot { root: state.join(B), source: "synced", sha: Some(B.into()), date: Some("2026-12-14T14:34:00Z".into()) });
    assert_eq!(write(json!({ "git_commit": C, "git_commit_date": "2026-12-14T16:00:00Z" }), synced.clone()), "release");
    // The release is the synced commit; a state that cannot be read; a directory that is gone.
    assert_eq!(write(json!({ "git_commit": B, "git_commit_date": "2026-12-14T15:24:00Z" }), synced.clone()), "release");
    for bad in [json!({ "sha": "x", "date": "", "at": "" }), json!([]), json!({ "sha": B, "at": "2026-12-14T15:30:00Z" }), json!({ "sha": B, "date": "", "at": "", "synced_at": null })] {
        assert_eq!(write(release("2026-12-11T02:50:00Z"), bad), "release");
    }
    assert_eq!(write(release("2026-12-14T15:24:00Z"), synced.clone()), "synced");
    fs::remove_dir(state.join(B)).unwrap();
    assert_eq!(write(release("2026-12-14T15:24:00Z"), synced), "release");
}

/// B waits behind another sync, and main is pushed to C, which does not contain B, at the moment that one ends. C was pushed last: it stays, whoever
/// gets to run first.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_waits_runs_before_what_comes_later() {
    let first = "d".repeat(40); // The content at the start is that of A.
    let (a, b, c) = (tarball(Some("TASK-000901"), &first), tarball(Some("TASK-000902"), B), tarball(Some("TASK-000903"), C));
    for round in 0..40 {
        let t = setup();
        for (sha, tar) in [(first.as_str(), &a), (B, &b), (C, &c)] { t.f.tar(sha, tar.clone()) }
        *t.f.contained.lock().unwrap() = Some(vec![]);
        let go = Stub::hold(&t.f.hold_tar);
        t.sync.trigger(Some(first.clone()));
        wait(|| t.f.calls.lock().unwrap().iter().any(|c| c.starts_with("tarball"))).await;
        t.sync.trigger(Some(B.into()));
        // The push comes from a thread of its own: in the moment in which nothing seems to run, or once B runs.
        let (sync, f) = (t.sync.clone(), t.f.clone());
        let runtime = tokio::runtime::Handle::current();
        let push = std::thread::spawn(move || {
            let _runtime = runtime.enter();
            let begun = || f.calls.lock().unwrap().contains(&format!("commit {B}"));
            'wait: while !begun() { for _ in 0..2000 { if !sync.is_busy() { break 'wait } } }
            sync.trigger(Some(C.into()));
        });
        go.notify_one();
        let mut n = 0;
        while !(push.is_finished() && !t.sync.is_busy()) { n += 1; assert!(n < 1500, "round {round}: {} {:?} {:?} {:?}", push.is_finished(), t.f.calls.lock().unwrap(), t.f.settled.lock().unwrap(), t.lines()); tokio::time::sleep(Duration::from_millis(5)).await }
        assert_eq!(t.sync.current_sha().as_deref(), Some(C), "round {round}: {:?}", t.f.calls.lock().unwrap());
    }
}
