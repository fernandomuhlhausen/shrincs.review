//! Direct calls of api/src/graveyard-mission.ts.
use super::{Call, map, undefined};
use serde_json::{Value, json};
use shrincs_api::{checker::{derive::FindingOutcome, points::PointsPolicy}, graveyard_mission as mission};

pub const CALLS: &[Call] = &[
    ("graveyard-mission.requireSchnitzel", |ctx, a| mission::require_schnitzel(ctx, a.get(0)?, &a.get::<Option<String>>(1)?.unwrap_or_else(|| "schnitzel-check".into())).map(undefined)),
    ("graveyard-mission.enrollGraveyardMission", |ctx, a| Ok(mission::enroll_graveyard_mission(ctx, a.repo(ctx, 0).as_deref())?.into())),
    ("graveyard-mission.sweepExpiredMissionLeases", |ctx, a| {
        Ok(mission::sweep_expired_mission_leases(ctx, &a.get::<Option<String>>(0)?.unwrap_or_else(|| "mission-sweep".into()))?.into())
    }),
    ("graveyard-mission.graveyardMissionStatus", |ctx, a| mission::graveyard_mission_status(ctx, a.get(0)?, &a.get::<String>(1)?)),
    ("graveyard-mission.claimMissionBatch", |ctx, a| mission::claim_mission_batch(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("graveyard-mission.heartbeatMissionBatch", |ctx, a| mission::heartbeat_mission_batch(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("graveyard-mission.releaseMissionBatch", |ctx, a| mission::release_mission_batch(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("graveyard-mission.submitMissionVerdicts", |ctx, a| mission::submit_mission_verdicts(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("graveyard-mission.verifyMisalignment", |ctx, a| mission::verify_misalignment(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get(2)?, &a.get::<String>(3)?)),
    ("graveyard-mission.promotedMisalignmentDesignations", |ctx, _| Ok(map(mission::promoted_misalignment_designations(ctx)?))),
    ("graveyard-mission.misalignmentFindingOriginCredit", |ctx, a| {
        let (repo, outcomes, pp) = (a.repo(ctx, 0).expect("repo"), a.get::<Vec<FindingOutcome>>(1)?, a.get::<PointsPolicy>(2)?);
        Ok(json!(mission::misalignment_finding_origin_credit(ctx, &repo, &outcomes, &pp)?))
    }),
    ("graveyard-mission.misalignmentOriginBonusDrafts", |ctx, a| {
        Ok(json!(mission::misalignment_origin_bonus_drafts(ctx, &a.repo(ctx, 0).expect("repo"), &a.get::<PointsPolicy>(1)?)?))
    }),
    ("graveyard-mission.settleMisalignmentRepoDeliverables", |ctx, a| {
        mission::settle_misalignment_repo_deliverables(ctx, &a.repo(ctx, 0).expect("repo"), &a.get::<String>(1)?, &a.get::<String>(2)?).map(undefined)
    }),
    ("graveyard-mission.recordMisalignmentGuardrailRelease", |ctx, a| mission::record_misalignment_guardrail_release(ctx, &a.get(0)?, &a.get::<String>(1)?).map(undefined)),
    // restoreMisalignmentSlotsForClosedPrs(ctx, { pr?, requestId, actor, db?, now? })
    ("graveyard-mission.restoreMisalignmentSlotsForClosedPrs", |ctx, a| {
        let text = |k: &str| a.at(0).and_then(|o| o.get(k)).and_then(Value::as_str).unwrap_or("");
        let pr = a.at(0).and_then(|o| o.get("pr")).and_then(Value::as_i64);
        let now = a.at(0).and_then(|o| o.pointer("/now/value")).and_then(Value::as_i64).unwrap_or_else(|| ctx.now());
        Ok(json!(mission::restore_misalignment_slots_for_closed_prs(ctx, pr, text("requestId"), text("actor"), now)?))
    }),
    ("graveyard-mission.restoreMisalignmentTask", |ctx, a| mission::restore_misalignment_task(ctx, &a.get::<String>(0)?, &a.get(1)?).map(undefined)),
    ("graveyard-mission.replayGraveyardMissionAudit", |ctx, a| Ok(mission::replay_graveyard_mission_audit(ctx, &a.get(0)?)?.into())),
    ("graveyard-mission.listMisalignmentsPublic", |ctx, a| mission::list_misalignments_public(ctx, a.at(0).and_then(Value::as_str))),
    ("graveyard-mission.misalignmentDetailPublic", |ctx, a| mission::misalignment_detail_public(ctx, &a.get::<String>(0)?)),
];
