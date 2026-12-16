//! The Rust side of atlas-gen.ts: FILE.jsonl.
use serde_json::{Value, json};
use shrincs_api::{checker::{derive::FindingOutcome, finding_web::*, knowledge_web::*, model::RepoContent, policy::Policy, research_methods::research_method}, context::*, db::{Db, open_db}, js, util::Object};
use std::{collections::{BTreeMap, HashMap}, io::BufRead, sync::Arc};

struct H;
impl Host for H {
    fn now(&self) -> i64 { 0 }
    fn random(&self) -> f64 { 0.5 }
    fn random_bytes(&self, n: usize) -> Vec<u8> { vec![7; n] }
}
impl Outbound for H {
    fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { Ok(Value::Null) }
}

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
    // A finding without a claimed severity has none in TypeScript either, not null.
    if r.kind == "finding" && r.severity.is_none() { o.shift_remove("severity"); }
    v
}

/// Where two values differ first, key order included.
fn differ(path: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let (kx, ky): (Vec<_>, Vec<_>) = (x.keys().collect(), y.keys().collect());
            x.iter().find_map(|(k, v)| differ(&format!("{path}.{k}"), v, y.get(k)?)).or_else(|| (kx != ky).then(|| format!("{path} keys\n  ts   {kx:?}\n  rust {ky:?}")))
        }
        (Value::Array(x), Value::Array(y)) => x.iter().zip(y).enumerate().find_map(|(i, (v, w))| differ(&format!("{path}[{i}]"), v, w)).or_else(|| (x.len() != y.len()).then(|| format!("{path} length {} and {}", x.len(), y.len()))),
        _ => (js::stringify(a) != js::stringify(b)).then(|| format!("{path}\n  ts   {}\n  rust {}", js::stringify(a), js::stringify(b))),
    }
}

