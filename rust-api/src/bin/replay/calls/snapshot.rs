//! Direct calls of api/src/snapshot.ts.
use super::Call;
use serde_json::{Value, json};
use shrincs_api::{audit::AuditRow, js, ops, snapshot::{self, LeaseSelection}, util::{Error, Object}};
use std::path::PathBuf;

/// Where the files of an export go: never to the directory the test named. The result still names that one.
fn export_dir() -> PathBuf {
    std::env::temp_dir().join(format!("shrincs-replay-export-{}-{:?}", std::process::id(), std::thread::current().id()))
}

pub const CALLS: &[Call] = &[
    ("snapshot.protocolInfo", |ctx, a| Ok(json!(snapshot::protocol_info(ctx, &a.get::<String>(0)?)?))),
    ("snapshot.lastSignedProtocolVersion", |ctx, _| Ok(json!(snapshot::last_signed_protocol_version(ctx)?))),
    ("snapshot.ledgerEntries", |ctx, _| Ok(ops::ledger_entries(ctx)?.into())),
    ("snapshot.statusObject", |ctx, _| snapshot::status_object(ctx)),
    ("snapshot.followUpItems", |ctx, a| Ok(snapshot::follow_up_items(ctx, a.get::<Option<String>>(0)?.as_deref(), a.get::<Option<String>>(1)?.as_deref()).into())),
    ("snapshot.intakeItems", |ctx, _| Ok(snapshot::intake_items(ctx)?.into())),
    ("snapshot.snapshotLeases", |ctx, a| {
        let o = a.get::<Option<Object>>(0)?.unwrap_or_default();
        let text = |k: &str| o.get(k).and_then(Value::as_str);
        Ok(snapshot::read_leases(ctx, match (text("id"), text("graceSince"), text("recentSince")) {
            (Some(id), ..) => LeaseSelection::Id(id),
            (_, Some(at), _) => LeaseSelection::GraceSince(at),
            (.., Some(at)) => LeaseSelection::RecentSince(at),
            _ if o.contains_key("all") => LeaseSelection::All,
            _ => LeaseSelection::Active,
        })?.into())
    }),
    ("snapshot.buildSnapshot", |ctx, a| {
        snapshot::build_snapshot(ctx, a.get::<Option<i64>>(0)?.unwrap_or(500), a.at(1).and_then(|o| o.get("allTasks")) == Some(&Value::Bool(true)))
    }),
    ("snapshot.exportData", |ctx, a| {
        let dir = export_dir();
        let out = snapshot::export_data(ctx, &dir, a.get::<Option<usize>>(1)?.unwrap_or(1000));
        let _ = std::fs::remove_dir_all(&dir);
        let mut out = out?;
        out["manifest"] = format!("{}/api-manifest.json", a.get::<String>(0)?).into();
        Ok(out)
    }),
    ("snapshot.rebuildFromAudit", |ctx, a| {
        let entries = a.get::<Vec<Object>>(0)?.into_iter().map(|mut e| {
            let data = e.get("data").filter(|d| js::truthy(Some(d))).map_or(Value::Null, |d| js::stringify(d).into());
            e.insert("data".into(), data);
            serde_json::from_value(e.into()).map_err(|e| Error::Internal(format!("audit entry: {e}")))
        }).collect::<Result<Vec<AuditRow>, _>>()?;
        Ok(json!({ "ok": true, "replayed": snapshot::rebuild_from_audit(ctx, &entries)? }))
    }),
    ("snapshot.renderIntake", |ctx, a| {
        let (status, html) = snapshot::render_intake(ctx, &a.get::<String>(0)?)?;
        Ok(json!({ "status": status, "html": html }))
    }),
];
