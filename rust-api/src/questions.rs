//! Questions to the swarm (ADR 0039; ADR 0041). Any signed-in person can put a question before the agents. From a person at T1
//! or above, a maintainer or an implementer it becomes an open lead-research task at once. From a tier named in
//! `questions.review_tiers` (T0 observers) it first waits in the review queue: public, with no task, until a maintainer
//! approves it (the task opens) or rejects it. Both paths use the same machinery as implementer focus
//! (`implementers::store_ask`): add-only storage, content and bidi lints, the untrusted envelope on every read, the public
//! audit entry, the synthetic task, asker-cannot-claim and the daily cap. Credit follows ADR 0033: `follow_up_credit` only when
//! someone else's finding from the task is accepted. Mirrors api/src/questions.ts.
use crate::{
    audit::{AuditInput, append_audit},
    checker::{envelope::{envelope, new_boundary}, follow_ups::{derive_follow_ups, follow_up_policy, similar}},
    context::Ctx,
    implementers::{AskInput, AskKind, EntryRow, ask_policy, asks_today, contributor_text, is_implementer, open_ask_task, store_ask},
    js::{self, DAY, number_text},
    people::{PersonRow, effective_tier, is_maintainer, require_person, sync_exception},
    replenish::{SOURCED_SUBJECT_PREFIX, after_sourced_question, check_sourced_question, require_sourcing_room, sourced_duplicate_of, sourcing_lease_for},
    tasks::{live_state, task_row},
    util::{ApiError, Category, Error, Object, Res, fail, invalid, string_array},
};
use indexmap::IndexSet;
use rusqlite::params;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub const TITLE_MAX: usize = 200;
pub const QUESTION_MAX: usize = 1000;
pub const WHY_MAX: usize = 1000;
/// Audit ops of a queued question and of a decision on one. A rebuild replays them.
pub const QUEUE_OP: &str = "question.queue";
pub const REVIEW_OP: &str = "question.review";

pub struct QueuePolicy {
    /// Questions of these tiers wait for review.
    pub review_tiers: Vec<String>,
    pub queue_per_person_per_day: f64,
    pub queue_max_pending: f64,
}

/// `policy.rates.questions` over the defaults.
pub fn queue_policy(ctx: &Ctx) -> QueuePolicy {
    let key = |k| ["rates", "questions", k];
    let text = |v: &Value| v.as_str().map_or_else(|| js::stringify(v), str::to_owned);
    QueuePolicy {
        review_tiers: ctx.policy.at(&key("review_tiers")).and_then(Value::as_array).map_or_else(|| vec!["T0".into()], |t| t.iter().map(text).collect()),
        queue_per_person_per_day: ctx.policy.num(&key("queue_per_person_per_day")).unwrap_or(10.0),
        queue_max_pending: ctx.policy.num(&key("queue_max_pending")).unwrap_or(500.0),
    }
}

const QUESTION_LABEL: &str = "Question";
const TARGETS_MAX: usize = 20;
const FIELDS: [&str; 5] = ["title", "question", "why", "targets", "lease"];
/// Why a queued question is rejected. The review only checks that a question is minimally sensible, new and not abuse.
pub const REJECT_REASONS: [&str; 5] = ["not-sensible", "duplicate", "spam", "off-topic", "abuse"];
const NOTE_MAX: usize = 300;
const REVIEW_BATCH_MAX: usize = 100;

/// Task states after which a question no longer counts as open (for duplicates and on the site).
fn closed(state: Option<&str>) -> bool {
    matches!(state, Some("done" | "retired"))
}

/// Title and question of a stored body, "title\n\nquestion" (the title is one line).
fn split(body: &str) -> (&str, &str) {
    body.split_once("\n\n").unwrap_or((body, ""))
}

/// Live state and priority of a question's task.
fn task_state_of(ctx: &Ctx, id: Option<&str>) -> Res<Option<(String, f64)>> {
    let Some(t) = (match id.filter(|id| !id.is_empty()) { Some(id) => task_row(ctx, id)?, None => None }) else { return Ok(None) };
    Ok(Some((live_state(ctx, &t.id, &t.base_state, t.slots, None, None)?, t.priority)))
}

/// Anyone signed in may ask (ADR 0041); only a suspended account is refused.
fn require_asker(ctx: &Ctx, person: i64, request_id: &str) -> Res<PersonRow> {
    let p = sync_exception(ctx, require_person(ctx, person)?, request_id)?;
    if p.suspended_reason.as_ref().is_some_and(|r| !r.is_empty()) { fail(Category::NotEligible, "suspended") } else { Ok(p) }
}

