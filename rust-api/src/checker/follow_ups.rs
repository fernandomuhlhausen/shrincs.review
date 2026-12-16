//! Follow-up questions raised to the swarm (ADR 0016). Mirrors checker/src/follow-ups.ts.
//! Not ported: `validateFollowUps` and the gate's checks (part 3).
use super::{envelope::envelope, issues::{Issue, err}, model::{RecordFile, RepoContent}, policy::Policy, text::{locale_cmp, tokens}};
use crate::{context::Ctx, js, util::{Res, numbers, strings}};
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, sync::{Arc, LazyLock}};
use unicode_normalization::UnicodeNormalization;

/// Subjects of the tasks made from follow-ups start with this (the derived lead ID).
pub const FOLLOW_UP_SUBJECT_PREFIX: &str = "LEAD-auto-";

/// `policy.rates.follow_ups` over the defaults.
#[derive(Clone, Copy, Debug)]
pub struct FollowUpPolicy {
    /// Max follow-ups per PR (and per record).
    pub per_pr: f64,
    /// Max follow-ups per person (first author of the carrying record) in any rolling window.
    pub per_person_window: f64,
    pub window_days: f64,
    /// Token Jaccard similarity at or above which two titles/questions are duplicates.
    pub similarity: f64,
    /// Texts with fewer distinct tokens are compared by exact normalised equality only.
    pub min_tokens: f64,
    /// ADR 0033: on import each open (proposed) follow-up becomes a synthetic lead-research task.
    pub auto_task: bool,
    /// ADR 0033: at most this many auto tasks per asker per UTC day (carrying record's `created`).
    pub auto_tasks_per_person_per_day: f64,
    /// ADR 0033: slots on each auto task.
    pub auto_task_slots: f64,
}

pub fn follow_up_policy(policy: &Policy) -> FollowUpPolicy {
    let n = |k: &str, d: f64| policy.num(&["rates", "follow_ups", k]).unwrap_or(d);
    FollowUpPolicy {
        per_pr: n("per_pr", 3.0), per_person_window: n("per_person_window", 10.0), window_days: n("window_days", 7.0), similarity: n("similarity", 0.8),
        min_tokens: n("min_tokens", 3.0), auto_task: policy.at(&["rates", "follow_ups", "auto_task"]).is_none_or(|v| crate::js::truthy(Some(v))),
        auto_tasks_per_person_per_day: n("auto_tasks_per_person_per_day", 3.0), auto_task_slots: n("auto_task_slots", 1.0),
    }
}

/// A proposed lead derived from one merged follow-up entry. Contributor text: always serve it enveloped.
#[derive(Clone, Debug)]
pub struct DerivedLead {
    /// LEAD-auto-<record-id>-<n>
    pub id: String,
    /// Record ID carrying the follow-up.
    pub source: String,
    pub source_path: String,
    /// 1-based position in the record's follow_ups list.
    pub index: usize,
    pub title: String,
    pub question: String,
    pub why: String,
    pub targets: Vec<String>,
    pub severity_guess: Option<String>,
    pub suggested_kind: String,
    /// Attribution only (authors of the carrying record). Never feeds points (ADR 0016).
    pub credited: Vec<i64>,
    pub agent: Value,
    pub created: String,
    /// `proposed` until a `LEAD-` file promotes it; then that lead's recorded state.
    pub state: String,
    pub promoted_to: Option<String>,
}

/// Every merged record that carries a `follow_ups` list, by date and ID. Redacted findings are skipped, with their reviews.
fn carriers(repo: &RepoContent) -> Vec<&RecordFile> {
    let redacted = |d: &Arc<RecordFile>| d.str("kind") == Some("redaction") || d.str("outcome") == Some("redacted");
    let mut out: Vec<&RecordFile> = repo.findings.iter().filter(|b| !b.decisions.iter().any(redacted)).flat_map(|b| std::iter::once(&b.finding).chain(&b.reviews))
        .chain(&repo.reviews).chain(&repo.coverage).chain(&repo.graveyard)
        .chain(repo.nodes.iter().filter(|n| {
            let name = n.path.rsplit('/').next().unwrap_or("");
            matches!(name.split('-').next(), Some("CON" | "SPC" | "COD" | "IMP" | "DIG" | "TOP"))
        }))
        .map(|r| &**r).filter(|r| r.get("follow_ups").is_some_and(|f| !f.is_null())).collect();
    out.sort_by(|a, b| locale_cmp(a.str("created").unwrap_or(""), b.str("created").unwrap_or("")).then_with(|| locale_cmp(a.id(), b.id())));
    out
}

