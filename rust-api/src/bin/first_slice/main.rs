//! Experiment: the Task API's busiest reads in Rust. Read-only, not deployed. See README.md for what is and is not ported.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod corpus;
mod reads;
mod repo;
use shrincs_api::checker::text;

use axum::{Router, body::{Body, Bytes}, extract::{Path, Query, Request, State}, http::{HeaderMap, Method, StatusCode, Uri}, response::{IntoResponse, Response}, routing::{get, post}};
use hmac::{Hmac, Mac};
use rusqlite::Connection;
use serde_json::{Map, Value, json};
use std::{cell::RefCell, collections::HashMap, path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use tokio::sync::OnceCell;

struct App {
    db: PathBuf,
    key: String,
    /// Fixed clock for comparisons.
    now: Option<i64>,
    rules: reads::Rules,
    entries: Vec<corpus::Entry>,
    index: corpus::Index,
    cache: Mutex<Cache>,
    ids: AtomicU64,
}
/// One in-flight or finished answer, shared by every request for it.
type Slot = Arc<OnceCell<(StatusCode, Bytes)>>;
type Shared = State<Arc<App>>;

struct Cache {
    slots: HashMap<String, (Instant, Slot)>,
    swept: Instant,
}

impl App {
    fn now(&self) -> i64 {
        self.now.unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64)
    }

    /// Runs `f` on a blocking thread with that thread's own read-only connection.
    async fn read<T: Send + 'static>(self: &Arc<Self>, f: impl FnOnce(&App, &Connection) -> reads::Res<T> + Send + 'static) -> Result<T, String> {
        thread_local!(static DB: RefCell<Option<Connection>> = const { RefCell::new(None) });
        let app = self.clone();
        tokio::task::spawn_blocking(move || DB.with_borrow_mut(|db| {
            if db.is_none() {
                *db = Some(reads::open(&app.db)?);
            }
            f(&app, db.as_ref().unwrap())
        })).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
    }

    /// Serves one answer per key for `ttl`. Requests that arrive while it is being built wait for it.
    async fn cached(&self, key: String, ttl: Duration, build: impl Future<Output = (StatusCode, Bytes)>) -> (StatusCode, Bytes) {
        let slot = {
            let mut cache = self.cache.lock().unwrap();
            // Once a second, not on every request: a sweep looks at every entry.
            if cache.swept.elapsed() > Duration::from_secs(1) {
                cache.slots.retain(|_, (at, _)| at.elapsed() < CACHE);
                cache.swept = Instant::now();
            }
            let e = cache.slots.entry(key).or_insert_with(|| (Instant::now(), Slot::default()));
            if e.0.elapsed() >= ttl {
                *e = (Instant::now(), Slot::default());
            }
            e.1.clone()
        };
        slot.get_or_init(|| build).await.clone()
    }

    fn signed(&self, h: &HeaderMap, method: &Method, uri: &Uri, body: &str) -> Result<(), &'static str> {
        let get = |n: &str| h.get(n).and_then(|v| v.to_str().ok()).filter(|v| !v.is_empty()).ok_or("missing-signature-headers");
        let (ts, delivery) = (get("x-shrincs-timestamp")?, get("x-shrincs-delivery")?);
        let (v1, v2) = (get("x-shrincs-signature-256")?, get("x-shrincs-signature-v2-256")?);
        let digits = (9..=12).contains(&ts.len()) && ts.bytes().all(|b| b.is_ascii_digit());
        if !digits || delivery.len() > 100 || !delivery.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err("malformed-signature-headers");
        }
        let plain = format!("{ts}.{delivery}.{body}");
        for (given, text) in [(v1, &plain), (v2, &format!("{method}\n{uri}\n{plain}"))] {
            let mut mac = Hmac::<sha2::Sha256>::new_from_slice(self.key.as_bytes()).unwrap();
            mac.update(text.as_bytes());
            let given = given.strip_prefix("sha256=").and_then(unhex).ok_or("bad-signature")?;
            mac.verify_slice(&given).map_err(|_| "bad-signature")?;
        }
        if (self.now() / 1000 - ts.parse::<i64>().unwrap()).abs() > 300 {
            return Err("outside-replay-window");
        }
        Ok(())
    }
}

/// Lowercase hex only, as the TypeScript compares the header text.
fn unhex(s: &str) -> Option<Vec<u8>> {
    let nibble = |b: u8| match b { b'0'..=b'9' => Some(b - b'0'), b'a'..=b'f' => Some(b - b'a' + 10), _ => None };
    s.as_bytes().chunks(2).map(|p| Some(nibble(p[0])? << 4 | nibble(*p.get(1)?)?)).collect()
}

fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719_468
}

/// `2026-12-15T22:00:00.000Z`, the only form the database holds.
pub fn parse_iso(s: &str) -> Option<i64> {
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let ms = if s.len() > 20 { n(20..23)? } else { 0 };
    Some((days(n(0..4)?, n(5..7)?, n(8..10)?) * 86_400 + n(11..13)? * 3600 + n(14..16)? * 60 + n(17..19)?) * 1000 + ms)
}

fn iso(ms: i64) -> String {
    let (day, t) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    let z = day + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", t / 3_600_000, t / 60_000 % 60, t / 1000 % 60, t % 1000)
}

fn bytes(v: Value) -> Bytes {
    v.to_string().into()
}
fn failed(e: String) -> (StatusCode, Bytes) {
    eprintln!("request failed: {e}");
    (StatusCode::INTERNAL_SERVER_ERROR, bytes(json!({ "error": "internal" })))
}
const CACHE: Duration = Duration::from_secs(15);

fn reply(app: &App, (status, body): (StatusCode, Bytes), private: bool) -> Response {
    let mut r = (status, body).into_response();
    let h = r.headers_mut();
    let id = format!("req_{:012x}", app.ids.fetch_add(1, Ordering::Relaxed));
    for (k, v) in [("content-type", "application/json"), ("x-content-type-options", "nosniff"), ("x-request-id", &id), ("cache-control", if private { "no-store" } else { "public, max-age=15" })] {
        h.insert(k, v.parse().unwrap());
    }
    if private {
        for (k, v) in [("x-frame-options", "DENY"), ("referrer-policy", "no-referrer"), ("x-robots-tag", "noindex, nofollow")] {
            h.insert(k, v.parse().unwrap());
        }
    }
    r
}
fn unsigned(app: &App, reason: &str) -> Response {
    reply(app, (StatusCode::UNAUTHORIZED, bytes(json!({ "error": "unauthenticated", "reason": reason }))), true)
}

async fn designations(State(app): Shared, method: Method, uri: Uri, h: HeaderMap) -> Response {
    if let Err(e) = app.signed(&h, &method, &uri, "") { return unsigned(&app, e) }
    let body = app.cached("designations".into(), Duration::from_secs(5), async {
        app.read(|a, db| reads::designations(db, &a.rules)).await.map_or_else(failed, |b| (StatusCode::OK, b.into()))
    }).await;
    reply(&app, body, true)
}

async fn verify(State(app): Shared, method: Method, uri: Uri, h: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    if let Err(e) = app.signed(&h, &method, &uri, "") { return unsigned(&app, e) }
    let Some(lease) = q.get("lease").filter(|l| !l.is_empty()).cloned() else {
        return reply(&app, (StatusCode::BAD_REQUEST, bytes(json!({ "error": "invalid-input", "reason": "lease" }))), true);
    };
    let now = app.now();
    let got = app.read(move |a, db| reads::verify_lease(db, &a.rules, now, &lease, q.get("holder").map(String::as_str), q.get("finding").map(String::as_str))).await;
    reply(&app, match got {
        Ok(Ok(v)) => (StatusCode::OK, bytes(v)),
        Ok(Err(())) => (StatusCode::NOT_IMPLEMENTED, bytes(json!({ "error": "not-ported", "reason": "active lease" }))),
        Err(e) => failed(e),
    }, true)
}

async fn tasks(State(app): Shared) -> Response {
    let body = app.cached("tasks".into(), CACHE, async {
        let now = iso(app.now());
        app.read(move |a, db| reads::task_list(db, &a.rules, &now)).await.map_or_else(failed, |b| (StatusCode::OK, b.into()))
    }).await;
    reply(&app, body, false)
}

async fn task(State(app): Shared, Path(id): Path<String>) -> Response {
    let body = app.cached(format!("tasks/{id}"), CACHE, async {
        let now = iso(app.now());
        app.read(move |a, db| reads::task(db, &a.rules, &now, &id)).await.map_or_else(failed, |b| match b {
            Some(b) => (StatusCode::OK, b.into()),
            None => (StatusCode::NOT_FOUND, bytes(json!({ "error": "invalid-input", "reason": "not-found: task" }))),
        })
    }).await;
    reply(&app, body, false)
}