fn pending_count(ctx: &Ctx) -> Res<i64> {
    ctx.db.count("SELECT COUNT(*) AS n FROM question_reviews WHERE decision = 'pending'", [])
}

/// Questions this person sent to the review queue today (UTC), whatever became of them.
fn queued_today(ctx: &Ctx, person: i64) -> Res<i64> {
    ctx.db.count(
        "SELECT COUNT(*) AS n FROM question_reviews r JOIN implementer_entries e ON e.id = r.question WHERE e.author = ? AND substr(r.queued_at, 1, 10) = ?",
        params![person, js::utc_day(ctx.now())],
    )
}

fn targets_of(v: Option<&Value>) -> Res<Vec<String>> {
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(vec![]) };
    // `^[A-Z]{3,5}-[A-Za-z0-9.-]{1,120}$`
    let is_target = |t: &String| t.split_once('-').is_some_and(|(p, n)| {
        (3..=5).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_uppercase()) && (1..=120).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    });
    match string_array(Some(v)).filter(|t| t.len() <= TARGETS_MAX && t.iter().all(is_target)) {
        Some(t) => Ok(t.into_iter().collect::<IndexSet<_>>().into_iter().collect()),
        None => invalid(format!("targets: up to {TARGETS_MAX} record IDs (e.g. [\"FND-000012\", \"SPC-wots-c\"])")),
    }
}

/// The open question or follow-up this one nearly repeats, if any: the follow-up rule (ADR 0016; `follow_ups.similarity`
/// and `min_tokens`) against open questions (ASK-, those waiting in the review queue included), implementer focus
/// questions (IMN-) and open follow-ups (LEAD-auto-). Rejected questions and `except` (the question itself, when a
/// queued one is approved) are not compared.
pub fn duplicate_of(ctx: &Ctx, title: &str, question: &str, except: Option<&str>) -> Res<Option<String>> {
    let p = follow_up_policy(&ctx.policy);
    let hit = |texts: [&str; 2]| texts.iter().any(|t| similar(t, title, &p) || similar(t, question, &p));
    let rejected: HashSet<String> = ctx.db.all::<String>("SELECT question FROM question_reviews WHERE decision = 'rejected'", [])?.into_iter().collect();
    for e in ctx.db.all::<EntryRow>("SELECT * FROM implementer_entries WHERE kind IN ('question', 'focus') ORDER BY at, id", [])? {
        if Some(e.id.as_str()) == except || rejected.contains(&e.id) || closed(task_state_of(ctx, e.round_task.as_deref())?.as_ref().map(|t| t.0.as_str())) {
            continue;
        }
        let (t, q) = split(&e.body);
        if hit([t, q]) {
            return Ok(Some(e.id));
        }
    }
    let leads = ctx.repo.as_ref().map(|r| derive_follow_ups(r)).unwrap_or_default();
    Ok(leads.into_iter().find(|d| d.state == "proposed" && hit([&d.title, &d.question])).map(|d| d.id))
}

fn seconds_to_next_utc_day(now: i64) -> f64 {
    ((DAY - now.rem_euclid(DAY)) as f64 / 1000.0).ceil().max(1.0)
}