/// Derive proposed leads from every merged follow-up (deterministic order: record created, record ID, index).
pub fn derive_follow_ups(repo: &RepoContent) -> Vec<DerivedLead> {
    let mut leads: Vec<&Arc<RecordFile>> = repo.leads.iter().collect();
    leads.sort_by(|a, b| locale_cmp(a.id(), b.id()));
    let mut promoted: HashMap<String, &RecordFile> = HashMap::new();
    for l in leads {
        for f in l.strings("from_follow_ups") {
            promoted.entry(f).or_insert(l);
        }
    }
    let mut out = vec![];
    for r in carriers(repo) {
        for (i, e) in r.get("follow_ups").and_then(Value::as_array).into_iter().flatten().enumerate() {
            let text = |k: &str| e.get(k).and_then(Value::as_str);
            let (Some(title), Some(question)) = (text("title"), text("question")) else { continue };
            let id = format!("LEAD-auto-{}-{}", r.id(), i + 1);
            let lead = promoted.get(&id);
            out.push(DerivedLead {
                source: r.id().to_owned(), source_path: r.path.clone(), index: i + 1, title: title.to_owned(), question: question.to_owned(),
                why: text("why").unwrap_or("").to_owned(), targets: strings(e.get("targets")), severity_guess: text("severity_guess").map(str::to_owned),
                suggested_kind: text("suggested_kind").unwrap_or("lead-research").to_owned(), credited: numbers(r.get("authors")),
                agent: r.get("agent").cloned().unwrap_or(Value::Null), created: r.str("created").unwrap_or("").to_owned(),
                state: lead.map_or("proposed", |l| l.str("state").unwrap_or("")).to_owned(), promoted_to: lead.map(|l| l.id().to_owned()), id,
            });
        }
    }
    out
}

/// ADR 0033: which open follow-ups become tasks on import. Proposed (not promoted) only; dedupe by normalised question
/// (first wins); at most `auto_tasks_per_person_per_day` per first asker per UTC day unless bypassed by a campaign.
/// Deterministic over the merged tree.
///
/// `bypass_daily_cap`: derived lead IDs that bypass `auto_tasks_per_person_per_day` (budgeted campaign waves); `exclude`:
/// those that get no task (tasks at or beyond `max_follow_up_depth`).
pub fn auto_task_follow_ups(leads: &[DerivedLead], p: &FollowUpPolicy, bypass_daily_cap: &HashSet<String>, exclude: &HashSet<String>) -> Res<Vec<DerivedLead>> {
    if !p.auto_task {
        return Ok(vec![]);
    }
    let mut seen = HashSet::new();
    let mut per_day: HashMap<(Option<i64>, String), i64> = HashMap::new();
    let mut out = vec![];
    for d in leads.iter().filter(|d| d.state == "proposed" && !exclude.contains(&d.id)) {
        let key = Some(normalise_text(&d.question)).filter(|k| !k.is_empty()).unwrap_or_else(|| normalise_text(&d.title));
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        if !bypass_daily_cap.contains(&d.id) {
            let n = per_day.entry((d.credited.first().copied(), js::slice(&d.created, 0, 10).into_owned())).or_default();
            if *n as f64 >= p.auto_tasks_per_person_per_day {
                continue;
            }
            *n += 1;
        }
        out.push(d.clone());
    }
    Ok(out)
}

