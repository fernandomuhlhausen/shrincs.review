//! Maintainer commands. Mirrors api/src/http-admin-writes.ts.
use crate::{
    app::{self, Lane, Route, mutation, plain}, auth::{Auth, check_maintainer_fresh}, context::Ctx, http_boundary::{Reply, TaskRequest, attempt}, js,
    mutation_boundary::Access::{Maintainer, Steward}, ops::{self, ControlActor}, questions, util::{Object, Res},
};
use serde_json::Value;

/// Only reassignment permits a run credential in place of a fresh maintainer session. ADR 0030: the two control paths miss
/// routing altogether unless `admin_http_controls` is on (app.rs).
pub const ROUTES: &[Route] = &[
    mutation("POST", "/api/v1/admin/leases/:id/reassign", Steward, reassign),
    mutation("POST", "/api/v1/admin/leases/:id/revoke", Maintainer, revoke),
    mutation("POST", "/api/v1/admin/questions/review", Maintainer, review_questions),
    mutation("POST", "/api/v1/admin/prs/:pr/approve-runner", Maintainer, approve),
    mutation("POST", "/api/v1/admin/control", Maintainer, control),
    plain("GET", "/api/v1/admin/controls", Lane::Write, list),
];

fn actor(a: &Auth) -> String {
    if a.session.role == "orchestrator" { format!("orchestrator:{}", a.session.run_id.as_ref().unwrap_or(&a.session.id)) } else { format!("u{}", a.person) }
}

// Every command but the question review needs a top-level `reason`: each function in ops.rs looks at it first.

fn reassign(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    ops::reassign(ctx, &actor(a), c.param("id"), body, &c.request_id)
}

fn revoke(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    ops::revoke(ctx, &actor(a), c.param("id"), body, &c.request_id)
}

/// Question review validates each decision separately.
fn review_questions(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    questions::review_questions(ctx, a.person, body, &c.request_id)
}

fn approve(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    ops::approve_runner(ctx, a.person, js::to_number(c.param("pr")), body, &c.request_id)
}

fn control(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    ops::control(ctx, ControlActor::Person(a.person), body, &c.request_id)
}

/// A plain route: it checks the maintainer itself.
fn list(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    let a = attempt(app::require_auth(ctx, c))?;
    attempt(check_maintainer_fresh(ctx, &a))?;
    Ok(Reply::json_reply(&attempt(ops::list_controls(ctx))?))
}
