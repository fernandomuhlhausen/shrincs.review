//! The Rust side of atlas.ts: TREE OUT.jsonl EVERY [DB].
use serde_json::{Value, json};
use shrincs_api::{checker::{derive::derive_all, follow_ups::derive_follow_ups, knowledge_web::*}, context::*, db::{Db, open_db}, js, tasks::{derive_ctx, import_repo}, util::parse_json};
use std::{collections::HashMap, io::Write, sync::Arc, time::Instant};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct H;
impl Host for H {
    fn now(&self) -> i64 { js::parse_date("2026-12-15T22:00:00.000Z").unwrap() }
    fn random(&self) -> f64 { 0.5 }
    fn random_bytes(&self, n: usize) -> Vec<u8> { vec![7; n] }
}
impl Outbound for H {
    fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { Ok(Value::Null) }
}

/// The fields TypeScript leaves out when there is no value, and the one it writes as null for a graveyard record only.
fn record(r: &LiveRecordFact) -> Value {
    let mut v = json!({
        "amnesty_promoted_to": r.amnesty_promoted_to, "assumptions": r.assumptions, "authors": r.authors, "baseline": r.baseline, "boundary_tested": r.boundary_tested, "boundary_truncated_fields": r.boundary_truncated_fields, "created": r.created, "evidence_summary": r.evidence_summary, "finding_type": r.finding_type,
        "id": r.id, "kind": r.kind, "misalignment_origin": r.misalignment_origin, "parent_task": r.parent_task, "path": r.path, "pin_hint": r.pin_hint, "pin_paths": r.pin_paths, "pin_refs": r.pinned.as_ref().and_then(|p| p.get("pins").cloned().or_else(|| (r.kind != "finding" && r.kind != "graveyard").then(|| json!([])))), "reproduction": r.reproduction, "severity": r.severity,
        "sha256": r.sha256, "state": r.state, "stratum": r.stratum, "sublayer": r.sublayer, "summary": r.summary, "targets": r.targets, "title": r.title,
    });
    let o = v.as_object_mut().unwrap();
    for k in ["misalignment_origin", "assumptions", "finding_type", "path", "pin_paths", "baseline", "boundary_truncated_fields", "evidence_summary"] { if o[k].is_null() { o.shift_remove(k); } }
    // `pins: null` in a record stays null.
    if o["pin_refs"].is_null() && r.pinned.as_ref().is_none_or(|p| p.get("pins").is_none()) { o.shift_remove("pin_refs"); }
    if r.kind != "graveyard" { o.shift_remove("boundary_tested"); }
    v
}

