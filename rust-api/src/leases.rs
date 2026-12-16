//! Leasing lifecycle (01 §3.2, §4.5, §5.4–5.7, §5.10, §6.2): eligibility, dispatch, heartbeat, extend, notes,
//! release, expiry sweep, submissions and ID reservation. Mirrors api/src/leases.ts.
//! Every mutation runs in BEGIN IMMEDIATE with its audit entry.
use crate::{
    audit::{AuditInput, append_audit}, autoreview::designations_fingerprint,
    checker::{
        derive::current_round, envelope::{envelope, new_boundary}, follow_ups::{DerivedLead, FOLLOW_UP_SUBJECT_PREFIX, derive_follow_ups, follow_up_policy},
        knowledge_web::{BuildAtlasOptions, KnowledgeAtlas, LeaseKnowledgeInput, build_knowledge_atlas, build_lease_knowledge_context},
        model::{AUTONOMY, MAX_SUBAGENTS, Member, RecordFile, RepoContent}, research_methods::research_method, text::{locale_cmp, tokens},
    },
    context::Ctx, controls::{clusters, is_paused, mode, paused_scopes}, db::{Args, is_unique_violation, number}, question_match::{QuestionMatchIndex, QuestionScope},
    graveyard_mission::{is_misalignment_task, record_misalignment_guardrail_release},
    guardrail::{guardrail_held_task_ids, held_from_agent, is_guardrail_held, settle_guardrail_release}, issue_map::{CallerFilterInput, suggest_alternatives}, js, lint::lint_text,
    people::{PersonRow, effective_tier, is_badge, is_conflicted, limits, new_account_allowance, on_probation, person_row, require_person, sync_exception},
    replenish::{is_sourcing, replenish, sourcing_progress, sourcing_refusal},
    tasks::{
        answered_duplicates, LIVE_LEASE_SQL, SlotCounts, TaskRow, UNBOUNDED, UNSOLICITED, Withheld, WithheldSets, all_slot_counts, answer_of, answer_record_authors,
        answer_record_lease, answered_duplicate_index, answered_or_pending_task_ids, derive_ctx, has_pending_answer, live_state, memoized_reads, next_id, question_pick_embargo, record_review_history,
        settle_answered, single_answer_kinds, task_display_title, task_duplicate_texts, task_row, unique_pin_ids, withheld, withheld_sets,
    },
    throughput::{is_schnitzel, throughput},
    util::{
        ApiError, Category, DAY, Error, GUARDRAIL_REASON, HOUR, MIN, Ms, Object, Res, canonical, fail, hex, iso, not_found, numbers, parse_json, parse_json_or, parse_object, sev_rank, sha256,
        string_array, strings, tier_rank,
    },
    window::{BACKLOG_REFUSAL, WINDOW_OBJECT, WINDOW_PROMOTE, is_backlogged, refill_window, task_window},
};
use indexmap::{IndexMap, IndexSet};
use parking_lot::Mutex;
use regex::Regex;
use rusqlite::params;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::{cell::OnceCell, collections::{HashMap, HashSet}, path::{Component, Path, PathBuf}, sync::{Arc, LazyLock}};

crate::row! {
    /// Stored lease, before projecting the agent JSON and related records for the public API.
    pub struct LeaseRow {
        pub id: String,
        pub task: String,
        pub slot: i64,
        pub holder: i64,
        pub kind: String,
        pub agent: String,
        pub issued_at: String,
        pub last_heartbeat_at: String,
        pub expires_at: String,
        pub hard_deadline: String,
        pub extensions_used: i64,
        /// The writer converts an unbounded decimal points_basis to Number; SQLite can store it as REAL.
        pub points_locked: Option<f64>,
        /// "active" | "released" | "expired" | "fulfilled" | "revoked"
        pub state: String,
        pub release_reason: Option<String>,
        pub ended_at: Option<String>,
        pub hb_seq: f64,
        pub ext_seq: f64,
        pub last_checkpoint_at: String,
        pub reassigned_at: Option<String>,
        pub public_reason: Option<String>,
        pub exclusive: i64,
        pub picked: i64,
    }
}

pub fn lease_row(ctx: &Ctx, id: &str) -> Res<Option<LeaseRow>> {
    ctx.db.get("SELECT * FROM leases WHERE id = ?", [id])
}

/// Without its list the policy is broken, and this fails as `undefined.includes` does: an answer would let people claim reviews.
fn in_required_list(ctx: &Ctx, list: &'static str, kind: &str) -> Res<bool> {
    match ctx.policy.at(&["leases", list]) {
        Some(Value::Array(kinds)) => Ok(kinds.iter().any(|k| k == kind)),
        _ => Err(Error::Internal(format!("leases.{list} is not a list"))),
    }
}
pub fn is_review_kind(ctx: &Ctx, kind: &str) -> Res<bool> {
    in_required_list(ctx, "review_kinds", kind)
}
pub fn is_finding_kind(ctx: &Ctx, kind: &str) -> Res<bool> {
    in_required_list(ctx, "finding_producing_kinds", kind)
}

// ---- model families -----------------------------------------------------------------------------

/// Model family = vendor of the declared model (REQ-303, REQ-594). Routed IDs name the host first
/// (`openai/gpt-6.1-sol`, `fireworks-ai/accounts/fireworks/models/deepseek-…`, `claude-agent/opus`), so the model is the
/// last `/` segment; its first token is mapped to its vendor (ADR 0024). Unknown names fall back to that first token.
pub fn model_family(model: &str) -> String {
    let m = model.to_lowercase();
    let m = js::trim(&m);
    let last = m.split('/').rfind(|s| !s.is_empty()).unwrap_or(m);
    let token = last.split(|c: char| matches!(c, '-' | '_' | ':' | '.') || js::is_space(c)).next().filter(|t| !t.is_empty()).unwrap_or(last);
    match token {
        "claude" | "opus" | "sonnet" | "haiku" => "anthropic",
        "gpt" | "o1" | "o3" | "o4" => "openai",
        "gemini" | "gemma" => "google",
        t => t,
    }.to_owned()
}

/// Every family a declaration touched: the primary model plus its subagents (ADR 0024). Used for the dispatch
/// tie-break only. REQ-594's "families represented" counts the primary `model` alone, so one run with subagents
/// never satisfies it by itself. The primary model's family comes first (`rank_candidates` relies on it).
pub fn declared_families(agent: &Value) -> Vec<String> {
    let subagents = agent.get("subagents").and_then(Value::as_array).into_iter().flatten();
    let mut out: Vec<String> = vec![];
    for m in std::iter::once(agent).chain(subagents).filter_map(|a| a.get("model")?.as_str()).filter(|m| !m.is_empty()) {
        let f = model_family(m);
        if !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

/// Dispatch tie-break weight for a caller (`fams` from `declared_families`, primary first) against the declarations
/// already on a task (ADR 0024): 2 when the primary families clash, 1 when any family either side touched clashes
/// (subagents included), 0 otherwise. Lower sorts first, so a long subagent list never outweighs a primary clash.
pub fn family_clash(fams: &[String], on_task: &[Value]) -> u8 {
    let primary = |a: &Value| a.get("model").and_then(Value::as_str).filter(|m| !m.is_empty()).map(model_family);
    if fams.first().is_some_and(|f| on_task.iter().any(|a| primary(a).as_ref() == Some(f))) {
        return 2;
    }
    u8::from(on_task.iter().flat_map(declared_families).any(|f| fams.contains(&f)))
}

// ---- attention list (REQ-531, REQ-532) --------------------------------------------------------

pub struct AttentionItem {
    pub kind: &'static str,
    pub object: String,
    pub since: String,
    pub blocks_leasing: bool,
    pub detail: Option<String>,
}

impl AttentionItem {
    fn to_json(&self) -> Value {
        let mut v = json!({ "kind": self.kind, "object": self.object, "since": self.since, "blocks_leasing": self.blocks_leasing });
        if let Some(d) = &self.detail {
            v["detail"] = d.as_str().into();
        }
        v
    }
}

/// Newest advisory items returned per kind; `total` gives the full count (the table only grows).
pub const ADVISORY_ITEMS_PER_KIND: i64 = 100;

/// Effective heartbeat time for expiry, extend silence and stale-lease warnings: the later of the holder's stored
/// heartbeat and the lease's meta `outage_grace` recovery time, capped at `now` so no future heartbeat is reported.
/// The heartbeat rate limit uses the stored actual `last_heartbeat_at` only.
pub fn effective_last_heartbeat_at(stored: &str, outage_grace_at: Option<&str>, now: Ms) -> String {
    let at = js::parse_date(stored).max(outage_grace_at.filter(|g| !g.is_empty()).and_then(js::parse_date));
    at.map_or_else(|| stored.to_owned(), |at| iso(at.min(now)))
}

/// Meta outage-grace recovery time stored for a lease, or None before any outage grace has applied.
fn lease_outage_grace_at(ctx: &Ctx, id: &str) -> Res<Option<String>> {
    ctx.db.get_meta(&format!("outage_grace:{id}"))
}

/// What blocks or needs the person's attention now.
pub fn blocking_obligations(ctx: &Ctx, person: i64) -> Res<Vec<AttentionItem>> {
    let now = ctx.now();
    let block_after = js::number_of(ctx.policy.at(&["leases", "attention_block_hours"])) * HOUR as f64;
    let overdue = |at: &str| js::parse_date(at).is_some_and(|t| (now - t) as f64 > block_after);
    let mut items = vec![];
    let failing = ctx.db.all::<(i64, String)>("SELECT pr, failing_since FROM prs WHERE author = ? AND state = 'open' AND failing_since IS NOT NULL", [person])?;
    for (pr, since) in failing {
        items.push(AttentionItem { kind: "failing-pr", object: format!("PR#{pr}"), blocks_leasing: overdue(&since), since, detail: None });
    }
    let interval = js::number_of(ctx.policy.at(&["leases", "heartbeat_interval_minutes"])) * MIN as f64;
    for l in ctx.db.all::<LeaseRow>("SELECT * FROM leases WHERE holder = ? AND state = 'active'", [person])? {
        let due = if l.expires_at < l.hard_deadline { &l.expires_at } else { &l.hard_deadline };
        let heartbeat_at = effective_last_heartbeat_at(&l.last_heartbeat_at, lease_outage_grace_at(ctx, &l.id)?.as_deref(), now);
        if *due <= iso(now) {
            items.push(AttentionItem { kind: "overdue-lease", object: l.id.clone(), since: due.clone(), blocks_leasing: overdue(due), detail: Some("finish or release".into()) });
        } else if js::parse_date(&heartbeat_at).is_some_and(|t| (now - t) as f64 > 2.0 * interval) {
            items.push(AttentionItem {
                kind: "stale-lease", object: l.id.clone(), since: heartbeat_at, blocks_leasing: false, detail: Some("heartbeat or release".into()),
            });
        } else if let Some(st) = stuck_state(ctx, &l, now)?.filter(|st| st.attention) {
            let what = if st.blocked { "last note is an obstacle that says blocked or waiting" } else { "no note or submission progress" };
            items.push(AttentionItem {
                kind: "stuck-lease", object: l.id.clone(), since: st.since, blocks_leasing: false,
                detail: Some(format!("{what}; post progress, submit or release before {} (then released as no-progress)", st.release_at)),
            });
        }
        if let Some(t) = task_row(ctx, &l.task)? && let Some(w) = other_answer_warning(ctx, &t, &l)? {
            items.push(AttentionItem { kind: w.kind, object: l.id.clone(), since: w.since.unwrap_or(l.issued_at), blocks_leasing: false, detail: Some(w.detail.into()) });
        }
    }
    Ok(items)
}

/// GET /me/attention: the blocking list, and shared suggestions for everyone (protocol: optional, never blocking),
/// newest first per kind, capped. The suggestions are left out when `advisory` is false.
pub fn attention(ctx: &Ctx, person: i64, advisory: bool) -> Res<Value> {
    let items: Vec<Value> = blocking_obligations(ctx, person)?.iter().map(AttentionItem::to_json).collect();
    let mut queues = vec![];
    let kinds = if advisory { ctx.db.all::<(String, i64)>("SELECT kind, COUNT(*) AS n FROM advisory GROUP BY kind ORDER BY kind", [])? } else { vec![] };
    for (kind, total) in kinds {
        let list = ctx.db.all::<String>("SELECT object FROM advisory WHERE kind = ? ORDER BY at DESC, object LIMIT ?", params![kind, ADVISORY_ITEMS_PER_KIND])?;
        queues.push(json!({ "kind": kind, "items": list, "total": total }));
    }
    Ok(json!({ "blocking_obligations": items, "advisory_queues": queues }))
}

/// Live early-warning for an active lease holder when another contributor has already answered or opened a PR on the
/// same task (or the task's base_state moved to done by someone else). Never warns about the holder's own PR or record.
pub struct TaskWarning {
    pub kind: &'static str,
    pub detail: &'static str,
    /// Only with `task-already-answered`.
    pub answers: Option<Vec<String>>,
    pub prs: Vec<i64>,
    pub since: Option<String>,
}

impl TaskWarning {
    pub fn to_json(&self) -> Value {
        let mut v = json!({ "kind": self.kind, "detail": self.detail });
        if let Some(a) = &self.answers {
            v["answers"] = json!(a);
        }
        v["prs"] = json!(self.prs);
        if let Some(s) = &self.since {
            v["since"] = s.as_str().into();
        }
        v
    }
}

pub fn other_answer_warning(ctx: &Ctx, t: &TaskRow, l: &LeaseRow) -> Res<Option<TaskWarning>> {
    let done = t.base_state == "done";
    if l.state != "active" || is_misalignment_task(t) || (!done && !ctx.policy.lists(&["dispatch", "single_answer_kinds"], &t.kind)) {
        return Ok(None);
    }
    let merged = ctx.db.all::<(i64, String)>(
        "SELECT pr, MIN(updated_at) AS updated_at FROM (
          SELECT p.pr AS pr, p.updated_at AS updated_at
          FROM submissions s JOIN leases l2 ON l2.id = s.lease JOIN prs p ON p.pr = s.pr
          WHERE l2.task = ?1 AND l2.id != ?2 AND (s.closing = 1 OR s.finding_id IS NOT NULL) AND p.state = 'merged'
          UNION ALL
          SELECT p.pr AS pr, p.updated_at AS updated_at
          FROM prs p JOIN leases l2 ON l2.id = p.lease
          WHERE l2.task = ?1 AND l2.id != ?2 AND p.state = 'merged'
        ) GROUP BY pr ORDER BY pr", [&t.id, &l.id],
    )?;
    let own_merged = ctx.db.exists(
        "SELECT p.pr FROM prs p
        WHERE p.state = 'merged' AND (
          p.lease = ?1
          OR p.pr IN (SELECT s.pr FROM submissions s WHERE s.lease = ?1 AND (s.closing = 1 OR s.finding_id IS NOT NULL))
        ) LIMIT 1", [&l.id],
    )?;
    let ans = answer_of(ctx, &t.id, &t.kind)?;
    let is_own = |r: &String| match answer_record_lease(ctx, r) {
        Some(lease) => lease == l.id,
        // Records with an optional `lease` field (e.g. graveyard) may omit it; fall back to author match.
        None => answer_record_authors(ctx, r).contains(&l.holder),
    };
    let (own, other): (Vec<String>, Vec<String>) = ans.as_ref().map(|a| a.records.clone()).unwrap_or_default().into_iter().partition(is_own);
    // Never warn a holder whose own PR or record for this lease already merged (including multi-slot reviews on quorum).
    if own_merged || !own.is_empty() {
        return Ok(None);
    }
    let other_lease = ans.as_ref().is_some_and(|a| a.leases.iter().any(|id| *id != l.id));
    if done || !merged.is_empty() || !other.is_empty() || other_lease {
        let state_at = if done {
            ctx.db.get::<String>("SELECT at FROM audit WHERE object = ? AND op = 'task.state' AND new_state = 'done' ORDER BY seq DESC LIMIT 1", [&t.id])?
        } else { None };
        let times = merged.iter().map(|r| r.1.clone()).chain(ans.and_then(|a| a.merged_at)).chain(state_at);
        return Ok(Some(TaskWarning {
            kind: "task-already-answered", detail: "this task is already answered/done; stop and release with reason already-reported", since: times.filter(|s| !s.is_empty()).min(),
            answers: Some(other), prs: merged.into_iter().map(|r| r.0).collect(),
        }));
    }
    let open = ctx.db.all::<(i64, String)>(
        "SELECT pr, MIN(updated_at) AS updated_at FROM (
          SELECT s.pr AS pr, COALESCE(p.updated_at, s.at) AS updated_at
          FROM submissions s JOIN leases l2 ON l2.id = s.lease LEFT JOIN prs p ON p.pr = s.pr
          WHERE l2.task = ?1 AND l2.id != ?2 AND (s.closing = 1 OR s.finding_id IS NOT NULL) AND COALESCE(p.state, 'open') = 'open'
          UNION ALL
          SELECT p.pr AS pr, p.updated_at AS updated_at
          FROM prs p JOIN leases l2 ON l2.id = p.lease
          WHERE l2.task = ?1 AND l2.id != ?2 AND p.state = 'open'
        ) GROUP BY pr ORDER BY pr", [&t.id, &l.id],
    )?;
    Ok((!open.is_empty()).then(|| TaskWarning {
        kind: "answer-in-review", detail: "another pull request is already open for this task; review before continuing", answers: None,
        since: open.iter().map(|r| r.1.clone()).filter(|s| !s.is_empty()).min(), prs: open.into_iter().map(|r| r.0).collect(),
    }))
}

// ---- stuck leases (session 21) ----------------------------------------------------------------

pub struct StuckState {
    /// The last note says blocked or waiting; otherwise there was no progress.
    pub blocked: bool,
    /// When the lease became stuck: its last blocked/waiting note, or `no_progress_minutes` after its last progress.
    pub since: String,
    pub attention: bool,
    pub release: bool,
    pub release_at: String,
}

/// Whether an active lease is stuck (policy leases.stuck). Progress is a note that does not say blocked/waiting, or a
/// linked submission; heartbeats are not progress. A note says blocked only when its type is in `blocked_note_types`
/// (policy: `obstacle`; absent = every type) and its text matches `blocked_note_pattern`, so a progress note such as
/// "no longer blocked" is progress (issue 356). None when the rule is off, the lease has a submission, or it is not
/// stuck yet.
pub fn stuck_state(ctx: &Ctx, l: &LeaseRow, now: Ms) -> Res<Option<StuckState>> {
    let Some(rule) = ctx.policy.at(&["leases", "stuck"]).filter(|r| js::truthy(Some(r)) && l.state == "active") else { return Ok(None) };
    if ctx.db.exists("SELECT 1 AS x FROM submissions WHERE lease = ? LIMIT 1", [&l.id])? {
        return Ok(None);
    }
    let minutes = |k: &str| (js::number_of(rule.get(k)) * MIN as f64) as i64;
    let notes = ctx.db.all::<(String, String, String)>("SELECT type, content, at FROM notes WHERE lease = ? ORDER BY seq", [&l.id])?;
    // `new RegExp(undefined)` matches everything.
    let pattern = rule.get("blocked_note_pattern").map_or_else(String::new, |p| js::string_of(Some(p)));
    let pattern = js::regex(&pattern, "i").ok_or_else(|| Error::Internal("leases.stuck.blocked_note_pattern: invalid".into()))?;
    let types = rule.get("blocked_note_types").filter(|t| js::truthy(Some(t)));
    let says_blocked = notes.last().filter(|(kind, content, _)| types.is_none_or(|t| strings(Some(t)).contains(kind)) && pattern.find(content).is_some());
    let since = match says_blocked {
        Some((_, _, at)) => js::parse_date(at),
        None => {
            // A question accepted under a question-sourcing lease is progress too (ADR 0040): it stands in for a note.
            // Outage-recovery grace (`applyWorkerOutageGrace`, issue #28884) also advances the no-progress baseline.
            let grace = lease_outage_grace_at(ctx, &l.id)?.filter(|g| !g.is_empty());
            let last = std::iter::once(l.issued_at.clone()).chain(grace).chain(notes.iter().map(|n| n.2.clone())).chain(sourcing_progress(ctx, &l.id)?).max();
            last.and_then(|at| js::parse_date(&at)).map(|at| at + minutes("no_progress_minutes"))
        }
    };
    // `toISOString` of an unreadable date throws.
    let since = since.ok_or_else(|| Error::Internal(format!("{}: RangeError: Invalid Date", l.id)))?;
    if now < since {
        return Ok(None);
    }
    let release_at = since + minutes("release_after_minutes");
    Ok(Some(StuckState {
        blocked: says_blocked.is_some(), since: iso(since), attention: now >= since + minutes("attention_after_minutes"), release: now >= release_at, release_at: iso(release_at),
    }))
}

// ---- eligibility (REQ-542, REQ-593) -------------------------------------------------------------

