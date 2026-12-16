//! Reads that api/src/app.ts defines itself: live status, the snapshot and the intake page.
//! Its other routes are in http_issue_map.rs, http_community.rs and http_mcp.rs.
use crate::{
    app::{Lane, Route, cached, plain, public_read}, context::Ctx, http_boundary::{Reply, TaskRequest, log_failure}, live_status::live_status_bytes, snapshot::{INTAKE_CSP, build_snapshot, render_intake}, snapshot_service::writer_ctx,
    people::record_throughput_changes, util::{Error, Res},
};

/// Only the snapshot is behind the 15 s cache. The others call `app::public_read` themselves.
pub const ROUTES: &[Route] = &[
    cached("/api/v1/snapshot", Lane::Write, snapshot),
    plain("GET", "/api/v1/status/live", Lane::Read, live_status),
    plain("GET", "/findings/:id", Lane::Read, intake),
    plain("GET", "/findings/:id/", Lane::Read, intake),
    plain("GET", "/findings/:id/index.html", Lane::Read, intake),
];

fn snapshot(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    let Some(service) = ctx.app.snapshots.get().filter(|_| ctx.db.is_reader()) else { return Ok(Reply::json(200, &build_snapshot(ctx, 500, false)?)) };
    // As the service itself does: the build holds a reader only, and the writer is asked for what it found missing in the audit log.
    let view = ctx.deferring_throughput_audit(ctx.now());
    let body = build_snapshot(&view, 500, false)?;
    let people = view.deferred_throughput();
    if !people.is_empty() {
        ctx.db.released(|| {
            service.while_open(|| if let Some(writer) = writer_ctx(ctx) && let Err(Error::Internal(text)) = record_throughput_changes(&writer, &people) { log_failure("snapshot", &text) });
            Ok(())
        })?;
    }
    Ok(Reply::json(200, &body))
}

fn live_status(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    public_read(ctx, c)?;
    Ok(Reply { body: live_status_bytes(ctx)?, ..Reply::new(200, "application/json", "") }.header("cache-control", "no-store"))
}

/// Intake HTML fallback (REQ-1211). CloudFront's origin-group fallback forwards the URI its viewer function already rewrote
/// for S3 (`/findings/<id>/index.html`), so the API accepts that form and the trailing-slash form too.
fn intake(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
    public_read(ctx, c)?;
    let (status, html) = render_intake(ctx, c.param("id"))?;
    Ok(Reply::new(status, "text/html; charset=UTF-8", html).header("content-security-policy", INTAKE_CSP).header("x-robots-tag", "noindex, nofollow")
        .header("strict-transport-security", "max-age=63072000; includeSubDomains").header("cache-control", "public, max-age=60"))
}
