//! Direct calls of api/src/ops.ts whose functions are in src/ops_community.rs.
use super::Call;
use serde_json::Value;
use shrincs_api::ops_community;

pub const CALLS: &[Call] = &[
    ("ops.report", |ctx, a| ops_community::report(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get(2)?, &a.get::<String>(3)?)),
    ("ops.confirmHuman", |ctx, a| ops_community::confirm_human(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?)),
    ("ops.acceptAnswer", |ctx, a| ops_community::accept_answer(ctx, a.get(0)?, a.at(1).and_then(Value::as_f64).unwrap_or(f64::NAN), &a.get(2)?, &a.get::<String>(3)?)),
];
