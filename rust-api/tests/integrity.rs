//! Stored data that is damaged must not pass for data that is not there. The expected answers are those of TypeScript under Bun 1.4.5.
mod common;
use common::Env;
use serde_json::json;
use shrincs_api::{
    audit::{AuditInput, AuditQuery, GENESIS, append_audit, audit_tail, read_audit_page, verify_db_chain}, checker::{derive::FindingOutcome, model::{FindingBundle, RecordFile}, frontmatter::parse_front_matter_marked, knowledge_web::{LeaseKnowledgeInput, build_lease_knowledge_context}, schema::validate_marked_record},
    controls::set_control, db::Db, people::person_row, settle::follow_up_credit, throughput::throughput, util::Error,
};

fn internal<T>(r: Result<T, Error>) -> bool {
    matches!(r, Err(Error::Internal(_)))
}

/// `JSON.parse` throws in `fromRow` of api/src/audit.ts, and the request ends with a 503: no answer is given about such a log, neither
/// "ok" nor a place.
#[test]
fn an_unreadable_audit_payload_is_no_empty_one() {
    let env = Env::new();
    let ctx = env.app.ctx(Db::hold(&env.db));
    for n in 0..3 {
        append_audit(&ctx, AuditInput { at: "2026-12-16T00:00:00.000Z".into(), actor: "a".into(), op: "x.y", object: format!("o{n}"), request_id: "r".into(), ..Default::default() }).unwrap();
    }
    let seq = ctx.db.count("SELECT MAX(seq) FROM audit", []).unwrap() - 1;
    ctx.db.batch("DROP TRIGGER audit_no_update").unwrap();
    let page = |after: i64| read_audit_page(&ctx.db, &AuditQuery { after, limit: 1, ..Default::default() });
    for (data, verify, readable, shown) in [
        (None, Some(true), true, true), (Some(""), Some(true), true, true), (Some("null"), Some(true), true, true),
        // JSON, but not what was hashed.
        (Some("\"TAMPERED\""), Some(false), true, false), (Some("[1]"), Some(false), true, false), (Some("{\"a\":1}"), Some(false), true, true),
        (Some("TAMPERED"), None, false, false), (Some("{\"broken\""), None, false, false), (Some(" "), None, false, false), (Some("{\"a\":\"\\x\"}"), None, false, false),
    ] {
        ctx.db.run("UPDATE audit SET data = ? WHERE seq = ?", rusqlite::params![data, seq]).unwrap();
        let chain = verify_db_chain(&ctx.db);
        match verify {
            Some(true) => assert_eq!(chain.unwrap()["ok"], true, "{data:?}"),
            Some(false) => assert_eq!((&chain.as_ref().unwrap()["ok"], &chain.as_ref().unwrap()["bad_seq"]), (&json!(false), &json!(seq)), "{data:?}"),
            None => assert!(internal(chain), "{data:?}"),
        }
        assert_eq!((internal(audit_tail(&ctx.db, 500).map(drop)), internal(page(seq - 1)), internal(page(seq))), (!readable, !shown, false), "{data:?}");
    }
    // Also when an entry before it broke the chain already.
    ctx.db.run("UPDATE audit SET prev_hash = ? WHERE seq = ?", rusqlite::params![GENESIS, seq - 1]).unwrap();
    assert!(internal(verify_db_chain(&ctx.db)));
}

/// `(JSON.parse(t.subject_authors || "[]") as number[]).filter(...)`.
#[test]
fn a_damaged_list_of_askers_stops_the_settlement() {
    let env = Env::new();
    let ctx = env.app.ctx(Db::hold(&env.db));
    let finding = RecordFile { path: "findings/FND-000777/finding.md".into(), data: json!({ "id": "FND-000777", "task": "TASK-900777", "lease": "LSE-900777", "authors": [5] }), body: String::new() };
    let bundle = FindingBundle { dir: "findings/FND-000777".into(), finding: finding.into(), reviews: vec![], decisions: vec![], withdrawal: None, evidence: vec![] };
    let outcome = FindingOutcome { id: "FND-000777".into(), state: "accepted".into(), ..Default::default() };
    ctx.db.batch("CREATE TEMP TABLE t AS SELECT * FROM tasks LIMIT 1; UPDATE t SET id = 'TASK-900777', synthetic = 1, kind = 'lead-research', subject = 'LEAD-auto-FND-000001-1', subject_round = 777;
        INSERT INTO tasks SELECT * FROM t;
        INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, state, last_checkpoint_at) VALUES ('LSE-900777', 'TASK-900777', 1, 5, 'lead-research', '{}', '', '', '', '', 'fulfilled', '')").unwrap();
    let credit = |askers: &str| {
        ctx.db.run("UPDATE tasks SET subject_authors = ? WHERE id = 'TASK-900777'", [askers]).unwrap();
        let out = follow_up_credit(&ctx, std::slice::from_ref(&bundle), std::slice::from_ref(&outcome), &json!({ "version": "v", "follow_up_credit": 10 }));
        out.map(|l| l.into_iter().map(|d| (d.person, d.centipoints)).collect::<Vec<_>>())
    };
    assert_eq!(credit("[5, 6, 7]").unwrap(), [(6, 5.0), (7, 5.0)]);
    assert!(credit("").unwrap().is_empty() && credit("[5]").unwrap().is_empty());
    for damaged in ["[5, 6", "null", "6"] {
        assert!(internal(credit(damaged)), "{damaged}");
    }
}