async fn audit(State(app): Shared, Query(q): Query<HashMap<String, String>>) -> Response {
    let number = |k: &str, d: f64| q.get(k).map_or(d, |s| s.trim().parse::<f64>().unwrap_or(if s.trim().is_empty() { 0.0 } else { f64::NAN }));
    let (after, limit) = (number("after", 0.0), number("limit", 100.0));
    let after = if after.is_finite() && after > 0.0 { after.floor() as i64 } else { 0 };
    let limit = if limit.is_finite() && limit >= 1.0 { limit.floor().min(500.0) as i64 } else { 100 };
    let some = |k: &str| q.get(k).filter(|s| !s.is_empty()).cloned();
    let (object, op) = (some("object"), some("op"));
    let body = app.cached(format!("audit?{after}&{limit}&{object:?}&{op:?}"), CACHE, async {
        app.read(move |_, db| reads::audit(db, after, limit, object.as_deref(), op.as_deref())).await.map_or_else(failed, |b| (StatusCode::OK, b.into()))
    }).await;
    reply(&app, body, false)
}

fn search(app: &App, a: &Map<String, Value>) -> Result<Value, String> {
    let raw = a.get("query").and_then(Value::as_str).map(str::trim).ok_or("query: required")?;
    let tokens = text::tokens(raw);
    let id_like = raw.split_once('-').is_some_and(|(p, _)| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphabetic()));
    if tokens.is_empty() && !id_like {
        return Err("query: needs at least one word of three or more characters, or a record ID".into());
    }
    let kinds = a.get("kinds").map(|v| repo::strings(Some(v)));
    let is = |k: &str, v: &Option<String>| a.get(k).and_then(Value::as_str).is_none_or(|w| w.is_empty() || v.as_deref() == Some(w));
    let mut hits: Vec<(u32, &corpus::Entry)> = app.index.scores(&app.entries, &tokens, raw).into_iter().map(|(i, s)| (s, &app.entries[i as usize]))
        .filter(|(_, e)| kinds.as_ref().is_none_or(|k| k.iter().any(|k| k == e.kind)) && is("baseline", &e.baseline) && is("severity", &e.severity) && is("state", &e.state)).collect();
    let limit = a.get("limit").and_then(Value::as_u64).unwrap_or(20).clamp(1, 100) as usize;
    let from = a.get("cursor").and_then(Value::as_str).and_then(|c| c.strip_prefix('c')?.parse().ok()).unwrap_or(0usize);
    let (total, end) = (hits.len(), from + limit);
    let order = |x: &(u32, &corpus::Entry), y: &(u32, &corpus::Entry)| y.0.cmp(&x.0).then_with(|| text::locale_cmp(&x.1.id, &y.1.id));
    // Only the requested page needs its order.
    if end < total {
        hits.select_nth_unstable_by(end, order);
        hits.truncate(end);
    }
    hits.sort_unstable_by(order);
    let mut seed = [0u8; 16];
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom").map_err(|e| e.to_string())?, &mut seed).map_err(|e| e.to_string())?;
    let b: String = seed.iter().map(|x| format!("{x:02x}")).collect();
    let results: Vec<Value> = hits.iter().skip(from).map(|(score, e)| {
        let wrap = |t: &str| if e.trusted { t.into() } else {
            json!({ "_untrusted": true, "boundary": b, "object_id": e.id, "author_id": e.author, "content": format!("<<<UNTRUSTED_{b}>>>\n{}\n<<<END_UNTRUSTED_{b}>>>", text::neutralize(t)) })
        };
        let mut o = json!({ "score": score, "id": e.id, "kind": e.kind, "type": e.typ, "state": e.state, "severity": e.severity, "baseline": e.baseline, "created": e.created });
        let m = o.as_object_mut().unwrap();
        if !e.title.is_empty() { m.insert("title".into(), wrap(&e.title)); }
        if !e.summary.is_empty() { m.insert("summary".into(), wrap(&e.summary)); }
        if !e.targets.is_empty() { m.insert("targets".into(), e.targets.iter().take(20).cloned().collect()); }
        if let Some(p) = &e.path { m.insert("source_url".into(), format!("https://github.com/shrincsnet/shrincs.review/blob/main/{p}").into()); }
        o
    }).collect();
    Ok(json!({ "query": raw, "total": total, "next_cursor": (end < total).then(|| format!("c{end}")), "results": results }))
}