/// Tool names are free text on both sides: tasks say "Python 3" or "regtest node built from PIN-R1-net-node", profiles
/// say "python" or "regtest". Exact matching hid such tasks from everyone whose profile used another spelling. A tool
/// is compared by a key: the known tools the protocol names (3.6) and the node a regtest task needs are matched by
/// keyword (the first that matches), anything else by its lower-case words. From pull request 1209.
pub fn tool_key(name: &str) -> String {
    static KEYWORDS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [(r"\bpython\b|\bpython ?[0-9]", "python"), (r"\bregtest\b", "regtest"), (r"\brust\b|\bcargo\b", "rust"), (r"\blean\b", "lean"), (r"\brocq\b|\bcoq\b", "rocq"), (r"\bbun\b", "bun")]
            .map(|(re, key)| (Regex::new(&re.replace(r"\b", r"(?-u:\b)")).unwrap(), key)).into()
    });
    static OTHER: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^a-z0-9]+").unwrap());
    let s = name.to_lowercase();
    let s = js::trim(&s);
    KEYWORDS.iter().find(|(re, _)| re.is_match(s)).map_or_else(|| OTHER.replace_all(s, " ").trim().to_owned(), |(_, key)| (*key).to_owned())
}

/// What a person can work on.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Capability {
    pub tracks: Vec<String>,
    pub tools: Vec<String>,
}

/// The stored profile, with the lists of a request's `profile` in place of its own.
pub fn capability_of(p: &PersonRow, request: Option<&Value>) -> Capability {
    let stored = parse_object(&p.capability);
    let list = |k: &str| string_array(request.and_then(|r| r.get(k))).or_else(|| string_array(stored.get(k))).unwrap_or_default();
    Capability { tracks: list("tracks"), tools: list("tools") }
}

/// The person's leases and links, read once for a pass over many tasks.
pub struct EligibilityPreload {
    holder_active_or_fulfilled: HashSet<String>,
    holder_any: HashSet<String>,
    badge_held: bool,
    clusters: Vec<Vec<i64>>,
    /// Subjects the person reviewed, read when the first task asks.
    reviewed: OnceCell<Vec<String>>,
}

/// Where in `repo.findings` the first one with an ID is.
struct FindingAt(HashMap<String, usize>);
impl FindingAt {
    fn of(repo: &RepoContent) -> FindingAt {
        FindingAt(repo.findings.iter().enumerate().rev().map(|(i, b)| (b.finding.id().to_owned(), i)).collect())
    }
}

impl EligibilityPreload {
    /// Whether the person reviewed `finding` or a round of it: `subject = finding OR subject LIKE 'finding#%'`.
    fn reviewed(&self, ctx: &Ctx, person: i64, finding: &str) -> Res<bool> {
        let all = match self.reviewed.get() {
            Some(all) => all,
            None => { let rows = ctx.db.all("SELECT subject FROM review_history WHERE reviewer = ?", [person])?; self.reviewed.get_or_init(|| rows) }
        };
        // LIKE ignores the case of ASCII letters, and an ID holds no wildcard.
        Ok(all.iter().any(|s| s == finding || (s.len() > finding.len() && s.as_bytes()[finding.len()] == b'#' && s.as_bytes()[..finding.len()].eq_ignore_ascii_case(finding.as_bytes()))))
    }
    /// Whether the person holds an active or fulfilled lease on the task.
    pub fn holds(&self, task: &str) -> bool {
        self.holder_active_or_fulfilled.contains(task)
    }
    /// The flagged clusters the person is in.
    pub fn clusters_of(&self, person: i64) -> Vec<Vec<i64>> {
        self.clusters.iter().filter(|m| m.contains(&person)).cloned().collect()
    }
}

pub fn preload_eligibility(ctx: &Ctx, person: i64) -> Res<EligibilityPreload> {
    let rows = ctx.db.all::<(String, String)>("SELECT task, state FROM leases WHERE holder = ?", [person])?;
    Ok(EligibilityPreload {
        holder_active_or_fulfilled: rows.iter().filter(|r| r.1 == "active" || r.1 == "fulfilled").map(|r| r.0.clone()).collect(),
        holder_any: rows.into_iter().map(|r| r.0).collect(), badge_held: is_badge(ctx, person), clusters: clusters(ctx)?, reviewed: OnceCell::new(),
    })
}

/// Why `p` cannot take task `t`, or None. Callers that ask about one task make the preload for it.
pub fn ineligible(ctx: &Ctx, p: &PersonRow, t: &TaskRow, cap: &Capability, on_probation: bool, conflicted: bool, pre: &EligibilityPreload) -> Res<Option<String>> {
    let no = |reason: &str| Ok(Some(reason.to_owned()));
    // Launch switch (ADR 0032): every kind and slot is open to T1+; the task keeps its min_tier for later.
    let min = ["T0", "T1", "T2", "T3", "T4", "T5"].iter().position(|x| *x == t.min_tier).unwrap_or(1) as i64;
    let need = if ctx.policy.on(&["tiers", "launch_open_tiers"]) { min.min(1) } else { min };
    if tier_rank(effective_tier(ctx, p)) < need {
        return no("tier");
    }
    if conflicted && t.kind != UNSOLICITED {
        return no("conflict");
    }
    if on_probation && is_finding_kind(ctx, &t.kind)? {
        return no("probation");
    }
    if t.skill_track != "general" && !cap.tracks.contains(&t.skill_track) {
        return no("track");
    }
    let have: HashSet<String> = cap.tools.iter().map(|x| tool_key(x)).collect();
    let needed = parse_json_or(&t.tools, json!([]));
    if !needed.is_array() {
        return Err(Error::Internal(format!("{}: tools is not a list", t.id)));
    }
    if strings(Some(&needed)).iter().map(|x| tool_key(x)).any(|x| x != "none" && !have.contains(&x)) {
        return no("tools");
    }
    if t.kind == UNSOLICITED {
        let limit = |k: &str| ctx.policy.num(&["dispatch", "unsolicited_finding_limits", k]).filter(|n| *n >= 0.0);
        if let Some(max) = limit("max_concurrent_per_person") {
            let sql = format!("SELECT COUNT(*) AS n FROM leases l, (SELECT ? AS now) clock WHERE l.holder = ? AND l.task = ? AND {LIVE_LEASE_SQL}");
            if ctx.db.count(&sql, params![ctx.now_iso(), p.id, UNSOLICITED])? as f64 >= max {
                return no("limit:unsolicited-concurrent");
            }
        }
        if let Some(max) = limit("max_per_person_per_hour") {
            let n = ctx.db.count("SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND task = ? AND issued_at > ?", params![p.id, UNSOLICITED, iso(ctx.now() - HOUR)])?;
            if n as f64 >= max {
                return no("limit:unsolicited-hourly");
            }
        }
        return Ok(None);
    }
    let authors = numbers(Some(&parse_json(Some(&t.subject_authors))));
    let in_cluster = || pre.clusters.iter().any(|m| m.contains(&p.id) && authors.iter().any(|a| m.contains(a)));
    let subject = t.subject.as_deref().unwrap_or("");
    // ADR 0033: a follow-up's auto task is for others; the asker (subject_authors) cannot claim it.
    // The same holds for an implementer's focus task (`<IMN>#focus`, ADR 0025 item 8) and for a question put to the
    // swarm (`<ASK>#question`, ADR 0039).
    if t.synthetic == 1 && (subject.starts_with("LEAD-auto-") || subject.ends_with("#focus") || subject.ends_with("#question") || is_misalignment_task(t)) {
        if authors.contains(&p.id) {
            return no("independence:own-question");
        }
        if in_cluster() {
            return no("independence:flagged-cluster");
        }
    }
    // Question sourcing (ADR 0040): one person holds few sourcing leases at once and per day (`dispatch.replenish`).
    if let Some(why) = sourcing_refusal(ctx, p.id, t)? {
        return no(why);
    }
    let review = is_review_kind(ctx, &t.kind)?;
    if if review { &pre.holder_any } else { &pre.holder_active_or_fulfilled }.contains(&t.id) {
        return no("independence:already-holds-slot");
    }
    if !review {
        return Ok(None);
    }
    if authors.contains(&p.id) {
        return no("independence:own-work");
    }
    // A second look or escalation needs independent reviewers: nobody who already reviewed this finding.
    if let Some(finding) = subject.strip_suffix("#second-look").or_else(|| subject.strip_suffix("#escalation")) {
        let before = pre.reviewed(ctx, p.id, finding)?;
        let in_repo = ctx.repo.as_ref().and_then(|r| r.findings.get(*r.memo.get(|| FindingAt::of(r)).0.get(finding)?))
            .is_some_and(|b| b.reviews.iter().any(|r| r.get("authors").and_then(|a| a.get(0)).and_then(Value::as_i64) == Some(p.id)));
        if before || in_repo {
            return no("independence:reviewed-before");
        }
    }
    // Per-author cap (policy quorum.independence.reviewed_author_per_30d; 0 = off, owner decision, ADR 0032).
    let cap30 = ctx.policy.number(&["quorum", "independence", "reviewed_author_per_30d"], 0.0);
    if cap30 > 0.0 {
        let since = iso(ctx.now() - 30 * DAY);
        for a in &authors {
            let n = ctx.db.count("SELECT COUNT(DISTINCT subject) AS n FROM review_history WHERE reviewer = ? AND author = ? AND at >= ?", params![p.id, a, since])?;
            if n as f64 >= cap30 {
                return no("independence:reviewed-author-cap-30d");
            }
        }
    }
    if in_cluster() {
        return no("independence:flagged-cluster");
    }
    if t.badge_slots > 0.0 && !pre.badge_held && !free_slots(ctx, t)?.iter().any(|s| *s as f64 > t.badge_slots) {
        return no("badge-slot-reserved");
    }
    Ok(None)
}

/// Slot numbers without an active or fulfilled lease, from 1.
pub fn free_slots(ctx: &Ctx, t: &TaskRow) -> Res<Vec<i64>> {
    let used = ctx.db.all::<i64>("SELECT slot FROM leases WHERE task = ? AND state IN ('active','fulfilled')", [&t.id])?;
    Ok((1..=t.slots as i64).filter(|s| !used.contains(s)).collect())
}

// ---- duplicates of answered and held work --------------------------------------------------------

/// Per-kind exact duplicate-question lookup for `rank_candidates`, scoped by task `kind`, baseline and target set so
/// holding or answering one kind (e.g. `lead-research`) never blocks another kind (e.g. `proof-new`) or a different
/// question/scope. Answered tasks come from the cached `answered_duplicate_index` (0 SQL rows in steady state / on repo answers), while in-review and
/// held tasks are indexed directly from the active tasks in memory. This is the second half: held and in review.
fn live_duplicate_index(ctx: &Ctx, tasks: &[TaskRow], strict_kinds: &[String], strict: &WithheldSets) -> Res<HashMap<String, QuestionMatchIndex>> {
    let mut out: HashMap<String, QuestionMatchIndex> = HashMap::new();
    for t in tasks.iter().filter(|t| is_strict(strict_kinds, t) && !strict.answered.contains(&t.id) && (strict.in_review.contains(&t.id) || strict.held.contains(&t.id))) {
        let texts = task_duplicate_texts(ctx, t)?;
        if !texts.is_empty() {
            out.entry(t.kind.clone()).or_insert_with(|| QuestionMatchIndex::new(&ctx.policy)).add(&t.id, &texts, &QuestionScope::of_row(t));
        }
    }
    Ok(out)
}

/// A task one merged answer settles, sourcing and misalignment tasks aside.
fn is_strict(strict_kinds: &[String], t: &TaskRow) -> bool {
    strict_kinds.contains(&t.kind) && !is_sourcing(t) && !is_misalignment_task(t)
}

// ---- next task / claim -------------------------------------------------------------------------

/// Protocol F10: an organisation owner or admin account (governance/org-admins.yaml) can never submit.
pub fn org_admin_entry<'a>(ctx: &'a Ctx, p: &PersonRow) -> Option<&'a Member> {
    ctx.governance.org_admins.iter().find(|a| a.id == p.id || (!p.login.is_empty() && a.login.to_lowercase() == p.login.to_lowercase()))
}

pub const ORG_ADMIN_REFUSAL: &str = "org-admin-account: protocol F10 forbids working with an organisation owner or admin GitHub account, so this account can never submit. \
    Sign in with a separate non-admin GitHub account and declare it in governance/conflicts.yaml (relationship: second account of this login) before claiming tasks.";

pub fn preflight(ctx: &Ctx, p: &PersonRow, want_research: bool, on_probation: bool) -> Res {
    // Behind policy leases.refuse_org_admin_claims, default off (owner decision 2026-12-11; protocol 0.3.3 draft).
    if ctx.policy.on(&["leases", "refuse_org_admin_claims"]) && org_admin_entry(ctx, p).is_some() {
        return fail(Category::NotEligible, ORG_ADMIN_REFUSAL);
    }
    match mode(ctx)?.as_str() {
        "paused" => return fail(Category::Paused, "global-pause"),
        "degraded-no-leases" if want_research => return fail(Category::Paused, "degraded-no-leases"),
        _ => {}
    }
    if tier_rank(effective_tier(ctx, p)) < 1 && !is_conflicted(ctx, p)? {
        return fail(Category::NotEligible, "tier");
    }
    if !is_schnitzel(ctx, p.id)? {
        let blocking: Vec<String> = blocking_obligations(ctx, p.id)?.iter().filter(|i| i.blocks_leasing).map(|i| format!("{}:{}", i.kind, i.object)).collect();
        if !blocking.is_empty() {
            return fail(Category::AttentionRequired, blocking.join(","));
        }
    }
    let lim = limits(ctx, p, Some(on_probation))?;
    if ctx.db.count("SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND state = 'active'", [p.id])? as f64 >= lim.leases {
        return fail(Category::LimitReached, "concurrent-leases");
    }
    if let Some(a) = new_account_allowance(ctx, p, Some(on_probation))?.filter(|a| a.used >= a.total) {
        return fail(Category::LimitReached, format!(
            "new-account-leases: a GitHub account under {} days old can take {} leases in all. The limit ends when one of your outputs is accepted (tier T2) or a maintainer extends it: file an eligibility exception request.",
            js::number_text(a.under_days), js::number_text(a.total),
        ));
    }
    Ok(())
}

/// REQ-216 cooldown: a Next-task cooldown (ADR 4005). It is checked by next-task (and its sign-in peek) only: claims
/// take no review task (`review-tasks-are-assigned-only`), so a cooldown has no bearing on them (issue 356).
pub fn check_cooldown(ctx: &Ctx, p: &PersonRow) -> Res {
    let now = ctx.now();
    let Some(until) = p.cooldown_until.as_ref().filter(|u| !u.is_empty() && **u > iso(now)) else { return Ok(()) };
    if is_schnitzel(ctx, p.id)? {
        return Ok(());
    }
    let wait = (js::parse_date(until).unwrap_or(now) - now) as f64 / 1000.0;
    Err(ApiError::new(Category::LimitReached, "cannot-assess-cooldown").retry(wait.ceil()).into())
}

/// REQ-546 review debt; waived whenever open eligible review slots < active callers.
pub fn review_debt(ctx: &Ctx, p: &PersonRow) -> Res<f64> {
    let rule = |k: &str| js::number_of(ctx.policy.at(&["dispatch", "review_debt", k]));
    if !ctx.policy.lists(&["dispatch", "review_debt", "applies_to_tiers"], effective_tier(ctx, p)) || is_badge(ctx, p.id) {
        return Ok(0.0);
    }
    let findings = ctx.db.count("SELECT COUNT(DISTINCT s.finding_id) AS n FROM submissions s JOIN leases l ON l.id = s.lease WHERE l.holder = ? AND s.finding_id IS NOT NULL", [p.id])?;
    let mut a = Args::default();
    let sql = format!("SELECT COUNT(*) AS n FROM leases WHERE holder = {} AND state = 'fulfilled' AND kind IN {}", a.put(p.id), a.list(ctx.policy.strings(&["leases", "review_kinds"])));
    let reviews = ctx.db.count(&sql, a.params())?;
    Ok(((findings as f64 - rule("free_findings")) * rule("reviews_per_finding") - reviews as f64).max(0.0))
}

/// REQ-546 (ADR 4005): with review debt, finding-producing kinds are withheld unless the free slots on review tasks
/// open to the caller are fewer than the distinct active lease holders (+1 for the caller). Next-task and claim both
/// decide here, from the same slot count (issue 356).
pub fn review_debt_withholds(ctx: &Ctx, p: &PersonRow, open_review_slots: impl FnOnce() -> Res<usize>) -> Res<bool> {
    if review_debt(ctx, p)? <= 0.0 {
        return Ok(false);
    }
    let callers = ctx.db.count("SELECT COUNT(DISTINCT holder) AS n FROM leases WHERE state = 'active' AND holder != ?", [p.id])? + 1;
    Ok(open_review_slots()? as i64 >= callers)
}

/// A directed question (ADR 0037 amendment of 2026-12-12, `dispatch-2`): while the launch switch `launch_open_tiers`
/// is on, a task of a `dispatch.directed_kinds` kind (any kind when the key is absent) whose priority is at least
/// `dispatch.directed_priority_min`. Next-task offers its free slots before ordinary reviews (only high/critical
/// finding reviews come first), and review debt (REQ-546) does not withhold it. Without the key, or with the launch
/// switch off, no task is directed and the ADR 4005 order applies unchanged.
/// A question already answered by a merged deliverable (`answer_of`, ADR 0037 amendment, dispatch-3) is not directed:
/// it ranks as ordinary work, so the directed slots go to unanswered questions first. Without `id` that is not checked.
pub fn is_directed(ctx: &Ctx, id: Option<&str>, kind: &str, priority: f64) -> Res<bool> {
    let Some(min) = directed_min(ctx) else { return Ok(false) };
    if priority < min || directed_kinds(ctx).is_some_and(|k| !k.iter().any(|k| k == kind)) {
        return Ok(false);
    }
    let Some(id) = id else { return Ok(true) };
    Ok(answer_of(ctx, id, kind)?.is_none() && !has_pending_answer(ctx, id, kind)?)
}
fn directed_min(ctx: &Ctx) -> Option<f64> {
    ctx.policy.num(&["dispatch", "directed_priority_min"]).filter(|_| ctx.policy.on(&["tiers", "launch_open_tiers"]))
}
fn directed_kinds(ctx: &Ctx) -> Option<Vec<String>> {
    ctx.policy.at(&["dispatch", "directed_kinds"]).filter(|v| v.is_array()).map(|v| strings(Some(v)))
}

/// Tasks next-task does not offer `person` again (ADR 0037 amendment, dispatch-3; issues 1139, 1155): those on which
/// they released a lease with a reason in `dispatch.no_reoffer_release_reasons`. They found the work done, the premise
/// doubtful or the scope wrong; offering the same task again only costs another release. A claim by name still works.
pub fn declined_tasks(ctx: &Ctx, person: i64) -> Res<HashSet<String>> {
    let listed = ctx.policy.at(&["dispatch", "no_reoffer_release_reasons"]).filter(|v| v.is_array());
    let mut reasons = listed.map_or_else(|| ["already-reported", "premise-doubtful", "out-of-scope"].map(str::to_owned).into(), |v| strings(Some(v)));
    // A guardrail release (ADR 0043) always counts: the same model would stop on the same task again.
    reasons.push(GUARDRAIL_REASON.into());
    let mut a = Args::default();
    let sql = format!("SELECT DISTINCT task FROM leases WHERE holder = {} AND state = 'released' AND release_reason IN {}", a.put(person), a.list(reasons));
    Ok(ctx.db.all::<String>(&sql, a.params())?.into_iter().collect())
}

/// Open, unpaused tasks the dispatcher can hand out now (the standing unsolicited-finding task is claimed by name). With the
/// active task window on (ADR 0041) only active tasks are read, through tasks_active_available. That index holds no
/// backlog row, so the backlog is never scanned, whatever its size.
pub fn dispatchable_tasks(ctx: &Ctx) -> Res<Vec<TaskRow>> {
    let paused = paused_scopes(ctx)?;
    if paused.global {
        return Ok(vec![]);
    }
    let sql = if task_window(ctx).enabled {
        "SELECT * FROM tasks INDEXED BY tasks_active_available WHERE base_state = 'open' AND backlog = 0 AND available_at <= ? AND id != ?"
    } else {
        "SELECT * FROM tasks WHERE base_state = 'open' AND available_at <= ? AND id != ?"
    };
    let mut rows = ctx.db.all::<TaskRow>(sql, params![ctx.now_iso(), UNSOLICITED])?;
    rows.retain(|t| !paused.kinds.contains(&t.kind) && !paused.tasks.contains(&t.id));
    Ok(rows)
}

/// Whether a synthetic `finding-review` task carries `deprioritized_review_priority` (Class 6, excluded from review-debt coercion).
fn is_deprioritized_review_task(ctx: &Ctx, t: &TaskRow) -> bool {
    let floor = ctx.policy.num(&["dispatch", "deprioritized_review_priority"]).unwrap_or(-1.0);
    t.kind == "finding-review" && floor >= 0.0 && if floor > 0.0 { t.priority > 0.0 && t.priority <= floor } else { t.priority == 0.0 }
}

/// What the leases of one task tell the dispatcher.
#[derive(Default)]
struct OnTask {
    counts: SlotCounts,
    /// The last end (or start) of a review of an object.
    last_review: Option<String>,
    /// The declarations on its active and fulfilled leases.
    agents: Vec<String>,
}

