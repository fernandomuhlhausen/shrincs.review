//! The board of open research questions. Both the publisher and the scheduled worker use this projection. No holds, mutations,
//! model calls or user lookups. Mirrors api/src/research.ts.
use crate::{
    checker::{envelope::{envelope, new_boundary}, research_whiteboard::{BLOCKER_DAYS, BLOCKER_LIMIT, ResearchQuestion, rank_questions, recent_council_roles}, text::locale_cmp},
    context::Ctx, controls::{mode, pauses}, js, task_catalog::read_research_catalog, tasks::{TaskRow, task_duplicate_texts}, util::{DAY, Error, Object, Res, iso, sha256},
};
use regex::Regex;
use rusqlite::params;
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, sync::LazyLock};

/// `proposed`: tasks whose blockers the scheduler leaves out (None for the public view, which shows all).
pub fn read_research_board(ctx: &Ctx, proposed: Option<&HashSet<String>>) -> Res<Value> {
    let now = ctx.now();
    let baseline = ctx.repo.as_ref().map_or("", |r| &r.baseline_current);
    // Distinct across reasons too. No holder identities, notes or guardrail releases reach the worker.
    let rows = ctx.db.all::<(String, i64, i64, i64, i64)>(
        "SELECT l.task, COUNT(DISTINCT l.holder) AS holders,
      COUNT(DISTINCT CASE WHEN l.release_reason = 'blocked-tool' THEN l.holder END) AS tools,
      COUNT(DISTINCT CASE WHEN l.release_reason = 'blocked-knowledge' THEN l.holder END) AS knowledge,
      COUNT(DISTINCT CASE WHEN l.release_reason = 'premise-doubtful' THEN l.holder END) AS premise
    FROM leases l JOIN tasks t ON l.task = t.id
    WHERE l.state = 'released' AND t.base_state = 'open' AND l.ended_at BETWEEN ? AND ?
      AND l.release_reason IN ('blocked-tool', 'blocked-knowledge', 'premise-doubtful')
      AND NOT EXISTS (SELECT 1 FROM audit a WHERE a.object = t.id AND a.op = 'task.rebaseline' AND a.at >= l.issued_at)
    GROUP BY l.task HAVING COUNT(DISTINCT l.holder) >= 2", params![iso(now - BLOCKER_DAYS * DAY), iso(now)])?;
    let paused: HashSet<String> = pauses(ctx)?.into_iter().map(|p| p.scope).collect();
    let tasks = read_research_catalog(ctx, &rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>())?;
    let counts: HashMap<&str, _> = rows.iter().map(|r| (r.0.as_str(), r)).collect();
    let (mut candidates, mut lookup, mut blockers): (Vec<ResearchQuestion>, HashMap<String, &Object>, Vec<(i64, &str, Value)>) = Default::default();
    let (mut flagged, mut omitted) = (0, 0);
    let enabled = !baseline.is_empty() && mode(ctx)? == "normal";
    for t in &tasks {
        let text = |k: &str| t.get(k).and_then(Value::as_str).unwrap_or("");
        let truthy = |k: &str| js::truthy(t.get(k));
        let (id, kind) = (text("id"), text("kind"));
        let lead = kind == "lead-research";
        if !enabled || text("state") != "open" || truthy("active") || truthy("fulfilled") || truthy("withheld") || text("baseline") != baseline
            || paused.contains(&format!("kind:{kind}")) || paused.contains(&format!("task:{id}")) || js::parse_date(text("available_at")).is_none_or(|at| at > now)
        {
            omitted += i64::from(lead);
            continue;
        }
        let blocked = counts.get(id);
        if let Some((task, holders, tools, knowledge, premise)) = blocked {
            blockers.push((*holders, task, json!({
                "task": id, "kind": kind, "holders": holders, "releases": { "blocked-knowledge": knowledge, "blocked-tool": tools, "premise-doubtful": premise },
            })));
        }
        if !lead {
            continue;
        }
        let subject = text("subject");
        if truthy("synthetic") && (subject.ends_with("#sourcing") || subject.ends_with("#misalignment")) {
            omitted += 1;
            continue;
        }
        flagged += i64::from(truthy("flagged"));
        if blocked.is_some() || truthy("flagged") {
            omitted += 1;
            continue;
        }
        let targets = match t.get("targets") {
            Some(Value::Array(a)) => a[..a.len().min(12)].to_vec().into(),
            Some(Value::String(s)) => js::slice(s, 0, 12).into(),
            _ => return Err(Error::Internal(format!("{id}: targets is not a list"))),
        };
        candidates.push(ResearchQuestion {
            task: id.to_owned(), source: subject.split('#').next().filter(|s| !s.is_empty()).unwrap_or(id).to_owned(), targets,
            priority: js::number_of(t.get("priority")), available_at: text("available_at").to_owned(),
        });
        lookup.insert(id.to_owned(), t);
    }
    let boundary = new_boundary(ctx);
    let eligible = candidates.len();
    let mut selected: Vec<Value> = vec![];
    for q in rank_questions(candidates) {
        let t = lookup[&q.task];
        let field = |k: &str| t.get(k).and_then(Value::as_str).map(str::to_owned);
        let row = TaskRow {
            id: q.task.clone(), kind: field("kind").unwrap_or_default(), title: field("title").unwrap_or_default(), subject: field("subject"), synthetic: i64::from(js::truthy(t.get("synthetic"))),
            ..Default::default()
        };
        let text = task_duplicate_texts(ctx, &row)?.join("\n");
        selected.push(json!({ "task": q.task, "source": q.source, "targets": q.targets, "priority": js::num(q.priority), "available_at": q.available_at, "text": js::slice(&text, 0, 800) }));
    }
    let revision = sha256(js::stringify(&json!([baseline, selected])));
    for q in &mut selected {
        q["text"] = envelope(ctx, q["text"].as_str().unwrap_or(""), q["task"].as_str().unwrap_or(""), None, Some(&boundary));
    }
    let blocked = blockers.len();
    // Apply the scheduler's exclusion before the cap so the next blocker can move up. The public view shows all.
    blockers.retain(|b| proposed.is_none_or(|p| !p.contains(b.1)));
    blockers.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| locale_cmp(a.1, b.1)));
    Ok(json!({
        "baseline": baseline, "revision": revision, "questions": selected, "eligible": eligible, "flagged": flagged, "omitted": omitted, "blocked": blocked,
        "blockers": blockers.into_iter().take(BLOCKER_LIMIT).map(|b| b.2).collect::<Vec<_>>(),
    }))
}

