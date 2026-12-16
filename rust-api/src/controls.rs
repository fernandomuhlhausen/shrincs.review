//! Maintainer controls: pauses (global/kind/task), mode (REQ-1312), caps, tier overrides, clusters. Mirrors api/src/controls.ts.
use crate::{context::Ctx, js, util::{Object, Res, numbers, parse_json, parse_object}};
use rusqlite::params;
use serde_json::Value;
use std::collections::HashSet;

crate::row! {
    struct Stored { scope: String, value: String, reason: String, by: String, at: String }
}
pub struct ControlRow {
    pub scope: String,
    pub value: Object,
    pub reason: String,
    pub by: String,
    pub at: String,
}

pub fn get_control(ctx: &Ctx, scope: &str) -> Res<Option<ControlRow>> {
    let r = ctx.db.get::<Stored>("SELECT * FROM controls WHERE scope = ?", [scope])?;
    Ok(r.map(|r| ControlRow { scope: r.scope, value: parse_object(&r.value), reason: r.reason, by: r.by, at: r.at }))
}

pub fn set_control(ctx: &Ctx, scope: &str, value: &Value, reason: &str, by: &str) -> Res {
    ctx.db.run(
        "INSERT INTO controls (scope, value, reason, by, at) VALUES (?, ?, ?, ?, ?)
        ON CONFLICT(scope) DO UPDATE SET value = excluded.value, reason = excluded.reason, by = excluded.by, at = excluded.at",
        params![scope, js::stringify(value), reason, by, ctx.now_iso()],
    ).map(drop)
}

pub fn delete_control(ctx: &Ctx, scope: &str) -> Res {
    ctx.db.run("DELETE FROM controls WHERE scope = ?", [scope]).map(drop)
}

/// "normal" | "paused" | "degraded-no-leases"
pub fn mode(ctx: &Ctx) -> Res<String> {
    if get_control(ctx, "pause:global")?.is_some() {
        return Ok("paused".into());
    }
    let m = get_control(ctx, "mode")?;
    Ok(m.and_then(|m| m.value.get("mode")?.as_str().map(str::to_owned)).unwrap_or_else(|| "normal".into()))
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Pause {
    pub scope: String,
    pub reason: String,
    pub since: String,
}
pub fn pauses(ctx: &Ctx) -> Res<Vec<Pause>> {
    let rows = ctx.db.all::<(String, String, String)>("SELECT scope, reason, at FROM controls WHERE scope LIKE 'pause:%' ORDER BY scope", [])?;
    Ok(rows.into_iter().map(|(scope, reason, since)| Pause { scope: scope["pause:".len()..].to_owned(), reason, since }).collect())
}

pub fn is_paused(ctx: &Ctx, kind: &str, task: &str) -> Res<bool> {
    Ok(get_control(ctx, "pause:global")?.is_some() || get_control(ctx, &format!("pause:kind:{kind}"))?.is_some() || get_control(ctx, &format!("pause:task:{task}"))?.is_some())
}

/// Bulk pause snapshot for hot loops (`dispatchable_tasks`), equivalent to calling `is_paused` per task.
#[derive(Default)]
pub struct PausedScopes {
    pub global: bool,
    pub kinds: HashSet<String>,
    pub tasks: HashSet<String>,
}
pub fn paused_scopes(ctx: &Ctx) -> Res<PausedScopes> {
    let mut out = PausedScopes::default();
    for scope in ctx.db.all::<String>("SELECT scope FROM controls WHERE scope LIKE 'pause:%'", [])? {
        if scope == "pause:global" {
            out.global = true;
        } else if let Some(k) = scope.strip_prefix("pause:kind:") {
            out.kinds.insert(k.to_owned());
        } else if let Some(t) = scope.strip_prefix("pause:task:") {
            out.tasks.insert(t.to_owned());
        }
    }
    Ok(out)
}

/// Flagged clusters: the person IDs of each.
pub fn clusters(ctx: &Ctx) -> Res<Vec<Vec<i64>>> {
    let rows = ctx.db.all::<String>("SELECT value FROM controls WHERE scope LIKE 'cluster:%'", [])?;
    Ok(rows.iter().map(|v| numbers(parse_json(Some(v)).get("members"))).collect())
}