/// By task, for the tasks that `dispatchable_tasks` can give. Every other lease would be read for nothing, and most leases are on
/// tasks that are done.
fn leases_of_offered(ctx: &Ctx, agents: bool) -> Res<HashMap<String, OnTask>> {
    let offered = if task_window(ctx).enabled { "tasks t INDEXED BY tasks_active_available" } else { "tasks t" };
    let backlog = if task_window(ctx).enabled { "AND t.backlog = 0" } else { "" };
    let agent = if agents { "l.agent" } else { "NULL" };
    let mut out: HashMap<String, OnTask> = HashMap::new();
    let rows = ctx.db.all::<(String, i64, i64, String, Option<String>)>(&format!(
        "SELECT l.task, l.state = 'active', l.state = 'fulfilled', CASE WHEN l.kind IN ('object-review', 'statement-check') THEN COALESCE(l.ended_at, l.issued_at) ELSE '' END,
          CASE WHEN l.state IN ('active', 'fulfilled') THEN {agent} END
         FROM {offered} CROSS JOIN leases l ON l.task = t.id WHERE t.base_state = 'open' {backlog} AND t.available_at <= ? AND t.id != ?"
    ), params![ctx.now_iso(), UNSOLICITED])?;
    for (task, active, fulfilled, reviewed, agent) in rows {
        let on = out.entry(task).or_default();
        on.counts.active += active;
        on.counts.fulfilled += fulfilled;
        on.last_review = on.last_review.take().max(Some(reviewed).filter(|r| !r.is_empty()));
        on.agents.extend(agent);
    }
    Ok(out)
}

pub struct Candidate {
    pub t: TaskRow,
    /// 0 high/critical finding review, 1 other finding review (priority 60),
    /// 2 starved other review (statement-check/object-review idle with 0 active holders >= review_starvation_hours),
    /// 3 directed question (>= 50), 4 other review, 5 newcomer track, 6 the rest (incl. bulk lead-research capped < 50),
    /// 7 deprioritized finding review.
    pub class: u8,
    ratio: f64,
    same_family: u8,
    /// Share of the task's slots already fulfilled: reviews closer to quorum are preferred on a tie (issue 356);
    /// non-review tasks prefer fewer fulfilled slots so untouched questions are offered first.
    done: f64,
    review: bool,
    deprioritized_review: bool,
    directed: bool,
}

/// Per-track active-window task counts used to explain a no-work reply (track mismatch vs window starvation).
#[derive(Default)]
pub struct TrackDiagnostics {
    active: HashMap<String, usize>,
    track_excluded: HashMap<String, usize>,
    excluded_reasons: HashMap<String, HashMap<String, usize>>,
}

impl TrackDiagnostics {
    fn exclude(&mut self, track: &str, reason: &str) {
        if reason == "track" {
            *self.track_excluded.entry(track.to_owned()).or_default() += 1;
        }
        *self.excluded_reasons.entry(track.to_owned()).or_default().entry(reason.to_owned()).or_default() += 1;
    }
}

fn track_of(t: &TaskRow) -> &str {
    if t.skill_track.is_empty() { "general" } else { &t.skill_track }
}

#[derive(Default)]
pub struct Ranked {
    /// Best first (REQ-591 order).
    pub eligible: Vec<Candidate>,
    /// How many tasks each rule excluded, in the order the rules first applied.
    pub reasons: IndexMap<String, usize>,
    pub tracks: TrackDiagnostics,
}

/// Eligible open tasks for `p`, best first, plus exclusion counts. Takes no lease. `fams`: `declared_families` of the caller.
/// `guardrail_held`: tasks on hold from the caller's model (ADR 0043).
pub fn rank_candidates(ctx: &Ctx, p: &PersonRow, cap: &Capability, fams: &[String], guardrail_held: Option<&HashSet<String>>, on_probation: bool) -> Res<Ranked> {
    let mut out = Ranked::default();
    let degraded = mode(ctx)? == "degraded-no-leases";
    let newcomer = !ctx.db.exists("SELECT 1 FROM leases WHERE holder = ? AND state = 'fulfilled'", [p.id])?;
    let newcomer_track = ctx.policy.str(&["dispatch", "newcomer_first_track"]).unwrap_or("general");
    // One time for all candidates: else a review could be starved only because it is looked at later.
    let now = ctx.now();
    let starvation = Some(js::number_of(ctx.policy.at(&["dispatch", "review_starvation_hours"])) * HOUR as f64).filter(|h| h.is_finite() && *h > 0.0);
    let declined = declined_tasks(ctx, p.id)?;
    let preload = preload_eligibility(ctx, p.id)?;
    let strict_kinds = single_answer_kinds(ctx);
    let strict = withheld_sets(ctx, answered_or_pending_task_ids(ctx)?)?;
    let (directed_min, directed_kinds) = (directed_min(ctx), directed_kinds(ctx));
    let tasks = dispatchable_tasks(ctx)?;
    let mut leases = leases_of_offered(ctx, !fams.is_empty())?;

    // Duplicates are looked up only when a task that could be offered has a title long enough to compare.
    let min_tokens = follow_up_policy(&ctx.policy).min_tokens;
    let withheld_now = |t: &TaskRow| strict.answered.contains(&t.id) || strict.in_review.contains(&t.id) || strict.held.contains(&t.id);
    let mut check = false;
    if !(strict.answered.is_empty() && strict.in_review.is_empty() && strict.held.is_empty()) {
        for t in tasks.iter().filter(|t| is_strict(&strict_kinds, t) && !withheld_now(t)) {
            if task_duplicate_texts(ctx, t)?.iter().any(|x| tokens(x).len() as f64 >= min_tokens) {
                check = true;
                break;
            }
        }
    }
    let cache = answered_duplicates(ctx);
    let live = if check { live_duplicate_index(ctx, &tasks, &strict_kinds, &strict)? } else { HashMap::new() };
    let answered = if check && !strict.answered.is_empty() { Some(answered_duplicate_index(ctx, &cache, &strict_kinds, &strict.answered, &tasks)?) } else { None };

    for t in tasks {
        let review = is_review_kind(ctx, &t.kind)?;
        if degraded && !review {
            continue;
        }
        let track = track_of(&t).to_owned();
        *out.tracks.active.entry(track.clone()).or_default() += 1;
        let mut exclude = |why: &str| {
            *out.reasons.entry(why.to_owned()).or_insert(0) += 1;
            out.tracks.exclude(&track, why);
        };
        if declined.contains(&t.id) {
            exclude("released-before");
            continue;
        }
        // ADR 0043: a task on hold after guardrail releases is not offered to the models the hold covers.
        if guardrail_held.is_some_and(|h| h.contains(&t.id)) {
            exclude("guardrail-held");
            continue;
        }
        let OnTask { counts, last_review, agents } = leases.remove(&t.id).unwrap_or_default();
        if t.slots != UNBOUNDED && (counts.active + counts.fulfilled) as f64 >= t.slots {
            out.tracks.exclude(&track, "slots-full");
            continue;
        }
        // Strict issue rule (dispatch-5) + active 3-minute reservations: a task with a live reservation is never offered by next-task.
        let why = if strict.reserved.contains(&t.id) {
            Some(Withheld::InProgress)
        } else if !strict_kinds.contains(&t.kind) || is_misalignment_task(&t) {
            None
        } else if strict.answered.contains(&t.id) {
            Some(Withheld::Answered)
        } else if strict.in_review.contains(&t.id) {
            Some(Withheld::AnswerInReview)
        } else {
            strict.held.contains(&t.id).then_some(Withheld::InProgress)
        };
        if let Some(why) = why {
            exclude(why.text());
            continue;
        }
        if check && is_strict(&strict_kinds, &t) {
            let (texts, scope) = (task_duplicate_texts(ctx, &t)?, QuestionScope::of_row(&t));
            if answered.as_ref().and_then(|a| a.get(&t.kind)).is_some_and(|i| i.find(&texts, &scope, Some(&t.id)).is_some()) {
                exclude("duplicate-answered");
                continue;
            }
            if live.get(&t.kind).is_some_and(|i| i.find(&texts, &scope, Some(&t.id)).is_some()) {
                exclude("duplicate-in-progress");
                continue;
            }
        }
        if let Some(why) = ineligible(ctx, p, &t, cap, on_probation, false, &preload)? {
            exclude(&why);
            continue;
        }
        let deprioritized_review = review && is_deprioritized_review_task(ctx, &t);
        let finding_review = review && !deprioritized_review && t.kind == "finding-review";
        let high = finding_review && sev_rank(t.subject_severity.as_deref().unwrap_or("")) >= 3;
        let last = last_review.and_then(|at| js::parse_date(&at)).into_iter().chain(js::parse_date(&t.available_at)).max().unwrap_or(0);
        let starved = review && !deprioritized_review && t.kind != "finding-review" && counts.active == 0 && starvation.is_some_and(|s| (now - last) as f64 >= s);
        let directed = directed_min.is_some_and(|min| t.priority >= min) && directed_kinds.as_ref().is_none_or(|k| k.contains(&t.kind))
            && !strict.answered.contains(&t.id) && !strict.in_review.contains(&t.id);
        let class = if deprioritized_review { 7 } else if high { 0 } else if finding_review { 1 } else if starved { 2 } else if directed { 3 } else if review { 4 }
            else if newcomer && t.skill_track == newcomer_track { 5 } else { 6 };
        let share = |n: i64| if t.slots == 0.0 { 0.0 } else { n as f64 / t.slots };
        out.eligible.push(Candidate {
            class, ratio: share(if review { counts.active } else { counts.active + counts.fulfilled }), done: share(counts.fulfilled),
            same_family: if agents.is_empty() { 0 } else { family_clash(fams, &agents.iter().map(|a| parse_json(Some(a))).collect::<Vec<_>>()) }, review, deprioritized_review, directed, t,
        });
    }
    drop(answered);
    // Review debt (REQ-546): finding-producing kinds blocked until debt is paid, unless waived. The eligible non-deprioritized
    // review candidates are exactly the set `openReviewSlotsFor` counts for a claim. Directed questions are never withheld.
    let open_slots = || out.eligible.iter().filter(|c| c.review && !c.deprioritized_review).try_fold(0, |n, c| Ok(n + free_slots(ctx, &c.t)?.len()));
    if review_debt_withholds(ctx, p, open_slots)? {
        let before = out.eligible.len();
        let mut keep = out.eligible.iter().map(|c| Ok(!is_finding_kind(ctx, &c.t.kind)? || c.directed)).collect::<Res<Vec<bool>>>()?.into_iter();
        let tracks = &mut out.tracks;
        out.eligible.retain(|c| {
            let keep = keep.next() == Some(true);
            if !keep {
                tracks.exclude(track_of(&c.t), "review-debt");
            }
            keep
        });
        if before != out.eligible.len() {
            out.reasons.insert("review-debt".into(), before - out.eligible.len());
        }
    }
    out.eligible.sort_by(|a, b| {
        a.class.cmp(&b.class).then(a.ratio.total_cmp(&b.ratio)).then(b.t.priority.total_cmp(&a.t.priority)).then(a.same_family.cmp(&b.same_family))
            .then(if a.review && b.review { b.done.total_cmp(&a.done) } else { a.done.total_cmp(&b.done) }).then_with(|| locale_cmp(&a.t.id, &b.t.id))
    });
    Ok(out)
}

/// Kinds suggested as a first task (ADR 0019): documentation and graph curation, when one is available.
pub const FIRST_TASK_KINDS: [&str; 2] = ["explainer-module", "graph-curation"];

/// Read-only peek for the sign-in result (ADR 0019): the task next-task would rank first for this person, preferring
/// FIRST_TASK_KINDS. Takes no lease, no randomness; None when nothing is eligible or the person can't lease now.
pub fn peek_first_task(ctx: &Ctx, p: &PersonRow) -> Res<Option<TaskRow>> {
    let peek = || {
        let on_probation = on_probation(ctx, p)?;
        preflight(ctx, p, false, on_probation)?;
        check_cooldown(ctx, p)?;
        if is_conflicted(ctx, p)? {
            return Ok(None);
        }
        let mut eligible = rank_candidates(ctx, p, &capability_of(p, None), &[], None, on_probation)?.eligible;
        let first = eligible.iter().position(|c| FIRST_TASK_KINDS.contains(&c.t.kind.as_str())).unwrap_or(0);
        Ok((!eligible.is_empty()).then(|| eligible.swap_remove(first).t))
    };
    match peek() {
        Err(Error::Api(_)) => Ok(None),
        r => r,
    }
}

/// `trackCountText`
fn track_count_text<'a>(m: impl IntoIterator<Item = (&'a String, &'a usize)>) -> String {
    let mut entries: Vec<_> = m.into_iter().filter(|e| *e.1 > 0).collect();
    entries.sort_by(|a, b| b.1.cmp(a.1).then_with(|| locale_cmp(a.0, b.0)));
    if entries.is_empty() {
        return "none".into();
    }
    let mut shown: Vec<String> = entries.iter().take(8).map(|(track, n)| format!("{track} ({n})")).collect();
    if entries.len() > 8 {
        shown.push(format!("+{} more", entries.len() - 8));
    }
    shown.join(", ")
}

/// Open backlog tasks by skill track, read only to explain the rare no-work reply; the active window path never calls it.
fn open_backlog_counts_by_track(ctx: &Ctx) -> Res<HashMap<String, usize>> {
    if !task_window(ctx).enabled {
        return Ok(HashMap::new());
    }
    let rows = ctx.db.all::<(String, i64)>(
        "SELECT skill_track, COUNT(*) AS n FROM tasks INDEXED BY tasks_backlog_kind WHERE base_state = 'open' AND backlog = 1 AND available_at <= ? GROUP BY skill_track", [ctx.now_iso()],
    )?;
    Ok(rows.into_iter().map(|(track, n)| (if track.is_empty() { "general".into() } else { track }, n as usize)).collect())
}

fn track_reason_text(tracks: &TrackDiagnostics) -> String {
    let mut by_track: Vec<_> = tracks.excluded_reasons.iter().collect();
    if by_track.is_empty() {
        return "none".into();
    }
    by_track.sort_by(|a, b| locale_cmp(a.0, b.0));
    by_track.into_iter().map(|(track, reasons)| {
        let mut reasons: Vec<_> = reasons.iter().collect();
        reasons.sort_by(|a, b| b.1.cmp(a.1).then_with(|| locale_cmp(a.0, b.0)));
        format!("{track}: {}", reasons.into_iter().map(|(reason, n)| format!("{reason} ({n})")).collect::<Vec<_>>().join(", "))
    }).collect::<Vec<_>>().join("; ")
}

/// The no-work reason, with track diagnostics and profile/backlog hints when track eligibility is an exclusion.
/// `from_request`: the request sent its own tracks; otherwise the stored ones count.
fn no_work_reason(ctx: &Ctx, top: Option<&str>, cap: &Capability, from_request: bool, stored_tracks: &[String], tracks: &TrackDiagnostics) -> Res<Option<String>> {
    let base = top.map(|top| format!("no eligible task (most common exclusion: {top})"));
    if top != Some("track") && tracks.track_excluded.is_empty() {
        return Ok(base);
    }
    let with_general = |tracks: &[String]| std::iter::once("general".to_owned()).chain(tracks.iter().filter(|t| *t != "general").cloned()).collect::<Vec<_>>();
    let eligible = with_general(&cap.tracks);
    let profile = if from_request {
        format!("resolved from per-call profile tracks [{}] (stored profile tracks [{}])", eligible.join(", "), with_general(stored_tracks).join(", "))
    } else {
        format!("resolved from stored profile tracks [{}]{}", eligible.join(", "), if stored_tracks.is_empty() { " (empty; general is always eligible)" } else { "" })
    };
    let backlog = open_backlog_counts_by_track(ctx)?;
    let total: usize = backlog.values().sum();
    let missing = |track: &String| !eligible.contains(track);
    let missing_active: Vec<_> = tracks.track_excluded.iter().filter(|e| missing(e.0)).collect();
    let (missing_backlog, eligible_backlog): (Vec<_>, Vec<_>) = backlog.iter().partition(|e| missing(e.0));
    let mut hint = vec![
        format!("profile: {profile}; a per-call \"profile\":{{\"tracks\":[...],\"tools\":[...]}} on POST /leases/next replaces the stored profile for that call, while PUT /me/profile saves it"),
        format!("active-window tasks by track: {}", track_count_text(&tracks.active)),
        format!("excluded by track: {}", track_count_text(&tracks.track_excluded)),
        format!("active-window exclusion reasons by track: {}", track_reason_text(tracks)),
        format!("open backlog tasks: {total}{}", if total > 0 { format!(" ({})", track_count_text(&backlog)) } else { String::new() }),
    ];
    if !eligible_backlog.is_empty() {
        hint.push(format!("backlog for eligible tracks: {}", track_count_text(eligible_backlog)));
    }
    if !missing_active.is_empty() || !missing_backlog.is_empty() {
        hint.push(format!("tracks missing from profile (active {}; backlog {}); add them to your profile", track_count_text(missing_active), track_count_text(missing_backlog)));
    }
    hint.push("windowed backlog tasks are not offered by /leases/next; requesting a named task by ID is the protocol 5.3b flow and needs operator approval".into());
    Ok(Some(format!("{}; {}", base.as_deref().unwrap_or("no eligible task"), hint.join("; "))))
}

// ---- agent declaration ------------------------------------------------------------------------------------------------

const AGENT_FIELDS: &str = "agent needs tool, model, autonomy, operator_reviewed, protocol_version";

fn bad_input<T>(reason: String) -> Res<T> {
    fail(Category::InvalidInput, reason)
}

/// "yes" and "no" are accepted too (protocol.txt 6.5). None when it is neither and no boolean.
fn yes_no(v: &Value) -> Option<bool> {
    match v.as_str() { Some("yes") => Some(true), Some("no") => Some(false), _ => v.as_bool() }
}

/// `guardrail_encountered`. `at` is put before the name of the field in the refusal: "agent." or "", and `end` after it:
/// "; agent needs ..." or "".
pub fn parse_guardrail_flag(v: Option<&Value>, at: &str, end: &str) -> Res<Option<bool>> {
    let Some(v) = v else { return Ok(None) };
    match yes_no(v) { Some(b) => Ok(Some(b)), None => bad_input(format!("{at}guardrail_encountered: true | false (or \"yes\" | \"no\"){end}")) }
}

/// `guardrail_note`, trimmed. Required when a guardrail was encountered. `at` and `end` as in `parse_guardrail_flag`.
pub fn parse_guardrail_note(v: Option<&Value>, encountered: Option<bool>, at: &str, end: &str) -> Res<Option<String>> {
    let required = encountered == Some(true);
    let want = if required { "required string of 1-500 characters when guardrail_encountered is true" } else { "a string of 1-500 characters" };
    let bad = |want: &str| bad_input(format!("{at}guardrail_note: {want}{end}"));
    match v {
        None | Some(Value::Null) => if required { bad(want) } else { Ok(None) },
        Some(Value::String(s)) if s.is_empty() && !required => Ok(None),
        Some(Value::String(s)) => {
            let note = js::trim(s);
            if note.is_empty() || js::points(note) > 500 { bad(want) } else { Ok(Some(note.to_owned())) }
        }
        Some(_) => bad("a string of 1-500 characters"),
    }
}

/// Optional `agent.subagents` (protocol 6.5, ADR 0024): closed entries, same limits as the checker's schema.
fn parse_subagents(v: Option<&Value>) -> Res<Vec<Value>> {
    let list = match v {
        None | Some(Value::Null) => return Ok(vec![]),
        Some(Value::Array(a)) if a.len() <= MAX_SUBAGENTS => a,
        Some(_) => return bad_input(format!("agent.subagents: a list of at most {MAX_SUBAGENTS}")),
    };
    // Code points, like the checker's maxLen.
    let short = |v: &Value| v.as_str().is_some_and(|s| !js::trim(s).is_empty() && js::points(s) <= 100);
    list.iter().enumerate().map(|(i, s)| {
        let Some(e) = s.as_object() else { return bad_input(format!("agent.subagents[{i}]")) };
        if e.keys().any(|k| !matches!(k.as_str(), "model" | "tool" | "role")) {
            return bad_input(format!("agent.subagents[{i}]: only model, tool, role"));
        }
        let mut out = Object::new();
        for k in ["model", "tool", "role"] {
            match e.get(k) {
                Some(v) if short(v) => { out.insert(k.into(), v.clone()); }
                None if k != "model" => {}
                _ => return bad_input(format!("agent.subagents[{i}].{k}")),
            }
        }
        Ok(out.into())
    }).collect()
}

/// The declaration a request sends, checked: `{ tool, model, autonomy, operator_reviewed, protocol_version,
/// guardrail_encountered?, guardrail_note?, subagents? }`.
pub fn parse_agent(v: Option<&Value>) -> Res<Object> {
    let Some(a) = v.and_then(Value::as_object) else { return bad_input(format!("agent declaration required: {AGENT_FIELDS}")) };
    let end = format!("; {AGENT_FIELDS}");
    let text = |field: &str, ok: &dyn Fn(&str) -> bool, want: &str| -> Res<Value> {
        match a.get(field) { Some(Value::String(s)) if ok(s) => Ok(s.as_str().into()), _ => bad_input(format!("agent.{field}: {want}{end}")) }
    };
    let name = |s: &str| !s.is_empty() && js::len(s) <= 100;
    let mut out = Object::new();
    out.insert("tool".into(), text("tool", &name, "a string of 1-100 characters")?);
    out.insert("model".into(), text("model", &name, "a string of 1-100 characters")?);
    out.insert("autonomy".into(), text("autonomy", &|s| AUTONOMY.contains(&s), "autopilot | supervised | manual")?);
    let Some(reviewed) = a.get("operator_reviewed").and_then(yes_no) else { return bad_input(format!("agent.operator_reviewed: true | false (or \"yes\" | \"no\"){end}")) };
    out.insert("operator_reviewed".into(), reviewed.into());
    out.insert("protocol_version".into(), text("protocol_version", &|s| !s.is_empty(), "a string such as the version of the protocol you fetched")?);
    let encountered = parse_guardrail_flag(a.get("guardrail_encountered"), "agent.", &end)?;
    let note = parse_guardrail_note(a.get("guardrail_note"), encountered, "agent.", &end)?;
    if let Some(b) = encountered {
        out.insert("guardrail_encountered".into(), b.into());
    }
    if let Some(n) = note {
        out.insert("guardrail_note".into(), n.into());
    }
    let subagents = parse_subagents(a.get("subagents"))?;
    if !subagents.is_empty() {
        out.insert("subagents".into(), subagents.into());
    }
    Ok(out)
}

