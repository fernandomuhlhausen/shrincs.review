//! The Rust side of imports.ts, with the same arguments but the first: TREES OUT SEED ORDER FLAGS.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use shrincs_api::{context::*, db::{Db, open_db}, js, replenish::replenish, tasks::import_repo, window::refill_window};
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
impl Outbound for H {
    // An import asks nothing of the outside: any call but a log line is a fault of the port.
    fn call(&self, dep: &str, function: &str, args: &[Value]) -> Result<Value, CallError> {
        assert!(dep == "autoReview" && function == "log", "unexpected call {dep}.{function} {args:?}");
        Ok(Value::Null)
    }
}

fn peak_mb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    s.lines().find_map(|l| l.strip_prefix("VmHWM:")).unwrap().trim().trim_end_matches(" kB").parse::<u64>().unwrap() / 1024
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [trees, out, seed, order, flags] = &a[..] else { panic!("TREES OUT SEED ORDER FLAGS") };
    let flag = |f: &str| flags.split(',').any(|x| x == f);
    std::fs::create_dir_all(out).unwrap();
    let file = format!("{out}/rust.db");
    for end in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{file}{end}")); }
    if seed != "-" { std::fs::copy(seed, &file).unwrap(); }
    let shared = open_db(Some(Path::new(&file))).unwrap();
    let root = |t: &str| format!("{trees}/t{t}");
    let loader = DiskLoader;
    let first = root(order.split(',').next().unwrap());
    let content = Content { policy: loader.policy(&first).unwrap(), governance: loader.governance(&first).unwrap(), repo: None, repo_root: first.as_str().into() };
    let on = Flags { auto_review: flag("auto-review").then(|| json!({ "functionName": "f", "model": "m" })), auto_review_gate: flag("gate"), ..Default::default() };
    let app = Arc::new(App::new(Box::new(H), Box::new(H), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets { internal_hmac_key: "k".into(), address_hash_key: "k".into(), bot_request_key: "k".into() }, on, content));
    for (i, t) in order.split(',').enumerate() {
        let step = format!("{}-t{t}", i + 1);
        *STATE.lock().unwrap() = State { now: js::parse_date(if seed == "-" { "2026-12-15T22:00:00.000Z" } else { "2026-12-16T02:00:00.000Z" }).unwrap() + i as i64 * 3_600_000, step: step.clone(), draws: 0, randoms: 0 };
        let ctx = app.ctx(Db::hold(&shared));
        let t0 = Instant::now();
        let (policy, repo) = (loader.policy(&root(t)).unwrap(), loader.repo(&root(t)).unwrap());
        let load = t0.elapsed();
        let policy = if flag("all-digests") {
            let mut p = (*policy).clone();
            let s = &mut p.0["strata"]["synthesis"];
            (s["max_open_digest_tasks"], s["min_records_per_digest"], s["target_records_per_digest"]) = ((1000 - i as i64 * 10).into(), 1.into(), (40 - i as i64).into());
            Arc::new(p)
        } else if flag("no-digests") {
            let mut p = (*policy).clone();
            p.0["strata"]["synthesis"]["auto_dispatch_digests"] = false.into();
            Arc::new(p)
        } else { policy };
        let ctx = ctx.replace_content(|c| (c.policy, c.repo_root) = (policy, root(t).as_str().into()));
        let t1 = Instant::now();
        let mut result = json!({ "step": step, "import": import_repo(&ctx, &format!("sync-{step}"), "system:content-sync", Some(repo), !flag("no-settle")).unwrap() });
        let import = t1.elapsed();
        let ctx = ctx.current();
        if flag("sweep") {
            result["window"] = json!(refill_window(&ctx, &format!("sweep-{step}"), true).unwrap());
            result["pool"] = json!(replenish(&ctx, &format!("sweep-{step}"), true).unwrap());
        }
        { let s = STATE.lock().unwrap(); result["draws"] = json!([s.draws, s.randoms]); }
        println!("{}", js::stringify(&result));
        eprintln!("rust {step} load {} ms, import {} ms, peak {} MB", load.as_millis(), import.as_millis(), peak_mb());
        if !flag("no-copies") {
            let copy = format!("{out}/rust-{step}.db");
            let _ = std::fs::remove_file(&copy);
            ctx.db.batch(&format!("VACUUM INTO '{copy}'")).unwrap();
        }
    }
}
