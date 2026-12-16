//! Direct calls of api/src/controls.ts.
use super::{Call, set, undefined};
use serde_json::json;
use shrincs_api::controls;

pub const CALLS: &[Call] = &[
    ("controls.getControl", |ctx, a| {
        let c = controls::get_control(ctx, &a.get::<String>(0)?)?;
        Ok(json!(c.map(|c| json!({ "scope": c.scope, "value": c.value, "reason": c.reason, "by": c.by, "at": c.at }))))
    }),
    ("controls.setControl", |ctx, a| controls::set_control(ctx, &a.get::<String>(0)?, &a.get(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?).map(undefined)),
    ("controls.deleteControl", |ctx, a| controls::delete_control(ctx, &a.get::<String>(0)?).map(undefined)),
    ("controls.mode", |ctx, _| Ok(controls::mode(ctx)?.into())),
    ("controls.pauses", |ctx, _| Ok(controls::pauses(ctx)?.into_iter().map(|p| json!({ "scope": p.scope, "reason": p.reason, "since": p.since })).collect())),
    ("controls.isPaused", |ctx, a| Ok(controls::is_paused(ctx, &a.get::<String>(0)?, &a.get::<String>(1)?)?.into())),
    ("controls.pausedScopes", |ctx, _| {
        let p = controls::paused_scopes(ctx)?;
        Ok(json!({ "global": p.global, "kinds": set(p.kinds), "tasks": set(p.tasks) }))
    }),
    ("controls.clusters", |ctx, _| Ok(json!(controls::clusters(ctx)?))),
];
