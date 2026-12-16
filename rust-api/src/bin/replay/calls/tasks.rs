//! Direct calls of api/src/tasks.ts.
use super::{Call, map, or_undefined, set, undefined};
use serde_json::{Value, json};
use shrincs_api::{tasks::{self, SlotCounts, TaskRow}, util::Object};

fn counts(c: SlotCounts) -> Value {
    json!({ "active": c.active, "fulfilled": c.fulfilled })
}

pub const CALLS: &[Call] = &[
    // An absent `repo` is loaded from `ctx.repoRoot`; it is not `ctx.repo`, as elsewhere.
    ("tasks.importRepo", |ctx, a| {
        let repo = a.at(2).and_then(|_| a.repo(ctx, 2));
        let settle = a.at(3).and_then(|o| o.get("settle")) != Some(&Value::Bool(false));
        let actor = a.get::<Option<String>>(1)?.unwrap_or_else(|| "system:import".into());
        Ok(json!(tasks::import_repo(ctx, &a.get::<String>(0)?, &actor, repo, settle)?))
    }),
    ("tasks.nextId", |ctx, a| Ok(tasks::next_id(ctx, &a.get::<String>(0)?)?.into())),
    ("tasks.bumpCounter", |ctx, a| tasks::bump_counter(ctx, &a.get::<String>(0)?, a.get(1)?).map(undefined)),
    ("tasks.repairTaskCounters", |ctx, _| tasks::repair_task_counters(ctx).map(undefined)),
    ("tasks.ensureSynthetic", |ctx, a| Ok(tasks::ensure_synthetic(ctx, &a.get(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?)?.into())),
    ("tasks.closedEscalations", |ctx, _| Ok(tasks::closed_escalations(ctx)?.into_iter().map(|(finding, round)| json!({ "finding": finding, "round": round })).collect())),
    ("tasks.recordReviewHistory", |ctx, a| {
        tasks::record_review_history(ctx, a.get(0)?, &a.get::<Vec<i64>>(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?, &a.get::<String>(4)?, a.get(5)?).map(undefined)
    }),
    ("tasks.markMatched", |ctx, a| {
        let reviews = a.get::<Vec<Object>>(2)?;
        let reviews: Vec<_> = reviews.iter().map(|r| (r["reviewer"].as_i64().unwrap(), r.get("verdict").and_then(Value::as_str).map(str::to_owned))).collect();
        tasks::mark_matched(ctx, &a.get::<String>(0)?, a.get::<Option<String>>(1)?.as_deref(), &reviews).map(undefined)
    }),
    ("tasks.taskRow", |ctx, a| Ok(or_undefined(tasks::task_row(ctx, &a.get::<String>(0)?)?))),
    ("tasks.slotCounts", |ctx, a| Ok(counts(tasks::slot_counts(ctx, &a.get::<String>(0)?)?))),
    ("tasks.allSlotCounts", |ctx, _| Ok(map(tasks::all_slot_counts(ctx)?.into_iter().map(|(t, c)| (t, counts(c)))))),
    ("tasks.mergedSlots", |ctx, a| Ok(tasks::merged_slots(ctx, &a.get::<String>(0)?)?.into())),
    ("tasks.liveState", |ctx, a| {
        let (t, given) = (a.get::<TaskRow>(0)?, a.get::<Option<Object>>(1)?);
        let n = |k: &str| given.as_ref().and_then(|g| g.get(k)).and_then(Value::as_i64);
        let counts = given.as_ref().map(|_| SlotCounts { active: n("active").unwrap_or(0), fulfilled: n("fulfilled").unwrap_or(0) });
        Ok(tasks::live_state(ctx, &t.id, &t.base_state, t.slots, counts, n("merged"))?.into())
    }),
    ("tasks.singleAnswerKinds", |ctx, _| Ok(json!(tasks::single_answer_kinds(ctx)))),
    ("tasks.answerOf", |ctx, a| {
        let t: TaskRow = a.get(0)?;
        Ok(json!(tasks::answer_of(ctx, &t.id, &t.kind)?.map(|r| json!({ "records": r.records, "leases": r.leases, "merged_at": r.merged_at }))))
    }),
    ("tasks.hasPendingAnswer", |ctx, a| {
        let t: TaskRow = a.get(0)?;
        Ok(tasks::has_pending_answer(ctx, &t.id, &t.kind)?.into())
    }),
    ("tasks.answeredOrPendingTaskIds", |ctx, _| {
        let s = tasks::answered_or_pending_task_ids(ctx)?;
        Ok(json!({ "answered": set(s.answered.iter().cloned()), "pending": set(s.pending.iter().cloned()) }))
    }),
    ("tasks.withheldSets", |ctx, _| {
        let s = tasks::withheld_sets(ctx, tasks::answered_or_pending_task_ids(ctx)?)?;
        Ok(json!({ "answered": set(s.answered.iter().cloned()), "inReview": set(s.in_review.iter().cloned()), "held": set(s.held), "reserved": set(s.reserved) }))
    }),
    // The test may give only `id` and `kind`; TypeScript then reads the row itself.
    ("tasks.withheld", |ctx, a| {
        let mut t: TaskRow = a.get(0)?;
        if a.at(0).is_some_and(|v| v.get("synthetic").is_none()) && let Some(row) = tasks::task_row(ctx, &t.id)? {
            t = TaskRow { kind: t.kind, ..row };
        }
        let exclude = a.at(1).and_then(|o| o.get("excludeReservationHolder")).and_then(Value::as_i64);
        Ok(json!(tasks::withheld(ctx, &t, exclude)?.map(|w| w.text())))
    }),
];
