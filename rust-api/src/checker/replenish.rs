//! Refilling the question pool (ADR 0040; owner direction 2026-12-13). When few questions are left to hand out, the
//! Task API offers "question sourcing" work: one person lists new security questions about one part of SHRINCS that
//! has little work recorded on it. This file holds the pure parts: the policy block, how many sourcing tasks are
//! needed, which part is chosen, the plain-language check on a sourced question and the pay for a batch. The Task API
//! (`crate::replenish`) does the rest. Mirrors checker/src/replenish.ts.
use super::{
    campaigns::excluded_campaign_pin_keys, locus::classify_curated_node, model::{RecordFile, RepoContent, STRATA, Stratum}, policy::Policy, text::locale_cmp,
    window::{StratumWeights, stratum_weights},
};
use crate::{js, util::Res};
use indexmap::IndexSet;
use regex::Regex;
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, sync::LazyLock};

/// `policy/dispatch.yaml` `replenish`. Off unless the policy turns it on.
#[derive(Clone, Debug, serde::Serialize)]
pub struct ReplenishPolicy {
    pub enabled: bool,
    /// Sourcing work is put on offer when fewer question tasks than this can be issued.
    #[serde(serialize_with = "js::serialize_num")]
    pub low_water: f64,
    /// Enough sourcing work is offered to bring the pool back to this many; at or above it, none is offered.
    #[serde(serialize_with = "js::serialize_num")]
    pub target: f64,
    /// New questions one sourcing task asks for.
    #[serde(serialize_with = "js::serialize_num")]
    pub questions_per_task: f64,
    #[serde(serialize_with = "js::serialize_num")]
    pub max_open_sourcing_tasks: f64,
    /// Sourcing leases one person may hold at once.
    #[serde(serialize_with = "js::serialize_num")]
    pub per_person_concurrent: f64,
    /// Sourcing leases one person may take per UTC day.
    #[serde(serialize_with = "js::serialize_num")]
    pub per_person_tasks_per_day: f64,
    /// Claim-order priority of a sourcing task.
    #[serde(serialize_with = "js::serialize_num")]
    pub priority: f64,
    /// The part is chosen at random among this many of the least explored (ties with the last one included).
    #[serde(serialize_with = "js::serialize_num")]
    pub area_pool: f64,
    /// Graph node kinds (ID prefixes) a part can be: spec sections and code regions by default.
    pub area_kinds: Vec<String>,
    /// A part whose pinned line range is shorter than this is skipped (a copyright line, a changelog). A pin of a whole file always counts.
    #[serde(serialize_with = "js::serialize_num")]
    pub min_area_lines: f64,
    /// A sourcing task is closed, and its part not chosen again, once this many people released it with nothing accepted because there was nothing to ask.
    #[serde(serialize_with = "js::serialize_num")]
    pub close_after_declined: f64,
    /// The pool is counted at most this often.
    #[serde(serialize_with = "js::serialize_num")]
    pub check_interval_seconds: f64,
    /// When true, areas closed after yielding >=1 accepted question remain eligible for later rounds, and starved pools recycle.
    pub recycle_productive_areas: bool,
    /// Optional mission-aligned target weights across the 4 strata when selecting areas for new sourcing tasks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stratum_weights: Option<StratumWeights>,
    /// Optional baseline pin keys (e.g. "impl-rue", "net-explorer") excluded from question-sourcing area selection.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded_pin_keys: Vec<String>,
    /// Optional source path prefixes (e.g. "src/qt/", "src/wallet/") excluded from question-sourcing area selection.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded_path_prefixes: Vec<String>,
}

pub fn replenish_policy(policy: &Policy) -> ReplenishPolicy {
    let key = |k| ["dispatch", "replenish", k];
    let n = |k, default: f64| policy.num(&key(k)).unwrap_or(default);
    let texts = |k| policy.strings(&key(k)).into_iter().filter(|s| !s.is_empty()).collect();
    let kinds = policy.at(&key("area_kinds")).and_then(|v| crate::util::string_array(Some(v)));
    ReplenishPolicy {
        enabled: policy.on(&key("enabled")), low_water: n("low_water", 300.0), target: n("target", 1000.0), questions_per_task: n("questions_per_task", 50.0),
        max_open_sourcing_tasks: n("max_open_sourcing_tasks", 20.0), per_person_concurrent: n("per_person_concurrent", 1.0), per_person_tasks_per_day: n("per_person_tasks_per_day", 5.0),
        priority: n("priority", 96.0), area_pool: n("area_pool", 12.0), area_kinds: kinds.unwrap_or_else(|| vec!["SPC".into(), "COD".into()]), min_area_lines: n("min_area_lines", 20.0),
        close_after_declined: n("close_after_declined", 2.0), check_interval_seconds: n("check_interval_seconds", 60.0), recycle_productive_areas: policy.on(&key("recycle_productive_areas")),
        stratum_weights: stratum_weights(policy.at(&key("stratum_weights"))), excluded_pin_keys: texts("excluded_pin_keys"), excluded_path_prefixes: texts("excluded_path_prefixes"),
    }
}

