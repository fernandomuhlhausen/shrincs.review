//! The active task window (ADR 0041): policy and the promotion order, with no database in them. Mirrors
//! checker/src/window.ts.
use super::{locus::classify_target_id_stratum, model::{STRATA, Stratum}, policy::Policy};
use crate::{js, util::Res};
use indexmap::IndexMap;
use regex::Regex;
use std::{collections::HashMap, sync::LazyLock};

/// Target shares of the strata, without the strata that have none.
pub type StratumWeights = HashMap<Stratum, f64>;

/// The finite positive weights of a policy block; None when there is none.
pub fn stratum_weights(raw: Option<&serde_json::Value>) -> Option<StratumWeights> {
    let weights: StratumWeights = STRATA.into_iter().filter_map(|s| Some((s, raw?.get(s)?.as_f64().filter(|w| *w > 0.0)?))).collect();
    Some(weights).filter(|w| !w.is_empty())
}

pub struct WindowPolicy {
    pub enabled: bool,
    /// Promotion fills the tasks on offer up to this number.
    pub size: i64,
    /// Promotion starts when fewer than this many windowed tasks are on offer.
    pub refill_below: i64,
    /// Task kinds the window applies to. Review kinds are never windowed, listed or not.
    pub kinds: Vec<String>,
    /// The window is checked at most this often (the sweep runs on every next-task call).
    pub check_interval_seconds: i64,
    /// Optional target stratum shares when spreading promoted backlog tasks across areas.
    pub stratum_weights: Option<StratumWeights>,
}

/// The window policy, with unusable values replaced by the defaults. `enabled` is true only when the policy says
/// `enabled: true` and at least one non-review kind is listed. `refill_below` is never above `size`.
pub fn window_policy(policy: &Policy) -> WindowPolicy {
    let key = |k| ["dispatch", "active_window", k];
    let at_least = |k, min: i64, fallback: i64| js::integer(policy.at(&key(k))).filter(|v| *v >= min).unwrap_or(fallback);
    let mut kinds = if policy.at(&key("kinds")).is_some_and(|v| v.is_array()) { policy.strings(&key("kinds")) } else { vec!["lead-research".to_owned()] };
    kinds.retain(|k| !policy.lists(&["leases", "review_kinds"], k));
    kinds.sort_by(|a, b| js::cmp(a, b));
    kinds.dedup();
    let size = at_least("size", 1, 500);
    WindowPolicy {
        enabled: policy.on(&key("enabled")) && !kinds.is_empty(), size, refill_below: size.min(at_least("refill_below", 0, size.min(300))), kinds,
        check_interval_seconds: at_least("check_interval_seconds", 0, 15), stratum_weights: stratum_weights(policy.at(&key("stratum_weights"))),
    }
}

/// The area of a task: the first entry of its `targets`.
pub fn window_area(targets: &serde_json::Value) -> String {
    targets.get(0).and_then(|t| t.as_str()).unwrap_or("").to_owned()
}

/// A backlog task that could be promoted.
#[derive(Clone, Debug)]
pub struct WindowCandidate {
    pub id: String,
    pub priority: f64,
    /// When the task was created in the API (`tasks.available_at`): the earlier, the older.
    pub since: String,
    /// The part of the subject the task is about: its first target, or "" when it names none.
    pub area: String,
}

/// Promotion order before the spread: highest priority, then oldest, then lowest ID.
fn compare_window_candidates(a: &WindowCandidate, b: &WindowCandidate) -> std::cmp::Ordering {
    b.priority.partial_cmp(&a.priority).unwrap_or(std::cmp::Ordering::Equal).then_with(|| js::cmp(&a.since, &b.since)).then_with(|| js::cmp(&a.id, &b.id))
}

fn is_core_library_aux_area(area: &str) -> bool {
    static PIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^PIN-R[0-9]+-net-(?:wallet|miniscript)$").unwrap());
    matches!(area, "IMP-net-wallet" | "IMP-net-miniscript") || area.starts_with("COD-net-wallet-") || area.starts_with("COD-net-miniscript-") || PIN.is_match(area)
}