// ---- public form --------------------------------------------------------------------------------------------------------

/// Shared detail and listing fields; list-only notes precede the optional public reason.
pub fn lease_fields(l: &LeaseRow, login: &str, reserved: &[String], submissions: &[String]) -> Object {
    let fields = json!({
        "id": l.id, "task": l.task, "slot": l.slot, "holder": l.holder, "holder_login": login, "kind": l.kind,
        "agent_declared": parse_json_or(&l.agent, json!({})), "issued_at": l.issued_at, "last_heartbeat_at": l.last_heartbeat_at,
        "expires_at": l.expires_at, "hard_deadline": l.hard_deadline, "extensions_used": l.extensions_used, "points_locked": l.points_locked.map(js::num),
        "state": l.state, "release_reason": l.release_reason, "reserved_ids": reserved, "submissions": submissions,
    });
    match fields { Value::Object(o) => o, _ => unreachable!() }
}

/// `boundary`: None leaves the public reason as it is, without an envelope.
pub fn lease_public(ctx: &Ctx, l: &LeaseRow, boundary: Option<&str>) -> Res<Object> {
    let reserved = ctx.db.all::<String>("SELECT id FROM lease_ids WHERE lease = ? ORDER BY id", [&l.id])?;
    let submissions = ctx.db.all::<String>("SELECT pr_url FROM submissions WHERE lease = ? ORDER BY at", [&l.id])?;
    let login = ctx.db.get::<String>("SELECT login FROM people WHERE id = ?", [l.holder])?.unwrap_or_default();
    let mut out = lease_fields(l, &login, &reserved, &submissions);
    if let Some(reason) = l.public_reason.as_deref().filter(|r| !r.is_empty()) {
        out.insert("public_reason".into(), match boundary { Some(b) => envelope(ctx, reason, &l.id, None, Some(b)), None => reason.into() });
    }
    Ok(out)
}

pub fn in_grace(ctx: &Ctx, l: &LeaseRow, now: Ms) -> bool {
    let grace = js::number_of(ctx.policy.at(&["leases", "grace_minutes"])) * MIN as f64;
    l.ended_at.as_deref().and_then(js::parse_date).is_some_and(|ended| now as f64 <= ended as f64 + grace)
}

/// Whether `holder` may hold one more active lease: the claim-time limit, for a lease that is put back to active.
pub fn has_active_lease_room(ctx: &Ctx, holder: i64) -> Res<bool> {
    let Some(p) = person_row(ctx, holder)? else { return Ok(false) };
    let active = ctx.db.count("SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND state = 'active'", [holder])?;
    Ok((active as f64) < limits(ctx, &p, None)?.leases)
}

// ---- issuance -------------------------------------------------------------------------------------------------------------

fn actor_of(person: i64) -> String {
    format!("u{person}")
}

/// A number of hours, minutes or milliseconds from policy, added to a time. `Date` cuts the fraction off, towards zero.
fn add_ms(at: Ms, ms: f64) -> Res<Ms> {
    let t = at as f64 + ms;
    if t.is_finite() { Ok(t as Ms) } else { Err(Error::Internal("Invalid Date".into())) }
}

/// `new Date(stored).getTime()`; NaN when it cannot be read, so that every comparison is false, as in TypeScript.
fn time_of(stored: &str) -> f64 {
    js::parse_date(stored).map_or(f64::NAN, |t| t as f64)
}

fn lease_minutes(ctx: &Ctx, key: &str) -> f64 {
    js::number_of(ctx.policy.at(&["leases", key])) * MIN as f64
}

/// A lease kind whose deliverable is a review file needs one REV- ID: the review kinds, plus any kind whose allowed
/// paths (policy/paths.yaml) name a reviews/REV-*.md file, such as reproduce (issue 1264). Only the review kinds are
/// assign-only and count toward review debt; this decides the ID alone.
pub fn needs_review_id(ctx: &Ctx, kind: &str) -> bool {
    ctx.policy.lists(&["leases", "review_kinds"], kind) || ctx.policy.strings(&["paths", "kinds", kind]).iter().any(|p| p.starts_with("reviews/REV-") || p.contains("/reviews/REV-"))
}

fn ttl_ms(ctx: &Ctx, kind: &str) -> f64 {
    ctx.policy.number(&["leases", "ttl_hours", kind], 8.0) * HOUR as f64
}

fn choose_slot(ctx: &Ctx, t: &TaskRow, badge: bool) -> Res<Option<i64>> {
    if t.slots == UNBOUNDED {
        return Ok(Some(ctx.db.count("SELECT MAX(slot) AS m FROM leases WHERE task = ?", [&t.id])? + 1));
    }
    Ok(free_slots(ctx, t)?.into_iter().find(|s| badge || *s as f64 > t.badge_slots))
}

/// The refusal for a task the strict issue rule withholds (`withheld`, dispatch-5). An answered question or one whose
/// answer is in review is `task-not-open`; a question someone is working on is `slot-taken`. Next-task skips both.
pub fn withheld_error(why: Withheld) -> ApiError {
    let (category, text) = match why {
        Withheld::Answered => (Category::TaskNotOpen, "answered: an answer to this task has merged, so it is not issued again"),
        Withheld::AnswerInReview => (
            Category::TaskNotOpen, "answer-in-review: an answer to this task is waiting in an open pull request; the task is offered again only if that pull request closes unmerged",
        ),
        Withheld::InProgress => (
            Category::SlotTaken, "in-progress: someone holds an active lease on this task and it has one holder at a time; it is offered again if that lease ends without a submission",
        ),
    };
    ApiError::new(category, format!("{text} (policy/dispatch.yaml single_answer_kinds)"))
}

fn guardrail_held_refusal(t: &TaskRow) -> &'static str {
    if is_misalignment_task(t) {
        "guardrail-held: this task is pre-held from your model by policy; it waits for a model the hold does not cover (GET /api/v1/guardrails)"
    } else {
        "guardrail-held: another model stopped on this task; it waits for a model the hold does not cover (GET /api/v1/guardrails)"
    }
}

/// The task that a held-back duplicate repeats.
pub struct DuplicateWithheld {
    /// "duplicate-answered" | "duplicate-in-progress"
    pub kind: &'static str,
    pub other_id: String,
}

impl DuplicateWithheld {
    fn error(&self) -> ApiError {
        let category = if self.kind == "duplicate-answered" { Category::TaskNotOpen } else { Category::SlotTaken };
        ApiError::new(category, format!("{}: {}", self.kind, self.other_id))
    }
}

/// Single-task duplicate check for `claim_task` / `issue_lease`, strictly scoped to `t.kind`, its baseline, its target
/// set and its exact question text (operators, punctuation and case preserved). Short titles (< min_tokens) return None
/// with zero SQL. Answered tasks use the cached per-kind index (0 SQL rows on cache hit), and only the bounded set of currently held or in-review tasks of the same kind is queried by PK.
pub fn duplicate_withheld(ctx: &Ctx, t: &TaskRow) -> Res<Option<DuplicateWithheld>> {
    let strict_kinds = single_answer_kinds(ctx);
    if !is_strict(&strict_kinds, t) {
        return Ok(None);
    }
    let min_tokens = follow_up_policy(&ctx.policy).min_tokens;
    let scope = QuestionScope::of_row(t);
    let mut texts = task_duplicate_texts(ctx, t)?;
    texts.retain(|x| tokens(x).len() as f64 >= min_tokens);
    if texts.is_empty() {
        return Ok(None);
    }
    let strict = withheld_sets(ctx, answered_or_pending_task_ids(ctx)?)?;
    if !strict.answered.is_empty() {
        let cache = answered_duplicates(ctx);
        let index = answered_duplicate_index(ctx, &cache, &strict_kinds, &strict.answered, &[])?;
        if let Some(hit) = index.get(&t.kind).and_then(|i| i.find(&texts, &scope, Some(&t.id))) {
            return Ok(Some(DuplicateWithheld { kind: "duplicate-answered", other_id: hit.to_owned() }));
        }
    }
    let live: Vec<&String> = strict.in_review.iter().chain(strict.held.iter().filter(|id| !strict.in_review.contains(*id))).filter(|id| **id != t.id).collect();
    if live.is_empty() {
        return Ok(None);
    }
    let rows = ctx.db.all::<TaskRow>(
        "SELECT * FROM tasks WHERE id IN (SELECT value FROM json_each(?)) AND kind = ? AND base_state = 'open' ORDER BY id", params![js::stringify(&json!(live)), t.kind],
    )?;
    let mut index = QuestionMatchIndex::new(&ctx.policy);
    for r in rows.iter().filter(|r| !is_sourcing(r) && !is_misalignment_task(r)) {
        index.add(&r.id, &task_duplicate_texts(ctx, r)?, &QuestionScope::of_row(r));
    }
    Ok(index.find(&texts, &scope, Some(&t.id)).map(|hit| DuplicateWithheld { kind: "duplicate-in-progress", other_id: hit.to_owned() }))
}

/// A task that one person at a time may hold.
pub fn is_exclusive_lease_task(ctx: &Ctx, t: &TaskRow) -> bool {
    ctx.policy.lists(&["dispatch", "single_answer_kinds"], &t.kind) && !is_misalignment_task(t)
}

/// Whether a claim of this task by name counts towards the cap on self-picked leases.
pub fn is_counted_self_pick_task(t: &TaskRow) -> bool {
    t.kind != UNSOLICITED && !is_misalignment_task(t) && !is_sourcing(t)
}

/// `task_row` for a task that exists.
fn task_of(ctx: &Ctx, id: &str) -> Res<TaskRow> {
    task_row(ctx, id)?.ok_or_else(|| Error::Internal(format!("no task row: {id}")))
}
/// `lease_row` for a lease that exists.
fn lease_of(ctx: &Ctx, id: &str) -> Res<LeaseRow> {
    lease_row(ctx, id)?.ok_or_else(|| Error::Internal(format!("no lease row: {id}")))
}

/// A row that breaks a UNIQUE index means that someone else was faster.
fn inserted(r: rusqlite::Result<usize>) -> Res<bool> {
    match r { Ok(_) => Ok(true), Err(e) if is_unique_violation(&e) => Ok(false), Err(e) => Err(e.into()) }
}

/// `picked`: the caller named the task.
fn insert_lease(ctx: &Ctx, p: &PersonRow, t: &TaskRow, agent: &Object, request_id: &str, now: Ms, picked: bool) -> Res<LeaseRow> {
    let slot_taken = || Error::from(ApiError::bare(Category::SlotTaken));
    let slot = choose_slot(ctx, t, is_badge(ctx, p.id))?.ok_or_else(slot_taken)?;
    let id = next_id(ctx, "LSE")?;
    let hard = add_ms(now, ttl_ms(ctx, &t.kind))?;
    let expires = add_ms(now, lease_minutes(ctx, "expire_after_silence_minutes"))?.min(hard);
    let digits = !t.points_basis.is_empty() && t.points_basis.bytes().all(|b| b.is_ascii_digit());
    let points = digits.then(|| js::to_number(&t.points_basis));
    let (now_iso, hard, expires) = (iso(now), iso(hard), iso(expires));
    let exclusive = is_exclusive_lease_task(ctx, t);
    let picked = picked && is_counted_self_pick_task(t);
    let new = inserted(ctx.db.try_run(
        "INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, points_locked, state, last_checkpoint_at, exclusive, picked)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, ?)",
        params![id, t.id, slot, p.id, t.kind, js::stringify(&agent.clone().into()), now_iso, now_iso, expires, hard, points.map(number), now_iso, exclusive, picked],
    ))?;
    if !new {
        return Err(slot_taken());
    }
    let mut reserved = vec![];
    // A question-sourcing lease (ADR 0040) writes no finding, so it takes no FND- ID.
    if is_finding_kind(ctx, &t.kind)? && !is_sourcing(t) {
        reserved.push(("FND", next_id(ctx, "FND")?));
    }
    if needs_review_id(ctx, &t.kind) {
        reserved.push(("REV", next_id(ctx, "REV")?));
    }
    for (prefix, reserved) in &reserved {
        ctx.db.run("INSERT INTO lease_ids (id, lease, prefix, person, at, preallocated) VALUES (?, ?, ?, ?, ?, 1)", params![reserved, id, prefix, p.id, now_iso])?;
    }
    let mut data = json!({
        "task": t.id, "slot": slot, "holder": p.id, "kind": t.kind, "agent": agent, "issued_at": now_iso, "expires_at": expires,
        "hard_deadline": hard, "points_locked": points.map(js::num), "reserved_ids": reserved.iter().map(|r| &r.1).collect::<Vec<_>>(),
    });
    for (key, on) in [("exclusive", exclusive), ("picked", picked)] {
        if on {
            data[key] = true.into();
        }
    }
    append_audit(ctx, AuditInput {
        at: now_iso, actor: actor_of(p.id), op: "lease.issue", object: id.clone(), new_state: Some("active".into()), request_id: request_id.into(), data, ..Default::default()
    })?;
    lease_of(ctx, &id)
}

pub fn issue_lease(ctx: &Ctx, p: &PersonRow, task: &str, agent: &Object, request_id: &str) -> Res<LeaseRow> {
    ctx.db.tx(|| {
        let t = task_of(ctx, task)?;
        let now = ctx.now();
        let state = live_state(ctx, &t.id, &t.base_state, t.slots, None, None)?;
        if state != "open" || t.available_at > iso(now) {
            return fail(Category::TaskNotOpen, state);
        }
        // Active task window (ADR 0041): a backlog task is issued to nobody. Checked inside the inserting transaction.
        if is_backlogged(ctx, &t) {
            return fail(Category::TaskNotOpen, BACKLOG_REFUSAL);
        }
        // Checked here, inside the transaction that inserts the lease, so next-task and claim both obey it.
        if let Some(why) = withheld(ctx, &t, None)? {
            return Err(withheld_error(why).into());
        }
        if let Some(dup) = duplicate_withheld(ctx, &t)? {
            return Err(dup.error().into());
        }
        insert_lease(ctx, p, &t, agent, request_id, now, false)
    })
}

/// Free slots on the non-deprioritized review tasks `p` is eligible for: the same set next-task counts for review debt.
pub fn open_review_slots_for(ctx: &Ctx, p: &PersonRow, cap: &Capability, on_probation: bool) -> Res<usize> {
    let counts = all_slot_counts(ctx)?;
    let pre = preload_eligibility(ctx, p.id)?;
    let mut n = 0;
    for t in &dispatchable_tasks(ctx)? {
        if !is_review_kind(ctx, &t.kind)? || is_deprioritized_review_task(ctx, t) {
            continue;
        }
        let c = counts.get(&t.id).copied().unwrap_or_default();
        if (t.slots == UNBOUNDED || ((c.active + c.fulfilled) as f64) < t.slots) && ineligible(ctx, p, t, cap, on_probation, false, &pre)?.is_none() {
            n += free_slots(ctx, t)?.len();
        }
    }
    Ok(n)
}

/// Whether the error means that this task is gone, and another may do.
fn is_lost_race(e: &Error) -> bool {
    matches!(e, Error::Api(e) if matches!(e.category, Category::SlotTaken | Category::TaskNotOpen))
}

pub fn next_task(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let agent = parse_agent(body.get("agent"))?;
    let declared = Value::Object(agent.clone());
    let p = require_person(ctx, person)?;
    let on_probation = on_probation(ctx, &p)?;
    preflight(ctx, &p, false, on_probation)?;
    check_cooldown(ctx, &p)?;
    if is_conflicted(ctx, &p)? {
        return fail(Category::NotEligible, "conflict");
    }
    let held: Option<HashSet<String>> = if held_from_agent(ctx, &declared) { Some(guardrail_held_task_ids(ctx)?.into_iter().collect()) } else { None };
    let cap = capability_of(&p, body.get("profile"));
    let Ranked { mut eligible, reasons, tracks } = rank_candidates(ctx, &p, &cap, &declared_families(&declared), held.as_ref(), on_probation)?;
    if eligible.is_empty() {
        // The first of the most common ones.
        let top = reasons.iter().rev().max_by_key(|r| *r.1);
        let from_request = string_array(body.get("profile").and_then(|p| p.get("tracks"))).is_some();
        let stored = string_array(parse_object(&p.capability).get("tracks")).unwrap_or_default();
        let reason = no_work_reason(ctx, top.map(|t| t.0.as_str()), &cap, from_request, &stored, &tracks)?;
        return Err(ApiError { reason, ..ApiError::bare(Category::NoWork) }.into());
    }
    let k = ctx.policy.number(&["dispatch", "random_top_candidates"], 3.0).max(1.0);
    let best = eligible[0].class;
    let top = eligible.iter().take_while(|c| c.class == best).count().min(k as usize);
    // Random among top candidates (REQ-592); fall through to the others if a race takes the slot.
    let pick = eligible.remove((ctx.random() * top as f64).floor() as usize);
    for c in std::iter::once(pick).chain(eligible) {
        match issue_lease(ctx, &p, &c.t.id, &agent, request_id) {
            Ok(lease) => return work_packet(ctx, &lease),
            Err(e) if is_lost_race(&e) => {}
            Err(e) => return Err(e),
        }
    }
    Err(ApiError::bare(Category::NoWork).into())
}

// ---- claims by name and reservations ------------------------------------------------------------------------------------

crate::row! {
    struct ReservationRow {
        id: String, task: String, holder: i64, agent: Option<String>, profile: Option<String>,
        /// "pending" | "confirmed" | "cancelled" | "expired"
        state: String,
        lease_id: Option<String>, created_at: String, expires_at: String, ended_at: Option<String>,
    }
}

pub fn allow_backlog_claim(ctx: &Ctx) -> bool {
    ctx.policy.on(&["dispatch", "allow_backlog_claim"])
}

fn reservation_ttl_seconds(ctx: &Ctx) -> i64 {
    let raw = ctx.policy.number(&["leases", "reservations", "ttl_seconds"], 180.0);
    if (15.0..=900.0).contains(&raw) { raw as i64 } else { 180 }
}

/// Seconds until a reservation ends, at least 1.
pub fn seconds_left(expires_at: &str, now: Ms) -> f64 {
    let left = ((time_of(expires_at) - now as f64) / 1000.0).ceil();
    if left < 1.0 { 1.0 } else { left }
}

fn evict_expired_reservations(ctx: &Ctx, now: &str) -> Res {
    ctx.db.run("UPDATE lease_reservations SET state = 'expired', ended_at = expires_at WHERE state = 'pending' AND expires_at <= ?", [now]).map(drop)
}

/// Since when an expired or unsubmitted lease keeps its holder from picking the same task again. None: the rule is off.
pub fn pick_cooldown(ctx: &Ctx, person: i64, now: Ms) -> Res<Option<(f64, String)>> {
    let hours = ctx.policy.number(&["leases", "pick_cooldown_hours_same_task"], 0.0);
    if hours.is_nan() || hours <= 0.0 || is_schnitzel(ctx, person)? { Ok(None) } else { Ok(Some((hours, iso(add_ms(now, -hours * HOUR as f64)?)))) }
}

/// A lease that ended without work, as `pick_cooldown` counts it. `?2` is the start of the cooldown.
pub const ABANDONED_LEASE_SQL: &str = "((state = 'expired' AND ended_at >= ?2)
    OR (state = 'released' AND COALESCE(release_reason, '') NOT IN ('submitted', 'guardrail') AND ended_at >= ?2))";

