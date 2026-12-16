//! Sign-in, refresh, recheck and sign-out. Mirrors api/src/http-session-writes.ts.
use crate::{
    app::{self, Lane, Route, mutation, plain}, auth::{self, Auth}, context::Ctx, github, http_boundary::{PUBLIC_BODY_LIMIT, Reply, TaskRequest, attempt, parse_json_object, read_body},
    js, mutation_boundary::Access, util::{Category, HOUR, MIN, Object, Res, fail, invalid, iso, safe_equal, sha256},
};
use rusqlite::params;
use serde_json::{Value, json};

/// Protocol Part 13: the unprefixed session route is an alias, with its own idempotency path.
pub const ROUTES: &[Route] = &[
    plain("POST", "/api/v1/auth/device/start", Lane::Write, start),
    plain("POST", "/api/v1/auth/device/poll", Lane::Write, poll),
    plain("POST", "/api/v1/auth/refresh", Lane::Write, refresh),
    mutation("POST", "/api/v1/auth/recheck-tier", Access::Contributor, recheck),
    mutation("DELETE", "/api/v1/auth/sessions/:id", Access::Contributor, revoke),
    mutation("DELETE", "/auth/sessions/:id", Access::Contributor, revoke),
    plain("GET", "/auth/github/login", Lane::Write, login),
    plain("GET", "/auth/github/callback", Lane::Write, callback),
];

fn input(c: &TaskRequest) -> Res<Object> {
    parse_json_object(&read_body(c, PUBLIC_BODY_LIMIT)?)
}

pub fn is_limited(path: &str) -> bool {
    matches!(path, "/api/v1/auth/device/start" | "/api/v1/auth/device/poll" | "/api/v1/auth/refresh" | "/auth/github/login" | "/auth/github/callback")
}

/// What each of these routes does first: its input, then its limits. The server does it before the request waits for the writer.
pub fn limits(ctx: &Ctx, c: &TaskRequest, path: &str) -> Res {
    match path {
        "/api/v1/auth/device/start" => limit_start(ctx, c),
        "/api/v1/auth/device/poll" => poll_token(ctx, c).map(drop),
        "/api/v1/auth/refresh" => refresh_token(ctx, c).map(drop),
        "/auth/github/login" => app::unauth_call(ctx, c, "oauth_start"),
        "/auth/github/callback" => app::unauth_call(ctx, c, "oauth_callback"),
        _ => Ok(()),
    }
}

fn limit_start(ctx: &Ctx, c: &TaskRequest) -> Res {
    input(c)?;
    if c.charged {
        return Ok(());
    }
    let address = app::addr_key(ctx, c);
    let global = ctx.policy.rate("signin_start_global_per_hour", 300.0);
    let local = ctx.policy.rate("signin_start_per_hour_per_address", 30.0);
    {
        // Never allocate an address bucket after the global cap, and never let a request the address limit refuses
        // spend the global budget: otherwise one address could drain sign-in for everyone.
        let (mut l, now, hour) = (ctx.app.limiter.lock(), ctx.now(), HOUR as f64);
        if !l.peek("signin:global", global, global / hour, now) {
            l.take("signin:global", global, global / hour, now, "sign-in-start-global")?;
        }
        l.take(&format!("signin:{address}"), local, local / hour, now, "sign-in-start-per-address")?;
        l.take("signin:global", global, global / hour, now, "sign-in-start-global")?;
    }
    Ok(())
}
fn start(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    limit_start(ctx, c)?;
    Ok(Reply::json_reply(&auth::device_start(ctx, &c.request_id)?))
}

fn poll_token(ctx: &Ctx, c: &TaskRequest) -> Res<String> {
    let body = input(c)?;
    let Some(token) = body.get("poll_token").and_then(Value::as_str) else { return invalid("poll_token") };
    if !c.charged {
        ctx.app.limiter.lock().take(&format!("poll:{}", app::addr_key(ctx, c)), 120.0, 120.0 / 60_000.0, ctx.now(), "device-poll-per-address")?;
    }
    Ok(token.to_owned())
}
fn poll(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let token = poll_token(ctx, c)?;
    let address = app::addr_key(ctx, c);
    let out = auth::device_poll(ctx, &token, &c.request_id)?;
    if out.get("status").and_then(Value::as_str) == Some("ok") {
        let person = out["person"]["id"].as_i64();
        ctx.db.run("INSERT INTO signin_addresses (addr_hash, person, at) VALUES (?, ?, ?)", params![address, person, ctx.now_iso()])?;
    }
    Ok(Reply::json_reply(&out.into()))
}