/// The stratum of each area, looked up once.
struct AreaStrata<'a> {
    policy: &'a Policy,
    known: HashMap<String, Stratum>,
}

impl AreaStrata<'_> {
    fn of(&mut self, area: &str) -> Res<Stratum> {
        if let Some(s) = self.known.get(area) {
            return Ok(s);
        }
        let s = classify_target_id_stratum(area, self.policy)?;
        self.known.insert(area.to_owned(), s);
        Ok(s)
    }
}

/// Which backlog tasks to promote, in order: at most `need` of `candidates`. `load`: the windowed tasks on offer per area.
/// `policy` is read for the strata (`opts.strataPolicy`).
///
/// Priority decides first: no task is taken while a candidate of a higher priority is left. Among the candidates of
/// one priority the choice is spread over areas (and, when `weights` is configured, balanced across the
/// 4 strata proportionally to their target weights first so high-area-count auxiliary repos never crowd out Core tasks).
/// The result depends on nothing but the arguments, so a promotion can be recomputed.
pub fn pick_promotions(candidates: &[WindowCandidate], need: i64, load: &HashMap<String, i64>, weights: Option<&StratumWeights>, policy: &Policy) -> Res<Vec<String>> {
    const AUX: Stratum = "auxiliary-apps";
    let mut picked: Vec<String> = vec![];
    if need <= 0 {
        return Ok(picked);
    }
    let need = need as usize;
    let mut on_offer = load.clone();
    let mut strata = AreaStrata { policy, known: HashMap::new() };
    let mut stratum_on_offer: HashMap<Stratum, i64> = HashMap::new();
    if weights.is_some() {
        for (area, n) in load {
            *stratum_on_offer.entry(strata.of(area)?).or_default() += n;
        }
    }
    let mut sorted: Vec<&WindowCandidate> = candidates.iter().collect();
    sorted.sort_by(|a, b| compare_window_candidates(a, b));
    for same_priority in sorted.chunk_by(|a, b| a.priority == b.priority) {
        if picked.len() >= need {
            break;
        }
        // One priority at a time: a queue per area, each oldest first, areas in the order of their oldest candidate.
        let mut queues: IndexMap<&str, Vec<&WindowCandidate>> = IndexMap::new();
        for c in same_priority {
            queues.entry(&c.area).or_default().push(c);
        }
        // Area -> the place of its first candidate that is left.
        let mut heads: IndexMap<&str, usize> = queues.keys().map(|a| (*a, 0)).collect();
        while picked.len() < need && !heads.is_empty() {
            let mut target = None;
            if let Some(weights) = weights {
                let mut best = f64::INFINITY;
                for area in heads.keys() {
                    let s = strata.of(area)?;
                    let ratio = weights.get(s).map_or(f64::INFINITY, |w| stratum_on_offer.get(s).copied().unwrap_or(0) as f64 / w);
                    if ratio < best - 1e-9 {
                        (best, target) = (ratio, Some(s));
                    }
                }
            }
            let mut has_core_library = false;
            for area in heads.keys() {
                if strata.of(area)? == AUX && is_core_library_aux_area(area) {
                    has_core_library = true;
                    break;
                }
            }
            let mut best: Option<(&str, i64)> = None;
            for area in heads.keys() {
                let s = strata.of(area)?;
                if target.is_some_and(|t| t != s) || (has_core_library && s == AUX && !is_core_library_aux_area(area)) {
                    continue;
                }
                let n = on_offer.get(*area).copied().unwrap_or(0);
                if best.is_none_or(|b| n < b.1) {
                    best = Some((area, n));
                }
            }
            // The target stratum is that of an area that is left, and a core library area is never skipped.
            let Some((area, n)) = best else { break };
            let (queue, at) = (&queues[area], heads[area]);
            picked.push(queue[at].id.clone());
            on_offer.insert(area.to_owned(), n + 1);
            if weights.is_some() {
                *stratum_on_offer.entry(strata.of(area)?).or_default() += 1;
            }
            if at + 1 < queue.len() {
                heads[area] = at + 1;
            } else {
                heads.shift_remove(area);
            }
        }
    }
    Ok(picked)
}