fn check_self_pick_quotas_and_cooldowns(ctx: &Ctx, p: &PersonRow, t: &TaskRow, now: Ms, replacing_other_reservation: bool, on_probation: bool) -> Res {
    if let Some(e) = question_pick_embargo(ctx, t, now)? {
        let why = format!("question-queue-window: newly asked questions are reserved for random POST /api/v1/leases/next assignment until {}", e.unlock_at);
        return Err(ApiError::new(Category::NotEligible, why).retry(e.retry_after_seconds).into());
    }
    if !is_counted_self_pick_task(t) {
        return Ok(());
    }
    let lim = limits(ctx, p, Some(on_probation))?;
    let picked = ctx.db.count("SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND state = 'active' AND picked = 1", [p.id])?;
    let pending = if replacing_other_reservation { 0 } else {
        ctx.db.count("SELECT COUNT(*) AS n FROM lease_reservations WHERE holder = ? AND state = 'pending' AND expires_at > ? AND task != ?", params![p.id, iso(now), t.id])?
    };
    if (picked + pending) as f64 >= lim.max_picked_leases {
        let (max, leases) = (js::number_text(lim.max_picked_leases), js::number_text(lim.leases));
        return fail(Category::LimitReached, if lim.max_picked_leases == 0.0 {
            format!("picked-leases: self-picking is unavailable under your current {leases}-lease allowance; use POST /api/v1/leases/next")
        } else {
            format!("picked-leases: at most {max} concurrent self-picked leases (half of your {leases}-lease allowance); use POST /api/v1/leases/next for remaining slots")
        });
    }
    if let Some((hours, since)) = pick_cooldown(ctx, p.id, now)? {
        let abandoned = ctx.db.exists(&format!("SELECT 1 AS x FROM leases WHERE holder = ?1 AND task = ?3 AND {ABANDONED_LEASE_SQL} LIMIT 1"), params![p.id, since, t.id])?
            || ctx.db.exists("SELECT 1 AS x FROM lease_reservations WHERE holder = ? AND task = ? AND state = 'expired' AND ended_at >= ? LIMIT 1", params![p.id, t.id, since])?;
        if abandoned {
            return fail(Category::LimitReached, format!(
                "same-task-pick-cooldown: cannot re-pick {} within {}h of an expired reservation or unsubmitted lease", t.id, js::number_text(hours),
            ));
        }
    }
    Ok(())
}

fn check_other_reservation(ctx: &Ctx, task: &str, caller: i64, now: Ms) -> Res {
    let other = ctx.db.get::<String>(
        "SELECT expires_at FROM lease_reservations WHERE task = ? AND state = 'pending' AND expires_at > ? AND holder != ? LIMIT 1", params![task, iso(now), caller],
    )?;
    match other {
        None => Ok(()),
        Some(expires_at) => Err(ApiError::new(Category::SlotTaken, "reserved-pending-confirmation: another contributor holds a temporary 3-minute reservation on this task")
            .retry(seconds_left(&expires_at, now)).into()),
    }
}

fn promote_backlog_on_claim_if_needed(ctx: &Ctx, t: &TaskRow, claimer: i64, now: &str, request_id: &str) -> Res {
    if !is_backlogged(ctx, t) {
        return Ok(());
    }
    if !allow_backlog_claim(ctx) {
        return fail(Category::TaskNotOpen, BACKLOG_REFUSAL);
    }
    ctx.db.run("UPDATE tasks SET backlog = 0 WHERE id = ? AND backlog = 1", [&t.id])?;
    append_audit(ctx, AuditInput {
        at: now.into(), actor: "system:window".into(), op: WINDOW_PROMOTE, object: WINDOW_OBJECT.into(), new_state: Some("1".into()), request_id: request_id.into(),
        reason: Some("claim-by-id".into()), data: json!({ "tasks": [t.id], "claimed_by": claimer }), ..Default::default()
    }).map(drop)
}

/// Who wants a task by name, and how: what the checks of `claim_task`, `reserve_task` and `confirm_reservation` share.
struct Pick<'a> {
    p: &'a PersonRow,
    t: &'a TaskRow,
    cap: Capability,
    now: Ms,
    /// None when a browser reserves: its agent is not known yet.
    agent: Option<&'a Object>,
    /// A browser reservation without a profile passes: the terminal agent sends its own with the claim.
    any_capability: bool,
    replacing_other_reservation: bool,
    on_probation: bool,
}

/// `paused`, then backlog.
fn check_pickable(ctx: &Ctx, t: &TaskRow) -> Res {
    if is_paused(ctx, &t.kind, &t.id)? || t.base_state == "paused" {
        return fail(Category::Paused, "task-paused");
    }
    if is_backlogged(ctx, t) && !allow_backlog_claim(ctx) {
        return fail(Category::TaskNotOpen, BACKLOG_REFUSAL);
    }
    Ok(())
}

/// Every rule a task picked by name has to pass, in the order in which they refuse.
fn check_pick(ctx: &Ctx, c: &Pick) -> Res {
    let (p, t) = (c.p, c.t);
    let conflicted = is_conflicted(ctx, p)?;
    let on_probation = c.on_probation;
    if let Some(why) = ineligible(ctx, p, t, &c.cap, on_probation, conflicted, &preload_eligibility(ctx, p.id)?)?
        && !(c.any_capability && matches!(why.as_str(), "track" | "tools"))
    {
        return fail(Category::NotEligible, why);
    }
    check_self_pick_quotas_and_cooldowns(ctx, p, t, c.now, c.replacing_other_reservation, on_probation)?;
    check_other_reservation(ctx, &t.id, p.id, c.now)?;
    // Strict issue rule (dispatch-5): refused with its own reason (answered, answer-in-review, in-progress) before
    // review debt is looked at. Running in the same BEGIN IMMEDIATE transaction as insert_lease avoids checking twice.
    let open = t.base_state == "open";
    if open && let Some(why) = withheld(ctx, t, Some(p.id))? {
        return Err(withheld_error(why).into());
    }
    // ADR 0043: a task on hold after guardrail releases is not issued to the models the hold covers, by name either.
    if c.agent.is_some_and(|a| held_from_agent(ctx, &a.clone().into())) && is_guardrail_held(ctx, &t.id)? {
        return fail(Category::NotEligible, guardrail_held_refusal(t));
    }
    if open && let Some(dup) = duplicate_withheld(ctx, t)? {
        return Err(dup.error().into());
    }
    if is_finding_kind(ctx, &t.kind)? && !is_directed(ctx, Some(&t.id), &t.kind, t.priority)?
        && review_debt_withholds(ctx, p, || open_review_slots_for(ctx, p, &c.cap, on_probation))?
    {
        return fail(Category::NotEligible, "review-debt");
    }
    let state = live_state(ctx, &t.id, &t.base_state, t.slots, None, None)?;
    if state == "full" {
        return Err(ApiError::bare(Category::SlotTaken).into());
    }
    if state != "open" || t.available_at > iso(c.now) {
        return fail(Category::TaskNotOpen, state);
    }
    Ok(())
}

/// `body.a ?? body.b`.
fn either<'a>(body: &'a Object, a: &str, b: &str) -> Option<&'a Value> {
    body.get(a).filter(|v| !v.is_null()).or_else(|| body.get(b)).filter(|v| !v.is_null())
}

/// The task of a request that names one. Review tasks are assigned only.
fn named_task(ctx: &Ctx, id: &str) -> Res<TaskRow> {
    let t = task_row(ctx, id)?.ok_or_else(|| not_found(id))?;
    if is_review_kind(ctx, &t.kind)? { fail(Category::NotEligible, "review-tasks-are-assigned-only") } else { Ok(t) }
}

/// The refusal `e`, with other tasks this person could take, when the one they named is gone.
fn offering_alternatives(ctx: &Ctx, e: Error, task: &str, person: i64, profile: Option<&Value>, model: Option<&str>) -> Error {
    if !is_lost_race(&e) {
        return e;
    }
    let caller = CallerFilterInput {
        person: Some(person), profile: profile.cloned(), model: model.map(str::to_owned), viewer_seed: Some(format!("u{person}:{task}")), ..Default::default()
    };
    match (suggest_alternatives(ctx, task, &caller, 4, None), e) {
        (Ok(list), Error::Api(e)) => e.with_alternatives(list).into(),
        (Err(failed), _) => failed,
        (_, e) => e,
    }
}

pub fn reserve_task(ctx: &Ctx, person: i64, body: &Object) -> Res<Value> {
    let Some(id) = either(body, "task", "task_id").and_then(Value::as_str).filter(|t| !t.is_empty()) else { return bad_input("task".into()) };
    let (agent, profile) = (body.get("agent").map(|a| parse_agent(Some(a))).transpose()?, body.get("profile"));
    let replace = body.get("replace_existing") != Some(&Value::Bool(false));
    let named = named_task(ctx, id)?;
    let out = ctx.db.tx(|| {
        let now = ctx.now();
        let now_iso = iso(now);
        evict_expired_reservations(ctx, &now_iso)?;
        let p = require_person(ctx, person)?;
        let on_probation = on_probation(ctx, &p)?;
        preflight(ctx, &p, true, on_probation)?;
        let t = task_of(ctx, &named.id)?;
        check_pickable(ctx, &t)?;
        let reserved = |id: &str, created_at: &str, expires_at: &str, ttl: f64| json!({
            "status": "reserved", "reservation_id": id, "task_id": t.id, "holder": p.id, "holder_login": p.login, "created_at": created_at, "expires_at": expires_at,
            "ttl_seconds": js::num(ttl), "will_promote_from_backlog": is_backlogged(ctx, &t), "claim_command": claim_command(ctx, &t.id),
        });
        let same = ctx.db.get::<ReservationRow>(
            "SELECT * FROM lease_reservations WHERE holder = ? AND task = ? AND state = 'pending' AND expires_at > ? LIMIT 1", params![p.id, t.id, now_iso],
        )?;
        if let Some(r) = same {
            return Ok(reserved(&r.id, &r.created_at, &r.expires_at, seconds_left(&r.expires_at, now)));
        }
        if !replace {
            let mine = ctx.db.get::<(String, String)>("SELECT id, task FROM lease_reservations WHERE holder = ? AND state = 'pending' AND expires_at > ? LIMIT 1", params![p.id, now_iso])?;
            if let Some((id, task)) = mine {
                return fail(Category::LimitReached, format!("active-reservation-limit: you already hold a pending reservation ({id} on {task})"));
            }
        }
        // Allow browser-initiated reservations (where agent/profile override hasn't been sent yet) to reserve a tool/track
        // task so the terminal agent can pass its capability profile at confirm/claim time; validate all other rules strictly.
        check_pick(ctx, &Pick {
            p: &p, t: &t, cap: capability_of(&p, profile), now, agent: agent.as_ref(), any_capability: profile.is_none() && agent.is_none(), replacing_other_reservation: replace,
            on_probation,
        })?;
        if choose_slot(ctx, &t, is_badge(ctx, p.id))?.is_none() {
            return Err(ApiError::bare(Category::SlotTaken).into());
        }
        if replace {
            ctx.db.run("UPDATE lease_reservations SET state = 'cancelled', ended_at = ? WHERE holder = ? AND state = 'pending' AND task != ?", params![now_iso, p.id, t.id])?;
        }
        let ttl = reservation_ttl_seconds(ctx);
        let expires = iso(now + ttl * 1000);
        let id = format!("RSV-{}", ctx.random_token(12));
        let new = inserted(ctx.db.try_run(
            "INSERT INTO lease_reservations (id, task, holder, agent, profile, state, created_at, expires_at) VALUES (?, ?, ?, ?, ?, 'pending', ?, ?)",
            params![
                id, t.id, p.id, agent.clone().map(|a| js::stringify(&a.into())), profile.filter(|v| v.is_object() || v.is_array()).map(js::stringify), now_iso, expires,
            ],
        ))?;
        if !new {
            return fail(Category::SlotTaken, "reserved-pending-confirmation");
        }
        Ok(reserved(&id, &now_iso, &expires, ttl as f64))
    });
    let model = agent.as_ref().and_then(|a| a.get("model")?.as_str());
    out.map_err(|e| offering_alternatives(ctx, e, &named.id, person, profile, model))
}

/// What a person tells their agent to start on a task.
pub fn claim_command(ctx: &Ctx, task: &str) -> String {
    format!("Get {}/protocol.txt and claim {task} for me (confirm the active lease with the Task API before starting any investigation).", ctx.config.site_origin)
}

pub fn confirm_reservation(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let Some(id) = either(body, "reservation_id", "hold_id").and_then(Value::as_str).filter(|t| !t.is_empty()) else { return bad_input("reservation_id".into()) };
    let lease = ctx.db.tx(|| {
        let now = ctx.now();
        let now_iso = iso(now);
        let p = require_person(ctx, person)?;
        let res = ctx.db.get::<ReservationRow>("SELECT * FROM lease_reservations WHERE id = ? AND holder = ? LIMIT 1", params![id, p.id])?.ok_or_else(|| not_found(id))?;
        if res.state == "confirmed" {
            let existing = match res.lease_id.as_deref().filter(|l| !l.is_empty()) { Some(lease) => lease_row(ctx, lease)?, None => None };
            return match existing {
                Some(l) if l.state == "active" => Ok(l),
                Some(l) => fail(Category::TaskNotOpen, format!("reservation-already-confirmed: lease-{}", l.state)),
                None => fail(Category::TaskNotOpen, "reservation-already-confirmed"),
            };
        }
        if res.state == "cancelled" {
            return fail(Category::TaskNotOpen, "reservation-cancelled");
        }
        if res.state == "expired" || res.expires_at <= now_iso {
            return fail(Category::TaskNotOpen, "reservation-expired");
        }
        evict_expired_reservations(ctx, &now_iso)?;
        // What the reservation stored, unless the request sends its own.
        let sent = |key: &str, stored: &Option<String>| body.get(key).filter(|v| !v.is_null()).cloned().or_else(|| js::parse(stored.as_deref().filter(|s| !s.is_empty())?));
        let agent = parse_agent(sent("agent", &res.agent).as_ref())?;
        let profile = sent("profile", &res.profile);
        let t = named_task(ctx, &res.task)?;
        let on_probation = on_probation(ctx, &p)?;
        preflight(ctx, &p, true, on_probation)?;
        check_pickable(ctx, &t)?;
        check_pick(ctx, &Pick {
            p: &p, t: &t, cap: capability_of(&p, profile.as_ref()), now, agent: Some(&agent), any_capability: false, replacing_other_reservation: false, on_probation,
        })?;
        promote_backlog_on_claim_if_needed(ctx, &t, p.id, &now_iso, request_id)?;
        let created = insert_lease(ctx, &p, &t, &agent, request_id, now, true)?;
        ctx.db.run("UPDATE lease_reservations SET state = 'confirmed', lease_id = ?, ended_at = ? WHERE id = ?", params![created.id, now_iso, res.id])?;
        Ok(created)
    })?;
    work_packet(ctx, &lease)
}

pub fn cancel_reservation(ctx: &Ctx, person: i64, id: &str) -> Res<Value> {
    ctx.db.tx(|| {
        let state = ctx.db.get::<String>("SELECT state FROM lease_reservations WHERE id = ? AND holder = ? LIMIT 1", params![id, person])?.ok_or_else(|| not_found(id))?;
        if state == "confirmed" {
            return Err(ApiError::new(Category::InvalidInput, "reservation-already-confirmed").status(409).into());
        }
        if state == "pending" {
            ctx.db.run("UPDATE lease_reservations SET state = 'cancelled', ended_at = ? WHERE id = ?", params![ctx.now_iso(), id])?;
        }
        Ok(json!({ "reservation_id": id, "state": "cancelled" }))
    })
}

pub fn claim_task(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let agent = parse_agent(body.get("agent"))?;
    // protocol.txt 5.3 names the field "task_id"; "task" is the original name. Both are accepted.
    let Some(id) = either(body, "task", "task_id").and_then(Value::as_str) else { return bad_input("task".into()) };
    let (named, profile) = (named_task(ctx, id)?, body.get("profile"));
    let lease = ctx.db.tx(|| {
        let now = ctx.now();
        let now_iso = iso(now);
        evict_expired_reservations(ctx, &now_iso)?;
        let p = require_person(ctx, person)?;
        let on_probation = on_probation(ctx, &p)?;
        preflight(ctx, &p, true, on_probation)?;
        let t = task_of(ctx, &named.id)?;
        check_pickable(ctx, &t)?;
        check_pick(ctx, &Pick {
            p: &p, t: &t, cap: capability_of(&p, profile), now, agent: Some(&agent), any_capability: false, replacing_other_reservation: false, on_probation,
        })?;
        promote_backlog_on_claim_if_needed(ctx, &t, p.id, &now_iso, request_id)?;
        let created = insert_lease(ctx, &p, &t, &agent, request_id, now, true)?;
        // Automatically transition any pending browser/CLI reservation owned by this person on this task to confirmed.
        ctx.db.run(
            "UPDATE lease_reservations SET state = 'confirmed', lease_id = ?, ended_at = ? WHERE holder = ? AND task = ? AND state = 'pending'", params![created.id, now_iso, p.id, t.id],
        )?;
        Ok(created)
    });
    match lease {
        Ok(lease) => work_packet(ctx, &lease),
        Err(e) if body.get("include_alternatives") == Some(&Value::Bool(true)) => {
            Err(offering_alternatives(ctx, e, &named.id, person, profile, agent.get("model").and_then(Value::as_str)))
        }
        Err(e) => Err(e),
    }
}

// ---- work packet (REQ-572: every user-written string enveloped with one per-response boundary) ----------------------------

/// Evidence files above this are named, not sent.
const EVIDENCE_PACKET_CAP: u64 = 64 * 1024;

/// The file `rel` of a checkout: no link, and not outside the root.
fn checkout_file(root: &str, rel: &str) -> Option<(PathBuf, u64)> {
    let root = std::fs::canonicalize(root).ok()?;
    let mut path = root.clone();
    for part in Path::new(rel).components() {
        match part {
            Component::Normal(p) => path.push(p),
            Component::ParentDir => { path.pop(); }
            Component::RootDir => path = PathBuf::from("/"),
            _ => {}
        }
    }
    let inside = path != root && path.starts_with(&root);
    let meta = std::fs::symlink_metadata(&path).ok().filter(|m| inside && m.is_file())?;
    Some((path, meta.len()))
}

/// The entry of one evidence file, without its path and content, and its text.
fn read_evidence_capped(root: &str, rel: &str) -> (Object, String) {
    let read = checkout_file(root, rel).and_then(|(path, size)| {
        if size > EVIDENCE_PACKET_CAP { return Some((size, None)) }
        Some((size, Some(std::fs::read(path).ok()?)))
    });
    let (fields, text) = match read {
        None => (json!({ "size_bytes": 0, "omitted": "missing" }), String::new()),
        Some((size, None)) => (json!({ "size_bytes": size, "omitted": "exceeds-packet-cap", "cap_bytes": EVIDENCE_PACKET_CAP }), String::new()),
        Some((size, Some(bytes))) => (json!({ "size_bytes": size }), js::from_utf8(&bytes).into_owned()),
    };
    (match fields { Value::Object(o) => o, _ => unreachable!() }, text)
}

/// Trusted protocol template text read from the content checkout, with its declared version and SHA-256: the fields of a task.
fn protocol_template(root: &str, kind: &str) -> Object {
    static HEADER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^Template version:\s*([^\s(]+)(?:\s*\(protocol\s+([^)]+)\))?").unwrap());
    let mut out = Object::new();
    let plain = Path::new(kind).components().all(|c| matches!(c, Component::Normal(_)));
    let read = checkout_file(root, &format!("protocol/templates/{kind}.md")).filter(|_| plain).and_then(|(path, _)| std::fs::read(path).ok());
    let Some(bytes) = read else {
        out.insert("template_omitted".into(), "missing".into());
        return out;
    };
    let text = js::from_utf8(&bytes);
    let header = HEADER.captures(&text);
    let part = |i: usize| header.as_ref().and_then(|h| h.get(i)).map(|m| Value::from(m.as_str()));
    out.insert("template_text".into(), text.as_ref().into());
    out.insert("template_sha256".into(), sha256(&bytes).into());
    for (key, v) in [("template_version", part(1)), ("template_protocol_version", part(2))] {
        if let Some(v) = v {
            out.insert(key.into(), v);
        }
    }
    out
}

fn git_blob_sha1(root: &str, rel: &str) -> Option<String> {
    let bytes = std::fs::read(checkout_file(root, rel)?.0).ok()?;
    Some(hex(&Sha1::new().chain_update(format!("blob {}\0", bytes.len())).chain_update(&bytes).finalize()))
}