/// Each text of a query is prepared once. With the person in the text, every contributor pushed two statements of others out.
#[test]
fn one_query_for_every_person() {
    let env = Env::new();
    let ctx = env.app.ctx(Db::hold(&env.db));
    for id in 1..=40 {
        ctx.db.run("INSERT INTO people (id, login, tier, tier_inputs, created_at, updated_at) VALUES (?, ?, 'T2', '{\"accepted_outputs\":5}', '2020-01-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')", rusqlite::params![800 + id, format!("p{id}")]).unwrap();
        ctx.db.run("INSERT INTO prs (pr, author, state, updated_at) VALUES (?1, ?2, 'merged', '2026-12-14T23:00:00.000Z')", [9000 + id, 800 + id]).unwrap();
    }
    drop(ctx);
    let prepared = || {
        let (c, mut now, mut high) = (env.db.lock(), 0, 0);
        // SAFETY: an open connection, held by this thread.
        unsafe { rusqlite::ffi::sqlite3_db_status(c.handle(), rusqlite::ffi::SQLITE_DBSTATUS_STMT_USED, &mut now, &mut high, 0) };
        now
    };
    let ask = |id: i64| {
        let ctx = env.app.ctx(Db::hold(&env.db));
        throughput(&ctx, &person_row(&ctx, id).unwrap().unwrap(), false, None).unwrap().limits.to_json()
    };
    let one = ask(801);
    let before = prepared();
    for id in 802..=840 {
        assert_eq!(ask(id), one);
    }
    assert!(prepared() < before + before / 10, "{before} -> {}", prepared());
}

/// The example is pasted into a shell, within single quotes.
#[test]
fn a_quote_does_not_end_the_curl_example() {
    let env = Env::new();
    let ctx = env.app.ctx(Db::hold(&env.db));
    let targets = ["SPC-x'; touch /tmp/owned; '".to_owned()];
    let input = LeaseKnowledgeInput { task_id: "TASK-000001", targets: &targets, pins: &[], subject: None, site_origin: "https://x.example", independent: true, built_at: None };
    let v = build_lease_knowledge_context(&ctx, None, &input, "b").unwrap();
    let curl = v["mcp_curl_example"].as_str().unwrap();
    let (_, sent) = curl.split_once(" -d '").unwrap();
    let sent = sent.strip_suffix('\'').unwrap();
    assert!(sent.contains(r"SPC-x\u0027; touch /tmp/owned; \u0027") && !sent.contains('\''), "{curl}");
    assert_eq!(shrincs_api::js::parse(sent).unwrap()["params"]["arguments"]["target"], targets[0]);
}

/// What checker/src/schema.ts says about the same drafts.
#[test]
fn numbers_that_json_lacks_are_not_absent_fields() {
    let issues = |kind: &str, path: &str, fields: &str| -> Vec<String> {
        let (data, _, marks) = parse_front_matter_marked(&format!("---\n{fields}\n---\n"), path).unwrap();
        validate_marked_record(kind, path, data.as_object().unwrap(), &marks).into_iter().map(|i| i.message).collect()
    };
    let review = |fields: &str| issues("review", "reviews/REV-000001.md", fields);
    let has = |list: &[String], text: &str| list.iter().any(|m| m == text);
    let got = review("narrower_claim: .nan\nconfidence: .inf\nagent: {subagents: -.inf}\nauthors: [1, .nan]");
    assert!(has(&got, "narrower_claim: must be a non-empty string"), "{got:?}");
    assert!(has(&got, "authors[1]: must be an integer"), "{got:?}");
    let null = review("narrower_claim: ~\nconfidence: ~");
    assert!(!null.iter().any(|m| m.starts_with("narrower_claim")), "{null:?}");
    let finding = |fields: &str| issues("finding", "findings/FND-000001/finding.md", fields);
    assert!(has(&finding("finder_confidence: .inf"), "finder_confidence: must be between 0 and 1"));
    assert!(has(&finding("finder_confidence: .nan"), "finder_confidence: must be a number"));
    assert!(has(&finding("finder_confidence: ~"), "finder_confidence: is required"));
}

/// `String(data.by ?? "maintainer")` of api/src/throughput.ts: the actor is part of the audit chain.
#[test]
fn a_grant_by_nobody_expires_in_the_name_of_the_maintainer() {
    for (by, actor) in [(json!(null), "maintainer"), (json!("maintainer:7"), "maintainer:7"), (json!(7), "7")] {
        let env = Env::new();
        let ctx = env.app.ctx(Db::hold(&env.db));
        ctx.db.run("INSERT INTO people (id, login, created_at, updated_at) VALUES (801, 'p', '2020-01-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')", []).unwrap();
        let profile = ctx.policy.at(&["throughput", "profiles"]).unwrap().as_object().unwrap().keys().next().unwrap().clone();
        set_control(&ctx, "throughput:801", &json!({ "profile": profile, "expires": "2026-12-10T00:00:00.000Z", "by": by }), "r", "x").unwrap();
        throughput(&ctx, &person_row(&ctx, 801).unwrap().unwrap(), false, None).unwrap();
        assert_eq!(ctx.db.get::<String>("SELECT actor FROM audit WHERE op = 'throughput.expire'", []).unwrap().as_deref(), Some(actor));
    }
}
