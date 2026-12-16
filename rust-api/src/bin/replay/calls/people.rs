//! Direct calls of api/src/people.ts.
use super::{Call, or_undefined};
use serde_json::{Value, json};
use shrincs_api::{js, people::{self, PersonRow}, util::{Object, Res}};

pub const CALLS: &[Call] = &[
    ("people.personRow", |ctx, a| Ok(or_undefined(people::person_row(ctx, a.get(0)?)?))),
    ("people.requirePerson", |ctx, a| Ok(json!(people::require_person(ctx, a.get(0)?)?))),
    ("people.isMaintainer", |ctx, a| Ok(people::is_maintainer(ctx, a.get(0)?).into())),
    ("people.isBadge", |ctx, a| Ok(people::is_badge(ctx, a.get(0)?).into())),
    ("people.isConflicted", |ctx, a| Ok(people::is_conflicted(ctx, &a.get(0)?)?.into())),
    ("people.isImplementerId", |ctx, a| Ok(people::is_implementer_id(ctx, a.get(0)?)?.into())),
    ("people.entryBar", |ctx, a| {
        let inputs = people::entry_bar(ctx, &a.get(0)?, a.date(1).unwrap());
        Ok(json!({ "meets": inputs["entry_bar_met"], "inputs": inputs }))
    }),
    ("people.projectInputs", |ctx, a| Ok(people::project_inputs(ctx, a.get(0)?, a.date(1).unwrap())?.to_object().into())),
    ("people.computeTier", |ctx, a| Ok(people::compute_tier(ctx, a.get(0)?, &a.get(1)?).into())),
    ("people.refreshTier", |ctx, a| {
        let t = people::refresh_tier(ctx, a.get(0)?, a.get::<Option<Object>>(1)?, &a.get::<Option<String>>(2)?.unwrap_or("system".into()))?;
        Ok(json!({ "prior": t.prior, "tier": t.tier, "inputs": t.inputs }))
    }),
    ("people.refreshAllTiers", |ctx, a| Ok(people::refresh_all_tiers(ctx, &a.get::<String>(0)?)?.into())),
    ("people.tierSource", |ctx, a| Ok(people::tier_source(ctx, &a.get(0)?).into())),
    ("people.effectiveTier", |ctx, a| Ok(people::effective_tier(ctx, &a.get(0)?).into())),
    ("people.limitsKey", |ctx, a| Ok(people::limits_key(ctx, &a.get(0)?).into())),
    ("people.probation", |ctx, a| {
        let until = people::probation(ctx, &a.get(0)?)?;
        Ok(json!({ "on": until.is_some(), "until": until }))
    }),
    ("people.onProbation", |ctx, a| Ok(people::on_probation(ctx, &a.get(0)?)?.into())),
    ("people.limits", |ctx, a| Ok(people::limits(ctx, &a.get(0)?, a.at(1).and_then(|o| o.get("onProbation")?.as_bool()))?.to_json())),
    ("people.throughput", |ctx, a| {
        let option = |k: &str| a.at(1).and_then(|o| o.get(k)?.as_bool());
        Ok(shrincs_api::throughput::throughput(ctx, &a.get(0)?, option("suppressEarned") == Some(true), option("onProbation"))?.to_json())
    }),
    ("people.newAccountAllowance", |ctx, a| Ok(or_undefined(people::new_account_allowance(ctx, &a.get(0)?, a.at(1).and_then(Value::as_bool))?.map(|n| {
        json!({ "total": js::num(n.total), "used": js::num(n.used), "under_days": js::num(n.under_days) })
    })))),
    ("people.upsertFromViewer", |ctx, a| upsert(ctx, &a.get(0)?)),
    ("people.publicPerson", |ctx, a| people::public_person(ctx, &a.get(0)?)),
    ("people.publicImplementer", |ctx, a| people::public_implementer(ctx, a.get(0)?)),
];

fn upsert(ctx: &shrincs_api::context::Ctx, v: &shrincs_api::github::Viewer) -> Res<Value> {
    let created = people::upsert_from_viewer(ctx, v)?;
    let person: PersonRow = people::require_person(ctx, v.database_id)?;
    Ok(json!({ "person": person, "created": created }))
}
