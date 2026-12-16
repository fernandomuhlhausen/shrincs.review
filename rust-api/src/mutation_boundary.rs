//! Authenticated commands: role and CSRF checks, rate limits, idempotency. Mirrors api/src/mutation-boundary.ts.
use crate::{
    app, auth::{self, Auth}, checker::schema::is_lead_auto_id, context::Ctx, http_boundary::{self as http, PUBLIC_BODY_LIMIT, Reply, TaskRequest},
    js, tasks, throughput::is_schnitzel, util::{ApiError, Category, Error, HOUR, Object, Res, fail, invalid, sha256},
};
use parking_lot::{Condvar, Mutex};
use rusqlite::params;
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy, PartialEq)]
pub enum Access {
    Contributor,
    Maintainer,
    Steward,
}

/// A mutation's own code. It gets authority only after admission and replay checks, and returns the body of a 200.
pub type Command = fn(&Ctx, &Auth, &Object, &TaskRequest) -> Res<Value>;

/// Idempotency replays may contain a work packet cached before follow-up titles were made safe.
fn safe_replayed_lease_packet(ctx: &Ctx, path: &str, body: String) -> Res<String> {
    if !matches!(path, "/api/v1/leases/next" | "/api/v1/leases/claim" | "/api/v1/leases/confirm") {
        return Ok(body);
    }
    let Some(mut packet) = js::parse(&body) else { return Err(Error::Internal("stored reply is not JSON".into())) };
    let Some(id) = packet.pointer("/task/id").and_then(Value::as_str) else { return Ok(body) };
    let Some(t) = tasks::task_row(ctx, id)? else { return Ok(body) };
    if t.synthetic != 1 || t.kind != "lead-research" || !is_lead_auto_id(t.subject.as_deref().unwrap_or("")) {
        return Ok(body);
    }
    packet["task"]["title"] = tasks::task_display_title(&t).into();
    Ok(js::stringify(&packet))
}

fn check_role_and_csrf(ctx: &Ctx, c: &TaskRequest, a: &Auth, access: Access) -> Res {
    let orchestrator = a.session.role == "orchestrator";
    if access == Access::Contributor && orchestrator {
        return fail(Category::NotEligible, "contributor-role-required");
    }
    if access == Access::Maintainer || (access == Access::Steward && !orchestrator) {
        auth::check_maintainer_fresh(ctx, a)?;
    }
    auth::check_origin_and_csrf(ctx, a, c.header("origin").as_deref(), c.header("x-csrf-token").as_deref())
}

fn authorize(ctx: &Ctx, c: &TaskRequest, a: &Auth, access: Access) -> Res {
    check_role_and_csrf(ctx, c, a, access)?;
    if a.session.role == "orchestrator" {
        let key = format!("orch-calls:{}", a.session.id);
        let used = js::to_number(ctx.db.get_meta(&key)?.as_deref().unwrap_or("0"));
        if used >= ctx.policy.rate("orchestrator_mutations_per_run", 100.0) {
            return Err(ApiError::new(Category::RateLimited, "orchestrator-run-cap").retry(3600.0).into());
        }
        ctx.db.run("INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)", [key, js::number_text(used + 1.0)])?;
    } else if !is_schnitzel(ctx, a.person)? {
        app::contributor_mutation(ctx, a.person)?;
    }
    Ok(())
}

crate::row! {
    struct Stored { input_hash: String, status: i64, body: String, at: String }
}

type Outcome = Result<(u16, String, Option<f64>), Error>;

/// A command that is running, for requests that repeat it meanwhile.
struct InFlight {
    input_hash: String,
    done: Mutex<Option<Outcome>>,
    ready: Condvar,
}
type Claims = Mutex<HashMap<(String, String), Arc<InFlight>>>;

/// Releases the claim however the command ends.
struct Owner<'a> {
    claims: &'a Claims,
    claim: (String, String),
    flight: Arc<InFlight>,
}
impl Owner<'_> {
    fn finish(self, out: Outcome) -> Outcome {
        *self.flight.done.lock() = Some(out.clone());
        out
    }
}
impl Drop for Owner<'_> {
    fn drop(&mut self) {
        self.claims.lock().remove(&self.claim);
        self.flight.done.lock().get_or_insert_with(|| Err(Error::Internal("command panicked".into())));
        self.flight.ready.notify_all();
    }
}

fn reply((status, text, retry_after): (u16, String, Option<f64>)) -> Reply {
    let r = Reply::new(status, "application/json", text);
    match retry_after { Some(s) => r.header("retry-after", js::number_text(s)), None => r }
}

