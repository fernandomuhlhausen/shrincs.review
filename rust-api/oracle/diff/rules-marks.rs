//! The Rust side of rules-marks.ts. usage: rules-marks <out of rules-marks.ts>
use serde_json::{Value, json};
use shrincs_api::{checker::{frontmatter::parse_front_matter_marked, schema::validate_marked_record}, js};
use std::io::BufRead;
fn main() {
    let (mut n, mut bad) = (0, 0);
    for l in std::io::BufReader::new(std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap()).lines() {
        let c = js::parse(&js::from_utf8(l.unwrap().as_bytes())).unwrap();
        let [kind, path, text] = [0, 1, 2].map(|i| c[i].as_str().unwrap());
        let got: Value = match parse_front_matter_marked(text, path) {
            Ok((data, _, marks)) => validate_marked_record(kind, path, data.as_object().unwrap(), &marks).iter().map(|i| json!({ "path": i.path, "rule": i.rule, "message": i.message, "level": i.level.text() })).collect(),
            Err(_) => "refused".into(),
        };
        n += 1;
        if js::stringify(&got) == js::stringify(&c[3]) { continue }
        bad += 1;
        if bad < 6 { println!("{kind} {path}\n  ts   {}\n  rust {}\n{}", js::slice(&js::stringify(&c[3]), 0, 900), js::slice(&js::stringify(&got), 0, 900), js::slice(text, 0, 700)) }
    }
    println!("{n} compared, {bad} differ");
}
