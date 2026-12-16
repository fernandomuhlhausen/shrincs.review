//! Direct calls of api/src/window.ts.
use super::{Call, or_undefined};
use serde_json::{Value, json};
use shrincs_api::window;

pub const CALLS: &[Call] = &[
    ("window.refillWindow", |ctx, a| {
        let force = a.at(1).and_then(|o| o.get("force")) == Some(&Value::Bool(true));
        Ok(json!(window::refill_window(ctx, &a.get::<String>(0)?, force)?))
    }),
    ("window.windowOnOffer", |ctx, _| Ok(window::window_on_offer(ctx, &window::task_window(ctx))?.into())),
    ("window.backlogCount", |ctx, a| Ok(window::backlog_count(ctx, &a.get::<Option<Vec<String>>>(0)?.unwrap_or_default())?.into())),
    ("window.windowStatus", |ctx, _| Ok(or_undefined(window::window_status(ctx)?))),
    ("window.replayWindow", |ctx, a| Ok(window::replay_window(ctx, &a.get(0)?)?.into())),
    ("window.replayPlacement", |ctx, a| Ok(window::replay_placement(ctx, &a.get(0)?)?.into())),
];
