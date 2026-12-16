use serde_json::{Value, json};
use shrincs_api::{checker::loader, js, util::sha256};
use std::path::Path;
fn main() {
    let (root, want) = (std::env::args().nth(1).unwrap(), std::env::args().nth(2).unwrap());
    let root = Path::new(&root);
    let mut out = vec![];
    let h = |v: &Value| sha256(&js::stringify(v));
    let error = |k: &str, e: String| format!("{k} error {}", e.split(": ").take_while(|p| *p != "invalid YAML").collect::<Vec<_>>().join(": ") + if e.contains("invalid YAML") { ": invalid YAML" } else { "" });
    match loader::load_repo(root) {
        Err(e) => out.push(error("repo", e)),
        Ok(repo) => {
            for b in &repo.findings { out.push(format!("finding {} {}", b.dir, h(&json!(b)))) }
            let Value::Object(all) = json!(repo) else { unreachable!() };
            for (k, v) in all {
                if k == "findings" { continue }
                match v.as_array() { Some(a) => { out.push(format!("{k} {}", a.len())); for r in a { out.push(format!("{k} {} {}", r["path"].as_str().unwrap(), h(r))) } } None => out.push(format!("{k} {}", h(&v))) }
            }
        }
    }
    match loader::load_governance(root) { Ok(g) => out.push(format!("gov {}", h(&json!(g)))), Err(e) => out.push(error("governance", e)) }
    match loader::load_policy(root) { Ok(p) => for (k, v) in p.0.as_object().unwrap() { out.push(format!("policy {k} {}", h(v))) }, Err(e) => out.push(error("policy", e)) }
    let want = std::fs::read_to_string(want).unwrap();
    let want: Vec<&str> = want.split('\n').collect();
    let mut bad = 0;
    for i in 0..want.len().max(out.len()) { let (a, b) = (want.get(i).copied().unwrap_or("-"), out.get(i).map_or("-", String::as_str)); if a != b { bad += 1; if bad < 6 { println!("  ts   {a}\n  rust {b}"); } } }
    println!("{} entries, {bad} differ", want.len());
}
