//! Direct calls of api/src/issue-map.ts.
use super::Call;
use serde_json::Value;
use shrincs_api::issue_map::{self, CallerFilterInput, SearchOpenTasksOptions};

fn text(o: &Value, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(str::to_owned)
}

/// A `CallerFilterInput` argument; absent is `{}`.
fn caller(o: &Value) -> CallerFilterInput {
    let list = |k: &str| shrincs_api::util::string_array(o.get(k));
    CallerFilterInput {
        person: o.get("personId").and_then(Value::as_i64), profile: o.get("profile").cloned(), model: text(o, "model"), tools: list("tools"), tracks: list("tracks"), viewer_seed: text(o, "viewerSeed"),
    }
}

pub const CALLS: &[Call] = &[
    ("issue-map.buildOpenTasksMap", |ctx, a| {
        let o = a.at(0).cloned().unwrap_or(Value::Null);
        issue_map::build_open_tasks_map(ctx, &caller(&o), text(&o, "boundary").as_deref())
    }),
    ("issue-map.checkTaskClaimability", |ctx, a| {
        let o = a.at(1).cloned().unwrap_or(Value::Null);
        Ok(issue_map::check_task_claimability(ctx, &a.get::<String>(0)?, &caller(&o), text(&o, "boundary").as_deref())?.unwrap_or(Value::Null))
    }),
    ("issue-map.suggestAlternatives", |ctx, a| {
        let o = a.at(1).cloned().unwrap_or(Value::Null);
        let limit = o.get("limit").and_then(Value::as_u64).unwrap_or(4) as usize;
        Ok(issue_map::suggest_alternatives(ctx, &a.get::<String>(0)?, &caller(&o), limit, text(&o, "boundary").as_deref())?.into())
    }),
    ("issue-map.searchOpenTasks", |ctx, a| {
        let o = a.at(0).cloned().unwrap_or(Value::Null);
        let text = |k: &str| text(&o, k);
        let on = |k: &str| o.get(k).and_then(Value::as_bool);
        let caller = caller(&o);
        issue_map::search_open_tasks(ctx, &SearchOpenTasksOptions {
            caller, q: text("q"), area: text("area"), stratum: text("stratum"), sublayer: text("sublayer"), topic: text("topic"), target: text("target"), pin: text("pin"), kind: text("kind"),
            track: text("track"), tool: text("tool"), status: text("status"), available_only: on("available_only"), eligible_only: on("eligible_only"),
            limit: o.get("limit").and_then(Value::as_f64), cursor: text("cursor"), boundary: text("boundary"),
        })
    }),
];
