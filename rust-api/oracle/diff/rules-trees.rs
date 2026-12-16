use serde_json::{Value, json};
use shrincs_api::{checker::{derive as d, loader, locus::{self, MissionInput, Strata}, model::RecordFile, points::{self as pts, ObjectPointsFacts, OutcomePointsOptions, PaidSoFar, PointsHistory}}, context::*, db::{Db, open_db}, js, linked_accounts::linked_accounts, tasks as t};
use std::{collections::HashSet, path::Path, rc::Rc, sync::Arc, time::Instant};
struct H(i64);
impl Host for H { fn now(&self) -> i64 { self.0 } fn random(&self) -> f64 { 0.5 } fn random_bytes(&self, n: usize) -> Vec<u8> { vec![0; n] } }
impl Outbound for H { fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { Err(CallError::Pending) } }
const DIR: &str = "/srv/shrincs-port/diff-a";
fn digit(id: &str) -> u32 { id.chars().rev().find_map(|c| c.to_digit(10)).unwrap_or(3) }
fn check(name: &str, key: &str, got: &str) {
    let want = std::fs::read_to_string(format!("{DIR}/{name}.{key}.json")).unwrap();
    if want == got { println!("  {name}.{key}: equal, {} bytes", got.len()); return; }
    let at = want.bytes().zip(got.bytes()).position(|(a, b)| a != b).unwrap_or(want.len().min(got.len()));
    let cut = |s: &str| String::from_utf8_lossy(&s.as_bytes()[at.saturating_sub(300).min(s.len())..(at + 200).min(s.len())]).into_owned();
    println!("  {name}.{key}: DIFFERENT at {at} ({} / {})\n   ts   {}\n   rust {}", want.len(), got.len(), cut(&want), cut(got));
}
fn mission(c: locus::MissionClassification) -> Value { json!(c) }
fn input(r: &RecordFile) -> MissionInput {
    let t = |k: &str| r.str(k).map(str::to_owned);
    let l = |k: &str| r.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    MissionInput { id: t("id"), targets: r.strings("targets"), pins: l("pins"), links: l("links"), finding_type: t("finding_type"), subject: t("subject").or(t("task")), title: t("title"), summary: t("summary"), claim: t("claim"), explicit_stratum: t("stratum") }
}
fn uncapped(pp: &Value) -> Value {
    let mut pp = pp.clone();
    for k in ["graph_daily_cap", "null_result_daily_cap", "failed_refutation_daily_cap", "deliverable_daily_cap", "pair_cap_per_30d"] { pp[k] = json!(9_007_199_254_740_991i64); }
    pp.as_object_mut().unwrap().shift_remove("bug_report_cap_7d"); pp["duplicate_free_count_30d"] = json!(0); pp["misalignment_origin_bonus"] = json!(500);
    if let Some(b) = pp.get_mut("breadth_bonus") { b["include_graph_nodes"] = json!(true); b["min_finding_severity"] = json!("informational"); }
    pp
}
fn main() {
    for i in std::env::args().skip(1) {
        let root = format!("/srv/shrincs-rust-oracle/trees/t{i}");
        let now = js::parse_date("2026-12-15T18:00:00.000Z").unwrap();
        let t0 = Instant::now();
        let repo = Arc::new(loader::load_repo(Path::new(&root)).unwrap());
        let policy = loader::load_policy(Path::new(&root)).unwrap();
        println!("load {:?}", t0.elapsed());
        let content = Content { policy: policy.into(), governance: loader::load_governance(Path::new(&root)).unwrap().into(), repo: Some(repo.clone()), repo_root: root.as_str().into() };
        for (name, file, gate, dense) in [(format!("p{i}"), format!("p{i}"), false, false), (format!("d{i}"), format!("d{i}"), false, true), (format!("s{i}"), format!("d{i}"), false, true), (format!("g{i}"), format!("d{i}"), true, true)] {
            let app = Arc::new(App::new(Box::new(H(now)), Box::new(H(0)), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets::default(), Flags { auto_review_gate: gate, ..Flags::default() }, content.clone()));
            let shared = open_db(Some(Path::new(&format!("{DIR}/{file}.db")))).unwrap();
            let ctx = &app.ctx(Db::hold(&shared));
            let base = t::memoized_reads(t::derive_ctx(ctx, ctx.repo.as_ref()).unwrap());
            let api = name.starts_with(['p', 's']);
            let facts = Rc::new(js::parse(&std::fs::read_to_string(format!("{DIR}/{name}.facts.json")).unwrap()).unwrap());
            let amnesty = shrincs_api::autoreview::designation_lookup(ctx, false, ctx.repo.as_ref()).unwrap();
            let since = facts.clone();
            let des = base.designation.clone().unwrap();
            let dctx = d::DeriveContext { designation: Some(Rc::new(move |id| {
                if api { return Ok(amnesty.get(id).map(|mut x| { if let Some(s) = since["since"][id].as_str() { x.accepted_since = Some(s.into()); } x })); }
                let mut x = des(id)?;
                if let Some(x) = &mut x && dense && digit(id).is_multiple_of(2) { x.accepted_since = Some("2026-12-04T01:02:03.000Z".into()); }
                Ok(x)
            })), ..base };
            let t1 = Instant::now();
            let rel: Vec<d::ReleasedLease> = serde_json::from_value(json!([
                { "id": "LSE-1", "task": "TASK-000001", "holder": 7, "release_reason": "time-exhausted", "outcome_note": "  é😀 note ".repeat(60), "at": "x" }, { "id": "LSE-2", "task": "T", "holder": 7, "release_reason": "submitted", "outcome_note": "n", "at": "x" },
                { "id": "LSE-3", "task": "T", "holder": 7, "release_reason": "zzz", "outcome_note": " \u{feff}", "at": "x" }, { "id": "LSE-4", "task": "T", "holder": 7, "release_reason": "zzz", "outcome_note": "q", "at": "x" }])).unwrap();
            let all = d::derive_all(&repo, &dctx, &rel).unwrap();
            println!("{name} derive_all {:?}", t1.elapsed());
            let s = |v: Value| js::stringify(&v);
            check(&name, "derive", &s(json!(all)));
            check(&name, "sup", &s(d::supersessions(&repo, Some(&dctx)).unwrap().into_iter().map(|e| json!(e)).collect()));
            check(&name, "supNoCtx", &s(d::supersessions(&repo, None).unwrap().into_iter().map(|e| json!(e)).collect()));
            check(&name, "acceptedAt", &s(repo.nodes.iter().chain(&repo.graveyard).map(|n| json!(d::node_accepted_at(n, &repo.reviews, &dctx, &repo.decisions).unwrap())).collect()));
            let pp = ctx.policy.at(&["points"]).unwrap();
            if name.starts_with('p') {
                let t1 = Instant::now();
                let sp = Strata::of(&ctx.policy).unwrap();
                let ix = sp.build_locus_index(&repo).unwrap();
                println!("{name} locus {:?}", t1.elapsed());
                check(&name, "locus", &s(json!({
                    "meta": ix.node_meta.iter().map(|(k, m)| json!([k, { "stratum": m.stratum, "isConcrete": m.is_concrete, "isMultiRoleRepo": m.is_multi_role_repo, "pinKeys": m.pin_keys }])).collect::<Vec<_>>(),
                    "inherited": ix.inherited_stratum.iter().collect::<Vec<_>>(), "targets": ix.task_targets.iter().collect::<Vec<_>>(), "tasks": ix.task_ids.len() })));
                let recs: Vec<&RecordFile> = repo.findings.iter().map(|b| &b.finding).chain(&repo.nodes).chain(&repo.graveyard).chain(&repo.tasks).chain(&repo.leads).map(|r| &**r).collect();
                let t1 = Instant::now();
                let m: Value = recs.iter().map(|r| { let o = input(r); json!([mission(sp.classify_record_mission(&o, Some(&ix), Some(pp)).unwrap()), mission(sp.classify_record_mission(&o, None, None).unwrap())]) }).collect();
                println!("{name} mission of {} records {:?}", recs.len(), t1.elapsed());
                check(&name, "mission", &s(m));
                let targets: indexmap::IndexSet<String> = recs.iter().flat_map(|r| { let o = input(r); o.targets.into_iter().chain(o.links.into_iter().map(|l| l["target"].as_str().unwrap().to_owned())).collect::<Vec<_>>() }).collect();
                check(&name, "targets", &s(targets.iter().map(|t| json!([t, sp.classify_target_id_stratum(t)])).collect()));
            }
            let links = linked_accounts(ctx, Some(&repo)).unwrap();
            let history = PointsHistory { linked: Some(Rc::new(move |(a, b)| Ok(links.linked(a, b)))), ..Default::default() };
            let proofs: HashSet<String> = if api { facts["proofs"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_owned()).collect() }
                else if dense { repo.nodes.iter().map(|n| n.id().to_owned()).filter(|i| i.starts_with("PRF-") && digit(i) == 2).collect() } else { HashSet::new() };
            let locked = |id: &str| Ok(if api { facts["locked"][id].as_f64() } else { (dense && digit(id) == 1).then_some(4321.0) });
            if api {
                check(&name, "desired", &s(json!(shrincs_api::settle::desired_ledger(ctx, &repo).unwrap())));
                let mut keys: Vec<String> = shrincs_api::settle::standing_keys(ctx, &repo).unwrap().into_iter().collect();
                keys.sort_by(|a, b| js::cmp(a, b));
                check(&name, "standing", &s(json!(keys)));
            }
            for (key, pp) in [("points", pp.clone()), ("uncapped", uncapped(pp))] {
                let t1 = Instant::now();
                let paid = PaidSoFar::default();
                let findings = pts::points_for_outcomes(&repo.findings, &all.findings, &pp, OutcomePointsOptions { dctx: &dctx, history: &history, repo: Some(&repo), locus_index: None, paid: &paid }).unwrap();
                let t2 = Instant::now();
                let objects = pts::object_points(&repo, &dctx, &pp, ObjectPointsFacts { points_locked: Some(&locked), finding_outcomes: Some(&all.findings), history: &history, paid: &paid, accepted_proof_subjects: Some(&proofs) }).unwrap();
                println!("{name} {key} findings {:?} objects {:?}", t2 - t1, t2.elapsed());
                check(&name, key, &s(json!({ "findings": findings, "objects": objects })));
            }
        }
    }
}