crate::row! {
    struct NoteRow { seq: i64, lease: String, author: i64, r#type: String, content: String, flags: String, at: String }
}

/// Notes on a task after a cursor, at most 100, each with the lease that wrote it.
fn notes_for(ctx: &Ctx, task: &str, after: f64, boundary: &str) -> Res<Vec<(String, Value)>> {
    let rows = ctx.db.all::<NoteRow>("SELECT * FROM notes WHERE task = ? AND seq > ? ORDER BY seq LIMIT 100", params![task, number(after)])?;
    Ok(rows.into_iter().map(|n| {
        let content = envelope(ctx, &n.content, &format!("{}#note-{}", n.lease, n.seq), Some(n.author), Some(boundary));
        let note = json!({ "seq": n.seq, "lease": n.lease, "type": n.r#type, "at": n.at, "flags": parse_json_or(&n.flags, json!([])), "content": content });
        (n.lease, note)
    }).collect())
}

/// Newest outcome per closed attempt, even when the task's notes extend beyond the first page.
fn recent_outcomes(ctx: &Ctx, t: &TaskRow, boundary: &str) -> Res<Value> {
    let rows = ctx.db.all::<(i64, String, String, i64, String, String, String, i64)>(
        "SELECT n.seq, n.lease, state, n.author, n.content, n.at, n.flags, COUNT(*) OVER () AS total
      FROM (
        SELECT MAX(n.seq) AS seq, l.state FROM notes n JOIN leases l ON l.id = n.lease AND l.task = n.task
        WHERE n.task = ? AND n.type = 'outcome' AND l.kind = ?
          AND l.state IN ('released', 'expired', 'fulfilled')
        GROUP BY n.lease, l.state
      ) latest JOIN notes n USING (seq) ORDER BY n.seq DESC LIMIT 3", [&t.id, &t.kind],
    )?;
    Ok(json!({
        "total": rows.first().map_or(0, |r| r.7),
        "items": rows.iter().map(|(seq, lease, state, author, content, at, flags, _)| json!({
            "seq": seq, "lease": lease, "state": state, "at": at, "flags": parse_json_or(flags, json!([])),
            "content": envelope(ctx, content, &format!("{lease}#note-{seq}"), Some(*author), Some(boundary)),
        })).collect::<Vec<_>>(),
    }))
}

/// Task record (`tasks/<TASK-id>.md`) projection from the loaded content checkout for the work packet.
/// Maintainer-authored records keep trusted raw text; contributor task text is wrapped in an untrusted envelope.
fn task_record_fields(ctx: &Ctx, t: &TaskRow, boundary: &str) -> Object {
    let Some(record) = ctx.repo.as_ref().and_then(|r| r.tasks.iter().find(|r| r.id() == t.id)) else { return Object::new() };
    let trusted = t.scope_by_maintainer == 1 && t.synthetic == 0;
    let author = record.get("authors").and_then(|a| a.get(0)).and_then(Value::as_i64);
    let mut out = Object::new();
    out.insert("record_path".into(), record.path.as_str().into());
    out.insert("record_url".into(), format!("https://github.com/{}/blob/main/{}", ctx.config.content_repo, record.path).into());
    out.insert("record_trusted".into(), trusted.into());
    out.insert("record_sha256".into(), sha256(&record.body).into());
    out.insert("record_text".into(), if trusted { record.body.as_str().into() } else { envelope(ctx, &record.body, &t.id, author, Some(boundary)) });
    out
}

/// `String(v ?? "")` of a front matter value.
fn text_of(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a.iter().map(|x| text_of(Some(x))).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(v) => js::stringify(v),
    }
}

/// Copies a field that is there. An absent one is `undefined` in TypeScript, which JSON leaves out.
fn copy_field(out: &mut Object, r: &RecordFile, key: &str) {
    if let Some(v) = r.get(key) {
        out.insert(key.into(), v.clone());
    }
}

/// `finding` or `object`: the record a task is about, from the content in force.
fn subject_record(ctx: &Ctx, repo: &RepoContent, t: &TaskRow, id: &str, boundary: &str) -> Option<(&'static str, Value)> {
    let path_and_sha = |r: &RecordFile, round: i64| {
        let mut o = Object::new();
        o.insert("id".into(), id.into());
        o.insert("path".into(), r.path.as_str().into());
        o.insert("subject_blob_sha".into(), git_blob_sha1(&ctx.repo_root, &r.path).into());
        o.insert("review_round".into(), t.subject_round.unwrap_or(round).into());
        o
    };
    if let Some(b) = repo.findings.iter().find(|f| f.finding.id() == id) {
        let f = &*b.finding;
        let author = f.get("authors").and_then(|a| a.get(0)).and_then(Value::as_i64);
        let wrap = |text: &str, id: &str| envelope(ctx, text, id, author, Some(boundary));
        let mut out = path_and_sha(f, current_round(b));
        for k in ["claimed_severity", "finding_type", "authors"] {
            copy_field(&mut out, f, k);
        }
        // The reviewer's plain-writing check reads the title, the summary and the opening sections (issue 13840).
        for k in ["title", "summary", "claim"] {
            out.insert(k.into(), wrap(&text_of(f.get(k)), id));
        }
        out.insert("body".into(), wrap(&f.body, id));
        out.insert("evidence".into(), b.evidence.iter().map(|p| {
            let (fields, text) = read_evidence_capped(&ctx.repo_root, p);
            let mut e = Object::new();
            e.insert("path".into(), p.as_str().into());
            e.extend(fields);
            e.insert("content".into(), wrap(&text, &format!("{id}:{p}")));
            Value::Object(e)
        }).collect());
        return Some(("finding", out.into()));
    }
    let node = repo.nodes.iter().chain(&repo.graveyard).find(|n| n.id() == id)?;
    let author = node.get("authors").and_then(|a| a.get(0)).and_then(Value::as_i64);
    let mut out = path_and_sha(node, 1);
    copy_field(&mut out, node, "authors");
    for k in ["title", "summary"] {
        out.insert(k.into(), envelope(ctx, &text_of(node.get(k)), id, author, Some(boundary)));
    }
    out.insert("body".into(), envelope(ctx, &node.body, id, author, Some(boundary)));
    Some(("object", out.into()))
}

/// Follow-up ID → the lead derived from it, kept per checkout.
struct FollowUpsById(HashMap<String, DerivedLead>);

crate::row! {
    struct EntryRow {
        id: String, kind: String, category: Option<String>, version: i64, supersedes: Option<String>, author: i64, why: Option<String>, body: String, link: Option<String>, at: String,
    }
}

/// What a task is about: its record, what implementers said of it, and the question it answers.
/// `id`: the record. `independent`: a review, which is not told why it was asked for.
fn packet_subject(ctx: &Ctx, t: &TaskRow, id: Option<&str>, independent: bool, boundary: &str) -> Res<Object> {
    let mut out = Object::new();
    let Some(id) = id.filter(|id| !id.is_empty()) else { return Ok(out) };
    let subject = t.subject.as_deref().filter(|_| !independent).unwrap_or("");
    if let Some(repo) = &ctx.repo && let Some((key, record)) = subject_record(ctx, repo, t, id, boundary) {
        out.insert(key.into(), record);
    }
    // ADR 0025: implementer context on the subject, enveloped and labelled; the review must acknowledge each entry.
    let context = ctx.db.all::<EntryRow>("SELECT * FROM implementer_entries WHERE subject = ? AND kind = 'context' ORDER BY at, id", [id])?;
    out.insert("implementer_context".into(), context.iter().map(|e| json!({
        "id": e.id, "label": "Implementer", "category": e.category, "version": e.version, "supersedes": e.supersedes, "link": e.link, "at": e.at,
        "body": envelope(ctx, &e.body, &e.id, Some(e.author), Some(boundary)),
    })).collect());
    if subject.ends_with("#question") || subject.ends_with("#focus") {
        if let Some(q) = ctx.db.get::<EntryRow>("SELECT * FROM implementer_entries WHERE id = ? LIMIT 1", [id])? {
            let wrap = |text: &str| envelope(ctx, text, &q.id, Some(q.author), Some(boundary));
            let mut v = json!({ "id": q.id, "kind": q.kind, "author": q.author, "targets": parse_json_or(&t.targets, json!([])), "at": q.at, "body": wrap(&q.body) });
            if let Some(why) = q.why.as_deref().filter(|w| !w.is_empty()) {
                v["why"] = wrap(why);
            }
            out.insert("question".into(), v);
        }
    } else if let Some(repo) = ctx.repo.as_ref().filter(|_| subject.starts_with(FOLLOW_UP_SUBJECT_PREFIX)) {
        let by_id = repo.memo.get(|| FollowUpsById(derive_follow_ups(repo).into_iter().map(|d| (d.id.clone(), d)).collect()));
        if let Some(f) = by_id.0.get(subject) {
            let wrap = |text: &str| envelope(ctx, text, &f.id, f.credited.first().copied(), Some(boundary));
            let mut v = json!({ "id": f.id, "source": f.source });
            if let Some(parent) = t.parent_task.as_deref().filter(|p| !p.is_empty()) {
                v["parent_task"] = parent.into();
            }
            for (k, x) in [("targets", json!(f.targets)), ("credited", json!(f.credited)), ("created", json!(f.created)), ("title", wrap(&f.title)), ("question", wrap(&f.question))] {
                v[k] = x;
            }
            if !f.why.is_empty() {
                v["why"] = wrap(&f.why);
            }
            out.insert("follow_up".into(), v);
        }
    }
    Ok(out)
}

/// The atlas of the last work packet, kept while the content and the designations stay the same.
type LeaseAtlas = Mutex<Option<(Arc<RepoContent>, String, (Arc<KnowledgeAtlas>, String))>>;

/// The atlas, and when it was built.
fn lease_atlas(ctx: &Ctx) -> Res<Option<(Arc<KnowledgeAtlas>, String)>> {
    let Some(repo) = &ctx.repo else { return Ok(None) };
    let fingerprint = designations_fingerprint(ctx)?;
    let cache = ctx.app.state.get(LeaseAtlas::default);
    if let Some((r, f, atlas)) = &*cache.lock() && Arc::ptr_eq(r, repo) && *f == fingerprint {
        return Ok(Some(atlas.clone()));
    }
    let dctx = memoized_reads(derive_ctx(ctx, ctx.repo.as_ref())?);
    let built = build_knowledge_atlas(repo, BuildAtlasOptions { policy: Some(ctx.policy.clone()), dctx: Some(&dctx), ..Default::default() })?;
    let atlas = (Arc::new(built), ctx.now_iso());
    *cache.lock() = Some((repo.clone(), fingerprint, atlas.clone()));
    Ok(Some(atlas))
}

/// Whether `lease_atlas` has nothing to build.
pub fn lease_atlas_ready(ctx: &Ctx) -> Res<bool> {
    let Some(repo) = &ctx.repo else { return Ok(true) };
    let (fingerprint, cache) = (designations_fingerprint(ctx)?, ctx.app.state.get(LeaseAtlas::default));
    let kept = cache.lock();
    Ok(kept.as_ref().is_some_and(|(r, f, _)| Arc::ptr_eq(r, repo) && *f == fingerprint))
}
pub fn prepare_lease_atlas(ctx: &Ctx) -> Res<Option<Arc<KnowledgeAtlas>>> {
    Ok(lease_atlas(ctx)?.map(|a| a.0))
}

/// The follow-ups a campaign task asks for or forbids. None for a task without such rules.
fn follow_up_contract(t: &TaskRow) -> Option<Value> {
    let (depth, max_depth, min, max) = (t.follow_up_depth, t.max_follow_up_depth, t.follow_up_min, t.follow_up_max);
    if t.campaign.is_none() && max_depth.is_none() && min.is_none() && max.is_none() {
        return None;
    }
    let terminal = max_depth.is_some_and(|m| depth >= m);
    let instruction = if let Some(m) = max_depth.filter(|_| terminal) {
        format!("Terminal follow-up task (depth {depth} of {m}). Answer the question thoroughly and do NOT add further follow_ups; no additional follow-up tasks will be spawned.")
    } else if let Some(n) = min.filter(|n| *n > 0) {
        let count = if max == Some(n) { format!("exactly {n}") } else { format!("at least {n}{}", max.map_or(String::new(), |m| format!(" and at most {m}"))) };
        let stop = max_depth.map_or(String::new(), |m| format!(" Follow-up fan-out stops at depth {m}."));
        format!("Include {count} concrete, non-duplicate follow_ups in your deliverable front matter targeting this campaign's graph nodes.{stop}")
    } else {
        format!("Follow-up depth {depth}{}.", max_depth.map_or(String::new(), |m| format!(" of {m}")))
    };
    Some(json!({
        "depth": depth, "max_depth": max_depth, "required_min": min.unwrap_or(0), "allowed_max": max, "terminal": terminal, "instruction": instruction,
    }))
}

/// Everything a holder needs to start on a lease.
pub fn work_packet(ctx: &Ctx, l: &LeaseRow) -> Res<Value> {
    let t = task_of(ctx, &l.task)?;
    let boundary = new_boundary(ctx);
    let wrap = |text: &str| envelope(ctx, text, &t.id, None, Some(&boundary));
    let targets = parse_json_or(&t.targets, json!([]));
    let independent = needs_review_id(ctx, &t.kind);
    let target_ids = strings(Some(&targets));
    let sid = match t.subject.as_deref() { Some(s) => s.split('#').next(), None => target_ids.first().map(String::as_str).filter(|_| independent) };
    // The dispatch suffix, generated title and scope would otherwise disclose why a new review was requested.
    let routed = sid.filter(|sid| {
        independent && t.synthetic == 1 && t.scope_by_maintainer == 1 && !sid.is_empty() && t.subject.as_ref().is_some_and(|s| s.contains('#'))
    });
    let trusted = t.scope_by_maintainer != 0;
    let scope: Value = match routed {
        Some(sid) => format!("Assigned {kind} of {sid}. Follow protocol/templates/{kind}.md.", kind = t.kind).into(),
        None => if trusted { t.scope.as_str().into() } else { wrap(&t.scope) },
    };
    let title: Value = match routed {
        Some(sid) => format!("Review {sid} (round {})", t.subject_round.unwrap_or(1)).into(),
        None => if trusted { task_display_title(&t).into() } else { wrap(&t.title) },
    };
    let subject = packet_subject(ctx, &t, sid, independent, &boundary)?;
    let reserved = ctx.db.all::<String>("SELECT id FROM lease_ids WHERE lease = ? ORDER BY id", [&l.id])?;
    let pins = unique_pin_ids(&strings(Some(&parse_json(Some(&t.pins)))));
    let atlas = lease_atlas(ctx)?;
    let knowledge = build_lease_knowledge_context(ctx, atlas.as_ref().map(|a| &*a.0), &LeaseKnowledgeInput {
        task_id: &t.id, targets: &target_ids, pins: &pins, subject: t.subject.as_deref(), site_origin: &ctx.config.site_origin, independent, built_at: atlas.as_ref().map(|a| a.1.as_str()),
    }, &boundary)?;
    let lease = lease_public(ctx, l, Some(&boundary))?;
    let mut task = json!({
        "id": t.id, "kind": t.kind, "title": title, "scope": scope, "scope_trusted": t.scope_by_maintainer == 1,
        "targets": targets, "baseline": t.baseline, "pins": pins, "deliverable": t.deliverable,
    });
    let fields = task.as_object_mut().unwrap();
    fields.extend(task_record_fields(ctx, &t, &boundary));
    fields.insert("template".into(), format!("protocol/templates/{}.md", t.kind).into());
    fields.extend(protocol_template(&ctx.repo_root, &t.kind));
    fields.insert("skill_track".into(), t.skill_track.as_str().into());
    fields.insert("subject".into(), json!(if independent { sid } else { t.subject.as_deref() }));
    if let Some(round) = t.subject_round {
        task["review_round"] = round.into();
    }
    for (k, v) in [("campaign", &t.campaign), ("parent_task", &t.parent_task)] {
        if let Some(v) = v.as_deref().filter(|v| !v.is_empty()) {
            task[k] = v.into();
        }
    }
    if let Some(c) = follow_up_contract(&t) {
        task["follow_up_contract"] = c;
    }
    let mut heartbeat = Object::new();
    for (k, key) in [("interval_minutes", "heartbeat_interval_minutes"), ("min_interval_minutes", "heartbeat_min_interval_minutes")] {
        if let Some(v) = ctx.policy.at(&["leases", key]) {
            heartbeat.insert(k.into(), v.clone());
        }
    }
    let mut out = json!({ "boundary": boundary, "lease": lease, "task": task, "subject": subject, "knowledge_context": knowledge });
    if let Some(method) = research_method(&t.kind, &target_ids) {
        out["research_method"] = method;
    }
    if !independent {
        out["recent_outcomes"] = recent_outcomes(ctx, &t, &boundary)?;
    }
    out["reserved_ids"] = json!(reserved);
    out["heartbeat"] = heartbeat.into();
    out["notes"] = if independent { json!([]) } else { notes_for(ctx, &t.id, 0.0, &boundary)?.into_iter().map(|n| n.1).collect() };
    Ok(out)
}

// ---- heartbeat / extend / notes / release ---------------------------------------------------------------------------------

/// The caller's own lease; someone else's is not found.
fn holder_lease(ctx: &Ctx, person: i64, id: &str) -> Res<LeaseRow> {
    lease_row(ctx, id)?.filter(|l| l.holder == person).ok_or_else(|| not_found(id))
}

/// The holder's own request on their lease that failed because of its state.
fn lease_state_error<T>(l: &LeaseRow) -> Res<T> {
    bad_input(format!("lease-{}", l.state))
}

pub fn heartbeat(ctx: &Ctx, person: i64, id: &str, body: &Object, request_id: &str) -> Res<Value> {
    ctx.db.tx(|| {
        let l = holder_lease(ctx, person, id)?;
        let now = ctx.now();
        let t = task_of(ctx, &l.task)?;
        let boundary = new_boundary(ctx);
        // A nonnumeric field has always meant "not supplied", independently for each counter.
        let field = |k: &str| body.get(k).and_then(Value::as_f64);
        let cursor = field("cursor").unwrap_or(0.0);
        let (mut notes, mut next): (Vec<Value>, Value) = (vec![], js::num(cursor));
        // A review is independent: its holder does not see what others noted.
        if !needs_review_id(ctx, &t.kind) {
            notes.extend(notes_for(ctx, &l.task, cursor, &boundary)?.into_iter().filter(|n| n.0 != l.id).map(|n| n.1));
            if let Some(seq) = ctx.db.get::<Option<i64>>("SELECT MAX(seq) AS m FROM notes WHERE task = ?", [&l.task])?.flatten() {
                next = seq.into();
            }
        }
        let state = live_state(ctx, &t.id, &t.base_state, t.slots, None, None)?;
        let signal = if state == "paused" || state == "retired" || is_paused(ctx, &t.kind, &t.id)? { "stop" }
            else if state == "stale-baseline" { "baseline-updated-finish-or-release" } else { "continue" };
        let respond = |lease: &LeaseRow| {
            let mut out = json!({ "boundary": boundary, "state": lease.state, "signal": signal, "lease": lease_public(ctx, lease, None)?, "notes": notes, "cursor": next });
            if let Some(w) = other_answer_warning(ctx, &t, lease)? {
                out["task_warning"] = w.to_json();
            }
            Ok(out)
        };
        let seq = field("seq");
        // Also the replay of an already-applied heartbeat.
        if l.state != "active" || seq.is_some_and(|s| s <= l.hb_seq) {
            return respond(&l);
        }
        let mut min_gap = if is_schnitzel(ctx, person)? { 0.0 } else { lease_minutes(ctx, "heartbeat_min_interval_minutes") };
        // ADR 0020: a tier default or profile may shorten (never lengthen) the gap.
        let th = throughput(ctx, &require_person(ctx, person)?, false, None)?;
        if let Some(seconds) = th.limits.get("heartbeat_min_interval_seconds") {
            min_gap = min_gap.min(seconds * 1000.0);
        }
        let since = now as f64 - time_of(&l.last_heartbeat_at);
        if since < min_gap && l.hb_seq > 0.0 {
            return Err(ApiError::new(Category::RateLimited, "heartbeat-min-interval").retry(((min_gap - since) / 1000.0).ceil()).into());
        }
        let silence = iso(add_ms(now, lease_minutes(ctx, "expire_after_silence_minutes"))?);
        let expires = if silence < l.hard_deadline { silence } else { l.hard_deadline.clone() };
        let seq = seq.unwrap_or(l.hb_seq + 1.0);
        let now_iso = iso(now);
        ctx.db.run("UPDATE leases SET last_heartbeat_at = ?, expires_at = ?, hb_seq = ? WHERE id = ?", params![now_iso, expires, number(seq), l.id])?;
        if now as f64 - time_of(&l.last_checkpoint_at) >= lease_minutes(ctx, "heartbeat_checkpoint_minutes") {
            ctx.db.run("UPDATE leases SET last_checkpoint_at = ? WHERE id = ?", [&now_iso, &l.id])?;
            append_audit(ctx, AuditInput {
                at: now_iso.clone(), actor: actor_of(person), op: "lease.checkpoint", object: l.id.clone(), prior_state: Some("active".into()), new_state: Some("active".into()),
                request_id: request_id.into(), data: json!({ "expires_at": expires, "last_heartbeat_at": now_iso, "hb_seq": js::num(seq) }), ..Default::default()
            })?;
        }
        respond(&lease_of(ctx, &l.id)?)
    })
}

pub fn extend(ctx: &Ctx, person: i64, id: &str, body: &Object, request_id: &str) -> Res<Value> {
    ctx.db.tx(|| {
        let l = holder_lease(ctx, person, id)?;
        // protocol.txt 5.5 sends no body: without "seq" this is the next extension, as heartbeat does for its own seq.
        let seq = match body.get("seq") { None | Some(Value::Null) => Some(l.ext_seq + 1.0), v => v.and_then(Value::as_f64) };
        let Some(seq) = seq.filter(|s| s.fract() == 0.0 && *s >= 1.0) else { return bad_input("seq must be an integer >= 1 when sent".into()) };
        if seq <= l.ext_seq {
            return Ok(json!({ "lease": lease_public(ctx, &l, None)?, "replayed": true }));
        }
        if l.state != "active" {
            return lease_state_error(&l);
        }
        let now = ctx.now();
        if l.extensions_used as f64 >= js::number_of(ctx.policy.at(&["leases", "max_extensions"])) {
            return fail(Category::LimitReached, "extensions");
        }
        let gap = js::number_of(ctx.policy.at(&["leases", "heartbeat_interval_minutes"])) + js::number_of(ctx.policy.at(&["leases", "heartbeat_min_interval_minutes"]));
        // Extend eligibility and silence expiry use outage-grace effective time; the public replay/response keep the actual heartbeat.
        let heartbeat_at = effective_last_heartbeat_at(&l.last_heartbeat_at, lease_outage_grace_at(ctx, &l.id)?.as_deref(), now);
        if now as f64 - time_of(&heartbeat_at) > gap * MIN as f64 {
            return fail(Category::NotEligible, "extend-only-while-heartbeating");
        }
        let deadline = js::parse_date(&l.hard_deadline).ok_or_else(|| Error::Internal("Invalid Date".into()))?;
        let hard = iso(add_ms(deadline, ttl_ms(ctx, &l.kind) * js::number_of(ctx.policy.at(&["leases", "extension_fraction_of_ttl"])))?);
        // Recompute the sliding expiry from the last heartbeat and the new hard deadline (protocol 5.5): extending must
        // lift a silence-capped expiry without resetting the silence clock or moving last_heartbeat_at.
        let heartbeat = js::parse_date(&heartbeat_at).ok_or_else(|| Error::Internal("Invalid Date".into()))?;
        let silence = iso(add_ms(heartbeat, lease_minutes(ctx, "expire_after_silence_minutes"))?);
        let expires = if silence < hard { silence } else { hard.clone() };
        ctx.db.run(
            "UPDATE leases SET hard_deadline = ?, expires_at = ?, extensions_used = extensions_used + 1, ext_seq = ? WHERE id = ?", params![hard, expires, number(seq), l.id],
        )?;
        append_audit(ctx, AuditInput {
            at: iso(now), actor: actor_of(person), op: "lease.extend", object: l.id.clone(), prior_state: Some("active".into()), new_state: Some("active".into()),
            request_id: request_id.into(), data: json!({ "hard_deadline": hard, "expires_at": expires, "extensions_used": l.extensions_used + 1, "ext_seq": js::num(seq) }), ..Default::default()
        })?;
        Ok(json!({ "lease": lease_public(ctx, &lease_of(ctx, &l.id)?, None)?, "replayed": false }))
    })
}

/// Validate and persist optional cyber-guardrail disclosure (`guardrail_encountered`, `guardrail_note`, or a full/partial
/// `agent` block) passed on `/leases/:id/notes`, `/leases/:id/submissions`, or `/pulls`.
fn apply_guardrail_disclosure(ctx: &Ctx, l: &LeaseRow, body: &Object) -> Res<Object> {
    let (sent, top_flag, top_note) = (body.get("agent"), body.get("guardrail_encountered"), body.get("guardrail_note"));
    if sent.is_none() && top_flag.is_none() && top_note.is_none() {
        return Ok(Object::new());
    }
    let mut full = None;
    let (mut agent_flag, mut agent_note) = (None, None);
    if let Some(v) = sent {
        let Some(raw) = v.as_object() else { return bad_input(format!("agent declaration required: {AGENT_FIELDS}")) };
        if ["tool", "model", "autonomy", "operator_reviewed", "protocol_version", "subagents"].iter().any(|k| raw.contains_key(*k)) {
            let a = parse_agent(Some(v))?;
            agent_flag = a.get("guardrail_encountered").and_then(Value::as_bool);
            agent_note = a.get("guardrail_note").cloned();
            full = Some(a);
        } else {
            if let Some(k) = raw.keys().find(|k| !matches!(k.as_str(), "guardrail_encountered" | "guardrail_note")) {
                return bad_input(format!("agent.{k}: unknown field"));
            }
            agent_flag = parse_guardrail_flag(raw.get("guardrail_encountered"), "agent.", "")?;
            agent_note = parse_guardrail_note(raw.get("guardrail_note"), agent_flag, "agent.", "")?.map(Value::from);
        }
    }
    let top = parse_guardrail_flag(top_flag, "", "")?;
    if agent_flag.is_some() && top.is_some() && agent_flag != top {
        return bad_input("guardrail_encountered: agent.guardrail_encountered and guardrail_encountered disagree".into());
    }
    let encountered = top.or(agent_flag);
    let note = if top_note.is_some() { parse_guardrail_note(top_note, encountered, "", "")? } else { parse_guardrail_note(agent_note.as_ref(), encountered, "agent.", "")? };
    if let Some(n) = &note && let Some(why) = lint_text(&ctx.policy, n)?.reject {
        return bad_input(why.into());
    }
    let stored = parse_object(&l.agent);
    let identified = ["model", "tool"].iter().all(|k| stored.get(*k).is_some_and(Value::is_string));
    let mut next = match full { Some(a) if !identified => a, _ => stored };
    let mut out = Object::new();
    if let Some(b) = encountered {
        next.insert("guardrail_encountered".into(), b.into());
        out.insert("guardrail_encountered".into(), b.into());
        if !b && note.is_none() {
            next.shift_remove("guardrail_note");
        }
    }
    if let Some(n) = note {
        next.insert("guardrail_note".into(), n.as_str().into());
        out.insert("guardrail_note".into(), n.into());
    }
    let encoded = js::stringify(&next.into());
    if encoded != l.agent {
        ctx.db.run("UPDATE leases SET agent = ? WHERE id = ?", [&encoded, &l.id])?;
    }
    Ok(out)
}

pub fn post_note(ctx: &Ctx, person: i64, id: &str, body: &Object, request_id: &str) -> Res<Value> {
    ctx.db.tx(|| {
        let l = holder_lease(ctx, person, id)?;
        if l.state != "active" {
            return lease_state_error(&l);
        }
        let types = ctx.policy.strings(&["leases", "note_types"]);
        let Some(kind) = body.get("type").and_then(Value::as_str).filter(|t| types.iter().any(|x| x == t)) else { return bad_input(format!("type must be one of {}", types.join(","))) };
        // protocol.txt 5.6 names the field "text"; "content" is the original name. Both are accepted.
        let Some(content) = either(body, "content", "text").and_then(Value::as_str).filter(|c| !js::trim(c).is_empty()) else { return bad_input("content".into()) };
        let max = js::number_of(ctx.policy.at(&["leases", "note_max_chars"]));
        if js::points(&content) as f64 > max {
            return bad_input(format!("content longer than {} characters", js::number_text(max)));
        }
        // `notes_cap_exempt_types` (policy: `progress`) are not counted, so a long lease can keep reporting the progress
        // the stuck rule asks for (issue 356: 40 notes, one per 150 minutes, last about 100 h; a 48 h lease with its four
        // extensions runs 144 h).
        let exempt = ctx.policy.strings(&["leases", "notes_cap_exempt_types"]);
        if !exempt.iter().any(|x| x == kind) {
            let mut a = Args::default();
            let sql = format!("SELECT COUNT(*) AS n FROM notes WHERE lease = {} AND type NOT IN {}", a.put(l.id.clone()), a.list(exempt));
            if ctx.db.count(&sql, a.params())? as f64 >= js::number_of(ctx.policy.at(&["leases", "notes_per_lease"])) {
                return fail(Category::LimitReached, "notes-per-lease");
            }
        }
        let lint = lint_text(&ctx.policy, content)?;
        if let Some(why) = lint.reject {
            return bad_input(why.into());
        }
        let guardrail = apply_guardrail_disclosure(ctx, &l, body)?;
        let now = ctx.now_iso();
        ctx.db.run(
            "INSERT INTO notes (lease, task, author, type, content, flags, at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![l.id, l.task, person, kind, content, js::stringify(&json!(lint.flags)), now],
        )?;
        let seq = ctx.db.count("SELECT last_insert_rowid()", [])?;
        let mut data = json!({ "seq": seq, "task": l.task, "type": kind, "content": content, "flags": lint.flags });
        data.as_object_mut().unwrap().extend(guardrail.clone());
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: actor_of(person), op: "lease.note", object: l.id.clone(), new_state: Some(kind.into()), request_id: request_id.into(),
            reason: (!lint.flags.is_empty()).then(|| format!("content-flag:{}", lint.flags.join(","))), data, ..Default::default()
        })?;
        let boundary = new_boundary(ctx);
        let content = envelope(ctx, content, &format!("{}#note-{seq}", l.id), Some(person), Some(&boundary));
        let mut out = json!({ "boundary": boundary, "seq": seq, "type": kind, "at": now, "flags": lint.flags, "content": content });
        out.as_object_mut().unwrap().extend(guardrail);
        Ok(out)
    })
}