/// New sourcing tasks to open now. Nothing while the pool is at or above `low_water`. Below it: enough tasks that the
/// pool, plus the questions the open sourcing tasks can still bring (`open_capacity`), reaches `target`, and never more
/// than `max_open_sourcing_tasks` open at once.
pub fn sourcing_tasks_needed(pol: &ReplenishPolicy, pool: f64, open_tasks: f64, open_capacity: f64) -> f64 {
    let missing = pol.target - pool - open_capacity;
    if !pol.enabled || pool >= pol.low_water || pol.questions_per_task < 1.0 || missing <= 0.0 {
        return 0.0;
    }
    (missing / pol.questions_per_task).ceil().min(pol.max_open_sourcing_tasks - open_tasks).max(0.0)
}

static LINES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9,-]{1,40}$").unwrap());

/// Lines a pin's `lines` field covers ("16-25", "3,10-12"), or None when it names none (the whole file).
fn line_count(lines: Option<&Value>) -> Option<f64> {
    let lines = lines?.as_str().filter(|l| LINES.is_match(l))?;
    Some(lines.split(',').map(|part| {
        let mut ends = part.split('-').map(js::to_number);
        match (ends.next(), ends.next()) { (Some(a), Some(b)) if b >= a => b - a + 1.0, _ => 1.0 }
    }).sum())
}

/// A part of the subject a sourcing task can ask about.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Area {
    pub id: String,
    /// Architectural stratum of this part.
    pub stratum: Stratum,
    /// The node's title, reduced to plain characters; None when it cannot be shown safely.
    pub label: Option<String>,
    pub path: String,
    pub pins: Vec<String>,
    /// File and lines of the first pinned source, e.g. "SHRINCS.md lines 16-25".
    #[serde(rename = "where")]
    pub place: String,
    /// Records that name this part: findings, null results, coverage notes, question tasks, leads, questions.
    pub existing: Vec<String>,
}

/// A node title for use inside task text the API writes. Titles are contributor text, so only a short title made of
/// letters, digits, spaces and `. , : ( ) + / _ -` is passed through; anything else gives None and the caller names
/// the part by its file and lines.
fn area_label(title: Option<&str>) -> Option<String> {
    static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s\u{feff}--\u{85}]+").unwrap());
    static PLAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9 .,:()+/_-]{3,90}$").unwrap());
    let t = SPACE.replace_all(js::trim(title?), " ");
    PLAIN.is_match(&t).then(|| t.into_owned())
}

/// A record that names parts of the subject in `targets`, for the count of what exists on each part.
pub struct AreaMention {
    pub id: String,
    pub targets: Vec<String>,
}

/// `PIN-R4-net-wallet` -> `net-wallet`, `PIN-EXT-foo` -> `foo`.
fn pin_key_of(pin: &str) -> &str {
    static PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^PIN-(?:R[0-9]+|EXT)-").unwrap());
    PREFIX.find(pin).map_or(pin, |m| &pin[m.end()..])
}

/// A source path without a leading `/` or `./`, in lower case.
fn bare_path(p: &str) -> String {
    static LEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\.?/+").unwrap());
    LEAD.replace(p, "").to_lowercase()
}

