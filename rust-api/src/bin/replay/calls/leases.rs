//! Direct calls of api/src/leases.ts.
use super::{Call, undefined};
use serde_json::{Value, json};
use shrincs_api::{js, leases, tasks::{self, TaskRow}};

pub const CALLS: &[Call] = &[
    ("leases.leasePublic", |ctx, a| Ok(leases::lease_public(ctx, &a.get(0)?, a.get::<Option<String>>(1)?.as_deref())?.into())),
    ("leases.hasActiveLeaseRoom", |ctx, a| Ok(leases::has_active_lease_room(ctx, a.get(0)?)?.into())),
    ("leases.attention", |ctx, a| {
        let advisory = a.at(1).and_then(|o| o.get("advisory")) != Some(&Value::Bool(false));
        leases::attention(ctx, a.get(0)?, advisory)
    }),
    ("leases.otherAnswerWarning", |ctx, a| Ok(json!(leases::other_answer_warning(ctx, &a.get(0)?, &a.get(1)?)?.map(|w| w.to_json())))),
    ("leases.isDirected", |ctx, a| {
        let t: TaskRow = a.get(0)?;
        Ok(leases::is_directed(ctx, Some(t.id.as_str()).filter(|i| !i.is_empty()), &t.kind, t.priority)?.into())
    }),
    ("leases.reviewDebt", |ctx, a| Ok(js::num(leases::review_debt(ctx, &a.get(0)?)?))),
    // eligibleFor(ctx, p, t, cap, { probation, conflicted, preload? })
    ("leases.eligibleFor", |ctx, a| {
        let (p, t): (shrincs_api::people::PersonRow, TaskRow) = (a.get(0)?, a.get(1)?);
        let on = |k: &str| a.at(3).and_then(|o| o.get(k)) == Some(&Value::Bool(true));
        let why = leases::ineligible(ctx, &p, &t, &a.get(2)?, on("probation"), on("conflicted"), &leases::preload_eligibility(ctx, p.id)?)?;
        Ok(why.map_or_else(|| json!({ "ok": true }), |reason| json!({ "ok": false, "reason": reason })))
    }),
    ("leases.nextTask", |ctx, a| leases::next_task(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("leases.claimTask", |ctx, a| leases::claim_task(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("leases.issueLease", |ctx, a| Ok(json!(leases::issue_lease(ctx, &a.get(0)?, &a.get::<TaskRow>(1)?.id, &a.get(2)?, &a.get::<String>(3)?)?))),
    ("leases.workPacket", |ctx, a| leases::work_packet(ctx, &a.get(0)?)),
    ("leases.reserveTask", |ctx, a| leases::reserve_task(ctx, a.get(0)?, &a.get(1)?)),
    ("leases.confirmReservation", |ctx, a| leases::confirm_reservation(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("leases.cancelReservation", |ctx, a| leases::cancel_reservation(ctx, a.get(0)?, &a.get::<String>(1)?)),
    ("leases.duplicateWithheld", |ctx, a| {
        Ok(json!(leases::duplicate_withheld(ctx, &a.get(0)?)?.map(|d| json!({ "kind": d.kind, "otherId": d.other_id }))))
    }),
    ("leases.heartbeat", |ctx, a| leases::heartbeat(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get(2)?, &a.get::<String>(3)?)),
    ("leases.extend", |ctx, a| leases::extend(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get(2)?, &a.get::<String>(3)?)),
    ("leases.postNote", |ctx, a| leases::post_note(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get(2)?, &a.get::<String>(3)?)),
    ("leases.release", |ctx, a| leases::release(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get(2)?, &a.get::<String>(3)?)),
    ("leases.reserveIds", |ctx, a| leases::reserve_ids(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("leases.linkSubmission", |ctx, a| leases::link_submission(ctx, &a.get::<String>(0)?, &a.get(1)?, &a.get(2)?, &a.get::<String>(3)?)),
    ("leases.voidForeignSubmissions", |ctx, a| Ok(json!(leases::void_foreign_submissions(ctx, a.get(0)?, a.get(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?)?))),
    ("leases.settleLease", |ctx, a| Ok(undefined(leases::settle_lease(ctx, &a.get::<String>(0)?, a.date(1).unwrap_or_else(|| ctx.now()), a.get::<Option<String>>(2)?.as_deref())?))),
    ("leases.sweep", |ctx, a| Ok(json!(leases::sweep(ctx, a.date(0).unwrap_or_else(|| ctx.now()), a.get::<Option<String>>(1)?.as_deref())?))),
    ("leases.sweepIfStale", |ctx, _| Ok(undefined(leases::sweep_if_stale(ctx)?))),
    ("leases.applyWorkerOutageGrace", |ctx, a| Ok(leases::apply_worker_outage_grace(ctx, a.date(0).unwrap_or_else(|| ctx.now()))?.into())),
    ("leases.peekFirstTask", |ctx, a| Ok(json!(leases::peek_first_task(ctx, &a.get(0)?)?.map(|t| {
        json!({ "id": t.id, "kind": t.kind, "title": tasks::task_display_title(&t), "synthetic": t.synthetic == 1 })
    })))),
];
