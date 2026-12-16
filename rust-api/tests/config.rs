//! The startup configuration. The cases are those of api/test/api-config.test.ts, and the rule that no client exists unless its
//! address is set.
mod common;
use common::{Temp, checkout, content_tree};
use serde_json::{Value, json};
use shrincs_api::{api_config::{Env, Settings, load_api_config}, aws::KeySource, checker::loader};
use std::{cell::RefCell, fs, os::unix::fs::symlink, path::Path, time::Duration};

const SECRETS: [&str; 3] = ["INTERNAL_HMAC_KEY", "ADDRESS_HASH_KEY", "BOT_REQUEST_KEY"];
const FAKE: &str = "http://127.0.0.1:9";

fn env(root: &Path, more: &[(&str, &str)]) -> Env {
    let base = [("CONTENT_ROOT", root.to_str().unwrap()), ("INTERNAL_HMAC_KEY", "test-hmac"), ("ADDRESS_HASH_KEY", "test-address"), ("BOT_REQUEST_KEY", "test-bot")];
    base.iter().chain(more).map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}
fn load(root: &Path, more: &[(&str, &str)]) -> Result<Settings, String> {
    load_api_config(&env(root, more), &|_| {})
}
fn error(r: Result<Settings, String>) -> String {
    r.err().expect("refused")
}
fn project(root: &Path, v: &Value) {
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(root.join("config/project.json"), v.to_string()).unwrap();
}

#[test]
fn defaults() {
    let lines = RefCell::new(vec![]);
    let s = load_api_config(&env(checkout(), &[]), &|l| lines.borrow_mut().push(l.to_owned())).unwrap();
    assert_eq!((s.repo_root.as_path(), s.db_path, s.port, s.hostname.as_str()), (checkout(), checkout().join("api/data/api.sqlite"), 8080, "127.0.0.1"));
    assert_eq!((s.config.job_quota_per_day, s.config.admin_http_controls, s.issue_filer_absence), (5, false, Some("unconfigured")));
    assert!(!s.config.minisign_keys.is_empty() && s.auto_review.is_none() && s.content_sync.is_none() && s.export_dir.is_none());
    // No client of any kind.
    let o = s.outside;
    assert!(o.github_api.is_none() && o.sign_in.is_none() && o.lambda.is_none() && o.broker.is_none() && o.read_token.is_none());
    assert_eq!(lines.borrow()[..], [format!("{{\"msg\":\"content.boot\",\"source\":\"release\",\"sha\":null,\"root\":\"{}\"}}", checkout().display())]);
}

/// Everything that could reach the world has to be named twice.
#[test]
fn real_addresses_are_refused() {
    let real = [("GITHUB_API_BASE", "https://api.github.com"), ("GITHUB_WEB_BASE", "https://github.com"), ("LAMBDA_BASE", "https://lambda.us-east-1.amazonaws.com"),
        ("AWS_METADATA_BASE", "http://169.254.169.254"), ("GITHUB_DOWNLOAD_BASE", "https://codeload.github.com")];
    for (name, value) in real {
        assert_eq!(error(load(checkout(), &[(name, value)])), format!("{name} is not on 127.0.0.1: set ALLOW_REAL_CLIENTS=1 to allow that"));
        assert!(error(load(checkout(), &[(name, value), ("ALLOW_REAL_CLIENTS", "yes")])).contains("ALLOW_REAL_CLIENTS=1"));
    }
    // What the production host sets, without addresses: features that need a client stop the start, the rest has no effect.
    for (more, want) in [
        (vec![("CONTENT_SYNC", "1")], "CONTENT_SYNC=1 needs GITHUB_API_BASE"), (vec![("BROKER_REPORTER_FUNCTION_NAME", "b")], "BROKER_REPORTER_FUNCTION_NAME needs LAMBDA_BASE and GITHUB_API_BASE"),
        (vec![("AUTO_REVIEW_FUNCTION_NAME", "r")], "AUTO_REVIEW_FUNCTION_NAME needs LAMBDA_BASE"), (vec![("GITHUB_WEB_BASE", FAKE)], "GITHUB_WEB_BASE needs GITHUB_API_BASE"),
        (vec![("GITHUB_WEB_BASE", FAKE), ("GITHUB_API_BASE", FAKE)], "missing required environment variable GITHUB_CLIENT_ID"),
        (vec![("LAMBDA_BASE", FAKE)], "missing required environment variable AWS_ACCESS_KEY_ID"), (vec![("LAMBDA_BASE", FAKE), ("AWS_METADATA_BASE", FAKE)], "missing required environment variable AWS_REGION"),
    ] {
        assert_eq!(error(load(checkout(), &more)), want);
    }
    let s = load(checkout(), &[("GITHUB_CLIENT_ID", "id"), ("GITHUB_CLIENT_SECRET", "s"), ("GITHUB_APP_READ_TOKEN", " tok "), ("HTTPS_PROXY", "http://10.0.0.1:3128"), ("AWS_REGION", "us-east-1")]).unwrap();
    assert!(s.outside.github_api.is_none() && s.outside.sign_in.is_none() && s.outside.lambda.is_none());
    assert_eq!(s.outside.read_token.as_deref(), Some(" tok ")); // Byte for byte.
    // The production set.
    let all: Vec<_> = real.into_iter().chain([("ALLOW_REAL_CLIENTS", "1"), ("GITHUB_CLIENT_ID", "id"), ("GITHUB_CLIENT_SECRET", "s"), ("AWS_REGION", "us-east-1"), ("BROKER_REPORTER_FUNCTION_NAME", "b"),
        ("AUTO_REVIEW_FUNCTION_NAME", "r"), ("CONTENT_STATE_DIR", "/nonexistent")]).collect();
    let s = load(checkout(), &all).unwrap();
    assert!(s.issue_filer_absence.is_none() && s.content_sync.is_some() && matches!(s.outside.lambda.unwrap().keys, KeySource::Instance { .. }));
}

