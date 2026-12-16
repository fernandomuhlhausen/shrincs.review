//! Who is in force on a date. Mirrors the lookups of checker/src/governance.ts.
//! Not ported: `validateGovernance` and the bug-credit rules (part 3).
use super::model::{GovernanceRoster, Implementer, TierException};
use crate::js::{self, Ms, utc_day};
use serde_json::Value;

/// The exception in force for `id` on `now` (granted_at <= today < expires, UTC dates), if any.
pub fn active_exception(g: &GovernanceRoster, id: i64, now: Ms) -> Option<&TierException> {
    let today = utc_day(now);
    g.exceptions.iter().find(|e| e.id == id && e.granted_at <= today && today < e.expires)
}

/// `^[a-z0-9][a-z0-9-]{0,40}$`: a scope key, the part of a pin ID after `PIN-R<n>-` (`bip-impl`, `net-node`).
pub fn is_implementer_scope(s: &str) -> bool {
    (1..=41).contains(&s.len()) && !s.starts_with('-') && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Roster entries in force on `now` (granted_at <= today < expires, UTC dates).
pub fn active_implementers(g: &GovernanceRoster, now: Ms) -> impl Iterator<Item = &Implementer> {
    let today = utc_day(now);
    g.implementers.iter().filter(move |e| e.granted_at <= today && today < e.expires)
}

/// Whether a pin ID (`PIN-R1-net-node`) falls in an implementer scope key (`net-node`). Exact key match.
pub fn pin_in_scope(pin: &str, scope: &[String]) -> bool {
    let Some((kind, key)) = pin.strip_prefix("PIN-").and_then(|p| p.split_once('-')) else { return false };
    let release = kind.strip_prefix('R').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    (release || kind == "EXT") && scope.iter().any(|s| s == key)
}

/// Dedupe key and ledger subject of a bug credit (points-11): `ISSUE-<issue>` for bug/feature, the advisory ID for security.
pub fn bug_credit_subject(e: &Value) -> String {
    if e.get("kind").and_then(Value::as_str) == Some("security") { js::text_of(e.get("advisory")).into_owned() } else { format!("ISSUE-{}", js::text_of(e.get("issue"))) }
}

/// Active trusted-reporter entry for `id` on the UTC day of `at` (`YYYY-MM-DD...`): `granted_at <= day < expires`.
pub fn active_trusted_reporter<'a>(reporters: &'a [Value], id: i64, at: &str) -> Option<&'a Value> {
    let day = js::slice(at, 0, 10);
    reporters.iter().find(|e| {
        let is = |key: &str, test: fn(std::cmp::Ordering) -> bool| e.get(key).and_then(Value::as_str).is_some_and(|d| test(js::cmp(d, &day)));
        js::integer(e.get("id")) == Some(id) && is("granted_at", |o| o.is_le()) && is("expires", |o| o.is_gt())
    })
}