fn refresh_token(ctx: &Ctx, c: &TaskRequest) -> Res<String> {
    let body = input(c)?;
    let Some(token) = body.get("refresh_token").and_then(Value::as_str) else { return invalid("refresh_token") };
    if !c.charged {
        ctx.app.limiter.lock().take(&format!("refresh:{}", app::addr_key(ctx, c)), 60.0, 60.0 / 60_000.0, ctx.now(), "refresh-per-address")?;
    }
    Ok(token.to_owned())
}
fn refresh(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json_reply(&auth::refresh_session(ctx, &refresh_token(ctx, c)?, &c.request_id)?.into()))
}

fn recheck(ctx: &Ctx, a: &Auth, _: &Object, c: &TaskRequest) -> Res<Value> {
    auth::recheck_tier(ctx, a.person, &c.request_id)
}

fn revoke(ctx: &Ctx, a: &Auth, _: &Object, c: &TaskRequest) -> Res<Value> {
    let id = c.param("id");
    auth::revoke_session(ctx, a.person, if id == "current" { &a.session.id } else { id }, &c.request_id)
}

fn sanitize_return_to(raw: Option<&str>) -> Option<String> {
    let raw = raw?;
    let ok = raw.starts_with('/') && !raw.starts_with("//") && !raw.starts_with("/\\") && js::len(raw) <= 400 && !raw.bytes().any(|b| b <= 0x20 || b == 0x7f);
    ok.then(|| raw.to_owned())
}

/// A stored state: `(at, return_to)`.
fn parse_stored_oauth_state(raw: &str) -> (String, Option<String>) {
    if raw.starts_with('{') && let Some(v) = js::parse(raw) && let Some(at) = v.get("at").and_then(Value::as_str) {
        return (at.to_owned(), sanitize_return_to(v.get("return_to").and_then(Value::as_str)));
    }
    (raw.to_owned(), None)
}

fn login(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    app::unauth_call(ctx, c, "oauth_start")?;
    let state = ctx.random_token(18);
    let (now, cutoff) = (ctx.now_iso(), iso(ctx.now() - 10 * MIN));
    let stored = match sanitize_return_to(c.query("return_to")) {
        Some(to) => js::stringify(&json!({ "at": now, "return_to": to })),
        None => now,
    };
    for (key, value) in ctx.db.all::<(String, String)>("SELECT key, value FROM meta WHERE key LIKE 'oauth-state:%'", [])? {
        if parse_stored_oauth_state(&value).0 < cutoff {
            ctx.db.run("DELETE FROM meta WHERE key = ?", [key])?;
        }
    }
    ctx.db.run("INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)", [format!("oauth-state:{}", sha256(&state)), stored])?;
    let location = attempt(github::web_authorize_url(ctx, &state))?;
    Ok(Reply::new(302, "", "").header("set-cookie", format!("__Host-shrincs_oauth={state}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=600")).header("location", location))
}

/// The browser gets the session in a cookie. Only the browser projection is sent in JSON.
fn callback(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    app::unauth_call(ctx, c, "oauth_callback")?;
    let state = c.query("state").unwrap_or("");
    let key = format!("oauth-state:{}", sha256(state));
    let stored = ctx.db.get_meta(&key)?.map(|v| parse_stored_oauth_state(&v));
    let known = !state.is_empty() && auth::cookie(c.header("cookie").as_deref(), "__Host-shrincs_oauth").is_some_and(|known| safe_equal(&known, state));
    // An unreadable date is NaN in TypeScript: never too old.
    let Some((_, return_to)) = stored.filter(|(at, _)| known && js::parse_date(at).is_none_or(|at| ctx.now() - at <= 10 * MIN)) else {
        return fail(Category::Unauthenticated, "oauth-state-invalid");
    };
    ctx.db.run("DELETE FROM meta WHERE key = ?", [&key])?;
    let Some(token) = github::exchange_web_code(ctx, c.query("code").unwrap_or(""))? else { return fail(Category::Unauthenticated, "oauth-code-invalid") };
    let r = auth::sign_in(ctx, &token, "browser", &c.request_id, None)?;
    let text = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let cookies = |reply: Reply| {
        reply.append("set-cookie", format!("__Host-shrincs_session={}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=86400", text("access_token")))
            .append("set-cookie", "__Host-shrincs_oauth=; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=0")
    };
    if let Some(to) = return_to {
        return Ok(cookies(Reply::new(302, "", ""))
            .append("set-cookie", format!("__Host-shrincs_csrf={}; Path=/; Secure; SameSite=Lax; Max-Age=86400", text("csrf_token"))).header("location", to));
    }
    Ok(cookies(Reply::json_reply(&json!({ "session_id": r["session_id"], "role": r["role"], "csrf_token": r["csrf_token"], "person": r["person"] }))))
}