fn rss_mb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    s.lines().find_map(|l| l.strip_prefix("VmRSS:")).unwrap().trim().trim_end_matches(" kB").parse::<u64>().unwrap() / 1024
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [tree, out, every, given @ ..] = &a[..] else { panic!("TREE OUT EVERY [DB]") };
    let given = given.first();
    let loader = DiskLoader;
    let mut policy = (*loader.policy(tree).unwrap()).clone();
    policy.0["strata"]["synthesis"]["auto_dispatch_digests"] = false.into();
    let content = Content { policy: Arc::new(policy), governance: loader.governance(tree).unwrap(), repo: given.map(|_| loader.repo(tree).unwrap()), repo_root: tree.as_str().into() };
    let app = Arc::new(App::new(Box::new(H), Box::new(H), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets { internal_hmac_key: "k".into(), address_hash_key: "k".into(), bot_request_key: "k".into() }, Flags::default(), content));
    let shared = open_db(given.map(std::path::Path::new)).unwrap();
    let repo = app.content.read().repo.clone().unwrap_or_else(|| loader.repo(tree).unwrap());
    if given.is_none() {
        import_repo(&app.ctx(Db::hold(&shared)), "sync", "system:content-sync", Some(repo.clone()), false).unwrap();
    }
    let ctx = app.ctx(Db::hold(&shared));
    let policy = ctx.policy.clone();
    let mut file = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let mut line = |v: Value| writeln!(file, "{}", js::stringify(&v)).unwrap();

    let dctx = derive_ctx(&ctx, ctx.repo.as_ref()).unwrap();
    let derived = derive_all(&repo, &dctx, &[]).unwrap();
    let follow_ups = derive_follow_ups(&repo);
    let states: HashMap<String, String> = repo.tasks.iter().take(50).enumerate().map(|(i, t)| (t.id().to_owned(), if i % 2 == 1 { "full" } else { "done" }.to_owned())).collect();
    for name in ["lease", "map", "mcp", "shas"] {
        let opts = || {
            let o = BuildAtlasOptions { policy: Some(policy.clone()), ..Default::default() };
            match name {
                "lease" => BuildAtlasOptions { dctx: Some(&dctx), ..o },
                "map" => BuildAtlasOptions { follow_ups: Some(&follow_ups), ..o },
                "mcp" => BuildAtlasOptions { outcomes: Some(&derived.findings), node_statuses: Some(&derived.nodes), follow_ups: Some(&follow_ups), ..o },
                _ => BuildAtlasOptions { dctx: Some(&dctx), live_task_states: Some(&states), compute_all_shas: true, ..o },
            }
        };
        let build = || { let t = Instant::now(); let a = build_knowledge_atlas(&repo, opts()).unwrap(); (t.elapsed(), a) };
        let best = (0..7).map(|_| build().0).min().unwrap();
        let (last, a) = build();
        eprintln!("rust {name} {} ms (best of 8), {} records, {} MB", best.min(last).as_millis(), a.records.len(), rss_mb());
        line(json!([name, "baseline", a.baseline]));
        line(json!([name, "strata", a.strata]));
        for (id, r) in &a.records { line(json!([name, "record", id, record(r)])); }
        line(json!([name, "curated", a.curated_node_ids]));
        for e in &a.curated_neighbors { line(json!([name, "neighbors", e.0, e.1])); }
        for e in &a.topics { line(json!([name, "topic", e.0, e.1])); }
        for e in &a.topics_by_target { line(json!([name, "by-target", e.0, e.1])); }
        for e in &a.web_freshness { line(json!([name, "fresh", e.0, e.1])); }
        for e in &a.edges_out { line(json!([name, "out", e.0, e.1])); }
        for e in &a.edges_in { line(json!([name, "in", e.0, e.1])); }
        for p in plan_digest_shards(&a, &Default::default()).unwrap() { line(json!([name, "shard", p])); }
        if name != "lease" { continue; }
        let tasks = ctx.db.all::<(String, String, String, Option<String>)>(&format!("SELECT id, targets, pins, subject FROM tasks WHERE CAST(substr(id, 6) AS INTEGER) % {every} = 0 {} ORDER BY id", if given.is_some() { "OR instr(subject, '#') > 0" } else { "" }), []).unwrap();
        let t1 = Instant::now();
        for (id, targets, pins, subject) in &tasks {
            let list = |s: &str| -> Vec<String> { serde_json::from_value(parse_json(Some(s))).unwrap() };
            let (targets, pins) = (list(targets), list(pins));
            let of = |task_id: &str, subject: Option<&str>, targets: &[String]| build_lease_knowledge_context(&ctx, Some(&a), &LeaseKnowledgeInput { task_id, targets, pins: &pins, subject, site_origin: "https://x", independent: false, built_at: None }, "b0unda4y").unwrap();
            line(json!(["context", id, of(id, subject.as_deref(), &targets)]));
            line(json!(["context of no task", id, of("TASK-none", subject.as_deref(), &[]), of("TASK-none", None, &targets), of(id, None, &[])]));
        }
        eprintln!("rust {} contexts {} ms", tasks.len(), t1.elapsed().as_millis());
    }
}
