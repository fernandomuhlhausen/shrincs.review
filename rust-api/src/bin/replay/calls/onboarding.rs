//! Direct calls of api/src/onboarding.ts.
use super::Call;
use shrincs_api::{js, onboarding};

pub const CALLS: &[Call] = &[
    ("onboarding.standing", |ctx, a| Ok(onboarding::standing(ctx, &a.get(0)?)?.into())),
    ("onboarding.maxRechecksPerDay", |ctx, _| Ok(js::num(onboarding::max_rechecks_per_day(ctx)))),
];
