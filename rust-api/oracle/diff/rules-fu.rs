use serde_json::{Value, json};
use shrincs_api::{checker::{follow_ups as f, loader, text::tokens}, js};
use std::path::Path;
fn main() {
    let j = js::parse(&std::fs::read_to_string("/srv/shrincs-port/diff-a/fu.json").unwrap()).unwrap();
    let root = format!("/srv/shrincs-rust-oracle/trees/t{}", std::env::args().nth(1).unwrap());
    let p = f::follow_up_policy(&loader::load_policy(Path::new(&root)).unwrap());
    let leads: Value = f::derive_follow_ups(&loader::load_repo(Path::new(&root)).unwrap()).iter().map(|d| json!({
        "id": d.id, "derived": true, "source": d.source, "source_path": d.source_path, "index": d.index, "title": d.title, "question": d.question, "why": d.why, "targets": d.targets, "severity_guess": d.severity_guess,
        "suggested_kind": d.suggested_kind, "credited": d.credited, "agent": d.agent, "created": d.created, "state": d.state, "promoted_to": d.promoted_to })).collect();
    println!("leads {} equal: {}", leads.as_array().unwrap().len(), js::stringify(&leads) == js::stringify(&j["leads"]));
    if std::env::args().nth(1).as_deref() == Some("5") { println!("{p:?}\n{}", j["pol"]); }
    let mut bad = 0;
    for c in j["pairs"].as_array().unwrap() {
        let (a, b) = (c[0].as_str().unwrap(), c[1].as_str().unwrap());
        let got = json!([a, b, f::normalise_text(a), tokens(a), js::num(f::jaccard(&tokens(a), &tokens(b))), f::similar(a, b, &p)]);
        if js::stringify(&got) != js::stringify(c) { bad += 1; if bad < 5 { println!("ts {c}\nrs {got}"); } }
    }
    println!("{bad} pairs differ");
}