/// The parts of the subject, least explored first. A part is a current graph node of one of `area_kinds` (spec sections
/// and code regions by default) that pins a source file (so there is text or code to read), whose pinned line range
/// is at least `min_area_lines` long, and that no other node is `part-of` (a whole document is covered through its
/// sections). What exists on a part is every record
/// that names it in `targets`: findings (not withdrawn), null results and other graveyard records, coverage notes,
/// question tasks in `tasks/`, leads, plus `extra` (questions held by the Task API). Order: fewest such records, then ID.
pub fn rank_areas(repo: &RepoContent, extra: &[AreaMention], policy: &Policy) -> Res<Vec<Area>> {
    let pol = replenish_policy(policy);
    let items = |r: &'_ RecordFile, key: &str| r.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let parents: HashSet<String> =
        repo.nodes.iter().flat_map(|n| items(n, "links")).filter(|l| text(l, "type").as_deref() == Some("part-of")).filter_map(|l| text(&l, "target")).collect();
    let mut by: HashMap<String, IndexSet<String>> = HashMap::new();
    let mut mention = |id: &str, targets: Vec<String>| for t in targets {
        by.entry(t).or_default().insert(id.to_owned());
    };
    for b in repo.findings.iter().filter(|b| b.withdrawal.is_none()) {
        mention(b.finding.id(), b.finding.strings("targets"));
    }
    for g in &repo.graveyard {
        mention(g.id(), [g.strings("targets"), vec![g.str("subject").unwrap_or("").to_owned()]].concat());
    }
    let questions = repo.tasks.iter().filter(|t| t.str("kind") == Some("lead-research") && !js::truthy(t.get("retired")));
    for r in repo.coverage.iter().chain(questions).chain(&repo.leads) {
        mention(r.id(), r.strings("targets"));
    }
    for m in extra {
        mention(&m.id, m.targets.clone());
    }
    let excluded: HashSet<&str> = pol.excluded_pin_keys.iter().map(String::as_str).chain(excluded_campaign_pin_keys(&repo.campaigns)).collect();
    let excluded_paths: Vec<String> = pol.excluded_path_prefixes.iter().map(|p| bare_path(p)).filter(|p| !p.is_empty()).collect();
    static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9 ._/-]{1,200}$").unwrap());
    let mut out = vec![];
    for n in &repo.nodes {
        let Some(id) = n.str("id") else { continue };
        if !pol.area_kinds.iter().any(|k| k == id.split('-').next().unwrap()) || js::truthy(n.get("deprecated")) || parents.contains(id) {
            continue;
        }
        let pins = items(n, "pins");
        let pin_ids: IndexSet<String> = pins.iter().filter_map(|p| text(p, "pin")).collect();
        let excluded_node = id.strip_prefix("IMP-").is_some_and(|k| excluded.contains(k)) || pin_ids.iter().any(|p| excluded.contains(pin_key_of(p)))
            || id.strip_prefix("COD-").is_some_and(|rest| excluded.iter().any(|k| rest.strip_prefix(k).is_some_and(|r| r.is_empty() || r.starts_with('-'))));
        let first_path = pins.first().and_then(|p| text(p, "path"));
        if excluded_node || first_path.as_ref().is_some_and(|p| { let p = bare_path(p); excluded_paths.iter().any(|pre| p.starts_with(pre)) }) {
            continue;
        }
        let Some(path) = first_path.filter(|p| PATH.is_match(p)) else { continue }; // no pinned text or code to read: not a part one can ask security questions about
        let lines = pins[0].get("lines");
        if line_count(lines).is_some_and(|span| span < pol.min_area_lines) {
            continue; // a few lines (a copyright notice, a changelog entry)
        }
        let shown = lines.and_then(Value::as_str).filter(|l| LINES.is_match(l)).map(|l| format!(" lines {l}")).unwrap_or_default();
        let mut existing: Vec<String> = by.get(id).into_iter().flatten().cloned().collect();
        existing.sort_by(|a, b| js::cmp(a, b));
        out.push(Area {
            id: id.to_owned(), stratum: classify_curated_node(n, policy)?, label: area_label(n.str("title")), path: n.path.clone(), pins: pin_ids.into_iter().collect(),
            place: format!("{path}{shown}"), existing,
        });
    }
    out.sort_by(|a, b| a.existing.len().cmp(&b.existing.len()).then_with(|| locale_cmp(&a.id, &b.id)));
    Ok(out)
}

/// One part for a new sourcing task: at random among the `pool_size` least explored parts not in `exclude` (every part
/// that ties with the last of them is in the draw too), so tasks opened together land on different parts.
/// When `weights` is configured, selects an available stratum proportionally to its mission weight first and draws
/// among the `pool_size` least explored parts within that stratum (gracefully falling back when a stratum is exhausted).
/// Draws one number, and none when no part is left.
pub fn pick_area<'a>(ranked: &'a [Area], exclude: &HashSet<String>, pool_size: f64, random: &dyn Fn() -> f64, weights: Option<&StratumWeights>) -> Option<&'a Area> {
    let unit = |u: f64| u.clamp(0.0, 0.999999999);
    let mut scoped: Vec<&Area> = ranked.iter().filter(|a| !exclude.contains(&a.id)).collect();
    if scoped.is_empty() {
        return None;
    }
    let mut u = unit(random());
    if let Some(weights) = weights {
        let weighted: Vec<(f64, Vec<&Area>)> = STRATA.iter().filter_map(|s| Some((*weights.get(s)?, scoped.iter().copied().filter(|a| a.stratum == *s).collect::<Vec<_>>())))
            .filter(|w| !w.1.is_empty()).collect();
        let target = u * weighted.iter().fold(0.0, |sum, w| sum + w.0);
        let (mut acc, last) = (0.0, weighted.len().saturating_sub(1));
        for (i, (weight, areas)) in weighted.into_iter().enumerate() {
            if target < acc + weight || i == last {
                (u, scoped) = (unit((target - acc) / weight), areas);
                break;
            }
            acc += weight;
        }
    }
    let cutoff = scoped[(pool_size.max(1.0) as usize).min(scoped.len()) - 1].existing.len();
    scoped.retain(|a| a.existing.len() <= cutoff);
    Some(scoped[((u * scoped.len() as f64) as usize).min(scoped.len() - 1)])
}

