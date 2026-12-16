//! The task map, task search and guardrails. These routes are in api/src/app.ts.
use crate::{
    app::{Lane, Route, addr_key, cached, optional_person, plain, public_read}, context::Ctx, guardrail::guardrail_stats, http_boundary::{Reply, TaskRequest},
    issue_map::{CallerFilterInput, SearchOpenTasksOptions, build_open_tasks_map, check_task_claimability, search_open_tasks}, js, util::{Object, Res, invalid, not_found},
};
use serde_json::Value;

/// The three task routes call `app::public_read` and `app::optional_person` themselves.
pub const ROUTES: &[Route] = &[
    cached("/api/v1/guardrails", Lane::Read, guardrails),
    plain("GET", "/api/v1/tasks/map", Lane::Caller, tasks_map),
    plain("GET", "/api/v1/tasks/search", Lane::Caller, tasks_search),
    plain("GET", "/api/v1/tasks/:id/claimability", Lane::Caller, claimability),
];

fn guardrails(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    let mut out = Object::new();
    out.insert("generated_at".into(), ctx.now_iso().into());
    if let Value::Object(stats) = guardrail_stats(ctx)? {
        out.extend(stats);
    }
    Ok(Reply::json(200, &out.into()))
}

/// A list sent as `a=x,y` or `a=x&a=y`; None when it holds nothing.
fn list_param(c: &TaskRequest, name: &str) -> Option<Vec<String>> {
    let all: Vec<String> = c.query_all(name).flat_map(|v| v.split(',')).map(js::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
    (!all.is_empty()).then_some(all)
}

fn text(c: &TaskRequest, name: &str) -> Option<String> {
    c.query(name).map(str::to_owned)
}

/// Who asks: the person when signed in, and the seed that keeps one viewer's order.
fn viewer(ctx: &Ctx, c: &TaskRequest) -> Res<CallerFilterInput> {
    public_read(ctx, c)?;
    let person = optional_person(ctx, c)?;
    Ok(CallerFilterInput {
        person, model: text(c, "model"), tools: list_param(c, "tools"), tracks: list_param(c, "tracks"),
        viewer_seed: Some(person.map_or_else(|| addr_key(ctx, c), |p| format!("u{p}"))), ..Default::default()
    })
}

/// `viewer`, with `tool` and `track` as other names of `tools` and `tracks`. In a search they are filters.
fn viewer_with_aliases(ctx: &Ctx, c: &TaskRequest) -> Res<CallerFilterInput> {
    let v = viewer(ctx, c)?;
    Ok(CallerFilterInput { tools: v.tools.or_else(|| list_param(c, "tool")), tracks: v.tracks.or_else(|| list_param(c, "track")), ..v })
}

fn private(body: &Value) -> Res<Reply> {
    Ok(Reply::json_reply(body).header("cache-control", "no-store").header("vary", "Authorization, Cookie"))
}

fn tasks_map(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    private(&build_open_tasks_map(ctx, &viewer_with_aliases(ctx, c)?, None)?)
}

fn tasks_search(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let mut caller = viewer(ctx, c)?;
    let status = c.query("status").map(str::to_owned);
    if status.as_deref().is_some_and(|s| !matches!(s, "" | "available" | "reserved" | "leased" | "queue-window" | "all")) {
        return invalid("status: must be available | reserved | leased | queue-window | all");
    }
    let limit = c.query("limit").filter(|l| !l.is_empty()).map(js::to_number);
    if limit.is_some_and(|n| n.fract() != 0.0 || !(1.0..=50.0).contains(&n)) {
        return invalid("limit: integer 1..50");
    }
    if let Some(seed) = text(c, "seed").filter(|s| !s.is_empty()) {
        caller.viewer_seed = Some(seed);
    }
    private(&search_open_tasks(ctx, &SearchOpenTasksOptions {
        caller, q: text(c, "q"), area: text(c, "area"), stratum: text(c, "stratum"), sublayer: text(c, "sublayer"), topic: text(c, "topic"), target: text(c, "target"), pin: text(c, "pin"),
        kind: text(c, "kind"), track: text(c, "track"), tool: text(c, "tool"), status, available_only: c.query("available_only").map(|v| v != "false" && v != "0"),
        eligible_only: c.query("eligible_only").map(|v| v == "true" || v == "1"), limit, cursor: text(c, "cursor"), boundary: None,
    })?)
}

fn claimability(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let caller = viewer_with_aliases(ctx, c)?;
    private(&check_task_claimability(ctx, c.param("id"), &caller, None)?.ok_or_else(|| not_found("task"))?)
}