/// POST /api/v1/questions `{title, question, why?, targets?}` (and the MCP tool ask_question). From a person at T1 or
/// above it opens a lead-research task at once (no approval step), up to `questions.auto_tasks_per_person_per_day` per
/// person per UTC day; past that the request is refused. Implementers and maintainers have no daily cap. From a tier in
/// `questions.review_tiers` (T0) the question is stored and waits in the review queue (ADR 0041): no task until a
/// maintainer approves it; at most `queue_per_person_per_day` per person per UTC day and `queue_max_pending` waiting
/// in total.
///
/// With `lease` (ADR 0040) the question is part of a question-sourcing batch: `lease` is the caller's active sourcing
/// lease. Such a question names the part the lease is about in `targets`, is written in plain words with no project
/// identifiers, is checked against all existing work (not only open questions), does not count toward the caller's
/// daily limit, and counts toward the batch (`dispatch.replenish.questions_per_task`), which ends the lease when full.
pub fn ask_question(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let asker = require_asker(ctx, person, request_id)?;
    if let Some(unknown) = body.keys().find(|k| !FIELDS.contains(&k.as_str())) {
        return invalid(format!("unknown field {unknown}: send title, question, why (optional), targets (optional), lease (only under a question-sourcing lease)"));
    }
    let title = contributor_text(ctx, body.get("title"), "title", None, Some(TITLE_MAX))?;
    if title.contains(['\r', '\n']) {
        return invalid("title: one line");
    }
    let question = contributor_text(ctx, body.get("question"), "question", None, Some(QUESTION_MAX))?;
    let why = match body.get("why").filter(|w| !w.is_null() && w.as_str() != Some("")) { Some(w) => Some(contributor_text(ctx, Some(w), "why", None, Some(WHY_MAX))?), None => None };
    let targets = targets_of(body.get("targets"))?;
    let pol = ask_policy(ctx, AskKind::Question);
    if !pol.auto_task {
        return fail(Category::NotEligible, "questions-closed: policy/rates.yaml questions.auto_task is off");
    }
    ctx.db.tx(|| {
        let src = match body.get("lease").filter(|l| !l.is_null()) { Some(l) => Some(sourcing_lease_for(ctx, person, l)?), None => None };
        if let Some(src) = &src {
            check_sourced_question(ctx, src, &title, &question, &targets)?;
            require_sourcing_room(ctx, src)?;
        }
        // Implementers and maintainers ask without a daily cap and never wait in the queue (owner decision 2026-12-13).
        let free = is_implementer(ctx, person)? || is_maintainer(ctx, person);
        let qp = queue_policy(ctx);
        let queued = src.is_none() && !free && qp.review_tiers.iter().any(|t| t == effective_tier(ctx, &asker));
        let limit = |reason: String, retry: f64| -> Res<Value> { Err(ApiError::new(Category::LimitReached, reason).retry(retry).into()) };
        if queued {
            if queued_today(ctx, person)? as f64 >= qp.queue_per_person_per_day {
                return limit(
                    format!("questions-per-day: at most {} questions per person per UTC day go to the review queue (policy/rates.yaml questions.queue_per_person_per_day)", number_text(qp.queue_per_person_per_day)),
                    seconds_to_next_utc_day(ctx.now()),
                );
            }
            if pending_count(ctx)? as f64 >= qp.queue_max_pending {
                return limit(
                    format!("question-queue-full: {} questions are waiting for review (policy/rates.yaml questions.queue_max_pending); try again later", number_text(qp.queue_max_pending)), 3600.0,
                );
            }
        } else if src.is_none() && !free && asks_today(ctx, AskKind::Question, person)? as f64 >= pol.daily_cap() {
            return limit(
                format!("questions-per-day: at most {} questions per person per UTC day (policy/rates.yaml questions)", number_text(pol.daily_cap())), seconds_to_next_utc_day(ctx.now()),
            );
        }
        let mut dup = duplicate_of(ctx, &title, &question, None)?;
        if dup.is_none() && src.is_some() {
            dup = sourced_duplicate_of(ctx, &title, &question)?;
        }
        if let Some(dup) = dup {
            let why = if src.is_some() {
                "existing work already asks or answers this (follow_ups.similarity); it is not counted toward the batch"
            } else {
                "an open question or follow-up already asks this (follow_ups.similarity); add to that one instead"
            };
            return Err(ApiError::new(Category::InvalidInput, format!("duplicate-of {dup}: {why}")).status(409).into());
        }
        let subject = src.as_ref().map_or_else(|| "general".into(), |s| format!("{SOURCED_SUBJECT_PREFIX}{}", s.lease.id));
        let entry = store_ask(ctx, AskKind::Question, person, AskInput { title, question, why, targets, subject }, !queued, request_id)?;
        if queued {
            let at = ctx.now_iso();
            ctx.db.run("INSERT INTO question_reviews (question, decision, queued_at) VALUES (?, 'pending', ?)", [&entry.id, &at])?;
            append_audit(ctx, AuditInput {
                at, actor: format!("u{person}"), op: QUEUE_OP, object: entry.id.clone(), new_state: Some("pending".into()), request_id: request_id.into(),
                data: json!({ "tier": effective_tier(ctx, &asker) }), ..Default::default()
            })?;
            return Ok(json!({
                "question": queued_view(ctx, &entry, None)?, "state": "pending-review", "task": null,
                "approval": "a maintainer checks that it is minimally sensible, new and not spam; once approved it joins the question list and its task opens for the swarm",
                "queue": { "position": pending_count(ctx)?, "list": "GET /api/v1/questions/queue" },
                "you": "Nothing more to do. You cannot claim the task. If someone else's finding from it is accepted you earn the follow-up credit (ADR 0033).",
            }));
        }
        let mut out = Object::new();
        if let Some(src) = &src {
            out.insert("sourcing".into(), after_sourced_question(ctx, src, request_id)?);
        }
        out.insert("question".into(), question_view(ctx, &entry, None)?);
        out.insert("state".into(), "open".into());
        out.insert("task".into(), json!(entry.round_task));
        out.insert("approval".into(), "none needed: the task is open for the swarm to claim".into());
        out.insert("you".into(), "You cannot claim this task. If someone else's finding from it is accepted you earn the follow-up credit (ADR 0033).".into());
        Ok(out.into())
    })
}

