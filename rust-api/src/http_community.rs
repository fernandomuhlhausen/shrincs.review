//! Public community reads (ADRs 0016, 0025, 0039). Mirrors api/src/http-community.ts. An unknown subject still
//! has an empty public view. The question queue and the watch feed are in api/src/app.ts.
use crate::{
    app::{Lane, Route, cached, plain, public_read}, context::Ctx, http_boundary::{Reply, TaskRequest}, js,
    implementers::{EntryFilter, all_entries, context_index as context_ids, parse_scope, read_index, snapshot_section, subject_view, watch_items, watch_rss},
    questions::{how_to_ask, question_views, queue_view}, snapshot::{follow_up_items, follow_up_items_page}, util::{Object, Res},
};
use serde_json::{Value, json};

pub const ROUTES: &[Route] = &[
    cached("/api/v1/follow-ups", Lane::Read, follow_ups),
    cached("/api/v1/implementer", Lane::Read, implementer),
    cached("/api/v1/implementer/subjects/:id", Lane::Read, subject),
    cached("/api/v1/questions", Lane::Read, questions),
    cached("/api/v1/implementer/focus", Lane::Read, focus),
    cached("/api/v1/implementer/context-index", Lane::Read, context_index),
    cached("/api/v1/questions/queue", Lane::Read, question_queue),
    // Calls `app::public_read` itself.
    plain("GET", "/api/v1/implementer/watch", Lane::Read, watch),
];

/// `{ generated_at, ...body }`
fn generated(ctx: &Ctx, body: Value) -> Object {
    let mut out = Object::new();
    out.insert("generated_at".into(), ctx.now_iso().into());
    if let Value::Object(body) = body {
        out.extend(body);
    }
    out
}

/// Default page size for opt-in GET /api/v1/follow-ups pagination when `offset` is given without `limit`.
const FOLLOW_UPS_PAGE_DEFAULT: usize = 100;
/// Maximum accepted `limit` for opt-in GET /api/v1/follow-ups pagination.
const FOLLOW_UPS_PAGE_MAX: usize = 500;

/// Opt-in follow-up pagination, (offset, limit); absent or empty parameters keep the full unpaginated read. Or why it is refused.
fn follow_up_page(c: &TaskRequest) -> Result<Option<(usize, usize)>, String> {
    let given = |k: &str| c.query(k).filter(|v| !v.is_empty());
    let whole = |v: &str| if v.bytes().all(|b| b.is_ascii_digit()) { js::to_number(v) } else { f64::NAN };
    let (limit, offset) = (given("limit"), given("offset"));
    if limit.is_none() && offset.is_none() {
        return Ok(None);
    }
    let limit = limit.map_or(FOLLOW_UPS_PAGE_DEFAULT as f64, whole);
    if !(1.0..=FOLLOW_UPS_PAGE_MAX as f64).contains(&limit) {
        return Err(format!("limit: integer 1..{FOLLOW_UPS_PAGE_MAX}"));
    }
    let offset = offset.map_or(0.0, whole);
    if !(0.0..=9_007_199_254_740_991.0).contains(&offset) {
        return Err("offset: integer >= 0".into());
    }
    Ok(Some((offset as usize, limit as usize)))
}

/// Optional `target` filter; absent or empty keeps the full list. A record or graph node ID, up to 126 characters: the longest
/// target a question may name (`TARGET_RE` of questions.rs).
fn target_filter(c: &TaskRequest) -> Result<Option<&str>, String> {
    let Some(target) = c.query("target").filter(|t| !t.is_empty()) else { return Ok(None) };
    let known = target.len() <= 126 && target.as_bytes()[0].is_ascii_alphanumeric() && target.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    if known { Ok(Some(target)) } else { Err("target: a record or graph node ID".into()) }
}

fn refused(reason: &str) -> Res<Reply> {
    Ok(Reply::json(400, &json!({ "error": "invalid-input", "reason": reason })))
}

fn follow_ups(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let follow_ups = match follow_up_page(c).and_then(|page| Ok((page, target_filter(c)?))) {
        Ok((None, target)) => follow_up_items(ctx, None, target),
        Ok((Some((offset, limit)), target)) => follow_up_items_page(ctx, offset, limit, target),
        Err(reason) => return refused(&reason),
    };
    let proposals = all_entries(ctx, EntryFilter::Kind("focus"))?.into_iter().map(|e| {
        let task = e.round_task.clone();
        let mut out = json!(e);
        out["state"] = if task.as_ref().is_some_and(|t| !t.is_empty()) { "open" } else { "proposed" }.into();
        out["task"] = json!(task);
        out["priority"] = true.into();
        out
    }).collect::<Vec<_>>();
    Ok(Reply::json(200, &generated(ctx, json!({ "follow_ups": follow_ups, "priority_proposals": proposals })).into()))
}
fn implementer(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    let mut out = generated(ctx, snapshot_section(ctx)?);
    out.insert("reads".into(), read_index());
    Ok(Reply::json(200, &out.into()))
}
fn subject(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json(200, &subject_view(ctx, c.param("id"), None)?))
}
fn questions(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let target = match target_filter(c) { Ok(target) => target, Err(reason) => return refused(&reason) };
    Ok(Reply::json(200, &generated(ctx, json!({ "questions": question_views(ctx, None, target)?, "ask": how_to_ask(ctx)? })).into()))
}
fn focus(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json(200, &json!({ "proposals": all_entries(ctx, EntryFilter::Kind("focus"))? })))
}
fn context_index(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json(200, &generated(ctx, json!({ "context": context_ids(ctx)? })).into()))
}
fn question_queue(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json(200, &generated(ctx, queue_view(ctx, None)?).into()))
}

fn watch(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    public_read(ctx, c)?;
    let scope = parse_scope(c.query("scope"))?;
    let items = watch_items(ctx, &scope)?;
    let reply = if c.query("format") == Some("rss") {
        Reply::new(200, "application/rss+xml; charset=utf-8", watch_rss(&ctx.config.site_origin, &scope, &items))
    } else {
        Reply::json_reply(&generated(ctx, json!({ "scope": scope, "items": items })).into())
    };
    Ok(reply.header("cache-control", "public, max-age=60"))
}
