//! Direct calls of api/src/guardrail.ts.
use super::{Call, set};
use shrincs_api::guardrail;

pub const CALLS: &[Call] = &[
    ("guardrail.guardrailHeldTaskIds", |ctx, _| Ok(set(guardrail::guardrail_held_task_ids(ctx)?))),
    ("guardrail.isGuardrailHeld", |ctx, a| Ok(guardrail::is_guardrail_held(ctx, &a.get::<String>(0)?)?.into())),
    ("guardrail.guardrailHeldTasks", |ctx, _| Ok(guardrail::guardrail_held_tasks(ctx)?.into())),
    ("guardrail.settleGuardrailRelease", |ctx, a| Ok(guardrail::settle_guardrail_release(ctx, &a.get(0)?, &a.get::<String>(1)?)?.to_json())),
    ("guardrail.guardrailStats", |ctx, _| guardrail::guardrail_stats(ctx)),
];