/// A question as the list shows it. `boundary`: None draws one.
pub fn question_view(ctx: &Ctx, r: &EntryRow, boundary: Option<&str>) -> Res<Value> {
    let boundary = boundary.map_or_else(|| new_boundary(ctx), str::to_owned);
    let (title, question) = split(&r.body);
    let task = task_state_of(ctx, r.round_task.as_deref())?;
    let state = task.as_ref().map(|t| t.0.as_str());
    let login = ctx.db.get::<String>("SELECT login FROM people WHERE id = ?", [r.author])?;
    let env = |text: &str| envelope(ctx, text, &r.id, Some(r.author), Some(&boundary));
    let targets: Vec<&str> = r.link.as_deref().filter(|l| !l.is_empty()).map(|l| l.split(',').collect()).unwrap_or_default();
    Ok(json!({
        "id": r.id, "label": QUESTION_LABEL, "asker": r.author, "asker_login": login, "at": r.at, "targets": targets, "task": r.round_task, "task_state": state,
        "state": if closed(state) { "closed" } else { "open" }, "priority": task.as_ref().map(|t| js::num(t.1)), "title": env(title), "question": env(question),
        "why": r.why.as_deref().map(env),
    }))
}

/// Every question on the formal list, oldest first, one envelope boundary per response (GET /api/v1/questions,
/// snapshot, export). A question waiting in the review queue or rejected there is not on it (ADR 0041).
/// `boundary`: None draws one. `target`: only the questions about this record or graph node.
pub fn question_views(ctx: &Ctx, boundary: Option<&str>, target: Option<&str>) -> Res<Vec<Value>> {
    let boundary = boundary.map_or_else(|| new_boundary(ctx), str::to_owned);
    let rows = ctx.db.all::<EntryRow>(
        "SELECT * FROM implementer_entries WHERE kind = 'question' AND id NOT IN (SELECT question FROM question_reviews WHERE decision != 'approved') ORDER BY at, id", [],
    )?;
    let about = |r: &&EntryRow| target.is_none_or(|t| r.link.as_deref().is_some_and(|l| l.split(',').any(|x| x == t)));
    rows.iter().filter(about).map(|r| question_view(ctx, r, Some(&boundary))).collect()
}

// ---- the review queue (ADR 0041) ---------------------------------------------------------------------------------------------

fn queued_view(ctx: &Ctx, r: &EntryRow, boundary: Option<&str>) -> Res<Value> {
    let Value::Object(mut out) = question_view(ctx, r, boundary)? else { unreachable!() };
    for k in ["state", "task", "task_state", "priority"] {
        out.shift_remove(k);
    }
    let queued_at = ctx.db.get::<String>("SELECT queued_at FROM question_reviews WHERE question = ?", [&r.id])?;
    out.insert("state".into(), "pending-review".into());
    out.insert("queued_at".into(), queued_at.unwrap_or_else(|| r.at.clone()).into());
    Ok(out.into())
}

/// How a maintainer decides queued questions; served with the queue.
fn how_to_review() -> Value {
    json!({
        "route": "POST /api/v1/admin/questions/review",
        "auth": "a maintainer's fresh browser session (Origin and CSRF token) and an Idempotency-Key header",
        "operator": "on the API host: hostctl control with {\"action\": \"question-review\", \"maintainer\": <maintainer id>, \"reason\": \"...\", \"decisions\": [...]} (ADR 0030)",
        "body": { "decisions": format!("up to {REVIEW_BATCH_MAX} of {{\"id\": \"ASK-...\", \"decision\": \"approve\" | \"reject\", \"reason\": one of {} (reject only), \"note\": optional, at most {NOTE_MAX} characters, \"force\": true to approve a near-duplicate}}", REJECT_REASONS.join(" | ")) },
        "check": ["minimally sensible: a question about SHRINCS, its specification, proofs, implementations or deployment that someone could answer with evidence", "new: not already asked or answered (duplicate_check)", "not spam, abuse or a flood from one account"],
        "not_checked": "whether the question is important or well worded: the swarm decides that by working it",
    })
}

