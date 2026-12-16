//! Direct calls of api/src/replenish.ts.
use super::{Args, Call, undefined};
use serde_json::{Value, json};
use shrincs_api::{checker::replenish::replenish_policy, context::Ctx, replenish::{self, LeaseLite, SourcingLease}, tasks::TaskRow, util::{Error, Object, Res}};

/// A `SourcingLease` argument. Its `pol` was made from the policy in force, so it is made again from that.
fn sourcing_lease(ctx: &Ctx, a: &Args, i: usize) -> Res<SourcingLease> {
    let o: Object = a.get(i)?;
    let part = |k: &str| o.get(k).cloned().unwrap_or_default();
    let bad = |e: serde_json::Error| Error::Internal(format!("argument {i}: {e}"));
    let (lease, task): (LeaseLite, TaskRow) = (serde_json::from_value(part("lease")).map_err(bad)?, serde_json::from_value(part("task")).map_err(bad)?);
    Ok(SourcingLease { lease, task, area: part("area").as_str().unwrap_or("").to_owned(), pol: replenish_policy(&ctx.policy) })
}

pub const CALLS: &[Call] = &[
    ("replenish.sourcingProgress", |ctx, a| Ok(json!(replenish::sourcing_progress(ctx, &a.get::<String>(0)?)?))),
    ("replenish.sourcingRefusal", |ctx, a| Ok(json!(replenish::sourcing_refusal(ctx, a.get(0)?, &a.get(1)?)?))),
    ("replenish.sourcedUnderTask", |ctx, a| Ok(replenish::sourced_under_task(ctx, &a.get::<String>(0)?)?.into())),
    ("replenish.sourcedUnderLease", |ctx, a| Ok(replenish::sourced_under_lease(ctx, &a.get::<String>(0)?)?.into())),
    ("replenish.issuableQuestions", |ctx, a| Ok(replenish::issuable_questions(ctx, a.get::<Option<i64>>(0)?.unwrap_or(i64::MAX))?.into())),
    ("replenish.rankedAreas", |ctx, _| Ok(json!(replenish::ranked_areas(ctx)?))),
    ("replenish.replenish", |ctx, a| {
        let force = a.at(1).and_then(|o| o.get("force")) == Some(&Value::Bool(true));
        Ok(json!(replenish::replenish(ctx, &a.get::<String>(0)?, force)?))
    }),
    ("replenish.replenishDigests", |ctx, a| Ok(json!(replenish::replenish_digests(ctx, &a.get::<String>(0)?)?))),
    ("replenish.restoreSourcingTask", |ctx, a| replenish::restore_sourcing_task(ctx, &a.get::<String>(0)?, &a.get(1)?).map(undefined)),
    ("replenish.settleSourcingPay", |ctx, a| Ok(replenish::settle_sourcing_pay(ctx, &a.get::<String>(0)?)?.into())),
    ("replenish.sourcedDuplicateOf", |ctx, a| Ok(json!(replenish::sourced_duplicate_of(ctx, &a.get::<String>(0)?, &a.get::<String>(1)?)?))),
    ("replenish.sourcingLeaseFor", |ctx, a| {
        let src = replenish::sourcing_lease_for(ctx, a.get(0)?, a.at(1).unwrap_or(&Value::Null))?;
        Ok(json!({ "lease": src.lease, "task": src.task, "area": src.area, "pol": src.pol }))
    }),
    ("replenish.afterSourcedQuestion", |ctx, a| replenish::after_sourced_question(ctx, &sourcing_lease(ctx, a, 0)?, &a.get::<String>(1)?)),
    ("replenish.sourcingDone", |ctx, a| replenish::sourcing_done(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?)),
];
