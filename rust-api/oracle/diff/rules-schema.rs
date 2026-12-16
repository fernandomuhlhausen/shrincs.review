use serde_json::{Value, json};
use shrincs_api::{checker::schema::validate_record, js};
use std::io::BufRead;
fn main() {
    let (mut n, mut bad) = (0, 0);
    for l in std::io::BufReader::new(std::fs::File::open("/srv/shrincs-port/diff-a/schema.jsonl").unwrap()).lines() {
        let c = js::parse(&js::from_utf8(l.unwrap().as_bytes())).unwrap();
        let data = js::parse(c[2].as_str().unwrap()).unwrap();
        let got: Value = validate_record(c[0].as_str().unwrap(), c[1].as_str().unwrap(), data.as_object().unwrap()).iter().map(|i| json!({ "path": i.path, "rule": i.rule, "message": i.message, "level": i.level.text() })).collect();
        n += 1;
        if js::stringify(&got) == js::stringify(&c[3]) { continue }
        bad += 1;
        if bad < 8 {
            let (a, b) = (c[3].as_array().unwrap(), got.as_array().unwrap());
            for i in 0..a.len().max(b.len()) { if a.get(i) != b.get(i) { println!("{} {}\n  ts   {:?}\n  rust {:?}", c[0], c[1], a.get(i).map(|x| x.to_string()), b.get(i).map(|x| x.to_string())); break } }
        }
    }
    println!("{n} compared, {bad} differ");
}