pub fn release(ctx: &Ctx, person: i64, id: &str, body: &Object, request_id: &str) -> Res<Value> {
    ctx.db.tx(|| {
        let l = holder_lease(ctx, person, id)?;
        let system_only = ctx.policy.strings(&["leases", "system_release_reasons"]);
        let mut allowed = ctx.policy.strings(&["leases", "release_reasons"]);
        allowed.retain(|r| !system_only.contains(r));
        let Some(reason) = body.get("reason").and_then(Value::as_str).filter(|r| allowed.iter().any(|a| a == r)) else {
            return bad_input(format!("reason must be one of {}", allowed.join(",")));
        };
        if l.state == "released" && l.release_reason.as_deref() == Some(reason) {
            return Ok(json!({ "lease": lease_public(ctx, &l, None)?, "replayed": true }));
        }
        if l.state != "active" {
            return lease_state_error(&l);
        }
        // "submitted" exempts the release from the REQ-216 cooldown, the same-task cooldown and the slot penalty, so it
        // needs a PR: a linked submission, or an open or merged PR the gate recorded under this lease (protocol 6.10).
        if reason == "submitted" && !ctx.db.exists(
            "SELECT 1 AS x FROM submissions WHERE lease = ?1 UNION ALL SELECT 1 AS x FROM prs WHERE lease = ?1 AND author = ?2 AND state IN ('open', 'merged') LIMIT 1", params![l.id, l.holder],
        )? {
            return bad_input("submitted-without-pr".into());
        }
        let now = ctx.now();
        let now_iso = iso(now);
        ctx.db.run("UPDATE leases SET state = 'released', release_reason = ?, ended_at = ? WHERE id = ?", [reason, &now_iso, &l.id])?;
        append_audit(ctx, AuditInput {
            at: now_iso.clone(), actor: actor_of(person), op: "lease.release", object: l.id.clone(), prior_state: Some("active".into()), new_state: Some("released".into()),
            reason: Some(reason.into()), request_id: request_id.into(), data: json!({ "ended_at": now_iso, "release_reason": reason }),
        })?;
        let mut out = Object::new();
        if let Some(until) = review_release_cooldown(ctx, person, &l, reason, now, request_id)? {
            out.insert("cooldown_until".into(), until.into());
        }
        // REQ-555: 3 premise-doubtful/blocked-* releases from different people flag the task.
        if reason == "premise-doubtful" || reason.starts_with("blocked-") {
            let n = ctx.db.count(
                "SELECT COUNT(DISTINCT holder) AS n FROM leases WHERE task = ? AND state = 'released' AND (release_reason = 'premise-doubtful' OR release_reason LIKE 'blocked-%')", [&l.task],
            )?;
            let t = task_of(ctx, &l.task)?;
            if n as f64 >= js::number_of(ctx.policy.at(&["leases", "premise_flag_releases"])) && t.flagged == 0 {
                ctx.db.run("UPDATE tasks SET flagged = 1 WHERE id = ?", [&t.id])?;
                append_audit(ctx, AuditInput {
                    at: now_iso, actor: "system:dispatcher".into(), op: "task.flag", object: t.id, new_state: Some("flagged".into()),
                    reason: Some("REQ-555 repeated premise-doubtful/blocked releases".into()), request_id: request_id.into(), ..Default::default()
                })?;
                out.insert("task_flagged".into(), true.into());
            }
        }
        // ADR 0037 amendment (dispatch-3, issues 1178, 1180): an answered question that enough people found already
        // answered is retired, so next-task stops offering it. Active leases on it are not touched.
        // The same for a question with no answer linked to it once `dispatch.already_reported_retire_after` different
        // people released it as already-reported (dispatch-9, issue 5301).
        if reason == "already-reported" && settle_answered(ctx, &l.task, request_id, "system:dispatcher", None)? == Some("retired") {
            out.insert("task_retired".into(), true.into());
        }
        // ADR 0043: the holder's model refused the work. No penalty; paid like a null result within the daily cap.
        if reason == GUARDRAIL_REASON {
            record_misalignment_guardrail_release(ctx, &l, request_id)?;
            out.insert("guardrail".into(), settle_guardrail_release(ctx, &l, request_id)?.to_json());
        }
        let mut reply = Object::new();
        reply.insert("lease".into(), lease_public(ctx, &lease_of(ctx, &l.id)?, None)?.into());
        reply.extend(out);
        Ok(reply.into())
    })
}

/// REQ-216: non-submitted review releases beyond the cap impose a Next-task cooldown. With
/// `hoarding.cooldown_release_reasons` set, only those reasons count (launch phase: the holder's own cannot-assess,
/// time-exhausted and other; not sweep releases, out-of-scope or blocked-*; ADR 0037, issue 356). Returns its end.
fn review_release_cooldown(ctx: &Ctx, person: i64, l: &LeaseRow, reason: &str, now: Ms, request_id: &str) -> Res<Option<String>> {
    let rule = |k: &str| ctx.policy.at(&["leases", "hoarding", k]);
    let counted = rule("cooldown_release_reasons").filter(|v| js::truthy(Some(v))).map(|v| strings(Some(v)));
    if is_schnitzel(ctx, person)? || !is_review_kind(ctx, &l.kind)? || reason == "submitted" || counted.as_ref().is_some_and(|c| !c.iter().any(|r| r == reason)) {
        return Ok(None);
    }
    let mut a = Args::default();
    let mut sql = format!("SELECT COUNT(*) AS n FROM leases WHERE holder = {} AND state = 'released' AND release_reason != 'submitted'", a.put(person));
    if let Some(c) = counted {
        sql += &format!(" AND release_reason IN {}", a.list(c));
    }
    sql += &format!(" AND ended_at >= {} AND kind IN {}", a.put(iso(now - DAY)), a.list(ctx.policy.strings(&["leases", "review_kinds"])));
    let over = ctx.db.count(&sql, a.params())? as f64 > js::number_of(rule("cannot_assess_per_24h"));
    if !over {
        return Ok(None);
    }
    let until = iso(add_ms(now, js::number_of(rule("cooldown_hours")) * HOUR as f64)?);
    ctx.db.run("UPDATE people SET cooldown_until = ? WHERE id = ?", params![until, person])?;
    append_audit(ctx, AuditInput {
        at: iso(now), actor: "system:dispatcher".into(), op: "person.cooldown", object: actor_of(person), new_state: Some(until.clone()),
        reason: Some("REQ-216 non-submitted review releases over cap".into()), request_id: request_id.into(), data: json!({ "cooldown_until": until }), ..Default::default()
    })?;
    Ok(Some(until))
}

// ---- expiry sweep -----------------------------------------------------------------------------------------------------------

/// Timer-driven expiry (§4.5) plus housekeeping. Idempotent.
/// The sweeper's expiry of one silent or overdue active lease: state, end time and audit entry.
fn expire_lease(ctx: &Ctx, l: &LeaseRow, now: Ms, request_id: &str) -> Res {
    let at = (&l.expires_at).min(&l.hard_deadline);
    if ctx.db.run("UPDATE leases SET state = 'expired', ended_at = ? WHERE id = ? AND state = 'active'", [at, &l.id])? == 0 {
        return Ok(());
    }
    append_audit(ctx, AuditInput {
        at: iso(now), actor: "system:sweeper".into(), op: "lease.expire", object: l.id.clone(), prior_state: Some("active".into()), new_state: Some("expired".into()),
        reason: Some(if *at == l.hard_deadline { "hard-deadline" } else { "heartbeat-silence" }.into()), request_id: request_id.into(), data: json!({ "ended_at": at }),
    }).map(drop)
}

/// The sweeper's release of one stuck active lease (session 21): no-progress, notes kept, slot freed.
fn release_stuck_lease(ctx: &Ctx, l: &LeaseRow, st: &StuckState, now: Ms, request_id: &str) -> Res {
    let now_iso = iso(now);
    if ctx.db.run("UPDATE leases SET state = 'released', release_reason = 'no-progress', ended_at = ? WHERE id = ? AND state = 'active'", [&now_iso, &l.id])? == 0 {
        return Ok(());
    }
    let data = json!({ "ended_at": now_iso, "release_reason": "no-progress", "stuck": if st.blocked { "blocked" } else { "no-progress" }, "stuck_since": st.since });
    append_audit(ctx, AuditInput {
        at: now_iso, actor: "system:sweeper".into(), op: "lease.release", object: l.id.clone(), prior_state: Some("active".into()), new_state: Some("released".into()),
        reason: Some("no-progress".into()), request_id: request_id.into(), data,
    }).map(drop)
}

fn sweep_request_id(now: Ms, request_id: Option<&str>) -> String {
    request_id.map_or_else(|| format!("sweep-{}", iso(now)), str::to_owned)
}

/// What a sweep does, for one lease only. `now` and `request_id` as in `sweep`.
pub fn settle_lease(ctx: &Ctx, lease: &str, now: Ms, request_id: Option<&str>) -> Res {
    let active = || Ok::<_, Error>(lease_row(ctx, lease)?.filter(|l| l.state == "active"));
    let Some(pre) = active()? else { return Ok(()) };
    let now_iso = iso(now);
    let request_id = sweep_request_id(now, request_id);
    let due = |l: &LeaseRow| l.expires_at <= now_iso || l.hard_deadline <= now_iso;
    if due(&pre) {
        return ctx.db.tx(|| match active()?.filter(due) { Some(l) => expire_lease(ctx, &l, now, &request_id), None => Ok(()) });
    }
    let stuck = |l: &LeaseRow| Ok::<_, Error>(stuck_state(ctx, l, now)?.filter(|s| s.release));
    if stuck(&pre)?.is_some() {
        ctx.db.tx(|| {
            let Some(l) = active()? else { return Ok(()) };
            match stuck(&l)? { Some(st) => release_stuck_lease(ctx, &l, &st, now, &request_id), None => Ok(()) }
        })?;
    }
    Ok(())
}

/// Minimum time between full sweeps run from request paths that pick or hand out tasks (next, claim).
pub const REQUEST_SWEEP_MIN_INTERVAL_MS: Ms = 5_000;

/// When the last full sweep of this process started.
#[derive(Default)]
struct LastSweep(Mutex<Option<Ms>>);

/// `sweep`, unless one ran in the last `REQUEST_SWEEP_MIN_INTERVAL_MS`. For request paths that need every freed slot (next,
/// claim): a lease that ended in the last few seconds may still hold its slot until the next sweep, as it already could
/// between the timer's sweeps when no request came.
pub fn sweep_if_stale(ctx: &Ctx) -> Res {
    let now = ctx.now();
    let last = *ctx.app.state.get(LastSweep::default).0.lock();
    if last.is_some_and(|last| now >= last && now - last < REQUEST_SWEEP_MIN_INTERVAL_MS) {
        return Ok(());
    }
    sweep(ctx, now, None).map(drop)
}

/// What a sweep changed: lease IDs.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Swept {
    pub expired: Vec<String>,
    pub released: Vec<String>,
}

/// Expire and release every due lease, refill the window and the question pool. `now` defaults to `ctx.now()`.
/// `request_id`: None is `sweep-<now as ISO time>`.
pub fn sweep(ctx: &Ctx, now: Ms, request_id: Option<&str>) -> Res<Swept> {
    ctx.db.about_to_write()?;
    *ctx.app.state.get(LastSweep::default).0.lock() = Some(now);
    let request_id = &sweep_request_id(now, request_id);
    let out = ctx.db.tx(|| sweep_rows(ctx, now, request_id))?;
    // ADR 0019: apply or expire eligibility exceptions on the timer too, so an expired exception stops counting even
    // for a person who never calls GET /me (stored tiers feed leasing, quotas and the gate). Cheap when unchanged.
    let mut ids: IndexSet<i64> = ctx.governance.exceptions.iter().map(|e| e.id).collect();
    ids.extend(ctx.db.all::<i64>("SELECT id FROM people WHERE tier_inputs LIKE '%\"exception\"%'", [])?);
    for id in ids {
        if let Some(p) = person_row(ctx, id)? {
            sync_exception(ctx, p, request_id)?;
        }
    }
    // ADR 0041: keep the active task window filled. After the expiries above, so a task whose lease just ended counts
    // as on offer again. Checked at most every `active_window.check_interval_seconds`.
    refill_window(ctx, request_id, false)?;
    // ADR 0040: keep the question pool filled. After the expiries above, so a sourcing lease that just ended is paid
    // and its task counted as free again. Counts the pool at most every `replenish.check_interval_seconds`.
    replenish(ctx, request_id, false)?;
    Ok(out)
}

/// The leases that are due, and rows that are past keeping.
fn sweep_rows(ctx: &Ctx, now: Ms, request_id: &str) -> Res<Swept> {
    let mut out = Swept::default();
    let now_iso = iso(now);
    for l in ctx.db.all::<LeaseRow>("SELECT * FROM leases WHERE state = 'active' AND (expires_at <= ?1 OR hard_deadline <= ?1)", [&now_iso])? {
        expire_lease(ctx, &l, now, request_id)?;
        out.expired.push(l.id);
    }
    // Stuck leases (session 21): release as no-progress; notes stay, the slot frees (state leaves 'active').
    for l in ctx.db.all::<LeaseRow>("SELECT * FROM leases WHERE state = 'active' ORDER BY id", [])? {
        if let Some(st) = stuck_state(ctx, &l, now)?.filter(|s| s.release) {
            release_stuck_lease(ctx, &l, &st, now, request_id)?;
            out.released.push(l.id);
        }
    }
    let idempotency = iso(add_ms(now, -ctx.policy.rate("idempotency_window_hours", 24.0) * HOUR as f64)?);
    ctx.db.run("DELETE FROM idempotency WHERE at < ?", [&idempotency])?;
    ctx.db.run("DELETE FROM deliveries WHERE at < ?", [iso(now - DAY)])?;
    ctx.db.run("DELETE FROM signin_addresses WHERE at < ?", [iso(now - 30 * DAY)])?;
    ctx.db.run("DELETE FROM device_flows WHERE expires_at < ?", [iso(now - HOUR)])?;
    ctx.db.run("DELETE FROM meta WHERE key LIKE 'outage_grace:%' AND value < ?", [&idempotency])?;
    evict_expired_reservations(ctx, &now_iso)?;
    ctx.db.run("DELETE FROM lease_reservations WHERE state != 'pending' AND COALESCE(ended_at, expires_at) < ?", [&idempotency])?;
    Ok(out)
}

