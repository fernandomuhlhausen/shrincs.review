//! Public catalog reads, including cacheable resource misses. Mirrors api/src/http-catalog.ts.
use crate::{
    app::{Lane, Route, cached}, autoreview::{all_designations, claimed_severity_of, designation_row, public_designation}, context::Ctx, http_boundary::{Reply, TaskRequest},
    internal::queue_snapshot, snapshot::{protocol_info, status_object}, js, task_catalog::{TaskCatalogQuery, all_tasks_public, one_task_public, read_task_catalog_page}, util::{Error, Res},
};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const ROUTES: &[Route] = &[
    cached("/api/v1/tasks", Lane::Read, tasks),
    cached("/api/v1/tasks/:id", Lane::Read, task),
    cached("/api/v1/queue", Lane::Read, queue),
    cached("/api/v1/protocol/:version", Lane::Read, protocol),
    cached("/api/v1/status", Lane::Read, status),
    cached("/api/v1/designations", Lane::Read, designations),
    cached("/api/v1/designations/:id", Lane::Read, designation),
];

/// Default page size for opt-in GET /api/v1/tasks pagination when `limit` is omitted or empty.
pub const TASKS_PAGE_DEFAULT: usize = 100;
/// Maximum accepted `limit` for opt-in GET /api/v1/tasks pagination.
pub const TASKS_PAGE_MAX: usize = 500;

/// The cache key and the filters both take the first occurrence of a parameter, including an empty value. A `limit` or
/// `cursor` asks for one page.
fn tasks(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    static CURSOR: LazyLock<Regex> = LazyLock::new(|| Regex::new("^c([0-9]{1,6})$").unwrap());
    let given = |k| c.query(k).filter(|v| !v.is_empty());
    let mut query = TaskCatalogQuery {
        kind: given("kind").map(str::to_owned), state: given("state").map(str::to_owned), claimable: matches!(c.query("claimable"), Some("true" | "1")), offset: 0, limit: None,
    };
    let (limit, cursor) = (given("limit"), given("cursor"));
    let invalid = |reason: String| Ok(Reply::json(400, &json!({ "error": "invalid-input", "reason": reason })));
    if limit.is_none() && cursor.is_none() {
        let tasks = if query.kind.is_some() || query.state.is_some() || query.claimable { read_task_catalog_page(ctx, &query)?.1 } else { all_tasks_public(ctx, true)? };
        return Ok(Reply::json(200, &json!({ "generated_at": ctx.now_iso(), "tasks": tasks })));
    }
    query.limit = Some(match limit.map(js::to_number) {
        None => TASKS_PAGE_DEFAULT,
        Some(n) if n.fract() == 0.0 && (1.0..=TASKS_PAGE_MAX as f64).contains(&n) => n as usize,
        Some(_) => return invalid(format!("limit: integer 1..{TASKS_PAGE_MAX}")),
    });
    if let Some(cursor) = cursor {
        let Some(m) = CURSOR.captures(cursor) else { return invalid("cursor: c<offset> from next_cursor".into()) };
        query.offset = m[1].parse().unwrap_or(0);
    }
    let (total, tasks) = read_task_catalog_page(ctx, &query)?;
    let next = query.offset + tasks.len();
    Ok(Reply::json(200, &json!({ "generated_at": ctx.now_iso(), "total": total, "next_cursor": (next < total).then(|| format!("c{next}")), "tasks": tasks })))
}

fn task(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    Ok(one_task_public(ctx, c.param("id"))?.map_or_else(|| missing("task"), |t| Reply::json(200, &t.into())))
}

fn queue(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json(200, &queue_snapshot(ctx)?))
}

/// A miss is an answer of the route, so the 15 s cache keeps it; an `ApiError` would not be kept.
fn missing(what: &str) -> Reply {
    Reply::json(404, &json!({ "error": "invalid-input", "reason": format!("not-found: {what}") }))
}

fn protocol(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    Ok(protocol_info(ctx, c.param("version"))?.map_or_else(|| missing("protocol version"), |p| Reply::json(200, &json!(p))))
}

fn status(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    let status = status_object(ctx)?;
    // A malformed rates version invalidates the contract; policy extensions remain public.
    if !status.pointer("/limits/rates/version").is_some_and(Value::is_string) {
        return Err(Error::Internal("status: limits.rates.version is not a string".into()));
    }
    Ok(Reply::json(200, &status))
}

fn designations(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json(200, &json!({ "designations": all_designations(ctx)? })))
}

fn designation(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let id = c.param("id");
    let Some(row) = designation_row(ctx, id)? else { return Ok(missing("designation")) };
    Ok(Reply::json(200, &public_designation(&row, claimed_severity_of(ctx.repo.as_deref(), id).as_deref())?))
}
