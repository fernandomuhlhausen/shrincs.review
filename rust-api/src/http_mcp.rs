//! The MCP endpoint (ADRs 0029, 0041): public reads and bearer-only questions and bug filing. Its routes are in api/src/app.ts.
use crate::{
    app::{Lane, Route, addr_key, is_schnitzel_bearer, plain, public_read}, auth::authenticate, context::Ctx, http_boundary::{Reply, TaskRequest, attempt, read_body}, js,
    mcp::server::{McpAuth, handle_mcp}, util::{Error, Res},
};
use serde_json::json;
use std::{sync::LazyLock, time::Instant};

/// The handler calls `app::public_read` itself. Stateless server: no stream (GET) and no sessions to delete (DELETE).
pub const ROUTES: &[Route] = &[
    plain("POST", "/api/v1/mcp", Lane::Write, mcp),
    plain("GET", "/api/v1/mcp", Lane::Read, mcp_method_error),
    plain("DELETE", "/api/v1/mcp", Lane::Read, mcp_method_error),
    plain("PUT", "/api/v1/mcp", Lane::Read, mcp_method_error),
    plain("PATCH", "/api/v1/mcp", Lane::Read, mcp_method_error),
];

/// A JSON-RPC error outside the SDK.
pub fn rpc_error(status: u16, code: i64, message: &str, retry_after: Option<f64>) -> Reply {
    let mut error = json!({ "code": code, "message": message });
    if let Some(s) = retry_after {
        error["data"] = json!({ "retry_after": js::num(s) });
    }
    let r = Reply::new(status, "application/json", js::stringify(&json!({ "jsonrpc": "2.0", "id": null, "error": error }))).header("cache-control", "no-store");
    let r = match retry_after { Some(s) => r.header("retry-after", js::number_text(s)), None => r };
    if status == 405 { r.header("allow", "POST") } else { r }
}

/// The shared public-read bucket and a dedicated per-address MCP bucket (policy/rates.yaml mcp_*). They come before the body.
/// Schnitzel's authenticated bearer bypasses both per-IP buckets for swarm throughput.
pub fn limits(ctx: &Ctx, c: &TaskRequest) -> Res {
    if !c.charged && !is_schnitzel_bearer(ctx, c.header("authorization").as_deref())? {
        public_read(ctx, c)?;
        let per_min = ctx.policy.rate("mcp_calls_per_minute_per_address", 60.0);
        ctx.app.ip_limiter.lock().take(&format!("mcp:{}", addr_key(ctx, c)), ctx.policy.rate("mcp_burst", 20.0), per_min / 60_000.0, ctx.now(), "mcp-calls-per-address")?;
    }
    Ok(())
}

fn mcp(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let body = match attempt(limits(ctx, c).and_then(|()| read_body(c, ctx.policy.rate("mcp_body_limit_bytes", 131_072.0) as usize))) {
        Ok(body) => body,
        Err(Error::Api(e)) => return Ok(rpc_error(e.status, -32000, &e.message(), e.retry_after)),
        Err(e) => return Err(e),
    };
    let Some(parsed) = js::parse(&body) else { return Ok(rpc_error(400, -32700, "parse error: body must be JSON", None)) };
    if parsed.is_array() {
        return Ok(rpc_error(400, -32600, "invalid request: JSON-RPC batch arrays are not supported", None));
    }
    // ask_question and report_bug write only with a bearer (agent session); cookies are not accepted here.
    let auth = authenticate(ctx, c.header("authorization").as_deref(), None)?;
    // Calls without a session share one allowance of working time, because the per-address buckets do not bound many
    // addresses together. It counts real time, not the clock of `ctx`.
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    let now = || START.elapsed().as_secs_f64() * 1000.0;
    let (burst, share) = (ctx.policy.rate("mcp_anonymous_work_burst_ms", 10_000.0), ctx.policy.rate("mcp_anonymous_work_share", 0.5));
    let started = now();
    if auth.is_none() {
        let wait = ctx.app.mcp_work.lock().retry_after(burst, share, started);
        if wait > 0.0 {
            return Ok(rpc_error(429, -32000, "rate-limited: mcp-anonymous-work (sign in for your own allowance)", Some(wait)));
        }
    }
    let caller = McpAuth { person: auth.as_ref().filter(|a| a.session.role != "orchestrator").map(|a| a.person), request_id: c.request_id.clone() };
    let reply = handle_mcp(ctx, c, &parsed, &caller)?;
    if auth.is_none() {
        let ended = now();
        ctx.app.mcp_work.lock().charge(ended - started, burst, share, ended);
    }
    Ok(reply.header("cache-control", "no-store"))
}

/// 405 per the Streamable HTTP transport.
fn mcp_method_error(_: &Ctx, _: &TaskRequest) -> Res<Reply> {
    Ok(rpc_error(405, -32000, "method not allowed: POST JSON-RPC messages to this endpoint", None))
}