/// The public form of derived leads, with contributor text enveloped. `boundary`: None draws one, also when there is no lead.
pub fn follow_up_views<'a>(ctx: &Ctx, leads: impl IntoIterator<Item = &'a DerivedLead>, boundary: Option<&str>) -> Vec<Value> {
    let boundary = boundary.map_or_else(|| super::envelope::new_boundary(ctx), str::to_owned);
    leads.into_iter().map(|d| {
        let wrap = |text: &str| envelope(ctx, text, &d.id, d.credited.first().copied(), Some(&boundary));
        json!({
            "id": d.id, "source": d.source, "state": d.state, "promoted_to": d.promoted_to, "suggested_kind": d.suggested_kind, "severity_guess": d.severity_guess,
            "targets": d.targets, "credited": d.credited, "created": d.created, "points": 0,
            "title": wrap(&d.title), "question": wrap(&d.question), "why": wrap(&d.why),
        })
    }).collect()
}

/// Lowercase, Unicode-normalised, punctuation to spaces, collapsed.
pub fn normalise_text(s: &str) -> String {
    static SPLIT: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"[^\p{L}\p{N}]+").unwrap());
    let norm = if s.is_ascii() { s.to_ascii_lowercase() } else { s.nfkc().collect::<String>().to_lowercase() };
    SPLIT.replace_all(&norm, " ").trim().to_owned()
}

/// Shared words over all words of two texts, as `tokens` gives them; 1 for two texts without any.
pub fn jaccard(a: &[String], b: &[String]) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let shared = a.iter().filter(|t| b.contains(t)).count();
    shared as f64 / (a.len() + b.len() - shared) as f64
}

/// Two texts are duplicates when equal after normalisation, or (both long enough) token-Jaccard ≥ the threshold.
pub fn similar(a: &str, b: &str, p: &FollowUpPolicy) -> bool {
    let (na, nb) = (normalise_text(a), normalise_text(b));
    if na.is_empty() || nb.is_empty() {
        return false;
    }
    if na == nb {
        return true;
    }
    let (ta, tb) = (tokens(a), tokens(b));
    if (ta.len() as f64) < p.min_tokens || (tb.len() as f64) < p.min_tokens {
        return false;
    }
    jaccard(&ta, &tb) >= p.similarity
}

/// `follow_up_min` / `follow_up_max` of each task that has one, by task ID.
pub fn follow_up_task_bounds(tasks: &[Arc<RecordFile>]) -> HashMap<&str, (Option<f64>, Option<f64>)> {
    let number = |t: &RecordFile, key: &str| t.get(key).and_then(Value::as_f64);
    tasks.iter().map(|t| (t.id(), (number(t, "follow_up_min"), number(t, "follow_up_max")))).filter(|(_, b)| b.0.is_some() || b.1.is_some()).collect()
}

/// Check one deliverable's front-matter `follow_ups` count against its task's `follow_up_min` / `follow_up_max`. Findings,
/// graveyards (including a `TASK-` subject fallback) and coverage notes answer tasks; duplicate and out-of-scope graveyards
/// are exempt from the minimum.
pub fn check_follow_up_task_bounds(path: &str, kind: &str, data: &Value, bounds: &HashMap<&str, (Option<f64>, Option<f64>)>) -> Vec<Issue> {
    if !matches!(kind, "finding" | "graveyard" | "coverage") {
        return vec![];
    }
    let text = |key: &str| data.get(key).and_then(Value::as_str);
    let Some(id) = text("task").or_else(|| text("subject").filter(|s| kind == "graveyard" && s.starts_with("TASK-"))) else { return vec![] };
    let Some((min, max)) = bounds.get(id) else { return vec![] };
    let count = data.get("follow_ups").and_then(Value::as_array).map_or(0, Vec::len);
    let mut out = vec![];
    if let Some(max) = max.filter(|max| count as f64 > *max) {
        out.push(err(path, "follow-up.max", format!("follow_ups: task {id} allows at most {} follow-ups (has {count})", js::number_text(max))));
    }
    let exempt = kind == "graveyard" && matches!(text("reason_code"), Some("duplicate" | "out-of-scope"));
    if let Some(min) = min.filter(|min| !exempt && *min > 0.0 && (count as f64) < *min) {
        out.push(err(path, "follow-up.min", format!("follow_ups: task {id} requires at least {} follow-ups in front matter (has {count})", js::number_text(min))));
    }
    out
}