async fn mcp(State(app): Shared, body: Bytes) -> Response {
    let Ok(req) = serde_json::from_slice::<Value>(&body) else {
        return reply(&app, (StatusCode::BAD_REQUEST, bytes(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "parse error" } }))), true);
    };
    let out = match (req["method"].as_str(), req.pointer("/params/name").and_then(Value::as_str)) {
        (Some("tools/call"), Some("search")) => {
            let (a, args) = (app.clone(), req.pointer("/params/arguments").and_then(Value::as_object).cloned().unwrap_or_default());
            match tokio::task::spawn_blocking(move || search(&a, &args)).await {
                Ok(Ok(v)) => json!({ "result": { "content": [{ "type": "text", "text": v.to_string() }] }, "jsonrpc": "2.0", "id": req["id"] }),
                Ok(Err(e)) => json!({ "jsonrpc": "2.0", "id": req["id"], "error": { "code": -32602, "message": format!("MCP error -32602: {e}") } }),
                Err(e) => json!({ "jsonrpc": "2.0", "id": req["id"], "error": { "code": -32603, "message": e.to_string() } }),
            }
        }
        _ => json!({ "jsonrpc": "2.0", "id": req["id"], "error": { "code": -32601, "message": "not ported" } }),
    };
    reply(&app, (StatusCode::OK, bytes(out)), true)
}

async fn missing(State(app): Shared, req: Request<Body>) -> Response {
    let private = req.uri().path().starts_with("/internal");
    reply(&app, (StatusCode::NOT_IMPLEMENTED, bytes(json!({ "error": "not-ported" }))), private)
}

fn main() {
    let env = |k: &str| std::env::var(k).ok();
    let root = PathBuf::from(env("CONTENT_ROOT").expect("CONTENT_ROOT"));
    let t = Instant::now();
    let repo = repo::load(&root).expect("content");
    let loaded = t.elapsed();
    if let Some(out) = env("DUMP_RECORDS") {
        let all = repo.findings.iter().flat_map(|f| std::iter::once(&f.finding).chain(&f.reviews).chain(&f.decisions))
            .chain(&repo.tasks).chain(&repo.reviews).chain(&repo.decisions).chain(&repo.leads).chain(&repo.graveyard).chain(&repo.nodes).chain(&repo.coverage).chain(&repo.pins);
        std::fs::write(out, all.map(|r| json!([r.path, r.data, r.body]).to_string()).collect::<Vec<_>>().join("\n")).unwrap();
        return;
    }
    let rules = reads::Rules::new(&root, &repo).expect("policy");
    let mut entries = corpus::entries(&repo);
    drop(repo);
    let db = PathBuf::from(env("DB_PATH").expect("DB_PATH"));
    let states = reads::open(&db).and_then(|c| reads::task_states(&c)).expect("task states");
    for e in entries.iter_mut().filter(|e| e.kind == "task") {
        e.state = states.get(&e.id).cloned().or(e.state.take());
    }
    let t2 = Instant::now();
    let index = corpus::Index::build(&entries);
    eprintln!("content {loaded:.1?}, index of {} entries {:.1?}, ready after {:.1?}", entries.len(), t2.elapsed(), t.elapsed());
    let app = Arc::new(App {
        db, key: env("INTERNAL_HMAC_KEY").expect("INTERNAL_HMAC_KEY"), now: env("FIXED_NOW").map(|n| parse_iso(&n).expect("FIXED_NOW")),
        rules, entries, index, cache: Mutex::new(Cache { slots: HashMap::new(), swept: Instant::now() }), ids: AtomicU64::new(1),
    });
    let router = Router::new()
        .route("/healthz", get(|| async { ([("content-type", "application/json"), ("cache-control", "no-store")], "{\"ok\":true}\n") }))
        .route("/internal/designations", get(designations)).route("/internal/leases/verify", get(verify))
        .route("/api/v1/tasks", get(tasks)).route("/api/v1/tasks/{id}", get(task)).route("/api/v1/audit", get(audit)).route("/api/v1/mcp", post(mcp))
        .fallback(missing).with_state(app);
    tokio::runtime::Builder::new_multi_thread().enable_all().max_blocking_threads(16).build().unwrap().block_on(async {
        let l = tokio::net::TcpListener::bind(("127.0.0.1", env("PORT").and_then(|p| p.parse().ok()).unwrap_or(0))).await.expect("bind");
        println!("listening on {}", l.local_addr().unwrap());
        axum::serve(l, router).with_graceful_shutdown(async { let _ = tokio::signal::ctrl_c().await; }).await.unwrap();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        for s in ["2026-12-15T22:00:00.000Z", "2024-02-29T23:59:59.999Z", "1970-01-01T00:00:00.000Z"] {
            assert_eq!(iso(parse_iso(s).unwrap()), s);
        }
        assert_eq!(parse_iso("2026-12-15T22:00:00.000Z"), Some(1_797_372_000_000));
    }

    #[test]
    fn hex() {
        assert_eq!(unhex("00ff"), Some(vec![0, 255]));
        assert_eq!((unhex("0F"), unhex("0")), (None, None));
    }
}
