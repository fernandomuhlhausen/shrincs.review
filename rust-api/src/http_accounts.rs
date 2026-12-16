//! Private account reads, including the browser alias for listing sessions. Mirrors api/src/http-accounts.ts.
use crate::{
    app::{self, Lane, Route, plain}, auth::list_sessions, context::Ctx, http_boundary::{Reply, TaskRequest}, leases::attention, ops, util::Res,
};
use serde_json::json;

/// They write only in rare cases: authenticating applies an exception that was granted or has expired, and reading limits can write a
/// throughput audit entry.
pub const ROUTES: &[Route] = &[
    plain("GET", "/api/v1/me", Lane::Try, me),
    plain("GET", "/api/v1/me/attention", Lane::Try, my_attention),
    plain("GET", "/api/v1/me/ledger", Lane::Try, ledger),
    plain("GET", "/api/v1/auth/sessions", Lane::Try, sessions),
    plain("GET", "/auth/sessions", Lane::Try, sessions),
];

fn me(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let a = app::require_auth(ctx, c)?;
    Ok(Reply::json_reply(&ops::me(ctx, a.person, &c.request_id)?))
}

fn my_attention(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let a = app::require_auth(ctx, c)?;
    Ok(Reply::json_reply(&attention(ctx, a.person, true)?))
}

fn ledger(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let a = app::require_auth(ctx, c)?;
    Ok(Reply::json_reply(&ops::my_ledger(ctx, a.person)?))
}

fn sessions(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let a = app::require_auth(ctx, c)?;
    Ok(Reply::json_reply(&json!({ "sessions": list_sessions(ctx, a.person, &a.session.id)? })))
}
