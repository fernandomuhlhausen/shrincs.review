use serde_json::{Value, json};
fn main() {
    let v: Vec<(String, String, Value)> = serde_json::from_slice(&std::fs::read("/srv/shrincs-port/diff-a/re.json").unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    let at = std::env::args().nth(1).is_some();
    for (p, t, w) in &v {
        if at { use std::io::Write; std::fs::write("/srv/shrincs-port/diff-a/re.at", format!("{p}\n{t:?}\n{w}")).unwrap(); std::io::stdout().flush().unwrap(); }
        let g = match shrincs_api::js::regex(p, "i") { None => Value::Null, Some(r) => match r.find(t) { None => json!(0), Some(m) => json!([m.start(), &t[m.range()]]) } };
        if g != *w { let k = if w.is_null() { "JS refuses" } else if g.is_null() { "Rust refuses" } else { "other match" }; let n = kinds.entry(k).or_default(); *n += 1; if *n < 7 { println!("{k}\t{p:?} on {t:?}: rust {g} ts {w}"); } }
    }
    println!("{} compared, different {kinds:?}", v.len());
}
