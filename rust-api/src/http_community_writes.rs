//! Add-only contributions and profile replacement. Mirrors api/src/http-community-writes.ts.
use crate::{
    app::{Route, mutation}, auth::Auth, bugreport, context::Ctx, http_boundary::TaskRequest, implementers, js, mutation_boundary::Access::Contributor, ops, ops_community, questions,
    util::{Category, Object, Res, fail},
};
use serde_json::Value;

pub const ROUTES: &[Route] = &[
    mutation("PUT", "/api/v1/me/profile", Contributor, profile),
    mutation("POST", "/api/v1/me/implementer/accept", Contributor, accept),
    mutation("POST", "/api/v1/me/implementer/decline", Contributor, decline),
    mutation("POST", "/api/v1/implementer/context", Contributor, context),
    mutation("POST", "/api/v1/implementer/addressed", Contributor, addressed),
    mutation("POST", "/api/v1/implementer/second-look", Contributor, second_look),
    mutation("POST", "/api/v1/implementer/focus", Contributor, focus),
    mutation("POST", "/api/v1/implementer/answers", Contributor, answer),
    mutation("POST", "/api/v1/reviews/:id/confirm-human", Contributor, confirm_human),
    mutation("POST", "/api/v1/questions", Contributor, ask),
    mutation("POST", "/api/v1/questions/:n/accept-answer", Contributor, accept_answer),
    mutation("POST", "/api/v1/reports/prior-work", Contributor, prior_work),
    mutation("POST", "/api/v1/reports/bug", Contributor, bug),
    mutation("POST", "/api/v1/reports/content-concern", Contributor, concern),
];

fn profile(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    ops::update_profile(ctx, a.person, body, &c.request_id)
}

fn accept(ctx: &Ctx, a: &Auth, _: &Object, c: &TaskRequest) -> Res<Value> {
    implementers::respond(ctx, a.person, true, &c.request_id)
}
fn decline(ctx: &Ctx, a: &Auth, _: &Object, c: &TaskRequest) -> Res<Value> {
    implementers::respond(ctx, a.person, false, &c.request_id)
}
fn context(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    implementers::add_context(ctx, a.person, body, &c.request_id)
}
fn addressed(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    implementers::add_addressed(ctx, a.person, body, &c.request_id)
}
fn second_look(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    implementers::request_second_look(ctx, a.person, body, &c.request_id)
}
fn focus(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    implementers::propose_focus(ctx, a.person, body, &c.request_id)
}
fn answer(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    implementers::add_answer(ctx, a.person, body, &c.request_id)
}
fn confirm_human(ctx: &Ctx, a: &Auth, _: &Object, c: &TaskRequest) -> Res<Value> {
    if a.session.channel != "browser" {
        return fail(Category::NotEligible, "browser-confirmation-required");
    }
    ops_community::confirm_human(ctx, a.person, c.param("id"), &c.request_id)
}
fn ask(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    questions::ask_question(ctx, a.person, body, &c.request_id)
}
fn accept_answer(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    let n = c.param("n");
    let is_number = !n.starts_with('0') && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    ops_community::accept_answer(ctx, a.person, if is_number { js::to_number(n) } else { f64::NAN }, body, &c.request_id)
}
fn prior_work(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    ops_community::report(ctx, a.person, "prior-work", body, &c.request_id)
}
fn bug(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    bugreport::file_bug(ctx, a.person, body, &c.request_id)
}
fn concern(ctx: &Ctx, a: &Auth, body: &Object, c: &TaskRequest) -> Res<Value> {
    ops_community::report(ctx, a.person, "content-concern", body, &c.request_id)
}
