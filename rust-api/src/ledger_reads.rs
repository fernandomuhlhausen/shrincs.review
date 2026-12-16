//! Reads of the points ledger. Mirrors api/src/ledger-reads.ts.
use crate::{checker::ledger_reasons::explain_ledger_entry, context::Ctx, js, util::{Res, parse_json}};
use serde_json::{Value, json};
use std::collections::HashMap;

crate::row! {
    struct LedgerRow {
        seq: i64, person: i64, centipoints: f64, event: String, subject: String, policy_version: String, at: String, agent: Option<String>, reverses: Option<i64>,
    }
}

/// Entries in sequence order, including reversals and their derived explanations: the whole ledger for the snapshot, or the
/// entries of one person.
pub fn read_ledger_entries(ctx: &Ctx, person: Option<i64>) -> Res<Vec<Value>> {
    let rows = match person {
        None => ctx.db.all::<LedgerRow>("SELECT * FROM ledger ORDER BY seq", [])?,
        Some(person) => ctx.db.all::<LedgerRow>("SELECT * FROM ledger WHERE person = ? ORDER BY seq", [person])?,
    };
    let events: HashMap<i64, &str> = rows.iter().map(|r| (r.seq, r.event.as_str())).collect();
    Ok(rows.iter().map(|r| {
        let mut v = json!({
            "seq": r.seq, "person": r.person, "centipoints": js::num(r.centipoints), "event": r.event, "subject": r.subject, "policy_version": r.policy_version,
            "at": r.at, "agent": parse_json(r.agent.as_deref()), "reverses": r.reverses,
        });
        if let Some((code, note)) = explain_ledger_entry(&r.event, r.reverses, |seq| events.get(&seq).copied()) {
            v["reason_code"] = code.into();
            v["note"] = note.into();
        }
        v
    }).collect())
}

/// `{ ledger_entry_count, ledger_max_seq }`: the watermark that public snapshots and authenticated ledger reads share, to
/// compare how fresh they are.
pub fn read_ledger_watermark(ctx: &Ctx) -> Res<(i64, Option<i64>)> {
    Ok(ctx.db.get::<(i64, Option<i64>)>("SELECT COUNT(*) AS ledger_entry_count, MAX(seq) AS ledger_max_seq FROM ledger", [])?.unwrap_or_default())
}