/// Runs `command` once per (identity, Idempotency-Key). `calls_nobody`: it never gives the writer back for an outbound call.
pub fn mutate(ctx: &Ctx, c: &TaskRequest, access: Access, command: Command, calls_nobody: bool) -> Res<Reply> {
    let a = http::attempt(app::require_auth(ctx, c))?;
    let raw = http::read_body(c, PUBLIC_BODY_LIMIT)?;
    let body = http::parse_json_object(&raw)?;
    http::attempt(check_role_and_csrf(ctx, c, &a, access))?;
    let Some(key) = c.header("idempotency-key").filter(|k| (8..=200).contains(&js::len(k))) else {
        http::attempt(authorize(ctx, c, &a, access))?;
        return invalid("Idempotency-Key header required (8-200 chars)");
    };
    let identity = if a.session.role == "orchestrator" { format!("run:{}", a.session.id) } else { format!("u{}", a.person) };
    let input_hash = sha256(format!("{} {}\n{raw}", c.raw.method, c.path));
    let claim = (identity.clone(), key.clone());
    let claims = ctx.app.state.get(Claims::default);
    let running = claims.lock().get(&claim).cloned();
    if let Some(running) = running {
        if running.input_hash != input_hash {
            return Err(ApiError::bare(Category::IdempotencyConflict).into());
        }
        // Share the owner's actual exit, even if it releases its reservation for a later retry.
        let out = ctx.db.released(|| {
            let mut done = running.done.lock();
            running.ready.wait_while(&mut done, |d| d.is_none());
            done.clone().unwrap()
        })?;
        let text = safe_replayed_lease_packet(ctx, &c.path, out.1)?;
        return Ok(reply((out.0, text, out.2)).header("idempotent-replayed", "true"));
    }
    let window_start = js::iso(ctx.now() - (ctx.policy.rate("idempotency_window_hours", 24.0) * HOUR as f64) as i64);
    let stored = || -> Res<Option<Stored>> {
        let r = ctx.db.get::<Stored>("SELECT * FROM idempotency WHERE identity = ? AND key = ?", [&identity, &key])?;
        Ok(r.filter(|r| r.at >= window_start))
    };
    let replay = |r: Stored| -> Res<Reply> {
        if r.input_hash != input_hash {
            return Err(ApiError::bare(Category::IdempotencyConflict).into());
        }
        if r.status == 503 {
            return fail(Category::Unavailable, "mutation-outcome-unknown");
        }
        let text = safe_replayed_lease_packet(ctx, &c.path, r.body)?;
        Ok(reply((r.status as u16, text, None)).header("idempotent-replayed", "true"))
    };
    if let Some(r) = stored()? {
        return replay(r);
    }
    http::attempt(authorize(ctx, c, &a, access))?;
    let reserve_and_run = || -> Res<Reply> {
        // The 503 can be replayed on rollback. Only this request can replace its reservation.
        let pending = js::stringify(&json!({ "error": "unavailable", "reason": "mutation-outcome-unknown", "request_id": c.request_id }));
        // Fence other connections and restarts before the first provider call.
        let previous = ctx.db.tx(|| {
            if let Some(r) = stored()? {
                return Ok(Some(r));
            }
            ctx.db.run(
                "INSERT OR REPLACE INTO idempotency (identity, key, input_hash, status, body, at) VALUES (?, ?, ?, 503, ?, ?)",
                params![identity, key, input_hash, pending, ctx.now_iso()],
            )?;
            Ok(None)
        })?;
        if let Some(r) = previous {
            return replay(r);
        }
        let flight = Arc::new(InFlight { input_hash: input_hash.clone(), done: Mutex::default(), ready: Condvar::new() });
        claims.lock().insert(claim.clone(), flight.clone());
        let owner = Owner { claims: &claims, claim, flight };
        let out = owner.finish(run(ctx, c, &a, &body, command, (&identity, &key, &pending)));
        out.map(reply)
    };
    // Such a command calls nobody outside, so nobody has to be fenced off before a call: the reservation, the work and the answer are
    // written together. An end of the process in between leaves nothing, and the request can be sent again.
    if calls_nobody { ctx.db.at_once(reserve_and_run)? } else { reserve_and_run() }
}

fn run(ctx: &Ctx, c: &TaskRequest, a: &Auth, body: &Object, command: Command, (identity, key, pending): (&str, &str, &str)) -> Outcome {
    let release = || ctx.db.run("DELETE FROM idempotency WHERE identity = ? AND key = ? AND status = 503 AND body = ?", [identity, key, pending]);
    let (status, text, retry_after) = match http::attempt(command(ctx, a, body, c)) {
        Ok(v) => (200, js::stringify(&v), None),
        Err(Error::Api(e)) => {
            let committed = e.status >= 500 && ctx.db.exists("SELECT 1 AS x FROM audit WHERE request_id = ? LIMIT 1", [&c.request_id])?;
            if matches!(e.category, Category::RateLimited | Category::Unauthenticated) || (e.status >= 500 && !committed) {
                release()?;
                return Err(Error::Api(e));
            }
            if committed {
                return fail(Category::Unavailable, "mutation-outcome-unknown");
            }
            (e.status, js::stringify(&e.to_json()), e.retry_after)
        }
        Err(e) => {
            release()?;
            return Err(e);
        }
    };
    ctx.db.run(
        "UPDATE idempotency SET status = ?, body = ?, at = ? WHERE identity = ? AND key = ? AND status = 503 AND body = ?",
        params![status, text, ctx.now_iso(), identity, key, pending],
    )?;
    Ok((status, text, retry_after))
}

