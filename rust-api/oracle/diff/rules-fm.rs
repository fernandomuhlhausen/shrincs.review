use serde_json::json;
use shrincs_api::{checker::frontmatter::parse_front_matter, js};
use std::{collections::BTreeMap, io::BufRead};
fn main() {
    let (mut n, mut kinds): (usize, BTreeMap<&str, usize>) = Default::default();
    let show: usize = std::env::args().nth(1).map_or(3, |x| x.parse().unwrap());
    for l in std::io::BufReader::new(std::fs::File::open("/srv/shrincs-port/diff-a/fm.jsonl").unwrap()).lines() {
        let Some(c) = js::parse(&js::from_utf8(l.unwrap().as_bytes())) else { continue };
        let t = c[0].as_str().unwrap();
        let got = match parse_front_matter(t, "P") { Ok((data, body)) => json!({ "data": data, "body": body }), Err(e) => json!({ "error": if e.contains("invalid YAML") { "P: invalid YAML".to_owned() } else { e } }) };
        n += 1;
        if js::stringify(&got) == js::stringify(&c[1]) { continue }
        let k = match (c[1].get("error").is_some(), got.get("error").is_some()) { (true, true) => "other error", (true, false) => "only TypeScript refuses", (false, true) => "only Rust refuses", _ => "other value" };
        let e = kinds.entry(k).or_default(); *e += 1;
        if *e <= show {
            let (a, b) = (js::stringify(&c[1]), js::stringify(&got));
            let at = a.bytes().zip(b.bytes()).position(|(a, b)| a != b).unwrap_or(0);
            let cut = |s: &str| String::from_utf8_lossy(&s.as_bytes()[at.saturating_sub(80)..(at + 160).min(s.len())]).into_owned();
            let why = shrincs_api::checker::yaml::parse(t.trim_start_matches("---\n").split("\n---").next().unwrap()).err();
            println!("== {k}: {why:?}\n   ts   {}\n   rust {}\n{}", cut(&a), cut(&b), if k == "other value" { String::new() } else { t.chars().take(1500).collect() });
        }
    }
    println!("{n} compared, different: {kinds:?}");
}
