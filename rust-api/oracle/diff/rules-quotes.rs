use serde_json::{Value, json};
use shrincs_api::{checker::lint_quotes::lint_quotes, js};
fn main() {
    let text = std::fs::read_to_string("/srv/shrincs-port/diff-a/quotes.jsonl").unwrap();
    let mut lines = text.lines();
    let policy = js::parse(lines.next().unwrap()).unwrap();
    let (mut n, mut bad) = (0, 0);
    for l in lines {
        let c = js::parse(l).unwrap();
        let pins: Vec<&Value> = c[1].as_array().unwrap().iter().collect();
        let got: Value = lint_quotes(c[0].as_str().unwrap(), "x.md", &pins, &policy).iter().map(|i| json!({ "path": i.path, "rule": i.rule, "message": i.message, "level": i.level.text() })).collect();
        n += 1;
        if js::stringify(&got) != js::stringify(&c[2]) { bad += 1; if bad < 4 { println!("{}\n  ts   {}\n  rust {}", c[0], js::stringify(&c[2]), js::stringify(&got)); } }
    }
    println!("{n} compared, {bad} differ");
}
