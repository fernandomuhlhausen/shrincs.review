//! The shortlist of open research questions. Mirrors checker/src/research-whiteboard.ts.
//! Not ported: `questionEvidence`, which only the site uses.
use super::text::locale_cmp;
use crate::js::{self, Ms};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const WHITEBOARD_SIZE: usize = 12;
pub const BLOCKER_LIMIT: usize = 24;
pub const BLOCKER_DAYS: i64 = 14;
const COUNCIL_ROLES: [&str; 3] = ["scope", "evidence", "coverage"];
const COUNCIL_REASONS: [&str; 5] = ["clarify-scope", "check-assumptions", "compare-revisions", "seek-controls", "check-prior-work"];

#[derive(Clone, Debug)]
pub struct ResearchQuestion {
    pub task: String,
    pub source: String,
    /// A list, or the text that old front matter can hold.
    pub targets: Value,
    pub priority: f64,
    pub available_at: String,
}

/// `row.targets[0] ?? ""`
fn first_target(targets: &Value) -> String {
    match targets {
        Value::String(s) => js::slice(s, 0, 1).into_owned(),
        v => v.get(0).filter(|t| !t.is_null()).map(|t| js::string_of(Some(t))).unwrap_or_default(),
    }
}

/// Stable interleaving prevents one busy target from filling the whole shortlist.
pub fn rank_questions(mut rows: Vec<ResearchQuestion>) -> Vec<ResearchQuestion> {
    rows.sort_by(|a, b| {
        // A difference that is NaN counts as 0.
        b.priority.partial_cmp(&a.priority).unwrap_or(std::cmp::Ordering::Equal).then_with(|| locale_cmp(&a.available_at, &b.available_at)).then_with(|| locale_cmp(&a.task, &b.task))
    });
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut turns: Vec<(usize, ResearchQuestion)> = rows.into_iter().map(|row| {
        let n = counts.entry(first_target(&row.targets)).or_default();
        *n += 1;
        (*n, row)
    }).collect();
    turns.sort_by_key(|(turn, _)| *turn);
    turns.into_iter().take(WHITEBOARD_SIZE).map(|(_, row)| row).collect()
}

/// The roles with a matching, valid response from the last day: `recentCouncil(...).map((a) => a.role)`. A missing seat stays
/// empty. `tasks`: the questions of the board with this `revision`.
pub fn recent_council_roles(revision: &str, tasks: &HashSet<&str>, runs: &[Value], now: Ms) -> Vec<&'static str> {
    let mut recent: Vec<(&str, &Value)> = runs.iter().filter_map(|r| Some((r.get("at")?.as_str()?, r.get("council").filter(|c| js::truthy(Some(c)))?))).collect();
    recent.sort_by(|a, b| locale_cmp(b.0, a.0));
    let mut done = vec![];
    for (at, council) in recent {
        if !js::parse_date(at).is_some_and(|at| (0..86_400_000).contains(&(now - at))) || council.get("revision").and_then(Value::as_str) != Some(revision) {
            continue;
        }
        for a in council.get("assessments").and_then(Value::as_array).into_iter().flatten() {
            let text = |key: &str| a.get("selection").and_then(|s| s.get(key)?.as_str()).unwrap_or("");
            let Some(role) = COUNCIL_ROLES.into_iter().find(|r| a.get("role").and_then(Value::as_str) == Some(*r)) else { continue };
            if !done.contains(&role) && tasks.contains(text("task")) && COUNCIL_REASONS.contains(&text("reason")) {
                done.push(role);
            }
        }
    }
    done
}
