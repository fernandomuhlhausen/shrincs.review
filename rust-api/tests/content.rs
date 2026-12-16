//! The loader against the content the recorder saw. Needs the traces (see PORTING.md); without them it says so and passes.
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use shrincs_api::{autoreview::finding_content_hash, checker::loader, js};
use std::{collections::HashMap, io::{BufRead, BufReader}, path::{Path, PathBuf}};

/// The value most traces start with: tests change some of them after loading.
fn most_common(values: impl Iterator<Item = String>) -> String {
    let mut n: HashMap<String, usize> = HashMap::new();
    values.for_each(|v| *n.entry(v).or_default() += 1);
    n.into_iter().max_by_key(|e| e.1).unwrap().0
}

#[test]
fn fixture_checkout() {
    let dir = std::env::var("ORACLE_TRACES").map_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join(".cache/shrincs-rust-oracle/traces"), PathBuf::from);
    let Ok(files) = std::fs::read_dir(&dir) else {
        eprintln!("skipped: no traces in {}", dir.display());
        return;
    };
    let seen: Vec<Value> = files.flatten().filter(|f| f.metadata().unwrap().len() < 40_000).take(60).filter_map(|f| {
        let mut line = String::new();
        BufReader::new(GzDecoder::new(std::fs::File::open(f.path()).unwrap())).read_line(&mut line).unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        v["pre"]["repoRoot"].as_str().is_some_and(|r| r.ends_with("/api/test/fixtures/repo")).then(|| v["pre"].clone())
    }).collect();
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    // The tests use the repository's own policy with a small set of records.
    let root = checkout.join("api/test/fixtures/repo");
    let recorded = |key: &str| most_common(seen.iter().map(|p| js::stringify(&p[key])));
    // What api/test/helpers.ts changes in the policy it loads.
    let mut policy = loader::load_policy(checkout).unwrap().0;
    for (path, v) in [
        ("/tiers/entry_bar/account_age_days", json!(90)), ("/leases/pick_cooldown_hours_same_task", json!(0)), ("/rates/follow_ups/auto_task", json!(false)),
        ("/dispatch/replenish/enabled", json!(false)), ("/dispatch/question_pick_delay_minutes", json!(0)), ("/strata/synthesis/auto_dispatch_digests", json!(false)),
    ] {
        *policy.pointer_mut(path).unwrap() = v;
    }
    policy["tiers"].as_object_mut().unwrap().shift_remove("new_account");
    assert_eq!(js::stringify(&policy), recorded("policy"));
    assert_eq!(js::stringify(&serde_json::to_value(loader::load_governance(&root).unwrap()).unwrap()), recorded("governance"));
    let mut repo: Value = serde_json::from_str(&recorded("repo")).unwrap();
    repo["root"] = root.to_string_lossy().into();
    assert_eq!(js::stringify(&serde_json::to_value(loader::load_repo(&root).unwrap()).unwrap()), js::stringify(&repo));
}

/// Hashes that the TypeScript API stored in `designations.finding_hash` (in the traces), for a record of the fixture.
#[test]
fn finding_hash() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("api/test/fixtures/repo");
    let repo = loader::load_repo(&root).unwrap();
    let b = repo.findings.iter().find(|b| b.finding.id() == "FND-000001").unwrap();
    assert_eq!(finding_content_hash(b), "09b9eb1ca94251b064d0798f226b51f3f70a15cf7cd561e2dcf962bcbf58b9b1");
}

/// Content loaded next to other content shares what is the same, and only that.
#[test]
fn shares_unchanged_records() {
    let dir = std::env::temp_dir().join(format!("shrincs-share-{}", std::process::id()));
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("api/test/fixtures/repo");
    assert!(std::process::Command::new("cp").arg("-r").arg(&fixture).arg(&dir).status().unwrap().success());
    let task = dir.join("tasks/TASK-000002.md");
    // The same fields in another order: equal as JSON, another hash.
    let text = std::fs::read_to_string(&task).unwrap();
    std::fs::write(&task, text.replace("id: TASK-000002\ntype: task\n", "type: task\nid: TASK-000002\n")).unwrap();
    let old = loader::load_repo(&fixture).unwrap();
    let (alone, shared) = (loader::load_repo(&dir).unwrap(), loader::load_repo_after(&dir, Some(&old)).unwrap());
    assert_eq!(js::stringify(&serde_json::to_value(&alone).unwrap()), js::stringify(&serde_json::to_value(&shared).unwrap()));
    for (a, b) in old.tasks.iter().zip(&shared.tasks) {
        assert_eq!(std::sync::Arc::ptr_eq(a, b), a.id() != "TASK-000002", "{}", a.path);
    }
    assert!(std::sync::Arc::ptr_eq(&old.findings[0].finding, &shared.findings[0].finding));
    std::fs::remove_dir_all(dir).unwrap();
}
