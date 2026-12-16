//! Functions a test calls directly, by their name in the trace: "file.name". One table per TypeScript file. A function that
//! is in no table counts as not ported. See "Adding a direct call" in PORTING.md.
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use shrincs_api::{checker::model::RepoContent, context::Ctx, js::Ms, util::{Error, Res}};
use std::sync::Arc;

mod auth;
mod autoreview;
mod board;
mod bugreport;
mod controls;
mod graveyard_mission;
mod guardrail;
mod implementers;
mod internal;
mod issue_map;
mod leases;
mod mcp_corpus;
mod mcp_tools;
mod mcp_views;
mod onboarding;
mod ops;
mod ops_community;
mod people;
mod pr_reconcile;
mod questions;
mod replenish;
mod settle;
mod snapshot;
mod task_catalog;
mod tasks;
mod throughput;
mod window;

/// The name in the trace, and how to call the Rust function: it decodes the arguments and encodes the result.
pub type Call = (&'static str, fn(&Ctx, &Args) -> Res<Value>);

const TABLES: &[&[Call]] = &[
    auth::CALLS,
    autoreview::CALLS,
    board::CALLS,
    bugreport::CALLS,
    controls::CALLS,
    graveyard_mission::CALLS,
    guardrail::CALLS,
    implementers::CALLS,
    internal::CALLS,
    issue_map::CALLS,
    leases::CALLS,
    mcp_corpus::CALLS,
    mcp_tools::CALLS,
    mcp_views::CALLS,
    onboarding::CALLS,
    ops::CALLS,
    ops_community::CALLS,
    people::CALLS,
    pr_reconcile::CALLS,
    questions::CALLS,
    replenish::CALLS,
    settle::CALLS,
    snapshot::CALLS,
    task_catalog::CALLS,
    tasks::CALLS,
    throughput::CALLS,
    window::CALLS,
];

/// Calls `name`, as the test did.
pub fn run(ctx: &Ctx, name: &str, args: &[Value]) -> Res<Value> {
    match TABLES.iter().flat_map(|t| t.iter()).find(|c| c.0 == name) {
        Some((_, f)) => f(ctx, &Args(args)),
        // The name lives as long as the process: there are about 200 of them.
        None => Err(Error::NotPorted(String::leak(name.to_owned()))),
    }
}

/// The arguments after `ctx`. `{"$": ...}` marks what JSON cannot hold.
pub struct Args<'a>(&'a [Value]);

/// The kind of a marked value: "undefined", "date", "map", "set", "number" or "ctx.repo".
fn mark(v: &Value) -> Option<&str> {
    v.get("$")?.as_str()
}

impl Args<'_> {
    /// Argument `i`; None when it is absent or `undefined`.
    pub fn at(&self, i: usize) -> Option<&Value> {
        self.0.get(i).filter(|v| mark(v) != Some("undefined"))
    }
    /// Argument `i` as any type that can be read from JSON: `i64`, `String`, `Object`, a struct made with `row!`.
    /// With `Option<T>`, absent and null are None.
    pub fn get<T: DeserializeOwned>(&self, i: usize) -> Res<T> {
        let v = self.at(i).cloned().unwrap_or(Value::Null);
        serde_json::from_value(v).map_err(|e| Error::Internal(format!("argument {i}: {e}")))
    }
    /// A `Date` argument; None when it is absent.
    pub fn date(&self, i: usize) -> Option<Ms> {
        date(self.at(i)?)
    }
    /// A `RepoContent` argument (`importRepo`, part 5). None for null; an absent one is the app's own, as the default `= ctx.repo`.
    #[allow(dead_code)]
    pub fn repo(&self, ctx: &Ctx, i: usize) -> Option<Arc<RepoContent>> {
        match self.at(i) {
            None => ctx.repo.clone(),
            Some(v) if mark(v) == Some("ctx.repo") => ctx.repo.clone(),
            Some(v) => crate::read_repo(v.clone()),
        }
    }
}

/// A `Date` inside an argument.
pub fn date(v: &Value) -> Option<Ms> {
    v.get("value").filter(|_| mark(v) == Some("date"))?.as_i64()
}

// ---- results -----------------------------------------------------------------------------------------------------------

/// A function that returns nothing.
pub fn undefined<T>(_: T) -> Value {
    json!({ "$": "undefined" })
}
/// `T | undefined`. For `T | null` use `json!` alone.
pub fn or_undefined<T: serde::Serialize>(v: Option<T>) -> Value {
    v.map_or_else(|| undefined(()), |v| json!(v))
}
/// A `Set`, in insertion order.
pub fn set<T: serde::Serialize>(values: impl IntoIterator<Item = T>) -> Value {
    json!({ "$": "set", "values": values.into_iter().map(|v| json!(v)).collect::<Vec<_>>() })
}
/// A `Map`, in insertion order.
pub fn map<K: serde::Serialize, V: serde::Serialize>(entries: impl IntoIterator<Item = (K, V)>) -> Value {
    json!({ "$": "map", "entries": entries.into_iter().map(|e| json!(e)).collect::<Vec<_>>() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name in two tables would hide one of them; a name in the wrong table would be looked for in vain.
    #[test]
    fn names() {
        let mut seen = std::collections::HashSet::new();
        for t in TABLES {
            let file = |c: &Call| c.0.split_once('.').unwrap().0;
            assert!(t.iter().all(|c| seen.insert(c.0) && file(c) == file(&t[0])));
        }
    }
}