/// The board and `completed`. Only role names go back to the scheduler. A new assessment never receives an earlier answer.
pub fn read_research_brief(ctx: &Ctx) -> Res<Value> {
    static REWORK: LazyLock<Regex> = LazyLock::new(|| Regex::new("^pr\\.task-(split|merge|rescope|retire|reopen)$").unwrap());
    static TASK: LazyLock<Regex> = LazyLock::new(|| Regex::new("^TASK-[0-9]+$").unwrap());
    let now = ctx.now();
    // One day fits within 64 rows under the pass admission caps. Use server receipt time for proposal cooldown.
    let rows = ctx.db.all::<String>(
        "SELECT data FROM orchestrator_runs
    WHERE at > ? AND at <= ? ORDER BY at DESC, id DESC LIMIT 64", [iso(now - DAY), iso(now)])?;
    let runs = rows.iter().map(|r| js::parse(r).ok_or_else(|| Error::Internal("orchestrator_runs: data is not JSON".into()))).collect::<Res<Vec<_>>>()?;
    let mut proposed = HashSet::new();
    for r in runs.iter().filter(|r| r.get("dry_run") == Some(&Value::Bool(false))) {
        for a in r.get("actions").and_then(Value::as_array).into_iter().flatten() {
            let text = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or("");
            if text("status") == "done" && REWORK.is_match(text("type")) {
                proposed.extend(text("object").split(',').filter(|id| TASK.is_match(id)).map(str::to_owned));
            }
        }
    }
    let mut board = read_research_board(ctx, Some(&proposed))?;
    let tasks: HashSet<&str> = board["questions"].as_array().into_iter().flatten().filter_map(|q| q["task"].as_str()).collect();
    let completed = recent_council_roles(board["revision"].as_str().unwrap_or(""), &tasks, &runs, now);
    board["completed"] = json!(completed);
    Ok(board)
}
