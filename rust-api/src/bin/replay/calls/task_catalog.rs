//! Direct calls of api/src/tasks.ts whose functions are in src/task_catalog.rs.
use super::Call;
use serde_json::{Value, json};
use shrincs_api::task_catalog;

pub const CALLS: &[Call] = &[
    ("tasks.taskPublic", |ctx, a| Ok(task_catalog::task_public(ctx, &a.get(0)?)?.into())),
    ("tasks.allTasksPublic", |ctx, a| Ok(json!(task_catalog::all_tasks_public(ctx, a.at(0).and_then(|o| o.get("backlog")) != Some(&Value::Bool(false)))?))),
];