crate::row! {
    struct DecidedRow {
        question: String, decision: String, reason: Option<String>, note: Option<String>, by: Option<i64>, decided_at: Option<String>, author: i64, round_task: Option<String>,
    }
}

/// GET /api/v1/questions/queue (public, like every record here): the questions waiting for review, oldest first, the
/// counts, and the most recent decisions. A rejected question's text is not repeated here; it stays in the audit log.
/// `boundary`: None draws one.
pub fn queue_view(ctx: &Ctx, boundary: Option<&str>) -> Res<Value> {
    let boundary = boundary.map_or_else(|| new_boundary(ctx), str::to_owned);
    let waiting = ctx.db.all::<EntryRow>(
        "SELECT e.* FROM implementer_entries e JOIN question_reviews r ON r.question = e.id WHERE r.decision = 'pending' ORDER BY r.queued_at, e.id", [],
    )?;
    let counts: HashMap<String, i64> = ctx.db.all::<(String, i64)>("SELECT decision, COUNT(*) AS n FROM question_reviews GROUP BY decision", [])?.into_iter().collect();
    let decided = ctx.db.all::<DecidedRow>(
        "SELECT r.*, e.author, e.round_task FROM question_reviews r JOIN implementer_entries e ON e.id = r.question WHERE r.decision != 'pending'
         ORDER BY r.decided_at DESC, r.question DESC LIMIT 50", [],
    )?;
    let pending = waiting.iter().map(|r| queued_view(ctx, r, Some(&boundary))).collect::<Res<Vec<_>>>()?;
    let n = |k: &str| counts.get(k).copied().unwrap_or(0);
    let qp = queue_policy(ctx);
    Ok(json!({
        "counts": { "pending": n("pending"), "approved": n("approved"), "rejected": n("rejected") },
        "limits": { "review_tiers": qp.review_tiers, "per_person_per_utc_day": js::num(qp.queue_per_person_per_day), "max_pending": js::num(qp.queue_max_pending) },
        "pending": pending,
        "recent_decisions": decided.iter().map(|r| json!({
            "id": r.question, "asker": r.author, "decision": r.decision, "reason": r.reason, "note": r.note, "by": r.by, "at": r.decided_at, "task": r.round_task,
        })).collect::<Vec<_>>(),
        "review": how_to_review(),
    }))
}

/// POST /api/v1/admin/questions/review `{decisions: [{id, decision, reason?, note?, force?}]}` (maintainers) and the maintainer
/// control. Approve: the question joins the formal list and its lead-research task opens, with the asker as its subject author.
/// Reject: the question never gets a task; `reason` is required. Each decision is its own transaction, so one bad item does
/// not undo the others; the result says what happened to each. A decision is final (add-only): a wrongly rejected
/// question is asked again.
pub fn review_questions(ctx: &Ctx, maintainer: i64, body: &Object, request_id: &str) -> Res<Value> {
    let Some(list) = body.get("decisions").and_then(Value::as_array).filter(|l| (1..=REVIEW_BATCH_MAX).contains(&l.len())) else {
        return invalid(format!("decisions: 1 to {REVIEW_BATCH_MAX} of {{id, decision, reason?, note?, force?}}"));
    };
    let results = list.iter().map(|d| {
        let id = d.get("id").and_then(Value::as_str).unwrap_or("");
        match review_one(ctx, maintainer, id, d, request_id) {
            Err(Error::Api(e)) => Ok(json!({ "id": id, "error": e.reason.as_deref().unwrap_or(e.category.text()) })),
            r => r,
        }
    }).collect::<Res<Vec<_>>>()?;
    Ok(json!({ "results": results, "pending": pending_count(ctx)? }))
}