/// reqwest leaves out a proxy that it cannot read, and would connect directly.
#[test]
fn a_proxy_that_cannot_be_used_stops_the_start() {
    for name in ["HTTPS_PROXY", "https_proxy"] {
        for value in ["10.0.0.1:3128", "proxy", "http://", "socks5://10.0.0.1:1080", "http://user:secret@:3128", "http://10.0.0.1:99999"] {
            assert_eq!(error(load(checkout(), &[(name, value)])), format!("invalid environment variable {name}"), "{value}");
        }
        for value in ["", "http://10.0.0.1:3128", "http://10.0.0.1:3128/", "https://user:secret@proxy.example:3128"] {
            assert!(load(checkout(), &[(name, value)]).is_ok(), "{value}");
        }
    }
}

/// Contributors write the content. A link to a file outside the checkout is no file, also when its target would do.
#[test]
fn links_do_not_lead_out_of_the_checkout() {
    let t = Temp::new();
    let (tree, outside) = (t.join("tree"), t.join("outside"));
    content_tree(&tree, None);
    fs::create_dir_all(tree.join("protocol")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let keys = r#"{"keys":[]}"#;
    fs::write(tree.join("protocol/signing-keys.json"), keys).unwrap();
    load(&tree, &[]).unwrap();
    let replace = |file: &str, text: Option<&str>| {
        let (inner, name) = (tree.join(file), file.replace('/', "-"));
        fs::write(outside.join(&name), text.map_or_else(|| fs::read(&inner).unwrap(), |t| t.into())).unwrap();
        fs::rename(&inner, t.join("kept")).unwrap();
        symlink(outside.join(&name), &inner).unwrap();
        move || { fs::remove_file(&inner).unwrap(); fs::rename(inner.parent().unwrap().parent().unwrap().parent().unwrap().join("kept"), &inner).unwrap() }
    };
    let back = replace("config/project.json", None);
    assert_eq!(error(load(&tree, &[])), "cannot read config/project.json");
    back();
    // No keyring is allowed, a link to one is none.
    let back = replace("protocol/signing-keys.json", Some("no JSON"));
    assert!(load(&tree, &[]).unwrap().config.minisign_keys.is_empty());
    back();
    let back = replace("policy/points.yaml", None);
    assert_eq!(loader::load_policy(&tree).err().unwrap(), "policy/points.yaml: No such file or directory (os error 2)");
    back();
    let own = loader::load_policy(&tree).unwrap().0;
    if !tree.join("policy/strata.yaml").exists() { fs::write(tree.join("policy/strata.yaml"), "x: 1\n").unwrap() }
    let back = replace("policy/strata.yaml", Some("stolen: 1\n"));
    assert_eq!(loader::load_policy(&tree).unwrap().0["strata"].get("stolen"), None);
    back();
    assert!(loader::read_content(&tree, "../outside/policy-strata.yaml").is_err());
    // Within the checkout a link is followed, also when the checkout itself is reached through one.
    fs::rename(tree.join("policy/points.yaml"), tree.join("policy/real.yaml")).unwrap();
    symlink("real.yaml", tree.join("policy/points.yaml")).unwrap();
    symlink(&tree, t.join("current")).unwrap();
    assert_eq!(loader::load_policy(&t.join("current")).unwrap().0["points"], own["points"]);
    // A limit that JSON cannot hold must not become "no limit".
    fs::write(tree.join("policy/rates.yaml"), "a: 1\nb: .inf\n").unwrap();
    assert_eq!(loader::load_policy(&tree).err().unwrap(), "policy/rates.yaml: .nan and .inf are not supported");
}

#[test]
fn missing_secrets_are_named() {
    for name in SECRETS {
        for value in [None, Some("")] {
            let mut e = env(checkout(), &[]);
            match value { None => drop(e.remove(name)), Some(v) => drop(e.insert(name.into(), v.into())) }
            assert_eq!(error(load_api_config(&e, &|_| {})), format!("missing required environment variable {name}"));
        }
    }
}

#[test]
fn numbers_are_checked_by_name_without_their_values() {
    let invalid = ["", "  ", "private-value", "NaN", "Infinity", "-Infinity", "1e308"];
    let with = |more: &[&'static str]| invalid.iter().copied().chain(more.iter().copied()).collect::<Vec<_>>();
    for (name, values) in [
        ("API_PORT", with(&["-1", "65536", "1.5"])), ("PORT", with(&["65536"])), ("JOB_QUOTA_PER_DAY", with(&["-1", "1.5", "9007199254740992"])), ("CONTENT_SYNC_MIN_GAP_SECONDS", with(&[])),
        ("CONTENT_SYNC_INTERVAL_SECONDS", with(&[])), ("AUTO_REVIEW_MAX_IN_FLIGHT", with(&["0"])), ("MAX_CONNECTIONS", with(&["0", "1.5"])),
    ] {
        for v in values {
            let more = [("GITHUB_API_BASE", FAKE), ("LAMBDA_BASE", FAKE), ("AWS_REGION", "x"), ("AWS_METADATA_BASE", FAKE), ("AUTO_REVIEW_FUNCTION_NAME", "reviewer"), ("CONTENT_STATE_DIR", "/nonexistent"), (name, v)];
            assert_eq!(error(load(checkout(), &more)), format!("invalid environment variable {name}"), "{v:?}");
        }
    }
    // Only what is in effect is checked.
    let s = load(checkout(), &[("API_PORT", "65535"), ("PORT", "ignored"), ("CONTENT_SYNC_MIN_GAP_SECONDS", "ignored"), ("AUTO_REVIEW_MAX_IN_FLIGHT", "ignored")]).unwrap();
    assert_eq!(s.port, 65535);
    let s = load(checkout(), &[("API_PORT", "0"), ("PORT", "8123"), ("DB_PATH", "a"), ("DATABASE_PATH", "b"), ("JOB_QUOTA_PER_DAY", "0"), ("ADMIN_HTTP_CONTROLS", "1"), ("MINISIGN_PUBKEY", ""), ("SITE_ORIGIN", "https://example.test"),
        ("GITHUB_API_BASE", FAKE), ("CONTENT_SYNC", "false"), ("CONTENT_STATE_DIR", "/nonexistent"), ("CONTENT_SYNC_MIN_GAP_SECONDS", "-3"), ("CONTENT_SYNC_INTERVAL_SECONDS", "42.5"), ("AUTO_REVIEW", "0"),
        ("AUTO_REVIEW_FUNCTION_NAME", "disabled"), ("ISSUE_FILER", "0")]).unwrap();
    let c = s.content_sync.unwrap();
    assert_eq!((s.port, s.db_path.to_str(), s.config.job_quota_per_day, s.config.admin_http_controls, s.config.minisign_pubkey.as_deref()), (0, Some("a"), 0, true, Some("")));
    assert_eq!((c.interval_seconds, c.min_gap, s.auto_review.is_none(), s.issue_filer_absence, s.config.site_origin.as_str()), (Some(42.5), Duration::ZERO, true, Some("disabled"), "https://example.test"));
    assert_eq!(load(checkout(), &[("DATABASE_PATH", "b"), ("PORT", "8090")]).map(|s| (s.db_path, s.port)).unwrap(), ("b".into(), 8090));
}

#[test]
fn the_review_panel() {
    let get = |more: &[(&str, &str)]| {
        let mut all = vec![("AUTO_REVIEW_FUNCTION_NAME", " reviewer "), ("LAMBDA_BASE", FAKE), ("AWS_REGION", "x"), ("AWS_METADATA_BASE", FAKE)];
        all.extend(more);
        load(checkout(), &all).unwrap().auto_review.unwrap()
    };
    assert_eq!(get(&[("AUTO_REVIEW_MODELS", " m1,m2 "), ("AUTO_REVIEW_MODEL", "single")]).model, "m1,m2");
    let r = get(&[("AUTO_REVIEW_MODELS", "  "), ("AUTO_REVIEW_MODEL", " single "), ("AUTO_REVIEW_MAX_IN_FLIGHT", "4.5")]);
    assert_eq!((r.function.as_str(), r.model.as_str(), r.max_in_flight), ("reviewer", "single", 4.0));
    assert_eq!(get(&[]).max_in_flight, 20.0);
}

#[test]
fn project_and_keyring_failures_show_no_path_and_no_content() {
    let t = Temp::new();
    let failure = || error(load(&t.0, &[]));
    assert_eq!(failure(), "cannot read config/project.json");
    let good = json!({ "siteOrigin": "https://example.test", "apiBase": "/api", "protocolVersion": "1", "contentRepo": "sample/repo" });
    project(&t.0, &good);
    fs::create_dir_all(t.join("protocol/signing-keys.json")).unwrap();
    assert_eq!(failure(), "cannot read protocol/signing-keys.json");
    fs::remove_dir(t.join("protocol/signing-keys.json")).unwrap();
    for text in ["private-value", "{\"keys\":[{\"pubkey\":\"private-value\"}]}", "{}"] {
        fs::write(t.join("protocol/signing-keys.json"), text).unwrap();
        assert_eq!(failure(), "invalid protocol/signing-keys.json");
    }
    fs::remove_file(t.join("protocol/signing-keys.json")).unwrap();
    for (text, want) in [("[]", "invalid config/project.json"), ("siteOrigin: yaml", "invalid config/project.json"), ("{\"siteOrigin\":\" \"}", "invalid config/project.json: siteOrigin")] {
        fs::write(t.join("config/project.json"), text).unwrap();
        assert_eq!(failure(), want);
    }
    let mut p = good;
    p["exceptionTemplate"] = json!(5);
    project(&t.0, &p);
    assert_eq!(failure(), "invalid config/project.json: exceptionTemplate");
}

#[test]
fn starts_from_newer_synced_content_and_checks_the_next() {
    let t = Temp::new();
    let sha = "a".repeat(40);
    let (release, state) = (t.join("content"), t.join("state"));
    let synced = state.join(&sha);
    for (root, version) in [(&release, "1"), (&synced, "2")] {
        project(root, &json!({ "siteOrigin": "https://example.test", "apiBase": "/api", "protocolVersion": version, "contentRepo": "sample/repo", "exceptionTemplate": "custom.yml", "extra": true }));
    }
    fs::write(t.join("release.json"), json!({ "git_commit": "b".repeat(40), "git_commit_date": "2026-12-11T00:00:00Z" }).to_string()).unwrap();
    fs::write(state.join("state.json"), json!({ "sha": sha, "date": "2026-12-12T00:00:00Z", "at": "2026-12-12T00:00:00Z" }).to_string()).unwrap();
    let on = [("CONTENT_STATE_DIR", state.to_str().unwrap()), ("GITHUB_API_BASE", FAKE)];
    let s = load(&release, &on).unwrap();
    assert_eq!((&s.repo_root, &s.db_path, s.config.protocol_version.as_str(), s.config.exception_template.as_str()), (&synced, &synced.join("api/data/api.sqlite"), "2", "custom.yml"));
    let c = s.content_sync.unwrap();
    assert_eq!((c.boot.sha.as_deref(), c.boot.date.as_deref(), c.min_gap), (Some(&sha[..]), Some("2026-12-12T00:00:00Z"), Duration::from_secs(300)));
    // Without sync, and without an address to sync from: the release.
    for off in [vec![on[0], on[1], ("CONTENT_SYNC", "0")], vec![on[0]]] {
        let s = load(&release, &off).unwrap();
        assert_eq!((s.repo_root, s.config.protocol_version.as_str(), s.boot.sha), (release.clone(), "1", Some("b".repeat(40))));
    }
    // The next checkout is checked under the host's overrides, not under the values of this one.
    let more = [on[0], on[1], ("SITE_ORIGIN", "https://host.test")];
    let validate = load(&release, &more).unwrap().content_sync.unwrap().validate;
    let next = t.join("next");
    assert_eq!(validate(&next).unwrap_err(), "cannot read config/project.json");
    let p = |version: &str| json!({ "siteOrigin": false, "apiBase": "/api", "protocolVersion": version, "contentRepo": "org/repo" });
    project(&next, &p("  "));
    assert_eq!(validate(&next).unwrap_err(), "invalid config/project.json: protocolVersion");
    project(&next, &p("2"));
    validate(&next).unwrap();
    assert_eq!((load(&release, &on).unwrap().content_sync.unwrap().validate)(&next).unwrap_err(), "invalid config/project.json: siteOrigin");
    fs::create_dir(next.join("protocol")).unwrap();
    fs::write(next.join("protocol/signing-keys.json"), "not JSON").unwrap();
    assert_eq!(validate(&next).unwrap_err(), "invalid protocol/signing-keys.json");
}
