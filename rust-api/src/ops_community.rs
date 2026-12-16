//! Reports on records, and the two badge actions: `report`, `confirmHuman`, `acceptAnswer` of api/src/ops.ts. The rest of that
//! file is in ops.rs.
use crate::{
    audit::{AuditInput, append_audit}, context::Ctx, js, people::{is_badge, require_person},
    util::{Category, Object, Res, aliased, canonical, fail, hmac_hex, invalid, sha256, utc_day},
};
use rusqlite::params;
use serde_json::{Value, json};

/// Reports a day (UTC), as for bug reports: every report stays in the database, the audit log and its exports.
pub const REPORTS_PER_PERSON_PER_DAY: i64 = 25;
pub const REPORTS_PER_DAY: i64 = 500;

/// `/^[A-Za-z]+-[A-Za-z0-9-#]+$/`
fn is_object_id(s: &str) -> bool {
    s.len() <= 120 && s.split_once('-').is_some_and(|(p, n)| {
        !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphabetic()) && !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'#')
    })
}

/// POST /api/v1/reports/*. `kind` is "prior-work" or "content-concern" (REQ-556, REQ-573).
pub fn report(ctx: &Ctx, person: i64, kind: &str, body: &Object, request_id: &str) -> Res<Value> {
    // protocol.txt 5.7 sends "lease_id" and 9.3 sends "object_id"; "object" is the original name. All are accepted.
    let object = aliased(body, &["object", "object_id", "lease_id"])?;
    let Some(object) = object.and_then(Value::as_str).filter(|o| is_object_id(o)) else { return invalid("object id (object, object_id or lease_id)") };
    let url = body.get("url").and_then(Value::as_str).map(js::trim);
    let is_url = |u: &str| js::len(u) <= 500 && js::regex(r#"^https?:\/\/[^\s<>"]+$"#, "i").expect("url pattern").is_match(u);
    if url.is_some_and(|u| !is_url(u)) {
        return invalid("url must be a valid http(s) URL (<= 500 chars)");
    }
    if kind == "prior-work" && url.is_none() {
        return invalid("url required");
    }
    // protocol.txt 9.3 names the free text "reason"; "note" is the original name. Both are accepted.
    let note = aliased(body, &["note", "reason"])?.and_then(Value::as_str).map(|t| js::slice(t, 0, 3000));
    ctx.db.tx(|| {
        require_person(ctx, person)?;
        let now = ctx.now_iso();
        let (mine, all) = ctx.db.get::<(Option<i64>, i64)>("SELECT SUM(reporter = ?) AS mine, COUNT(*) AS n FROM reports WHERE at >= ?", params![person, utc_day(ctx.now())])?.unwrap_or_default();
        if mine.unwrap_or(0) >= REPORTS_PER_PERSON_PER_DAY {
            return fail(Category::LimitReached, "reports-per-person-per-day");
        }
        if all >= REPORTS_PER_DAY {
            return fail(Category::LimitReached, "reports-per-day");
        }
        let id = format!("RPT-{}", ctx.random_token(8));
        ctx.db.run(
            "INSERT INTO reports (id, kind, reporter, object, url, note, at, state) VALUES (?, ?, ?, ?, ?, ?, ?, 'open')", params![id, kind, person, object, url, note, now],
        )?;
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: format!("u{person}"), op: if kind == "prior-work" { "report.prior-work" } else { "report.content-concern" }, object: object.into(),
            new_state: Some("open".into()), request_id: request_id.into(), data: json!({ "report": id, "url": url }), ..Default::default()
        })?;
        let triage = format!("TRI-{}", ctx.random_token(8));
        ctx.db.run("INSERT INTO triage_proposals (id, source_report, object, at, state) VALUES (?, ?, ?, ?, 'proposed')", params![triage, id, object, now])?;
        append_audit(ctx, AuditInput {
            at: now, actor: "system:dispatcher".into(), op: "triage.propose", object: triage.clone(), new_state: Some("proposed".into()), reason: Some(format!("{kind} report {id}")),
            request_id: request_id.into(), ..Default::default()
        })?;
        Ok(json!({ "report": id, "triage_proposal": triage, "state": "open" }))
    })
}

// ---- badge actions (REQ-512, REQ-1005) ----------------------------------------------------------------------------------------

pub fn confirm_human(ctx: &Ctx, person: i64, review: &str, request_id: &str) -> Res<Value> {
    if !review.strip_prefix("REV-").is_some_and(|n| n.len() >= 6 && n.bytes().all(|b| b.is_ascii_digit())) {
        return invalid("review id");
    }
    if !is_badge(ctx, person) {
        return fail(Category::NotEligible, "badge-required");
    }
    ctx.db.tx(|| {
        if let Some((by, at)) = ctx.db.get::<(i64, String)>("SELECT person, at FROM human_confirmations WHERE review = ?", [review])? {
            return if by == person { Ok(json!({ "review": review, "confirmed_at": at })) } else { fail(Category::NotEligible, "confirmed-by-another-person") };
        }
        if !ctx.db.exists("SELECT 1 AS x FROM lease_ids WHERE id = ? AND person = ?", params![review, person])? {
            return fail(Category::NotEligible, "review-not-assigned-to-caller");
        }
        let now = ctx.now_iso();
        ctx.db.run("INSERT INTO human_confirmations (review, person, at) VALUES (?, ?, ?)", params![review, person, now])?;
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: format!("u{person}"), op: "review.confirm-human", object: review.into(), new_state: Some("confirmed".into()), request_id: request_id.into(),
            ..Default::default()
        })?;
        Ok(json!({ "review": review, "confirmed_at": now }))
    })
}

/// Queues a signed request for the bot. `discussion` is a number as sent; NaN when it was none.
pub fn accept_answer(ctx: &Ctx, person: i64, discussion: f64, body: &Object, request_id: &str) -> Res<Value> {
    if !is_badge(ctx, person) {
        return fail(Category::NotEligible, "badge-required");
    }
    let Some(discussion) = js::integer(Some(&js::num(discussion))).filter(|d| *d >= 1) else { return invalid("discussion") };
    let Some(comment) = body.get("comment_id").and_then(Value::as_str).filter(|c| !c.is_empty()) else { return invalid("comment_id") };
    let id = format!("BOT-{}", &sha256(format!("{discussion}:{comment}"))[..16]);
    ctx.db.tx(|| {
        if let Some(at) = ctx.db.get::<String>("SELECT at FROM bot_requests WHERE id = ?", [&id])? {
            return Ok(json!({ "request": id, "state": "queued", "at": at }));
        }
        let now = ctx.now_iso();
        let payload = canonical(&json!({ "op": "markDiscussionCommentAsAnswer", "discussion": discussion, "comment_id": comment, "on_behalf_of": person, "at": now }));
        let signature = format!("sha256={}", hmac_hex(&ctx.secrets.bot_request_key, &payload));
        ctx.db.run("INSERT INTO bot_requests (id, kind, payload, signature, at, state) VALUES (?, 'accept-answer', ?, ?, ?, 'queued')", [&id, &payload, &signature, &now])?;
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: format!("u{person}"), op: "question.accept-answer", object: format!("discussion:{discussion}"), new_state: Some("queued".into()),
            request_id: request_id.into(), data: json!({ "request": id, "comment_id": comment }), ..Default::default()
        })?;
        Ok(json!({ "request": id, "state": "queued", "at": now }))
    })
}