fn review_one(ctx: &Ctx, maintainer: i64, id: &str, d: &Value, request_id: &str) -> Res<Value> {
    let Some(approve) = d.get("decision").and_then(Value::as_str).and_then(|d| match d { "approve" => Some(true), "reject" => Some(false), _ => None }) else {
        return invalid("decision: approve | reject");
    };
    let note = match d.get("note").filter(|n| !n.is_null() && n.as_str() != Some("")) { Some(n) => Some(contributor_text(ctx, Some(n), "note", None, Some(NOTE_MAX))?), None => None };
    ctx.db.tx(|| {
        let decision = ctx.db.get::<String>("SELECT decision FROM question_reviews WHERE question = ?", [id])?;
        let entry = ctx.db.get::<EntryRow>("SELECT * FROM implementer_entries WHERE id = ? AND kind = 'question'", [id])?;
        let (Some(decision), Some(e)) = (decision, entry) else { return invalid("id: not a question in the review queue") };
        if decision != "pending" {
            return invalid(format!("already {decision}"));
        }
        let at = ctx.now_iso();
        let audit = AuditInput {
            at: at.clone(), actor: format!("u{maintainer}"), op: REVIEW_OP, object: id.into(), prior_state: Some("pending".into()), request_id: request_id.into(), ..Default::default()
        };
        if !approve {
            let Some(reason) = d.get("reason").and_then(Value::as_str).filter(|r| REJECT_REASONS.contains(r)) else { return invalid(format!("reason: {}", REJECT_REASONS.join(" | "))) };
            ctx.db.run("UPDATE question_reviews SET decision = 'rejected', reason = ?, note = ?, by = ?, decided_at = ? WHERE question = ?", params![reason, note, maintainer, at, id])?;
            append_audit(ctx, AuditInput {
                new_state: Some("rejected".into()), reason: Some(reason.into()), data: json!({ "reason": reason, "note": note, "by": maintainer, "asker": e.author }), ..audit
            })?;
            return Ok(json!({ "id": id, "decision": "rejected", "reason": reason }));
        }
        if d.get("force") != Some(&Value::Bool(true)) {
            let (title, question) = split(&e.body);
            if let Some(dup) = duplicate_of(ctx, title, question, Some(id))? {
                return invalid(format!("duplicate-of {dup}: reject it with reason \"duplicate\", or approve with \"force\": true"));
            }
        }
        let task = open_ask_task(ctx, AskKind::Question, &e, request_id, &format!("u{maintainer}"))?;
        ctx.db.run("UPDATE question_reviews SET decision = 'approved', note = ?, by = ?, decided_at = ? WHERE question = ?", params![note, maintainer, at, id])?;
        append_audit(ctx, AuditInput { new_state: Some("approved".into()), data: json!({ "note": note, "by": maintainer, "asker": e.author, "task": task }), ..audit })?;
        Ok(json!({ "id": id, "decision": "approved", "task": task }))
    })
}

/// How to ask, served with the list (same text as /questions/ and llms.txt).
pub fn how_to_ask(ctx: &Ctx) -> Res<Value> {
    let pol = ask_policy(ctx, AskKind::Question);
    let qp = queue_policy(ctx);
    let tiers = if qp.review_tiers.is_empty() { "No tier".into() } else { qp.review_tiers.join(", ") };
    Ok(json!({
        "route": "POST /api/v1/questions",
        "mcp": "the ask_question tool of POST /api/v1/mcp with the same bearer token (no Idempotency-Key); draft_question and the ask-question prompt help word it",
        "auth": "Authorization: Bearer <access token> (protocol Part 3 device sign-in) and an Idempotency-Key header",
        "who": format!("any signed-in person. T1 or above, maintainers and implementers: the task opens at once. {tiers}: the question waits in the review queue (GET /api/v1/questions/queue) until a maintainer approves it"),
        "body": {
            "title": format!("required, one line, at most {TITLE_MAX} characters"), "question": format!("required, at most {QUESTION_MAX} characters"),
            "why": format!("optional, at most {WHY_MAX} characters"), "targets": "optional list of record IDs",
            "lease": "only under a question-sourcing lease (ADR 0040): your lease ID; the question then counts toward that batch, not toward your daily limit",
        },
        "limits": {
            "per_person_per_utc_day": pol.auto_tasks_per_person_per_day.map(js::num), "implementers_and_maintainers": "no daily cap",
            "queued_per_person_per_utc_day": js::num(qp.queue_per_person_per_day), "queue_max_pending": js::num(qp.queue_max_pending), "open": pol.auto_task,
        },
        "result": "an open lead-research task at once, or after approval for a queued question; the asker cannot claim it; near-duplicates of open questions and follow-ups are refused with the existing ID",
    }))
}
