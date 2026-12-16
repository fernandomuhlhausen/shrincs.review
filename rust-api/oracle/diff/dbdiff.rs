use serde_json::{Value, json};
use shrincs_api::{autoreview as ar, checker::loader, context::*, db::{Db, open_db}, guardrail as g, js, leases as ls, linked_accounts as la, tasks as t, window as w};
use std::{collections::{BTreeMap, HashMap}, path::Path, sync::Arc};
struct H(i64);
impl Host for H { fn now(&self) -> i64 { self.0 } fn random(&self) -> f64 { 0.5 } fn random_bytes(&self, n: usize) -> Vec<u8> { vec![0; n] } }
impl Outbound for H { fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { Err(CallError::Pending) } }
fn main() {
    let dir = std::env::args().nth(1).unwrap(); let r = std::env::args().nth(2).unwrap();
    let root = format!("{r}/tests/fixtures/content");
    let j = js::parse(&std::fs::read_to_string(format!("{dir}/db.json")).unwrap()).unwrap();
    let strs = |k: &str| -> Vec<String> { serde_json::from_value(j[k].clone()).unwrap() };
    let (people, fnd, rev, ids, task, agents): (Vec<i64>, _, _, _, _, _) = (serde_json::from_value(j["people"].clone()).unwrap(), strs("FND"), strs("REV"), strs("ids"), strs("TASK"), strs("agents"));
    let mut policy = loader::load_policy(Path::new(&r)).unwrap(); policy.0["dispatch"]["question_pick_delay_minutes"] = json!(120);
    let content = Content { policy: policy.into(), governance: loader::load_governance(Path::new(&root)).unwrap().into(), repo: Some(Arc::new(loader::load_repo(Path::new(&root)).unwrap())), repo_root: root.as_str().into() };
    let now = js::parse_date("2026-12-10T12:00:00Z").unwrap();
    let (mut bad, mut nonempty) = (BTreeMap::<String, usize>::new(), BTreeMap::<String, usize>::new());
    for (n, want) in j["all"].as_array().unwrap().iter().enumerate() {
        let app = Arc::new(App::new(Box::new(H(now)), Box::new(H(0)), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets::default(), Flags::default(), content.clone()));
        let shared = open_db(Some(Path::new(&format!("{dir}/t{n}.db")))).unwrap();
        let ctx = &app.ctx(Db::hold(&shared));
        let repo = ctx.repo.as_ref();
        let d = t::memoized_reads(t::derive_ctx(ctx, repo).unwrap());
        fn sorted(m: HashMap<String, Value>) -> Value { let b: BTreeMap<_, _> = m.into_iter().collect(); Value::Object(b.into_iter().collect()) }
        let rows = ctx.db.all::<t::TaskRow>("SELECT * FROM tasks ORDER BY id", []).unwrap();
        let lrows = ctx.db.all::<ls::LeaseRow>("SELECT * FROM leases ORDER BY id", []).unwrap();
        let without = ar::designation_lookup(ctx, false, repo).unwrap(); let nc = la::linked_account_not_counted(ctx, repo);
        let mut o: BTreeMap<&str, Value> = BTreeMap::new();
        o.insert("people", people.iter().chain(&people).take(people.len()).map(|p| { let i = (d.people)(*p).unwrap(); json!({"tier": i.tier, "badge": i.badge, "conflicted": i.conflicted}) }).collect());
        o.insert("leases", fnd.iter().map(|f| json!(d.active_review_leases.as_ref().unwrap()(f).unwrap())).collect());
        o.insert("closed", fnd.iter().flat_map(|f| [1, 2].map(|r| json!(d.escalation_closed.as_ref().unwrap()(f, r).unwrap()))).collect());
        o.insert("designation", ids.iter().map(|i| json!(d.designation.as_ref().unwrap()(i).unwrap())).collect());
        o.insert("noPromoted", ids.iter().map(|i| json!(without.get(i))).collect());
        o.insert("notCounted", rev.iter().map(|i| json!(nc(i).unwrap())).collect());
        o.insert("recorded", rev.iter().flat_map(|r| people.iter().take(4).flat_map(|p| fnd.iter().take(2).map(|f| json!(d.review_recorded_at.as_ref().unwrap()(r, *p, f).unwrap()))).collect::<Vec<_>>()).collect());
        o.insert("confirmed", rev.iter().flat_map(|r| people.iter().map(|p| json!(d.human_confirmed.as_ref().unwrap()(r, *p).unwrap())).collect::<Vec<_>>()).collect());
        o.insert("final", d.require_final_auto_review.into());
        o.insert("fingerprint", ar::designations_fingerprint(ctx).unwrap().into());
        o.insert("effective", json!(ar::effective_designations(ctx).unwrap())); o.insert("all", ar::all_designations(ctx).unwrap().into());
        o.insert("embargo", rows.iter().map(|r| t::question_pick_embargo(ctx, r, now).unwrap().map_or(Value::Null, |e| json!({"unlockAt": e.unlock_at, "retryAfterSeconds": js::num(e.retry_after_seconds)}))).collect());
        o.insert("decided", task.iter().map(|x| json!([t::closed_as_decided(ctx, x).unwrap(), t::retired_as_answered(ctx, x).unwrap()])).collect());
        o.insert("live", sorted(t::live_slot_counts(ctx, &js::iso(now)).unwrap().into_iter().map(|(k, c)| (k, json!({"active": c.active, "fulfilled": c.fulfilled}))).collect()));
        o.insert("merged", sorted(t::all_merged_slots(ctx).unwrap().into_iter().map(|(k, c)| (k, json!(c))).collect()));
        o.insert("escalations", t::closed_escalations(ctx).unwrap().into_iter().map(|(f, r)| json!({"finding": f, "round": r})).collect());
        o.insert("stats", g::guardrail_stats(ctx).unwrap()); o.insert("isHeld", task.iter().map(|x| json!(g::is_guardrail_held(ctx, x).unwrap())).collect());
        o.insert("fromAgent", agents.iter().map(|a| json!(g::held_from_agent(ctx, &js::parse(a).unwrap()))).collect());
        o.insert("window", json!(w::window_status(ctx).unwrap()));
        o.insert("grace", lrows.iter().map(|l| json!(ls::in_grace(ctx, l, now))).collect()); o.insert("public", lrows.iter().map(|l| Value::Object(ls::lease_public(ctx, l, None).unwrap())).collect());
        o.insert("room", people.iter().map(|p| json!(ls::has_active_lease_room(ctx, *p).unwrap())).collect());
        assert_eq!(o.len(), want.as_object().unwrap().len());
        for (k, got) in &o {
            let (a, b) = (js::stringify(&want[*k]), js::stringify(got));
            if a.contains("true") || a.contains('"') || a.bytes().any(|c| (b'1'..=b'9').contains(&c)) { *nonempty.entry((*k).into()).or_default() += 1; }
            if a != b { let c = bad.entry((*k).into()).or_default(); *c += 1; if *c <= 2 { println!("{n} {k}\n  ts   {a}\n  rust {b}"); } }
        }
    }
    println!("different: {bad:?}\nwith a non-trivial value: {nonempty:?}");
}
