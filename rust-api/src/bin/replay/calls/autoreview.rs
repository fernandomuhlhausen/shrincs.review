//! Direct calls of api/src/autoreview.ts.
use super::{Call, date, or_undefined};
use serde_json::{Value, json};
use shrincs_api::{autoreview, js};

pub const CALLS: &[Call] = &[
    ("autoreview.designationRow", |ctx, a| Ok(or_undefined(autoreview::designation_row(ctx, &a.get::<String>(0)?)?))),
    ("autoreview.allDesignations", |ctx, _| Ok(autoreview::all_designations(ctx)?.into())),
    // enqueueFromImport(ctx, repo, requestId)
    ("autoreview.enqueueFromImport", |ctx, a| {
        let repo = a.repo(ctx, 0).expect("content");
        let e = autoreview::enqueue_from_import(ctx, &repo, &a.get::<String>(1)?)?;
        Ok(json!({ "queued": e.queued, "backlog": e.backlog }))
    }),
    ("autoreview.replayAutoReview", |ctx, a| Ok(autoreview::replay_auto_review(ctx, &a.get(0)?)?.into())),
    // backfill(ctx, { kind?, dryRun? }, actor, requestId)
    ("autoreview.backfill", |ctx, a| {
        let option = |k: &str| a.at(0).and_then(|o| o.get(k));
        autoreview::backfill(ctx, option("kind").and_then(Value::as_str), js::truthy(option("dryRun")), &a.get::<String>(1)?, &a.get::<String>(2)?)
    }),
    ("autoreview.retryFailed", |ctx, a| {
        let option = |k: &str| a.at(0).and_then(|o| o.get(k));
        autoreview::retry_failed(ctx, option("object").and_then(Value::as_str), js::truthy(option("dryRun")), &a.get::<String>(1)?, &a.get::<String>(2)?)
    }),
    ("autoreview.spend", |ctx, a| Ok(json!(autoreview::spend(ctx, a.date(0).unwrap_or(ctx.now()))?))),
    ("autoreview.budgetCheck", |ctx, a| Ok(json!(autoreview::budget_check(ctx, a.get(0)?, a.date(1).unwrap_or(ctx.now()))?))),
    ("autoreview.buildJob", |ctx, a| autoreview::build_job(ctx, &a.get(0)?, a.get(1)?, a.at(2).and_then(date).unwrap_or(ctx.now()))),
    ("autoreview.dispatch", |ctx, _| Ok(json!(autoreview::dispatch(ctx, &|| false)?))),
    ("autoreview.applyResult", |ctx, a| autoreview::apply_result(ctx, &a.get(0)?, &a.get::<String>(1)?)),
    ("autoreview.resettle", |ctx, a| Ok(autoreview::resettle(ctx, &a.get::<String>(0)?)?.into())),
    ("autoreview.confirmDesignation", |ctx, a| autoreview::confirm_designation(ctx, &a.get::<String>(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?)),
    ("autoreview.proverVerified", |ctx, a| autoreview::prover_verified(ctx, &a.get::<String>(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?)),
    ("autoreview.clearDesignation", |ctx, a| autoreview::clear_designation(ctx, &a.get::<String>(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?)),
    // autoReviewStatus(ctx, env?)
    ("autoreview.autoReviewStatus", |ctx, a| {
        let env = |key: &str| a.at(0).and_then(|e| e.get(key)).and_then(Value::as_str).map(str::to_owned);
        autoreview::auto_review_status(ctx, a.at(0).map(|_| &env as &dyn Fn(&str) -> Option<String>))
    }),
];
