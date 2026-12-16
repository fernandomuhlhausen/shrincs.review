//! The Rust side of mcp.ts: TREE OUT_DIR.
use serde_json::{Value, json};
use shrincs_api::{context::*, db::{Db, open_db}, http_boundary::{RawRequest, TaskRequest}, js, mcp::{server::{McpAuth, handle_mcp}, tools::{ToolCaller, ToolError, call_tool, is_worker_call}}};
use std::{collections::BTreeMap, io::BufRead, path::Path, sync::Arc, time::Instant};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct H;
impl Host for H {
    fn now(&self) -> i64 { js::parse_date("2026-12-15T22:00:00.000Z").unwrap() }
    fn random(&self) -> f64 { 0.5 }
    fn random_bytes(&self, n: usize) -> Vec<u8> { vec![0xbb; n] }
}
impl Outbound for H {
    fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { Ok(Value::Null) }
}

/// The text around the first difference.
fn around(a: &str, b: &str) -> String {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let i = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
    let cut = |t: &[char]| t[i.saturating_sub(160).min(t.len())..(i + 160).min(t.len())].iter().collect::<String>();
    format!("at {i} of {} and {}\n  ts   {}\n  rust {}", a.len(), b.len(), cut(&a), cut(&b))
}

fn rss_mb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    s.lines().find_map(|l| l.strip_prefix("VmRSS:")).unwrap().trim().trim_end_matches(" kB").parse::<u64>().unwrap() / 1024
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [tree, out] = &a[..] else { panic!("TREE OUT_DIR") };
    let loader = DiskLoader;
    let content = Content { policy: loader.policy(tree).unwrap(), governance: loader.governance(tree).unwrap(), repo: Some(loader.repo(tree).unwrap()), repo_root: tree.as_str().into() };
    let app = Arc::new(App::new(Box::new(H), Box::new(H), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets { internal_hmac_key: "k".into(), address_hash_key: "k".into(), bot_request_key: "k".into() }, Flags::default(), content));
    let shared = open_db(Some(&Path::new(out).join("mcp.db"))).unwrap();
    let ctx = app.ctx(Db::hold(&shared));
    let caller = ToolCaller { person: None, request_id: Some("req_x".into()) };
    let warm = |what: &str, name: &str, args: Value| {
        let (t, m) = (Instant::now(), rss_mb());
        let _ = call_tool(&ctx, name, Some(&args), &caller);
        eprintln!("rust {what}: {} ms, {m} to {} MB", t.elapsed().as_millis(), rss_mb());
    };
    warm("corpus", "get", json!({ "id": "FND-000001" }));
    warm("word index", "search", json!({ "query": "counter" }));
    warm("duplicate index", "duplicate_check", json!({ "title": "counter" }));
    let mut tally: BTreeMap<String, (u32, u32, u32, Vec<f64>)> = BTreeMap::new();
    for line in std::io::BufReader::new(std::fs::File::open(Path::new(out).join("calls.jsonl")).unwrap()).lines() {
        let c = js::parse(&js::from_utf8(line.unwrap().as_bytes())).unwrap();
        let t = Instant::now();
        let (what, got, want, input) = if let Some(name) = c["name"].as_str() {
            // What an anonymous caller gets on a reading connection must not write.
            let reads = is_worker_call(&serde_json::to_vec(&json!({ "method": "tools/call", "params": { "name": name } })).unwrap());
            ctx.db.batch(if reads { "PRAGMA query_only = ON" } else { "PRAGMA query_only = OFF" }).unwrap();
            let got = match call_tool(&ctx, name, c.get("args"), &caller) {
                Ok(text) => json!({ "ok": text }),
                Err(ToolError::InvalidParams(m)) => json!({ "err": m, "kind": "invalid" }),
                Err(ToolError::TooLarge(m)) => json!({ "err": m, "kind": "large" }),
                Err(ToolError::Other(e)) => json!({ "err": format!("{e:?}"), "kind": "other" }),
            };
            (name.to_owned(), got, c["r"].clone(), &c["args"])
        } else {
            let headers = c["rpc"]["headers"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), js::trim(v.as_str().unwrap()).to_owned())).collect();
            let request = TaskRequest { raw: RawRequest { method: "POST".into(), path: String::new(), query: String::new(), headers, body: vec![] }, path: String::new(), query: vec![], request_id: "req_x".into(), params: vec![] };
            let body = &c["rpc"]["body"];
            let r = handle_mcp(&ctx, &request, body, &McpAuth { person: None, request_id: "req_x".into() }).unwrap();
            let got = json!({ "ok": format!("{} {} {}", r.status, r.headers.iter().find(|h| h.0 == "content-type").map_or("null", |h| h.1.as_str()), js::from_utf8(&r.body)) });
            let want = json!({ "ok": format!("{} {} {}", c["status"], c["type"].as_str().unwrap_or("null"), c["text"].as_str().unwrap()) });
            (format!("rpc {}", body["method"].as_str().unwrap_or("-")), got, want, &c["rpc"])
        };
        let e = tally.entry(what.clone()).or_default();
        e.0 += 1;
        e.3.push(t.elapsed().as_secs_f64() * 1000.0);
        let text = |v: &Value| if let Some(t) = v["ok"].as_str() { t.replace(&"b".repeat(32), &"B".repeat(32)) } else { js::stringify(v) };
        let (want, got) = (text(&want), text(&got));
        if want != got {
            static YAML: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"invalid YAML:(?:[^"\\]|\\.)*"#).unwrap());
            if YAML.replace_all(&want, "") == YAML.replace_all(&got, "") {
                e.2 += 1;
                if std::env::var("YAML").is_ok() { println!("{}", around(&want, &got)); }
            } else {
                e.1 += 1;
                if e.1 <= 2 { println!("{what} {}\n{}", js::stringify(input).chars().take(400).collect::<String>(), around(&want, &got)); }
            }
        }
    }
    let mut bad = 0;
    for (name, (n, different, worded, mut ms)) in tally {
        ms.sort_by(f64::total_cmp);
        println!("{name}: {n} calls, {different} different{}, median {:.1} ms, max {:.0} ms", if worded > 0 { format!(", {worded} word a YAML error differently") } else { String::new() }, ms[ms.len() / 2], ms.last().unwrap());
        bad += different;
    }
    eprintln!("rust {} MB", rss_mb());
    std::process::exit(i32::from(bad > 0));
}
