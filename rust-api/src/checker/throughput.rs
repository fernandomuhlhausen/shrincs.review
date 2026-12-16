//! Throughput profiles (ADR 0020): named per-person capacity limits (policy/throughput.yaml) assigned by
//! governance/throughput.yaml. A profile only ever raises throughput; it never touches quorum, independence, points,
//! eligibility or probation. Mirrors checker/src/throughput.ts. Not ported: `validateThroughput` (part 3).
use super::{model::{GovernanceRoster, ThroughputGrant}, policy::Policy};
use crate::{js::{self, Ms}, util::Object};
use serde_json::Value;

/// Every limit a profile may set. Counts are "at most N"; *_interval_seconds are "at least N seconds apart".
pub const THROUGHPUT_KEYS: [&str; 10] = [
    "leases", "open_prs", "submissions_per_day", "contributor_mutations_per_minute", "next_task_min_interval_seconds", "heartbeat_min_interval_seconds",
    "questions_per_day", "pushes_per_hour", "job_quota_per_day", "follow_ups_per_window",
];
/// Keys where a smaller value is more throughput.
pub fn is_interval(key: &str) -> bool {
    matches!(key, "next_task_min_interval_seconds" | "heartbeat_min_interval_seconds")
}

/// Resolved limits, in the order of THROUGHPUT_KEYS. None means unlimited (M's submissions_per_day).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThroughputLimits([Option<f64>; 10]);

impl ThroughputLimits {
    fn index(key: &str) -> usize {
        THROUGHPUT_KEYS.iter().position(|k| *k == key).expect("throughput key")
    }
    pub fn get(&self, key: &str) -> Option<f64> {
        self.0[Self::index(key)]
    }
    pub fn set(&mut self, key: &str, v: Option<f64>) {
        self.0[Self::index(key)] = v;
    }
    /// The more generous of the limit and `v`; unlimited stays unlimited.
    pub fn raise(&mut self, key: &str, v: f64) {
        let v = self.get(key).map(|d| if is_interval(key) { d.min(v) } else { d.max(v) });
        self.set(key, v);
    }
    pub fn to_json(&self) -> Value {
        THROUGHPUT_KEYS.iter().zip(self.0).map(|(k, v)| ((*k).to_owned(), v.map_or(Value::Null, js::num))).collect::<Object>().into()
    }
}

/// The defaults for one limits key (T0-T5, E, M): tier values from tiers.yaml, rate values from tiers.yaml `tier_rates` or rates.yaml.
pub fn tier_defaults(policy: &Policy, limits_key: &str) -> ThroughputLimits {
    let tier = policy.at(&["tiers", "tiers", limits_key]);
    let value = |k: &str| match tier { Some(t) => t.get(k).and_then(Value::as_f64), None => Some(0.0) };
    let rate = |k: &str, fallback: f64| Some(policy.num(&["tiers", "tier_rates", limits_key, k]).or_else(|| policy.num(&["rates", k])).unwrap_or(fallback));
    ThroughputLimits([
        value("leases"),
        value("open_prs"),
        value("submissions_per_day"),
        rate("contributor_mutations_per_minute", 30.0),
        rate("next_task_min_interval_seconds", 10.0),
        rate("heartbeat_min_interval_seconds", 300.0),
        rate("questions_per_day", 10.0),
        rate("pushes_per_hour", 20.0),
        rate("job_quota_per_day", 5.0),
        Some(policy.num(&["tiers", "tier_rates", limits_key, "follow_ups_per_window"]).or_else(|| policy.num(&["rates", "follow_ups", "per_person_window"])).unwrap_or(10.0)),
    ])
}

/// The assignment for `id` and whether it is in force at `now`: active from granted_at up to, not including, the
/// expires day (UTC). None when there is none or it has not started yet.
pub fn throughput_grant(g: &GovernanceRoster, id: i64, now: Ms) -> Option<(&ThroughputGrant, bool)> {
    let day = |s: &str| js::parse_date(s).map(js::utc_day);
    let grant = g.throughput.as_deref().unwrap_or_default().iter().find(|e| e.id == id)?;
    let today = js::utc_day(now);
    if today < day(&grant.granted_at)? {
        return None; // not started (or unreadable: the file is validated in CI)
    }
    Some((grant, day(&grant.expires).is_some_and(|to| today < to)))
}

/// Limits for a person with `limits_key` under `profile` (or none). A profile value replaces the default only when it
/// is more generous, so a profile can never lower a limit even if the file were wrong. No effect at T0.
pub fn resolve_throughput(policy: &Policy, limits_key: &str, profile: Option<&str>) -> ThroughputLimits {
    let mut out = tier_defaults(policy, limits_key);
    let Some(values) = profile.filter(|_| limits_key != "T0").and_then(|p| policy.at(&["throughput", "profiles", p])) else { return out };
    for k in THROUGHPUT_KEYS {
        if let Some(v) = values.get(k).and_then(Value::as_f64) {
            out.raise(k, v);
        }
    }
    out
}
