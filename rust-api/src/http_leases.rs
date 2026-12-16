//! Public lease reads. Mirrors api/src/http-leases.ts. The detail never includes notes.
use crate::{
    app::{Lane, Route, cached, unauth_call}, context::Ctx, http_boundary::{Reply, TaskRequest}, http_internal::verify_request, js, snapshot::{LeaseSelection, read_leases},
    util::{Error, MIN, Res, iso},
};
use serde_json::{Value, json};

/// `?include_grace=1` is a signed call: the cache wrapper passes it straight to the handler, which spends
/// `unauth_call(.., "internal")` and checks the signature.
pub const ROUTES: &[Route] = &[cached("/api/v1/leases", Lane::Read, list), cached("/api/v1/leases/:id", Lane::Read, detail)];

fn list(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    // Match the cache bypass exactly, including the first value of a repeated parameter.
    if c.query("include_grace") == Some("1") {
        return signed_list(ctx, c);
    }
    Ok(Reply::json(200, &json!({ "generated_at": ctx.now_iso(), "leases": read_leases(ctx, LeaseSelection::Active)? })))
}

/// The signed listing with the leases in their grace period. Only this one omits `generated_at`.
fn signed_list(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    match unauth_call(ctx, c, "internal").and_then(|()| verify_request(ctx, c, "")) {
        Ok(_) => {}
        // These failures are part of the route's contract, so its framework encodes them.
        Err(Error::Api(e)) => {
            let r = Reply::json(e.status, &e.to_json());
            return Ok(match e.retry_after { Some(s) => r.header("retry-after", js::number_text(s)), None => r });
        }
        Err(e) => return Err(e),
    }
    let grace = js::number_of(ctx.policy.at(&["leases", "grace_minutes"])) * MIN as f64;
    if !grace.is_finite() {
        return Err(Error::Internal("leases.grace_minutes is not a number".into()));
    }
    let since = iso((ctx.now() as f64 - grace) as i64);
    Ok(Reply::json_reply(&json!({ "leases": read_leases(ctx, LeaseSelection::GraceSince(&since))? })))
}

fn detail(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let Some(Value::Object(mut lease)) = read_leases(ctx, LeaseSelection::Id(c.param("id")))?.pop() else {
        return Ok(Reply::json(404, &json!({ "error": "invalid-input", "reason": "not-found: lease" })));
    };
    lease.shift_remove("notes");
    Ok(Reply::json(200, &lease.into()))
}
