//! The graveyard mission and misalignment feeds. Mirrors api/src/http-graveyard-mission.ts.
use crate::{
    app::{Lane, Route, cached, mutation, plain, require_auth}, auth::{Auth, check_origin_and_csrf}, context::Ctx,
    graveyard_mission::{self as mission, require_schnitzel}, http_boundary::{self as http, INTERNAL_BODY_LIMIT, Reply, TaskRequest, attempt}, js,
    mutation_boundary::Access::Contributor, util::{ApiError, Category, HOUR, Object, Res, invalid, iso, sha256},
};
use rusqlite::params;
use serde_json::Value;

/// The mission routes have their own idempotency (`schnitzel_write`), so they are not `mutation`s. The two public reads answer
/// with `Reply::json_reply`: the cache never stores them.
pub const ROUTES: &[Route] = &[
    cached("/api/v1/misalignments", Lane::Read, misalignments),
    cached("/api/v1/misalignments/:id", Lane::Read, misalignment),
    plain("GET", "/api/v1/missions/graveyard/status", Lane::Write, status),
    plain("GET", "/api/v1/missions/graveyard/leases", Lane::Write, leases),
    plain("POST", "/api/v1/missions/graveyard/claim", Lane::Write, claim),
    plain("POST", "/api/v1/missions/graveyard/heartbeat", Lane::Write, heartbeat),
    plain("POST", "/api/v1/missions/graveyard/release", Lane::Write, release),
    plain("POST", "/api/v1/missions/graveyard/verdicts", Lane::Write, verdicts),
    mutation("POST", "/api/v1/misalignments/:id/verify", Contributor, verify),
];

fn misalignments(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json_reply(&mission::list_misalignments_public(ctx, c.query("state"))?))
}
fn misalignment(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json_reply(&mission::misalignment_detail_public(ctx, c.param("id"))?))
}
fn verify(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    mission::verify_misalignment(ctx, a.person, c.param("id"), body, &c.request_id)
}

/// Schnitzel-only read: authenticates, refuses everyone else with 403 `not-eligible: schnitzel-only`, and applies no rate limit.
fn schnitzel_read(ctx: &Ctx, c: &TaskRequest) -> Res<i64> {
    let a = require_auth(ctx, c)?;
    require_schnitzel(ctx, a.person, &c.request_id)?;
    Ok(a.person)
}
fn status(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let person = schnitzel_read(ctx, c)?;
    Ok(Reply::json_reply(&mission::graveyard_mission_status(ctx, person, &c.request_id)?))
}
fn leases(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let person = schnitzel_read(ctx, c)?;
    Ok(Reply::json_reply(&mission::list_mission_leases(ctx, person, c.query("state"), c.query("limit"), c.query("after"), &c.request_id)?))
}

crate::row! {
    struct Stored { input_hash: String, status: i64, body: String, at: String }
}

/// Schnitzel-only batch mutation:
/// - Authenticates and refuses everyone else before reading or changing anything.
/// - No rate limit, and a body of up to 512 KiB.
/// - `Idempotency-Key` (8-200 chars) is optional: with one, a repeat gets the stored answer. Only a success is stored.
fn schnitzel_write(ctx: &Ctx, c: &TaskRequest, f: fn(&Ctx, i64, &Object, &str) -> Res<Value>) -> Res<Reply> {
    let a = require_auth(ctx, c)?;
    if a.via_cookie {
        check_origin_and_csrf(ctx, &a, c.header("origin").as_deref(), c.header("x-csrf-token").as_deref())?;
    }
    require_schnitzel(ctx, a.person, &c.request_id)?;
    let raw = http::read_body(c, INTERNAL_BODY_LIMIT)?;
    let body = http::parse_json_object(&raw)?;
    let run = || attempt(f(ctx, a.person, &body, &c.request_id));
    let Some(key) = c.header("idempotency-key") else { return Ok(Reply::json_reply(&run()?)) };
    if !(8..=200).contains(&js::len(&key)) {
        return invalid("Idempotency-Key header must be 8-200 chars");
    }
    let identity = format!("u{}", a.person);
    let input_hash = sha256(format!("{} {}\n{raw}", c.raw.method, c.path));
    let window_start = iso(ctx.now() - (ctx.policy.rate("idempotency_window_hours", 24.0) * HOUR as f64) as i64);
    let previous = ctx.db.get::<Stored>("SELECT * FROM idempotency WHERE identity = ? AND key = ?", [&identity, &key])?;
    if let Some(r) = previous.filter(|r| r.at >= window_start) {
        if r.input_hash != input_hash {
            return Err(ApiError::bare(Category::IdempotencyConflict).into());
        }
        return Ok(Reply::new(r.status as u16, "application/json", r.body).header("idempotent-replayed", "true"));
    }
    let text = js::stringify(&run()?);
    ctx.db.tx(|| ctx.db.run(
        "INSERT OR REPLACE INTO idempotency (identity, key, input_hash, status, body, at) VALUES (?, ?, ?, 200, ?, ?)", params![identity, key, input_hash, text, ctx.now_iso()],
    ))?;
    Ok(Reply::new(200, "application/json", text))
}
fn claim(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    schnitzel_write(ctx, c, mission::claim_mission_batch)
}
fn heartbeat(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    schnitzel_write(ctx, c, mission::heartbeat_mission_batch)
}
fn release(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    schnitzel_write(ctx, c, mission::release_mission_batch)
}
fn verdicts(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    schnitzel_write(ctx, c, mission::submit_mission_verdicts)
}
