use serde_json::{Value, json};
use shrincs_api::{checker::{auto_review::Designation, derive as d, loader, locus::{self, MissionInput, Strata}, model::{RecordFile, RepoContent}, points::{self as pts, ObjectPointsFacts, OutcomePointsOptions, PaidSoFar, PointsHistory}}, js, util::Error};
use std::{collections::{BTreeMap, HashSet}, io::BufRead, path::Path, rc::Rc};
fn set(v: &Value) -> Option<HashSet<String>> { v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap().to_owned()).collect()) }
fn input(r: &RecordFile) -> MissionInput {
    let t = |k: &str| r.str(k).map(str::to_owned);
    let l = |k: &str| r.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    MissionInput { id: t("id"), targets: r.strings("targets"), pins: l("pins"), links: l("links"), finding_type: t("finding_type"), subject: t("subject").or(t("task")), title: t("title"), summary: t("summary"), claim: t("claim"), explicit_stratum: t("stratum") }
}
fn pair(k: &str) -> (i64, i64) { let (a, b) = k.split_once('|').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }
fn counts(v: &Value) -> Option<std::collections::HashMap<(i64, i64), f64>> { v.as_object().map(|o| o.iter().map(|(k, n)| (pair(k), n.as_f64().unwrap())).collect()) }
fn main() {
    let refs: Vec<String> = serde_json::from_str(&std::fs::read_to_string("/srv/shrincs-port/diff-a/refs.json").unwrap()).unwrap();
    let base = loader::load_policy(Path::new("/srv/shrincs-port/port-a")).unwrap();
    let (mut bad, mut n): (BTreeMap<String, usize>, BTreeMap<String, usize>) = Default::default();
    for file in std::env::args().skip(1) {
        for (line, l) in std::io::BufReader::new(std::fs::File::open(&file).unwrap()).lines().enumerate() {
            let c = js::parse(&js::from_utf8(l.unwrap().as_bytes())).unwrap();
            let f = &c["facts"];
            let mut policy = base.clone();
            for e in c["patch"].as_array().unwrap() {
                let mut keys: Vec<&str> = e[0].as_str().unwrap().split('.').collect();
                let last = keys.pop().unwrap();
                let Some(o) = keys.iter().try_fold(&mut policy.0, |o, k| o.get_mut(*k)) else { continue };
                let Some(o) = o.as_object_mut() else { continue };
                match e.get(1) { Some(v) => { o.insert(last.into(), v.clone()); } None => { o.shift_remove(last); } }
            }
            if f["uncapped"] == true {
                let pp = policy.0["points"].as_object_mut().unwrap();
                for k in ["graph_daily_cap", "null_result_daily_cap", "failed_refutation_daily_cap", "deliverable_daily_cap", "pair_cap_per_30d"] { pp.insert(k.into(), json!(9_007_199_254_740_991i64)); }
                pp.shift_remove("bug_report_cap_7d"); pp.insert("duplicate_free_count_30d".into(), json!(0));
                if let Some(b) = pp.get_mut("breadth_bonus") { b["include_graph_nodes"] = json!(true); b["min_finding_severity"] = json!("informational"); }
            }
            let repo: RepoContent = serde_json::from_value(c["repo"].clone()).unwrap();
            let by_id = |k: &str| set(&f[k]).map(|s| Rc::new(move |i: &str| Ok(s.contains(i))) as d::ById<bool>);
            let by_round = |k: &str| set(&f[k]).map(|s| Rc::new(move |i: &str, _: i64| Ok(s.contains(i))) as d::ByRound);
            let (people, des, rec) = (f["people"].clone(), f["designation"].clone(), f["recorded"].clone());
            let dctx = d::DeriveContext {
                policy: policy.clone().into(), now: js::parse_date("2026-12-10T12:00:00Z").unwrap(),
                people: Rc::new(move |i| Ok(people.get(i.to_string()).map_or(d::ReviewerInfo { tier: "T1".into(), badge: false, conflicted: false }, |p| d::ReviewerInfo { tier: p["tier"].as_str().unwrap().into(), badge: p["badge"] == true, conflicted: p["conflicted"] == true }))),
                active_review_leases: set(&f["active"]).map(|s| Rc::new(move |i: &str| Ok(i64::from(s.contains(i)))) as d::ById<i64>),
                escalation_closed: by_round("closed"), escalation_opened: by_round("opened"),
                not_counted: set(&f["notCounted"]).map(|s| Rc::new(move |i: &str| Ok(s.contains(i).then(|| "linked-account".to_owned()))) as d::ById<Option<String>>),
                echo_review: by_id("echo"),
                designation: Some(Rc::new(move |i| Ok(des.get(i).map(|x| serde_json::from_value::<Designation>(x.clone()).unwrap())))),
                require_final_auto_review: f["final"] == true,
                review_recorded_at: if rec.is_null() { None } else { Some(Rc::new(move |i, _, _| Ok(rec.get(i).and_then(Value::as_str).map(str::to_owned)))) },
                human_confirmed: set(&f["confirmed"]).map(|s| Rc::new(move |i: &str, _: i64| Ok(s.contains(i))) as Rc<dyn Fn(&str, i64) -> _>),
            };
            let mut check = |k: &str, got: Result<Value, Error>| {
                let got = match got { Ok(v) => js::stringify(&v), Err(Error::Internal(_)) => "\"throws\"".into(), Err(e) => format!("{e:?}") };
                let want = js::stringify(&c["out"][k]);
                *n.entry(k.into()).or_default() += 1;
                if got != want {
                    let b = bad.entry(k.into()).or_default(); *b += 1;
                    if *b <= 2 {
                        let at = want.bytes().zip(got.bytes()).position(|(a, b)| a != b).unwrap_or(want.len().min(got.len()));
                        let cut = |s: &str| String::from_utf8_lossy(&s.as_bytes()[at.saturating_sub(400).min(s.len())..(at + 200).min(s.len())]).into_owned();
                        println!("{file}:{} {k}\n   ts   {}\n   rust {}", line + 1, cut(&want), cut(&got));
                    }
                }
            };
            let list = |m: indexmap::IndexMap<String, Vec<String>>| m.into_iter().map(|e| json!(e)).collect::<Value>();
            check("derive", d::derive_all(&repo, &dctx, &[]).map(|v| json!(v)));
            check("sup", d::supersessions(&repo, Some(&dctx)).map(list));
            check("supNoCtx", d::supersessions(&repo, None).map(list));
            check("acceptedAt", repo.nodes.iter().chain(&repo.graveyard).map(|x| Ok(json!(d::node_accepted_at(x, &repo.reviews, &dctx, &repo.decisions)?))).collect());
            let sp = Strata::of(&policy);
            check("locus", (|| { let ix = locus::build_locus_index(Some(&repo), &policy)?; Ok(json!({
                "meta": ix.node_meta.iter().map(|(k, m)| json!([k, { "stratum": m.stratum, "isConcrete": m.is_concrete, "isMultiRoleRepo": m.is_multi_role_repo, "pinKeys": m.pin_keys }])).collect::<Vec<_>>(),
                "inherited": ix.inherited_stratum.iter().collect::<Vec<_>>(), "targets": ix.task_targets.iter().collect::<Vec<_>>(), "tasks": ix.task_ids.len() })) })());
            check("curated", repo.nodes.iter().map(|n| Ok(json!(locus::classify_curated_node(n, &policy)?))).collect());
            let pp = policy.at(&["points"]).unwrap();
            if c["out"]["locus"] != "throws" {
                check("mission", (|| { let (sp, ix) = (sp.as_ref().map_err(Clone::clone)?, locus::build_locus_index(Some(&repo), &policy)?);
                    repo.findings.iter().map(|b| &b.finding).chain(&repo.nodes).chain(&repo.graveyard).flat_map(|r| { let o = input(r); [sp.classify_record_mission(&o, Some(&ix), Some(pp)), sp.classify_record_mission(&o, None, None)] }).map(|m| m.map(|m| json!(m))).collect() })());
                check("targets", refs.iter().map(|t| Ok(json!(locus::classify_target_id_stratum(t, &policy)?))).collect());
            }
            check("points", (|| {
                let outcomes = repo.findings.iter().map(|b| d::derive_finding(b, &dctx)).collect::<Result<Vec<_>, _>>()?;
                let linked: Option<HashSet<(i64, i64)>> = f["linked"].as_array().map(|a| a.iter().map(|k| pair(k.as_str().unwrap())).collect());
                let (paid_pairs, dup) = (counts(&f["pairPaid"]), f["dup"].as_object().cloned());
                let history = PointsHistory {
                    linked: linked.map(|l| Rc::new(move |k| Ok(l.contains(&k))) as Rc<dyn Fn((i64, i64)) -> _>), pair_paid: paid_pairs.map(|m| Rc::new(move |k| Ok(m.get(&k).copied().unwrap_or(0.0))) as Rc<dyn Fn((i64, i64)) -> _>),
                    duplicates_30d: dup.map(|m| Rc::new(move |p: i64| Ok(m.get(&p.to_string()).and_then(Value::as_f64).unwrap_or(0.0))) as Rc<dyn Fn(i64) -> _>), ..Default::default()
                };
                let paid = PaidSoFar { in_call: counts(&f["preset"]).unwrap_or_default().into(), ..Default::default() };
                let a = pts::points_for_outcomes(&repo.findings, &outcomes, pp, OutcomePointsOptions { dctx: &dctx, history: &history, repo: (f["noIndex"] != true).then_some(&repo), locus_index: None, paid: &paid })?;
                let locked = |id: &str| Ok(f["locked"][id].as_f64());
                let proofs = set(&f["proofs"]);
                let b = pts::object_points(&repo, &dctx, pp, ObjectPointsFacts { points_locked: if f["locked"].is_null() { None } else { Some(&locked) }, finding_outcomes: (f["passOutcomes"] == true).then_some(&outcomes), history: &history, paid: &paid, accepted_proof_subjects: proofs.as_ref() })?;
                Ok(json!([a, b]))
            })());
            check("assessments", repo.nodes.iter().chain(&repo.graveyard).map(|x| { let a = d::derive_node_assessment(x, &repo.reviews, &dctx, &[], &repo.decisions)?; Ok(json!([a.status, a.basis, a.counted_reviews, a.disputed])) }).collect());
            check("evidence", (|| {
                use shrincs_api::checker::research_evidence::{GraveyardEvidence, finding_evidence};
                let all = d::derive_all(&repo, &dctx, &[])?;
                // With what derive_all found, as the atlas asks, and derived again.
                let (known, own) = (GraveyardEvidence::of(&repo, Some(&dctx), Some(&all.assessments)), GraveyardEvidence::of(&repo, Some(&dctx), None));
                let mut out = vec![];
                for g in &repo.graveyard {
                    let status = all.nodes[g.id()].as_str();
                    let e = json!(known.evidence(g, status)?);
                    assert_eq!(e, json!(own.evidence(g, status)?));
                    out.push(e);
                }
                for g in &repo.graveyard { out.push(json!(own.evidence(g, None)?)); }
                out.extend(repo.findings.iter().zip(&all.findings).map(|(b, o)| json!(finding_evidence(b, Some(o)))));
                out.extend(repo.findings.iter().map(|b| json!(finding_evidence(b, None))));
                Ok(out.into())
            })());
            check("rounds", Ok(repo.findings.iter().map(|b| json!(d::current_round(b))).collect()));
        }
    }
    println!("compared {n:?}\ndifferent {bad:?}");
}
