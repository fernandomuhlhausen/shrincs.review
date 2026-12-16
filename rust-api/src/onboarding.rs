//! Sign-in result and one next action (ADR 0019). Shared by GET /me and the device-flow poll success body.
//! Mirrors api/src/onboarding.ts.
use crate::{
    context::Ctx, js, leases::peek_first_task, people::{PersonRow, effective_tier, missing_requirements, tier_source}, util::{DAY, Object, Res, iso, tier_rank, utc_day},
};
use serde_json::{Value, json};

/// URL of the "Eligibility exception request" issue form.
pub fn exception_issue_url(ctx: &Ctx) -> String {
    format!("https://github.com/{}/issues/new?template={}", ctx.config.content_repo, js::encode_uri_component(&ctx.config.exception_template))
}

/// Maximum POST /auth/recheck-tier calls per identity per UTC day (policy/tiers.yaml `recheck_per_day`).
pub fn max_rechecks_per_day(ctx: &Ctx) -> f64 {
    let n = ctx.policy.number(&["tiers", "recheck_per_day"], 1.0);
    if n.is_finite() && n >= 1.0 { n.floor() } else { 1.0 }
}

/// Parse a `recheck:<person>:<day>` meta value into the count used today.
/// Legacy rows stored an ISO timestamp string instead of a numeric counter; treat any non-numeric value as 1.
pub fn parse_recheck_count(raw: Option<&str>) -> f64 {
    match raw {
        None | Some("") => 0.0,
        Some(s) if s.bytes().all(|b| b.is_ascii_digit()) => js::to_number(s),
        Some(_) => 1.0,
    }
}

/// When POST /auth/recheck-tier may next be called: next UTC midnight once today's recheck allowance is exhausted, else None.
pub fn recheck_after(ctx: &Ctx, person: i64) -> Res<Option<String>> {
    let now = ctx.now();
    let count = parse_recheck_count(ctx.db.get_meta(&format!("recheck:{person}:{}", utc_day(now)))?.as_deref());
    Ok((count >= max_rechecks_per_day(ctx)).then(|| iso(now - now.rem_euclid(DAY) + DAY)))
}

/// `tier`, `eligible`, `tier_source`, `missing_requirements`, `recheck_after` and `next_action`.
pub fn standing(ctx: &Ctx, p: &PersonRow) -> Res<Object> {
    let eligible = tier_rank(effective_tier(ctx, p)) >= 1;
    let site = ctx.config.site_origin.strip_suffix('/').unwrap_or(&ctx.config.site_origin);
    let next_action = if !eligible {
        json!({ "code": "request-exception", "url": exception_issue_url(ctx), "questions_url": format!("{site}/questions/") })
    } else {
        // Repo tasks have a page at /node/<id>/; synthetic review tasks don't, so they point at the board.
        match peek_first_task(ctx, p)?.filter(|t| t.synthetic == 0) {
            Some(t) => json!({ "code": "first-task", "url": format!("{site}/node/{}/", t.id), "task": t.id, "kind": t.kind }),
            None => json!({ "code": "next-task", "url": format!("{site}/board/") }),
        }
    };
    let out = json!({
        "tier": p.tier, "eligible": eligible, "tier_source": tier_source(ctx, p), "missing_requirements": missing_requirements(ctx, p),
        "recheck_after": recheck_after(ctx, p.id)?, "next_action": next_action,
    });
    Ok(match out { Value::Object(o) => o, _ => Object::new() })
}
