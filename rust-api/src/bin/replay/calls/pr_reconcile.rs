//! Direct calls of api/src/pr-reconcile.ts.
use super::Call;
use serde_json::{Value, json};
use shrincs_api::pr_reconcile::{self, CheckedAt};
use std::collections::BTreeMap;

/// A `Map` of times by pull request.
fn checked_at(v: Option<&Value>) -> CheckedAt {
    let entries = v.and_then(|m| m.get("entries")).cloned().unwrap_or(json!([]));
    serde_json::from_value::<Vec<(i64, i64)>>(entries).expect("a map of times").into_iter().collect()
}

pub const CALLS: &[Call] = &[
    // Not in the recorded tests, which pass a reader: oracle/diff/events.fuzz.ts calls it as reconcilePrs(ctx, checked).
    ("pr-reconcile.reconcilePrs", |ctx, a| {
        let mut checked = checked_at(a.at(0));
        let result = pr_reconcile::reconcile_prs(ctx, &mut checked, &|| false, &|_| {})?;
        // TypeScript's map keeps the order of insertion, which nothing reads.
        let ours: BTreeMap<i64, i64> = checked.into_iter().collect();
        Ok(json!({ "result": result, "checked": ours }))
    }),
    // reconcileCandidates(ctx, checked: Map, limit?)
    ("pr-reconcile.reconcileCandidates", |ctx, a| {
        Ok(json!(pr_reconcile::reconcile_candidates(ctx, &checked_at(a.at(0)), a.get::<Option<usize>>(1)?.unwrap_or(pr_reconcile::BATCH))?))
    }),
];
