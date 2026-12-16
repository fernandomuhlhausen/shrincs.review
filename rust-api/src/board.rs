//! Public board occupancy without the full snapshot, per-task queries or lease identifiers. Mirrors api/src/board.ts.
use crate::{context::Ctx, js, ledger_reads::read_ledger_watermark, task_catalog::Loose, tasks::{LIVE_LEASE_SQL, MERGED_LEASE_SQL, SlotCounts, live_state}, util::{Error, Res, string_array}};
use serde_json::{Value, json};

/// `readPublicBoard`. Only login names identify active holders.
pub fn public_board(ctx: &Ctx) -> Res<Value> {
    let now = ctx.now_iso();
    let rows = ctx.db.all::<(String, String, Loose, i64, i64, i64, String)>(&format!(
        "SELECT t.id, t.base_state, t.slots,
       COUNT(*) FILTER (WHERE l.state = 'active') AS active,
       COUNT(*) FILTER (WHERE l.state = 'fulfilled') AS fulfilled,
       COUNT(*) FILTER (WHERE {MERGED_LEASE_SQL}) AS merged,
       json_group_array(p.login ORDER BY l.slot) FILTER (WHERE l.state = 'active' AND p.login IS NOT NULL) AS logins
     FROM tasks t JOIN (SELECT ? AS now) clock LEFT JOIN leases l ON l.task = t.id AND
       (l.state = 'fulfilled' OR ({LIVE_LEASE_SQL}))
     LEFT JOIN people p ON p.id = l.holder
     GROUP BY t.id ORDER BY t.id"), [&now])?;
    let tasks = rows.into_iter().map(|(id, base_state, slots, active, fulfilled, merged, logins)| {
        let state = live_state(ctx, &id, &base_state, slots.slots(), Some(SlotCounts { active, fulfilled }), Some(merged))?;
        let holders = string_array(js::parse(&logins).as_ref()).ok_or_else(|| Error::Internal(format!("board: logins of {id}")))?;
        Ok(json!({ "id": id, "state": state, "slots": slots.to_json(), "active": active, "fulfilled": fulfilled, "holders": holders }))
    }).collect::<Res<Vec<Value>>>()?;
    let (count, max_seq) = read_ledger_watermark(ctx)?;
    Ok(json!({ "schema": "shrincs-board/1", "generated_at": now, "ledger_entry_count": count, "ledger_max_seq": max_seq, "tasks": tasks }))
}