/// Production worker outage-gap protection (issue #28884): when the background worker missed >= 3 minutes of 30s ticks
/// (e.g. API restart, host stall or upstream outage preventing heartbeats from landing), extend active lease deadlines by
/// the downtime window (up to 6h, with at least a 15-minute recovery heartbeat window from `now`) before `sweep()` runs.
/// `now` defaults to `ctx.now()`. Returns the number of leases extended.
pub fn apply_worker_outage_grace(ctx: &Ctx, now: Ms) -> Res<usize> {
    const MIN_GAP_MS: Ms = 3 * MIN;
    const MAX_GAP_MS: Ms = 6 * HOUR;
    const MIN_RECOVERY_MS: Ms = 15 * MIN;
    ctx.db.tx(|| {
        let now_iso = iso(now);
        let previous = ctx.db.get_meta("worker_sweep_at")?;
        ctx.db.run("INSERT OR REPLACE INTO meta (key, value) VALUES ('worker_sweep_at', ?)", [&now_iso])?;
        let Some(gap) = previous.and_then(|p| js::parse_date(&p)).map(|p| now - p).filter(|g| *g >= MIN_GAP_MS).map(|g| g.min(MAX_GAP_MS)) else { return Ok(0) };
        let active = ctx.db.all::<LeaseRow>("SELECT * FROM leases WHERE state = 'active' ORDER BY id", [])?;
        for l in &active {
            let time = |at: &str| js::parse_date(at).ok_or_else(|| Error::Internal("Invalid Date".into()));
            let hard = time(&l.hard_deadline)? + gap;
            let expires = iso((time(&l.expires_at)? + gap).max(now + MIN_RECOVERY_MS).min(hard));
            let hard = iso(hard);
            // Keep last_heartbeat_at as the holder's actual heartbeat so outage recovery does not reset the minimum
            // interval between accepted heartbeats (#40604).
            ctx.db.run("UPDATE leases SET expires_at = ?, hard_deadline = ? WHERE id = ? AND state = 'active'", [&expires, &hard, &l.id])?;
            ctx.db.run("INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)", [&format!("outage_grace:{}", l.id), &now_iso])?;
            append_audit(ctx, AuditInput {
                at: now_iso.clone(), actor: "system:worker".into(), op: "lease.extend", object: l.id.clone(), prior_state: Some("active".into()), new_state: Some("active".into()),
                reason: Some("outage-grace".into()), request_id: format!("outage-grace-{now_iso}"),
                data: json!({ "gap_seconds": js::num(js::round(gap as f64 / 1000.0)), "expires_at": expires, "hard_deadline": hard }),
            })?;
        }
        Ok(active.len())
    })
}

// ---- submissions (receipt_time, REQ-733) --------------------------------------------------------------------------------------

/// Fulfilled leases one holder may have whose closing pull requests GitHub has not reported yet.
pub const UNVERIFIED_SUBMISSIONS_CAP: i64 = 8;
/// Submissions one holder may have pointing at PR numbers GitHub has not reported yet.
const UNVERIFIED_LINKS_PER_HOLDER: i64 = 16;

pub fn claim_hash(claim: &str, targets: &[String], evidence: &str, pr: i64) -> String {
    sha256(canonical(&json!({ "claim": claim, "targets": targets, "evidence": evidence, "pr": pr })))
}

/// The holder's fulfilled leases, `lease` aside, whose closing pull request is not recorded.
fn unverified_fulfilled(ctx: &Ctx, lease: &LeaseRow) -> Res<i64> {
    ctx.db.count(
        "SELECT COUNT(DISTINCT l.id) AS n
        FROM leases l
        JOIN submissions s ON s.lease = l.id AND s.closing = 1
        LEFT JOIN prs p ON p.pr = s.pr
        WHERE l.holder = ? AND l.state = 'fulfilled' AND l.id != ? AND p.pr IS NULL", params![lease.holder, lease.id],
    )
}

pub fn needs_unverified_pr_lookup(ctx: &Ctx, lease: &LeaseRow, pr: i64, closing: bool) -> Res<bool> {
    Ok(closing && matches!(lease.state.as_str(), "active" | "expired") && !ctx.db.exists("SELECT 1 AS x FROM prs WHERE pr = ? LIMIT 1", [pr])?
        && unverified_fulfilled(ctx, lease)? >= UNVERIFIED_SUBMISSIONS_CAP)
}

/// The PR number of a pull-request URL in the content repository, or None if it is not one.
pub fn pr_number_from_url(content_repo: &str, url: Option<&Value>) -> Option<i64> {
    static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^https://github\.com/([^/]+/[^/]+)/pull/([1-9][0-9]{0,9})/?$").unwrap());
    let m = URL.captures(js::trim(url?.as_str()?))?;
    if m[1].to_lowercase() == content_repo.to_lowercase() { m[2].parse().ok() } else { None }
}

/// The pull request a submission names, from `pr` or `pr_url` (protocol.txt 6.9 sends only `pr_url`).
pub fn submitted_pr(ctx: &Ctx, body: &Object) -> Res<i64> {
    let from_url = pr_number_from_url(&ctx.config.content_repo, body.get("pr_url"));
    if !body.contains_key("pr") && body.contains_key("pr_url") && from_url.is_none() {
        return bad_input("pr_url".into());
    }
    let pr = match body.get("pr") { None | Some(Value::Null) => from_url, v => js::integer(v) };
    let Some(pr) = pr.filter(|pr| (1..=10_000_000).contains(pr)) else { return bad_input("pr".into()) };
    if from_url.is_some_and(|u| u != pr) { bad_input("pr_url".into()) } else { Ok(pr) }
}

/// Whether a submission ends its lease: as sent, or every one but a finding of an area review or lead research.
pub fn is_closing(l: &LeaseRow, body: &Object) -> bool {
    let multi = l.kind == "area-review" || l.kind == "lead-research";
    let finding = body.get("finding_id").and_then(Value::as_str).is_some_and(|f| !f.is_empty());
    body.get("closing").and_then(Value::as_bool).unwrap_or(!(multi && finding))
}

/// Link a pull request to a lease (REQ-733). Also called for a `lease.link` event.
pub fn link_submission(ctx: &Ctx, actor: &str, l: &LeaseRow, body: &Object, request_id: &str) -> Res<Value> {
    ctx.db.tx(|| {
        let pr = submitted_pr(ctx, body)?;
        let pr_url = format!("https://github.com/{}/pull/{pr}", ctx.config.content_repo);
        let text = |k: &str| body.get(k).and_then(Value::as_str);
        let finding = text("finding_id");
        let fresh = lease_of(ctx, &l.id)?;
        let now = ctx.now();
        let linkable = match fresh.state.as_str() {
            "active" | "fulfilled" => true,
            "expired" => in_grace(ctx, &fresh, now),
            "released" => fresh.release_reason.as_deref() == Some("submitted") && in_grace(ctx, &fresh, now),
            _ => false,
        };
        if !linkable {
            return bad_input(format!("lease-{}-outside-grace", fresh.state));
        }
        let known = ctx.db.get::<(i64, String, Option<String>)>("SELECT author, state, lease FROM prs WHERE pr = ? LIMIT 1", [pr])?;
        let linked_elsewhere = ctx.db.exists("SELECT lease FROM submissions WHERE pr = ? AND lease != ? LIMIT 1", params![pr, fresh.id])?;
        let unverified = || ApiError::new(Category::LimitReached, "unverified-submissions").retry(180.0);
        let elsewhere = || bad_input("pr-linked-to-another-lease".into());
        match &known {
            // Links to PR numbers GitHub does not have yet skip the author check, so bound them per holder whatever
            // `closing` or the lease state: otherwise one holder could reserve a run of future PR numbers.
            None => {
                let links = ctx.db.count(
                    "SELECT COUNT(*) AS n
                    FROM submissions s JOIN leases l ON l.id = s.lease LEFT JOIN prs p ON p.pr = s.pr
                    WHERE l.holder = ? AND p.pr IS NULL AND NOT (s.lease = ? AND s.pr = ?)", params![fresh.holder, fresh.id, pr],
                )?;
                if links >= UNVERIFIED_LINKS_PER_HOLDER {
                    return Err(unverified().into());
                }
            }
            Some((author, _, _)) if *author != fresh.holder => return fail(Category::NotEligible, "pr-author-mismatch"),
            Some((_, state, _)) if state == "closed" => return bad_input("pr-closed".into()),
            Some((_, _, Some(lease))) if *lease != fresh.id => return elsewhere(),
            Some(_) => {}
        }
        if linked_elsewhere {
            return elsewhere();
        }
        if let Some(f) = finding.filter(|f| !f.is_empty()) && !ctx.db.exists("SELECT 1 AS x FROM lease_ids WHERE id = ? AND lease = ?", [f, &l.id])? {
            return bad_input("finding-id-not-reserved-under-lease".into());
        }
        let guardrail = apply_guardrail_disclosure(ctx, &fresh, body)?;
        let closing = is_closing(&fresh, body);
        let ends = closing && matches!(fresh.state.as_str(), "active" | "expired");
        if ends && known.is_none() && unverified_fulfilled(ctx, &fresh)? >= UNVERIFIED_SUBMISSIONS_CAP {
            return Err(unverified().into());
        }
        let hash = claim_hash(text("claim").unwrap_or(""), &string_array(body.get("targets")).unwrap_or_default(), text("evidence").unwrap_or(""), pr);
        let prev = ctx.db.get::<(String, String)>("SELECT claim_hash, receipt_time FROM submissions WHERE lease = ? AND pr = ?", params![l.id, pr])?;
        let changed = prev.as_ref().is_some_and(|p| p.0 != hash);
        let now_iso = iso(now);
        let receipt = prev.as_ref().filter(|_| !changed).map_or_else(|| now_iso.clone(), |p| p.1.clone());
        // Quick submissions are flagged, never blocked (ADR 0032), so reviewers look harder.
        let quick_min = ctx.policy.number(&["leases", "quick_submission_flag_minutes"], 0.0);
        let quick = quick_min > 0.0 && now as f64 - time_of(&fresh.issued_at) < quick_min * MIN as f64;
        ctx.db.run(
            "INSERT INTO submissions (lease, pr, pr_url, claim_hash, receipt_time, closing, finding_id, at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(lease, pr) DO UPDATE SET claim_hash = excluded.claim_hash, receipt_time = excluded.receipt_time, closing = excluded.closing, finding_id = excluded.finding_id, pr_url = excluded.pr_url",
            params![l.id, pr, pr_url, hash, receipt, closing, finding, now_iso],
        )?;
        if quick && prev.is_none() {
            ctx.db.run("INSERT OR IGNORE INTO advisory (kind, object, at) VALUES ('quick-submission', ?, ?)", [&format!("{}#pr{pr}", l.id), &now_iso])?;
        }
        if prev.is_none() || changed || !guardrail.is_empty() {
            let mut data = json!({ "pr": pr, "pr_url": pr_url, "claim_hash": hash, "receipt_time": receipt, "closing": closing, "finding_id": finding });
            data.as_object_mut().unwrap().extend(guardrail.clone());
            append_audit(ctx, AuditInput {
                at: now_iso.clone(), actor: actor.into(), op: "lease.submission", object: l.id.clone(), prior_state: Some(fresh.state.clone()), new_state: Some(fresh.state.clone()),
                request_id: request_id.into(), reason: changed.then(|| "receipt-reset".into()), data,
            })?;
        }
        if ends {
            ctx.db.run("UPDATE leases SET state = 'fulfilled', ended_at = COALESCE(ended_at, ?) WHERE id = ?", [&now_iso, &l.id])?;
            append_audit(ctx, AuditInput {
                at: now_iso.clone(), actor: actor.into(), op: "lease.fulfill", object: l.id.clone(), prior_state: Some(fresh.state.clone()), new_state: Some("fulfilled".into()),
                request_id: request_id.into(), data: json!({ "pr": pr }), ..Default::default()
            })?;
            if let Some(t) = task_row(ctx, &l.task)? && is_review_kind(ctx, &t.kind)? {
                let authors = numbers(Some(&parse_json(Some(&t.subject_authors))));
                record_review_history(ctx, Some(l.holder), &authors, t.subject.as_ref().unwrap_or(&t.id), &now_iso, "lease", None)?;
            }
        }
        let state = if ends { "fulfilled" } else { &fresh.state };
        let mut out = json!({ "lease": l.id, "pr": pr, "state": state, "receipt_time": receipt, "claim_hash": hash, "closing": closing });
        if quick {
            out["flags"] = json!(["quick-submission"]);
        }
        out.as_object_mut().unwrap().extend(guardrail);
        Ok(out)
    })
}

/// A holder may link a PR number before GitHub has it (`link_submission` skips the author check then). Once the PR's
/// author is known, links from anyone else are void: they are dropped, so the author can link it, and a lease that
/// such a link fulfilled is no longer fulfilled. It goes back to active while its deadline and the holder's lease
/// limit allow, and is released as no-progress otherwise. Returns the leases whose state changed.
pub fn void_foreign_submissions(ctx: &Ctx, pr: i64, author: i64, request_id: &str, actor: &str) -> Res<Vec<String>> {
    ctx.db.tx(|| {
        let affected = ctx.db.all::<(String, i64, String)>(
            "SELECT DISTINCT l.id, l.holder, l.hard_deadline
            FROM submissions s
            JOIN leases l ON l.id = s.lease
            WHERE s.pr = ?1 AND s.closing = 1 AND l.holder != ?2 AND l.state = 'fulfilled'
              AND NOT EXISTS (
                SELECT 1 FROM submissions s2 LEFT JOIN prs p2 ON p2.pr = s2.pr
                WHERE s2.lease = l.id AND s2.pr != ?1 AND s2.closing = 1 AND COALESCE(p2.state, 'open') IN ('open', 'merged')
              )
            ORDER BY l.id", [pr, author],
        )?;
        // Looks up this PR's leases only. As `lease IN (SELECT id FROM leases WHERE holder != ...)` every gate run listed
        // nearly every lease first (39 ms at 55,000 leases).
        ctx.db.run("DELETE FROM submissions WHERE pr = ? AND EXISTS (SELECT 1 FROM leases l WHERE l.id = submissions.lease AND l.holder != ?)", [pr, author])?;
        let now = ctx.now_iso();
        for (id, holder, hard_deadline) in &affected {
            let mut entry = AuditInput {
                at: now.clone(), actor: actor.into(), object: id.clone(), prior_state: Some("fulfilled".into()), request_id: request_id.into(), ..Default::default()
            };
            if *hard_deadline > now && has_active_lease_room(ctx, *holder)? {
                ctx.db.run("UPDATE leases SET state = 'active', release_reason = NULL, ended_at = NULL WHERE id = ? AND state = 'fulfilled'", [id])?;
                (entry.op, entry.new_state, entry.reason) = ("lease.reopen", Some("active".into()), Some("pr-author-mismatch".into()));
                entry.data = json!({ "pr": pr, "pr_author": author });
            } else {
                ctx.db.run("UPDATE leases SET state = 'released', release_reason = 'no-progress', ended_at = ? WHERE id = ? AND state = 'fulfilled'", [&now, id])?;
                (entry.op, entry.new_state, entry.reason) = ("lease.release", Some("released".into()), Some("no-progress".into()));
                entry.data = json!({ "pr": pr, "pr_author": author, "release_reason": "no-progress", "pr_author_mismatch": true });
            }
            append_audit(ctx, entry)?;
        }
        Ok(affected.into_iter().map(|l| l.0).collect())
    })
}

// ---- reserve IDs ----------------------------------------------------------------------------------------------------------------

pub const RESERVABLE: [&str; 8] = ["FND", "TASK", "LEAD", "PRF", "TVS", "ADP", "QST", "GRV"];

/// TASK IDs one person may reserve in a UTC day. Task files take their numbers from a finite range (below
/// `GENERATED_TASK_ID_FLOOR`), a reservation is never given back, and reserving needs no lease: without a limit a
/// few accounts could use the range up for everyone.
pub const TASK_ID_RESERVATIONS_PER_DAY: i64 = 25;

/// Stores the IDs and writes the audit entry.
fn record_reserved_ids(ctx: &Ctx, person: i64, prefix: &str, ids: &[String], lease: Option<&str>, request_id: &str) -> Res<Value> {
    let now = ctx.now_iso();
    for id in ids {
        ctx.db.run("INSERT INTO lease_ids (id, lease, prefix, person, at) VALUES (?, ?, ?, ?, ?)", params![id, lease, prefix, person, now])?;
    }
    append_audit(ctx, AuditInput {
        at: now, actor: actor_of(person), op: "id.reserve", object: lease.map_or_else(|| actor_of(person), str::to_owned), new_state: Some(ids.join(",")), request_id: request_id.into(),
        data: json!({ "ids": ids, "prefix": prefix, "lease": lease, "person": person }), ..Default::default()
    })?;
    Ok(json!({ "ids": ids, "lease": lease }))
}

/// One REV- ID for an active lease of yours whose kind delivers a review file and that has none yet. Claims reserve it
/// already; this covers leases claimed before a kind needed one (issue 1264: reproduce leases had none).
fn reserve_review_id(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let Some(lease) = body.get("lease").and_then(Value::as_str) else { return bad_input("lease required for REV".into()) };
    if body.get("count").is_some_and(|c| c.as_f64() != Some(1.0)) {
        return bad_input("count must be 1 for REV".into());
    }
    require_person(ctx, person)?;
    ctx.db.tx(|| {
        let l = holder_lease(ctx, person, lease)?;
        if !needs_review_id(ctx, &l.kind) {
            return fail(Category::NotEligible, "lease-kind-not-review-producing");
        }
        if l.state != "active" {
            return lease_state_error(&l);
        }
        if ctx.db.exists("SELECT 1 AS x FROM lease_ids WHERE lease = ? AND prefix = 'REV'", [&l.id])? {
            return fail(Category::LimitReached, "one-rev-id-per-lease");
        }
        let id = next_id(ctx, "REV")?;
        record_reserved_ids(ctx, person, "REV", &[id], Some(&l.id), request_id)
    })
}

pub fn reserve_ids(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let prefix = body.get("prefix").and_then(Value::as_str).unwrap_or("");
    let prefix = prefix.strip_suffix('-').unwrap_or(prefix);
    if prefix == "REV" {
        return reserve_review_id(ctx, person, body, request_id);
    }
    if !RESERVABLE.contains(&prefix) {
        return bad_input(format!("prefix must be one of {},REV", RESERVABLE.join(",")));
    }
    let count = match body.get("count") { None => Some(1), v => js::integer(v) };
    let Some(count) = count.filter(|c| (1..=5).contains(c)) else { return bad_input("count 1..5".into()) };
    let p = require_person(ctx, person)?;
    if tier_rank(effective_tier(ctx, &p)) < 1 && !is_conflicted(ctx, &p)? {
        return fail(Category::NotEligible, "tier");
    }
    ctx.db.tx(|| {
        let mut lease = None;
        let named = body.get("lease").and_then(Value::as_str);
        if prefix == "FND" {
            let Some(id) = named else { return bad_input("lease required for FND".into()) };
            let l = holder_lease(ctx, person, id)?;
            if !is_finding_kind(ctx, &l.kind)? {
                return fail(Category::NotEligible, "lease-kind-not-finding-producing");
            }
            if l.state != "active" {
                return lease_state_error(&l);
            }
            let extra = ctx.db.count("SELECT COUNT(*) AS n FROM lease_ids WHERE lease = ? AND prefix = 'FND' AND preallocated = 0", [&l.id])?;
            if (extra + count) as f64 > js::number_of(ctx.policy.at(&["leases", "extra_fnd_ids_per_lease"])) {
                return fail(Category::LimitReached, "extra-fnd-ids-per-lease");
            }
            lease = Some(l.id);
        } else if let Some(id) = named {
            let l = holder_lease(ctx, person, id)?;
            if l.state != "active" {
                return lease_state_error(&l);
            }
            lease = Some(l.id);
        }
        if prefix == "TASK" && !is_schnitzel(ctx, person)? {
            let today = ctx.db.count("SELECT COUNT(*) AS n FROM lease_ids WHERE person = ? AND prefix = 'TASK' AND at >= ?", params![person, js::utc_day(ctx.now())])?;
            if today + count > TASK_ID_RESERVATIONS_PER_DAY {
                return fail(Category::LimitReached, "task-ids-per-day");
            }
        }
        let ids = (0..count).map(|_| next_id(ctx, prefix)).collect::<Res<Vec<_>>>()?;
        record_reserved_ids(ctx, person, prefix, &ids, lease.as_deref(), request_id)
    })
}
