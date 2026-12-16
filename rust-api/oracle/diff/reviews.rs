//! The Rust side of reviews.ts, with the same arguments but the first: TREES OUT TREE PASSES.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use shrincs_api::{autoreview::*, context::*, db::{Db, open_db}, js, tasks::import_repo};
use std::{path::Path, sync::{Arc, Mutex}, time::Instant};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Default)]
struct State { now: i64, step: String, draws: usize, randoms: usize }
static STATE: Mutex<State> = Mutex::new(State { now: 0, step: String::new(), draws: 0, randoms: 0 });

struct H;
impl Host for H {
    fn now(&self) -> i64 { STATE.lock().unwrap().now }
    fn random(&self) -> f64 {
        let mut s = STATE.lock().unwrap();
        let d = Sha256::digest(format!("{}:r:{}", s.step, s.randoms));
        s.randoms += 1;
        d[..6].iter().fold(0u64, |n, b| n << 8 | u64::from(*b)) as f64 / (1u64 << 48) as f64
    }
    fn random_bytes(&self, n: usize) -> Vec<u8> {
        let mut s = STATE.lock().unwrap();
        let i = s.draws;
        s.draws += 1;
        let mut out: Vec<u8> = (0..n.div_ceil(32).max(1)).flat_map(|b| Sha256::digest(format!("{}:{i}:{b}", s.step)).to_vec()).collect();
        out.truncate(n);
        out
    }
}
static JOBS: Mutex<Vec<Value>> = Mutex::new(vec![]);
fn say(v: &Value) { println!("{}", js::stringify(v)); }
fn hash(text: &str) -> String { Sha256::digest(text).iter().map(|b| format!("{b:02x}")).collect() }
impl Outbound for H {
    fn call(&self, dep: &str, function: &str, args: &[Value]) -> Result<Value, CallError> {
        assert_eq!(dep, "autoReview");
        match function {
            "invoke" => {
                let text = js::stringify(&args[1]);
                say(&json!([args[1]["object"], js::len(&text), hash(&text)]));
                JOBS.lock().unwrap().push(args[1].clone());
            }
            "log" => say(&args[0]),
            _ => {}
        }
        Ok(Value::Null)
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [trees, out, tree, passes] = &a[..] else { panic!("TREES OUT TREE PASSES") };
    std::fs::create_dir_all(out).unwrap();
    let file = format!("{out}/rust.db");
    for end in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{file}{end}")); }
    let shared = open_db(Some(Path::new(&file))).unwrap();
    let root = format!("{trees}/t{tree}");
    let loader = DiskLoader;
    let content = Content { policy: loader.policy(&root).unwrap(), governance: loader.governance(&root).unwrap(), repo: None, repo_root: root.as_str().into() };
    let on = Flags { auto_review: Some(json!({ "functionName": "f", "model": "m", "maxInFlight": 40, "scheduleResettle": true })), ..Default::default() };
    let app = Arc::new(App::new(Box::new(H), Box::new(H), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets { internal_hmac_key: "k".into(), address_hash_key: "k".into(), bot_request_key: "k".into() }, on, content));
    let begin = |step: &str| { let mut s = STATE.lock().unwrap(); *s = State { now: s.now, step: step.into(), draws: 0, randoms: 0 } };
    STATE.lock().unwrap().now = js::parse_date("2026-12-15T22:00:00.000Z").unwrap();
    begin("import");
    let ctx = app.ctx(Db::hold(&shared));
    import_repo(&ctx, "sync", "system:content-sync", Some(loader.repo(&root).unwrap()), true).unwrap();
    let ctx = ctx.current();
    begin("backfill");
    let b = backfill(&ctx, None, false, "operator:test", "bf").unwrap();
    say(&json!([b["queued"], b["would_queue"]]));
    let mut n = 0;
    for i in 0..passes.parse::<usize>().unwrap() {
        begin(&format!("pass-{i}"));
        STATE.lock().unwrap().now += 11 * 60_000;
        let t = Instant::now();
        say(&json!(dispatch(&ctx, &|| false).unwrap()));
        eprintln!("rust pass {i}: {} ms", t.elapsed().as_millis());
        for j in std::mem::take(&mut *JOBS.lock().unwrap()) {
            let k = n;
            n += 1;
            if k % 2 == 1 { continue }
            let verdict = ["valid", "valid", "invalid", "needs-info", "out-of-scope"][k % 5];
            let severity = (verdict == "valid").then(|| ["low", "medium", "high", "critical", "informational"][k / 2 % 5]);
            let citations: Vec<Value> = j["citations"].as_array().unwrap().iter().map(|c| json!({ "pin": c["pin"], "path": c["path"], "check": "supports" })).collect();
            let event = json!({
                "job_id": j["job_id"], "ok": k % 14 != 0, "error": "model call failed: ValidationException: x", "cost_micros": 1000 + k, "input_citations": j["citations"],
                "result": { "verdict": verdict, "severity": severity, "confidence": 0.8, "duplicate_of": null, "reasoning": if k % 8 != 0 { "Checked." } else { "I could not execute the code." }, "citations": citations },
            });
            say(&apply_result(&ctx, event.as_object().unwrap(), &format!("r-{k}")).unwrap());
        }
    }
    begin("end");
    let status = auto_review_status(&ctx, None).unwrap();
    for (i, object) in status["provisional"].as_array().unwrap().iter().take(20).enumerate() {
        let (object, id) = (object.as_str().unwrap(), format!("c-{i}"));
        match i % 3 {
            0 => drop(clear_designation(&ctx, object, "u1", "wrong", &id).unwrap()),
            1 => drop(confirm_designation(&ctx, object, "u1", "right", &id).unwrap()),
            _ => {}
        }
    }
    retry_failed(&ctx, None, false, "operator:test", "retry").unwrap();
    say(&resettle(&ctx, "settle").unwrap().into());
    say(&auto_review_status(&ctx, None).unwrap());
    say(&json!(effective_designations(&ctx).unwrap()));
    say(&hash(&js::stringify(&all_designations(&ctx).unwrap().into())).into());
    let copy = format!("{out}/rust-1-t{tree}.db");
    let _ = std::fs::remove_file(&copy);
    ctx.db.batch(&format!("VACUUM INTO '{copy}'")).unwrap();
}
