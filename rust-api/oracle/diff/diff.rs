use serde_json::{Value, json};
use shrincs_api::{checker::{auto_review::{self as ar, Designation}, derive, issues::Issue, knowledge_web as kw, lint_content, loader, model::RecordFile, points}, js, leases, lint, util::Error};
use std::{collections::BTreeMap, io::BufRead, path::Path};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let policy = loader::load_policy(Path::new(&a[2])).unwrap();
    let mut n: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    for l in std::io::BufReader::new(std::fs::File::open(&a[1]).unwrap()).lines() {
        let c = js::parse(&js::from_utf8(l.unwrap().as_bytes())).unwrap();
        let (f, g) = (c["fn"].as_str().unwrap(), &c["args"]);
        let t = || g["t"].as_str().unwrap();
        let err = |e: Error| match e { Error::Api(e) => json!({ "err": e.message() }), e => json!({ "err": format!("{e:?}") }) };
        let ok = |v: Value| json!({ "ok": v });
        let got = match f {
            "parseAgent" => leases::parse_agent(g.get("a")).map_or_else(err, |v| ok(v.into())),
            "lintContent" => ok(lint_content::lint_content(t(), "p", &policy).unwrap().into_iter().map(|i: Issue| json!([i.rule, i.message, i.level.text(), i.path])).collect()),
            "lintText" => { let r = lint::lint_text(&policy, t()).unwrap(); ok(json!({ "reject": r.reject, "flags": r.flags })) }
            "neutralize" => ok(lint_content::neutralize_for_context(t()).into()),
            "designation" => {
                let d: Designation = serde_json::from_value(g["d"].clone()).unwrap();
                let (s, r) = (g["c"].as_str(), g["reasoning"].as_str().unwrap());
                ok(json!([ar::designation_advisory(&d), ar::designation_requires_confirmation(&d, s), ar::designation_state(&d, s), ar::has_unverified_execution_caveat(r),
                    ar::designation_effect(g["kind"].as_str().unwrap(), d.severity.as_deref(), &d.verdict, Some(&d.object), s, d.confidence, Some(r))]))
            }
            "isProofRelated" => ok(ar::is_proof_related(&RecordFile { path: "".into(), data: g["data"].clone(), body: "".into() }).into()),
            "roundHalfEven" => ok(js::num(points::round_half_even(g["x"].as_f64().unwrap()))),
            "splitHalfEven" => ok(points::split_half_even(g["total"].as_f64().unwrap(), &serde_json::from_value::<Vec<f64>>(g["weights"].clone()).unwrap()).into_iter().map(js::num).collect()),
            "reconcile" => {
                let l = |k: &str| serde_json::from_value::<Vec<points::LedgerDraft>>(g[k].clone()).unwrap();
                ok(json!(points::reconcile_ledger(&l("posted"), &l("desired"), "w", Some(&|d| Ok(d.subject == "S"))).unwrap()))
            }
            "bundle" => {
                let repo = loader::load_repo(Path::new(g["root"].as_str().unwrap())).unwrap();
                let b = repo.findings.iter().find(|b| b.finding.id() == g["id"].as_str().unwrap()).unwrap();
                ok(json!([derive::current_round(b), kw::record_content_sha256(&b.finding)]))
            }
            "merkle" => ok(kw::compute_inputs_merkle_root(&serde_json::from_value::<Vec<kw::WebRecordInput>>(g["inputs"].clone()).unwrap()).into()),
            f => panic!("{f}"),
        };
        let e = n.entry(f.into()).or_default();
        e.0 += 1;
        if js::stringify(&got) != js::stringify(&c["r"]) { e.1 += 1; if e.1 <= 3 { println!("{f} {}\n  ts   {}\n  rust {}", js::stringify(g), js::stringify(&c["r"]), js::stringify(&got)); } }
    }
    println!("{n:#?}");
}
