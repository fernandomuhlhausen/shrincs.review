//! A fake service on 127.0.0.1, and content to import. Nothing here leaves the machine: `Base::parse` refuses every other address.
#![allow(dead_code)]
use serde_json::{Value, json};
use shrincs_api::{
    checker::loader, context::{ApiConfig, ApiSecrets, App, CallError, Content, DiskLoader, Flags, Host, Outbound}, db::{Db, Shared, open_db}, http_client::{Base, Http}, js, tasks::import_repo,
};
use std::{
    collections::HashMap, fs, path::{Path, PathBuf}, process::Command, sync::{Arc, Mutex, atomic::{AtomicI64, AtomicU64, Ordering}}, time::Duration,
};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};

#[derive(Clone, Debug)]
pub struct Request {
    pub method: String,
    /// With its query.
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: String,
}
impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
    pub fn json(&self) -> Value {
        js::parse(&self.body).unwrap_or_default()
    }
}

pub enum Answer {
    /// Status, headers, body.
    Http(u16, Vec<(&'static str, String)>, Vec<u8>),
    /// Accepts the request and never answers.
    Hang,
    /// Sends the headers and the beginning of the body, then nothing.
    Stall(Vec<u8>),
    /// Sends exactly this and closes.
    Raw(Vec<u8>),
    After(Duration, Box<Answer>),
}
pub fn ok(v: Value) -> Answer {
    Answer::Http(200, vec![("content-type", "application/json".into())], v.to_string().into_bytes())
}
pub fn status(n: u16) -> Answer {
    Answer::Http(n, vec![], b"{}".to_vec())
}

pub struct Fake {
    pub base: String,
    pub seen: Arc<Mutex<Vec<Request>>>,
    /// Connections that the other side closed while an answer was still due.
    pub cut: Arc<AtomicU64>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Fake {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn read_request(s: &mut TcpStream) -> Option<Request> {
    let mut b = vec![];
    let end = loop {
        if let Some(i) = b.windows(4).position(|w| w == b"\r\n\r\n") { break i }
        if s.read_buf(&mut b).await.ok()? == 0 { return None }
    };
    let head = String::from_utf8_lossy(&b[..end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let (method, path) = (first.next()?.to_owned(), first.next()?.to_owned());
    let headers: HashMap<String, String> = lines.filter_map(|l| l.split_once(": ").map(|(k, v)| (k.to_lowercase(), v.to_owned()))).collect();
    let length = headers.get("content-length").map_or(0, |l| l.parse().unwrap());
    let mut body = b.split_off(end + 4);
    while body.len() < length {
        if s.read_buf(&mut body).await.ok()? == 0 { return None }
    }
    Some(Request { method, path, headers, body: String::from_utf8_lossy(&body).into_owned() })
}

async fn gone(s: &mut TcpStream, cut: &AtomicU64) {
    let mut b = [0; 64];
    while let Ok(1..) = s.read(&mut b).await {}
    cut.fetch_add(1, Ordering::SeqCst);
}

async fn serve(mut s: TcpStream, answer: Arc<dyn Fn(&Request) -> Answer + Send + Sync>, seen: Arc<Mutex<Vec<Request>>>, cut: Arc<AtomicU64>) {
    while let Some(r) = read_request(&mut s).await {
        let mut a = answer(&r);
        seen.lock().unwrap().push(r);
        while let Answer::After(time, next) = a {
            tokio::select! { () = tokio::time::sleep(time) => {}, () = gone(&mut s, &cut) => return }
            a = *next;
        }
        match a {
            Answer::Http(status, headers, body) => {
                let extra: String = headers.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect();
                let length = if status == 304 { String::new() } else { format!("content-length: {}\r\n", body.len()) };
                if s.write_all(format!("HTTP/1.1 {status} X\r\n{extra}{length}\r\n").as_bytes()).await.is_err() || s.write_all(&body).await.is_err() {
                    cut.fetch_add(1, Ordering::SeqCst);
                    return;
                }
            }
            Answer::Hang => return gone(&mut s, &cut).await,
            Answer::Stall(start) => {
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100000000\r\n\r\n").await;
                let _ = s.write_all(&start).await;
                return gone(&mut s, &cut).await;
            }
            Answer::Raw(bytes) => {
                let _ = s.write_all(&bytes).await;
                return;
            }
            Answer::After(..) => unreachable!(),
        }
    }
}

impl Fake {
    pub async fn new(answer: impl Fn(&Request) -> Answer + Send + Sync + 'static) -> Fake {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let (seen, cut): (Arc<Mutex<Vec<Request>>>, Arc<AtomicU64>) = Default::default();
        let answer: Arc<dyn Fn(&Request) -> Answer + Send + Sync> = Arc::new(answer);
        let (s, c) = (Arc::clone(&seen), Arc::clone(&cut));
        let task = tokio::spawn(async move {
            while let Ok((stream, _)) = l.accept().await {
                tokio::spawn(serve(stream, answer.clone(), s.clone(), c.clone()));
            }
        });
        Fake { base, seen, cut, task }
    }
    /// Answers in order, then 500.
    pub async fn replies(list: Vec<Answer>) -> Fake {
        let list = Mutex::new(list.into_iter());
        Fake::new(move |_| list.lock().unwrap().next().unwrap_or(status(500))).await
    }
    pub fn at(&self) -> Base {
        Base::parse("FAKE", &self.base, false, false).unwrap()
    }
    pub fn http(&self) -> Http {
        Http::new(vec![self.at()], HashMap::new()).unwrap()
    }
    pub fn requests(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }
    pub async fn wait_cut(&self, n: u64) {
        wait(|| self.cut.load(Ordering::SeqCst) >= n).await;
    }
}

/// Waits for something that another task or thread does.
pub async fn wait(done: impl Fn() -> bool) {
    for _ in 0..1000 {
        if done() { return }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("it did not happen within 10 s");
}

// ---- directories and content ----------------------------------------------------------------------------------------------------------

pub struct Temp(pub PathBuf);
impl Temp {
    pub fn new() -> Temp {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!("shrincs-h-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }
    pub fn join(&self, p: &str) -> PathBuf {
        self.0.join(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}
pub fn fixture() -> PathBuf {
    checkout().join("api/test/fixtures/repo")
}
pub fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    assert!(Command::new("cp").arg("-r").arg(from).arg(to).status().unwrap().success());
}

/// The fixture repo plus policy/ and config/ of this checkout: a loadable content root. `task`: one more task, "Synced task".
pub fn content_tree(dir: &Path, task: Option<&str>) {
    fs::create_dir_all(dir).unwrap();
    assert!(Command::new("cp").arg("-r").arg(fixture().join(".")).arg(dir).status().unwrap().success());
    for d in ["policy", "config"] {
        assert!(Command::new("cp").arg("-r").arg(checkout().join(d)).arg(dir).status().unwrap().success());
    }
    if let Some(id) = task {
        let text = fs::read_to_string(fixture().join("tasks/TASK-000001.md")).unwrap();
        fs::write(dir.join(format!("tasks/{id}.md")), text.replace("TASK-000001", id).replace("Area review of the signing state machine", "Synced task")).unwrap();
    }
}

/// GitHub's tarball of a tree: one top directory.
pub fn tar_of(tree: &Path, top: &str) -> Vec<u8> {
    let t = Temp::new();
    copy(tree, &t.join(&format!("s/{top}")));
    assert!(Command::new("tar").arg("-czf").arg(t.join("c.tgz")).arg("-C").arg(t.join("s")).arg(top).status().unwrap().success());
    fs::read(t.join("c.tgz")).unwrap()
}
pub fn tarball(task: Option<&str>, sha: &str) -> Vec<u8> {
    let t = Temp::new();
    content_tree(&t.join("tree"), task);
    tar_of(&t.join("tree"), &format!("shrincsnet-shrincs.review-{}", &sha[..7]))
}

// ---- an app ---------------------------------------------------------------------------------------------------------------------------

pub const NOW: i64 = 1_797_300_000_000; // 2026-12-15
pub struct Clock(pub Arc<AtomicI64>);
impl Host for Clock {
    fn now(&self) -> i64 { self.0.load(Ordering::SeqCst) }
    fn random(&self) -> f64 { 0.0 }
    fn random_bytes(&self, n: usize) -> Vec<u8> {
        let mut b = vec![0; n];
        getrandom::fill(&mut b).unwrap();
        b
    }
}
pub struct Nobody;
impl Outbound for Nobody {
    fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { Err(CallError::NotPorted("a test")) }
}

pub struct Env {
    pub app: Arc<App>,
    pub db: Shared,
    pub clock: Arc<AtomicI64>,
}
impl Env {
    /// The fixture's content, imported into a database in memory.
    pub fn new() -> Env {
        let root = fixture();
        let repo = Arc::new(loader::load_repo(&root).unwrap());
        let content = Content { policy: loader::load_policy(checkout()).unwrap().into(), governance: loader::load_governance(&root).unwrap().into(), repo: Some(repo.clone()), repo_root: root.to_str().unwrap().into() };
        let clock = Arc::new(AtomicI64::new(NOW));
        let app = Arc::new(App::new(Box::new(Clock(clock.clone())), Box::new(Nobody), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets::default(), Flags::default(), content));
        let db = open_db(None).unwrap();
        import_repo(&app.ctx(Db::hold(&db)), "startup", "system:import", Some(repo), true).unwrap();
        Env { app, db, clock }
    }
    pub fn rows(&self, sql: &str) -> Vec<Value> {
        Db::hold(&self.db).all::<Value>(sql, []).unwrap()
    }
    pub fn task_title(&self, id: &str) -> Option<String> {
        Db::hold(&self.db).get("SELECT title FROM tasks WHERE id = ?", [id]).unwrap()
    }
    pub fn root(&self) -> String {
        self.app.content.read().repo_root.to_string()
    }
    /// Audit entries of content syncs.
    pub fn syncs(&self) -> Vec<Value> {
        self.rows("SELECT object, new_state, reason, json_extract(data, '$.detail') AS detail FROM audit WHERE op = 'content.sync' ORDER BY seq")
    }
}
pub fn failed(object: &str, reason: &str, detail: Option<&str>) -> Value {
    json!({ "object": object, "new_state": "failed", "reason": reason, "detail": detail })
}
