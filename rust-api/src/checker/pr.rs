//! Pull request rules that the MCP tool `validate_draft` uses. Mirrors parts of checker/src/pr.ts.
//! Not ported: everything else of the gate. `files` is the one new file that a draft is.
use super::issues::{Issue, err};
use crate::js;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

/// What a PR head branch says (§7.2). Only the task is used here.
pub struct BranchInfo {
    pub task: Option<String>,
}

/// Parse a PR head branch per the §7.2 naming table. None when it matches no row.
pub fn parse_branch(branch: &str) -> Option<BranchInfo> {
    static WITH_TASK: LazyLock<[Regex; 2]> = LazyLock::new(|| [
        r"^t/(TASK-[0-9]{6,}|unsolicited-finding)/(?:LSE-)?[0-9]+/FND-[0-9]{6,}$", r"^t/(TASK-[0-9]{6,})/(?:LSE-)?[0-9]+$",
    ].map(|p| Regex::new(p).unwrap()));
    static OTHERS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:r/REV-[0-9]{6,}|w/FND-[0-9]{6,}|a/FND-[0-9]{6,}|[pm]/[a-z0-9]+(?:-[a-z0-9]+)*|orchestrator/[A-Za-z0-9._-]+/[0-9]+)$").unwrap()
    });
    if let Some(m) = WITH_TASK.iter().find_map(|p| p.captures(branch)) {
        return Some(BranchInfo { task: Some(m[1].to_owned()) });
    }
    OTHERS.is_match(branch).then_some(BranchInfo { task: None })
}

/// A task that the API made (cross-checks, re-asks, follow-ups).
fn is_generated(task: &str) -> bool {
    task.strip_prefix("TASK-9").is_some_and(|n| n.len() >= 5 && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Issue #36245: a graveyard record added or modified on a branch targeting a generated task (`TASK-900000+`) must carry
/// front-matter `task:` matching that task ID.
pub fn check_graveyard_task_required(branch: &BranchInfo, path: &str, data: &Value) -> Vec<Issue> {
    static GRAVEYARD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^graveyard/GRV-[0-9]+\.md$").unwrap());
    let Some(task) = branch.task.as_deref().filter(|t| is_generated(t) && GRAVEYARD.is_match(path)) else { return vec![] };
    if data.get("task").and_then(Value::as_str) == Some(task) {
        return vec![];
    }
    vec![err(path, "graveyard.task-required", format!("graveyard record for generated task {task} must set front-matter `task: {task}`"))]
}

/// A new finding, coverage or graveyard record answers the task of the branch it comes on. Its front-matter `task` (and a
/// graveyard `subject` naming a task) must be that task: settlement pays follow-up credit to the task's asker and marks
/// single-answer tasks answered from these fields, so pointing them at any other open task would retire it or mint credit for it.
pub fn check_record_task_binding(branch: &BranchInfo, path: &str, data: &Value) -> Vec<Issue> {
    static TASK_BOUND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:findings/FND-[^/]+/finding\.md|findings/coverage/COV-[^/]+\.md|graveyard/GRV-[^/]+\.md)$").unwrap());
    let Some(task) = branch.task.as_deref().filter(|_| TASK_BOUND.is_match(path)) else { return vec![] };
    let given = |key: &str| data.get(key).filter(|v| !v.is_null() && v.as_str() != Some("")).map(|v| js::string_of(Some(v)));
    let (own, subject) = (given("task"), given("subject").filter(|s| path.starts_with("graveyard/") && s.starts_with("TASK-")));
    let mut out = vec![];
    // A generated task (cross-checks, re-asks) legitimately records the older task it is about as the graveyard `subject`, so
    // only `task` is bound on those branches. There, a record whose `subject` names another task must say which task it
    // answers: the API counts such a record for its `task` only, and with no `task` it would count for the subject, a task
    // this branch has no lease on.
    if is_generated(task) && own.is_none() && let Some(s) = subject.as_ref().filter(|s| *s != task) {
        out.push(err(path, "record.task-mismatch", format!("this record's subject names task {s}, so it must also carry task: {task}, the task of this branch")));
    }
    for named in own.into_iter().chain(subject.filter(|_| !is_generated(task))).filter(|n| n != task) {
        out.push(err(path, "record.task-mismatch", format!("this record names task {named}, but the branch is for {task}")));
    }
    out
}