fn main() {
    let file = std::env::args().nth(1).expect("FILE");
    let mut lines = std::io::BufReader::new(std::fs::File::open(file).unwrap()).lines()
        .map(|l| js::parse(&js::from_utf8(l.unwrap().as_bytes())).unwrap());
    let mut policy = Policy(lines.next().unwrap()["policy"].take());
    let content = Content { policy: Arc::new(policy.clone()), governance: Default::default(), repo: None, repo_root: "/none".into() };
    let app = Arc::new(App::new(Box::new(H), Box::new(H), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets { internal_hmac_key: "k".into(), address_hash_key: "k".into(), bot_request_key: "k".into() }, Flags::default(), content));
    let shared = open_db(None).unwrap();
    let ctx = app.ctx(Db::hold(&shared));
    let mut tally: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    for (n, c) in lines.enumerate() {
        let repo: RepoContent = serde_json::from_value(c["repo"].clone()).unwrap();
        policy.0["strata"]["synthesis"]["target_records_per_digest"] = c["perDigest"].clone();
        policy.0["strata"]["synthesis"]["min_records_per_digest"] = c["limits"][0].clone();
        policy.0["strata"]["synthesis"]["max_records_per_digest"] = c["limits"][1].clone();
        let outcomes: Option<Vec<FindingOutcome>> = c.get("outcomes").map(|o| serde_json::from_value(o.clone()).unwrap());
        let statuses: Option<&Object> = c.get("nodeStatuses").and_then(Value::as_object);
        let live: Option<HashMap<String, String>> = c.get("live").map(|l| serde_json::from_value::<Vec<(String, String)>>(l.clone()).unwrap().into_iter().collect());
        let a = build_knowledge_atlas(&repo, BuildAtlasOptions {
            policy: Some(Arc::new(policy.clone())), outcomes: outcomes.as_deref(), node_statuses: statuses, live_task_states: live.as_ref(), compute_all_shas: c["computeAllShas"] == true, ..Default::default()
        }).unwrap();
        let list = |k: &str| c[k].as_array().unwrap().iter();
        let strings = |v: &Value| -> Vec<String> { serde_json::from_value(v.clone()).unwrap() };
        let contexts = |atlas: Option<&KnowledgeAtlas>| -> Vec<Value> { list("leases").map(|l| {
            let (targets, pins) = (strings(&l["targets"]), strings(&l["pins"]));
            build_lease_knowledge_context(&ctx, atlas, &LeaseKnowledgeInput {
                task_id: l["taskId"].as_str().unwrap(), targets: &targets, pins: &pins, subject: l["subject"].as_str(), site_origin: "https://x", independent: l["independent"] == true, built_at: l["builtAt"].as_str(),
            }, "b0unda4z").unwrap()
        }).collect() };
        let (leases, no_atlas) = (contexts(Some(&a)), contexts(None));
        let reservations: indexmap::IndexMap<String, Vec<String>> = serde_json::from_value(c["reservations"].clone()).unwrap();
        let tasks_of = |ids: &[&str]| -> QuestionTasks { ids.iter().filter_map(|id| { let t = c["tasksOf"].get(*id)?; Some(((*id).to_owned(), (t["id"].as_str()?.to_owned(), t["state"].as_str()?.to_owned()))) }).collect() };
        let webs_live: Vec<Value> = list("webs").map(|o| finding_web(&ctx, &a, o, Some(&tasks_of))).collect();
        let synthetic: Vec<Value> = list("synthetic").map(|t| {
            let s = |k: &str| t[k].as_str().unwrap_or("");
            let task = SyntheticTask { id: s("id"), kind: s("kind"), title: s("title"), state: s("state"), subject: t["subject"].as_str(), targets: strings(&t["targets"]) };
            let x = synthetic_task_lineage_tree(&a, &task, t["depth"].as_i64().unwrap()).unwrap();
            let mut v = shown(&x);
            v["root"] = json!([x.root.id, x.root.stratum, x.root.sublayer, x.root.sha256]);
            v
        }).collect();
        let kinds = ["area-review", "finding-review", "object-review", "reproduce", "refute-attempt", "crosstest-vectors", "crosstest-adapter", "model-section", "proof-recheck", "proof-new",
            "statement-check", "lead-research", "explainer-module", "graph-curation", "triage", "baseline-update", "unsolicited-finding", "other"];
        let webs: Vec<Value> = list("webs").map(|o| finding_web(&ctx, &a, o, None)).collect();
        let trees: Vec<Value> = list("trees").map(|t| tree(&a, t["id"].as_str().unwrap(), t["depth"].as_i64().unwrap())).collect();
        let got = json!({
            "strata": a.strata, "records": a.records.iter().map(|(id, r)| json!([id, record(r)])).collect::<Vec<_>>(), "curated": a.curated_node_ids, "neighbors": a.curated_neighbors.iter().collect::<Vec<_>>(),
            "topics": a.topics.iter().collect::<Vec<_>>(), "by_target": a.topics_by_target.iter().collect::<Vec<_>>(), "fresh": a.web_freshness.iter().collect::<Vec<_>>(),
            "out": a.edges_out.iter().collect::<Vec<_>>(), "in": a.edges_in.iter().collect::<Vec<_>>(), "shards": plan_digest_shards(&a, &Default::default()).unwrap(), "leases": leases, "no_atlas": no_atlas,
            "reserved": plan_digest_shards(&a, &reservations).unwrap(), "webs_live": webs_live, "synthetic": synthetic,
            "current": a.topics.values().map(|t| is_current_topic(t, &a.records)).collect::<Vec<_>>(),
            "previews": a.records.values().map(|r| research_source_preview(&ctx, &a, r, "b0unda4z")).collect::<Vec<_>>(),
            "companies": (["claude", "Opus", "gpt-6", "codex", "o1-mini", "foo-o4", "fooo4", "gemini", "antigravity", "deepseek-v4", "grok", "muse", "glm-5", "z.ai", "qoder", "k3.1", "ergo", "minimax", "nvidia/nemotron", "hy4", "mistral", " ", "İ", "other"].map(shrincs_api::checker::model::normalize_model_company)),
            "methods": repo.tasks.iter().enumerate().map(|(i, t)| research_method(kinds[(n + i) % kinds.len()], &t.strings("targets"))).collect::<Vec<_>>(),
            "webs": webs, "trees": trees,
        });
        for (k, want) in c["expect"].as_object().unwrap() {
            let e = tally.entry(k.clone()).or_default();
            e.0 += 1;
            if let Some(d) = differ(k, want, &js::parse(&js::stringify(&got[k])).unwrap()) {
                e.1 += 1;
                if e.1 <= 2 { println!("case {n}: {}", d.chars().take(1500).collect::<String>()); }
            }
        }
    }
    println!("part: cases, different\n{tally:#?}");
    std::process::exit(i32::from(tally.values().any(|t| t.1 > 0)));
}

fn finding_web(ctx: &Ctx, a: &KnowledgeAtlas, o: &Value, tasks: Option<&dyn Fn(&[&str]) -> QuestionTasks>) -> Value {
    let (s, n) = (|k: &str| o.get(k).and_then(Value::as_str), |k: &str| o.get(k).and_then(Value::as_i64));
    let opts = FindingWebOptions {
        target: s("target"), topic: s("topic"), sublayer: s("sublayer"), stratum: s("stratum"), depth: n("depth"), min_severity: s("min_severity"), include_in_review: o.get("include_in_review") == Some(&true.into()),
        max_findings: n("max_findings"), max_invariants: n("max_invariants"), max_open_questions: n("max_open_questions"), site_origin: "https://x", resolve_question_tasks: tasks,
    };
    build_finding_web(ctx, a, opts, "b0unda4z").unwrap_or_else(|e| json!({ "error": e }))
}

fn tree(a: &KnowledgeAtlas, id: &str, depth: i64) -> Value {
    lineage_tree(a, id, depth).map_or(Value::Null, |t| shown(&t))
}

fn shown(t: &LineageTree) -> Value {
    fn node(n: &LineageTreeNode) -> Value {
        let r = n.record;
        json!({ "id": r.id, "kind": r.kind, "stratum": r.stratum, "state": r.state, "severity": r.severity, "title": r.title, "relation_from_parent": n.relation_from_parent, "children": n.children.iter().map(node).collect::<Vec<_>>() })
    }
    let all = |l: &[LineageTreeNode]| l.iter().map(node).collect::<Vec<_>>();
    json!({ "root": t.root.id, "ancestors": all(&t.ancestors), "descendants": all(&t.descendants), "matching_topics": t.matching_topics })
}