const SOURCED_TITLE_MIN_WORDS: usize = 3;
const SOURCED_QUESTION_MIN_WORDS: usize = 8;

/// What a program can check of the rule that a sourced question is a plain, self-contained sentence a SHRINCS
/// implementer can read with no knowledge of this project: no project identifiers in the title or the question, a
/// title of a few words, and a question of at least a short sentence that asks something. Returns the reason it
/// fails, or None. Whether the question is a good one is for the people who answer it.
pub fn plain_question_issue(title: &str, question: &str) -> Option<String> {
    /// Project identifiers a reader outside the project cannot resolve. They belong in `targets`, not in the sentence.
    static PROJECT_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?-u:\b)(?:FND|SPC|COD|CON|IMP|QST|PIN|PRF|TVS|ADP|TASK|LSE|REV|DEC|COV|LEAD|GRV|IMN|ASK|EXP)-[A-Za-z0-9][A-Za-z0-9-]*").unwrap());
    let words = |s: &str| s.split(|c: char| js::trim(c.encode_utf8(&mut [0; 4])).is_empty()).filter(|w| !w.is_empty()).count();
    if let Some(id) = PROJECT_ID.find(title).or_else(|| PROJECT_ID.find(question)) {
        return Some(format!("project identifier {} in the text: name the document, file or function the way its reader would and put record IDs in targets", id.as_str()));
    }
    if words(title) < SOURCED_TITLE_MIN_WORDS {
        return Some(format!("title: at least {SOURCED_TITLE_MIN_WORDS} words that say what the question is about"));
    }
    if words(question) < SOURCED_QUESTION_MIN_WORDS {
        return Some(format!("question: a full sentence of at least {SOURCED_QUESTION_MIN_WORDS} words"));
    }
    (!question.contains('?')).then(|| "question: ask one question, ending in a question mark".into())
}

/// Centipoints for the questions one lease brought under a sourcing task. `full` (`policy/points.yaml`
/// `question_batch_full`) is the amount for a whole batch of `per_task` questions accepted as new. Fewer are paid pro
/// rata, rounded down per question, never more than `full`. Duplicates and refused questions are not counted here.
pub fn batch_pay(full: f64, per_task: f64, accepted: f64) -> f64 {
    if !(full > 0.0 && per_task > 0.0 && accepted > 0.0) {
        return 0.0;
    }
    if accepted >= per_task {
        return full.floor();
    }
    full.floor().min(accepted * (full / per_task).floor())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lines_and_labels() {
        assert_eq!([json!("16-25"), json!("3,10-12"), json!("9-4"), json!("all")].map(|l| line_count(Some(&l))), [Some(10.0), Some(4.0), Some(1.0), None]);
        assert_eq!(area_label(Some(" Section\u{a0}\n 5.2 ")), Some("Section 5.2".into()));
        assert_eq!((area_label(Some("ab")), area_label(Some("a \"quoted\" title"))), (None, None));
        assert_eq!((pin_key_of("PIN-R4-net-wallet"), bare_path("./SRC/qt")), ("net-wallet", "src/qt".into()));
    }

    #[test]
    fn wording_and_pay() {
        let q = "Does the signer reuse its counter after a restart?";
        assert_eq!(plain_question_issue("Counter after restart", q), None);
        assert!(plain_question_issue("About SPC-x now", q).unwrap().starts_with("project identifier SPC-x "));
        assert_eq!([batch_pay(125.0, 25.0, 25.0), batch_pay(125.0, 50.0, 3.0), batch_pay(0.0, 25.0, 3.0)], [125.0, 6.0, 0.0]);
    }
}
