//! Public live operational telemetry and stuck-work triage detector (GET /api/v1/status/live). Mirrors api/src/live-status.ts.
//! Memoized for 2 seconds so rapid browser polling (every 3-5 s across tabs) stays cheap, while remaining strictly public
//! (never reads sessions, operator_audit, implementer_reservations, report notes, or raw errors).
use crate::{
    autoreview::{DEFAULT_MAX_IN_FLIGHT, limits, runtime}, bugreport::BUGS_PER_DAY, checker::{derive::derive_all, follow_ups::derive_follow_ups, model::{RecordFile, RepoContent}}, context::Ctx,
    controls::{mode, pauses}, db::{Args, FromRow}, internal::queue_snapshot, js, leases::{LeaseRow, effective_last_heartbeat_at, stuck_state}, questions::queue_policy, release::release_version, snapshot::protocol_info,
    task_catalog::Loose, tasks::{all_merged_slots, all_slot_counts, derive_ctx, live_state}, util::{DAY, HOUR, MIN, Ms, Res, iso}, window::{task_window, window_status},
};
use parking_lot::Mutex;
use regex::Regex;
use crate::db::Params;
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, sync::{Arc, LazyLock}};

const TTL: Ms = 2_000;
const MICRO_USD: f64 = 1_000_000.0;
const BUCKET: Ms = 5 * MIN;
const BUCKET_COUNT: i64 = 12;
const STALLED_DISPATCH: Ms = 10 * MIN;
const STALLED_QUEUE: Ms = 10 * MIN;
const AGING_INTAKE: Ms = 30 * MIN;
const EXPIRING_SOON: Ms = 20 * MIN;

// ---- sitrep ------------------------------------------------------------------------------------------------------------------

/// What the content alone gives: counts, the authors of every record and the task IDs.
#[derive(Default)]
struct RepoSitrep {
    /// The designations it was derived with, by number and latest time. Nothing else that the derivation reads makes a new one.
    key: String,
    accepted: i64,
    under_review: i64,
    filed: usize,
    duplicate: i64,
    refuted: i64,
    nothing_found: usize,
    reviews_written: usize,
    /// critical, high, medium, low, informational, unrated
    severities: [i64; 6],
    authors: HashSet<u64>,
    tasks: Option<HashSet<String>>,
}

const SEVERITIES: [&str; 5] = ["critical", "high", "medium", "low", "informational"];

#[derive(Default)]
struct SitrepMemo(Mutex<Option<Arc<RepoSitrep>>>);

fn repo_sitrep(ctx: &Ctx) -> Res<Arc<RepoSitrep>> {
    let Some(repo) = &ctx.repo else { return Ok(Arc::default()) };
    let (n, latest) = ctx.db.get::<(i64, Option<String>)>("SELECT COUNT(*) AS n, MAX(COALESCE(confirmed_at, at)) AS latest FROM designations", [])?.unwrap_or_default();
    let key = format!("{n}:{}", latest.unwrap_or_default());
    let memo = repo.memo.get(SitrepMemo::default);
    if let Some(hit) = memo.0.lock().as_ref().filter(|h| h.key == key) {
        return Ok(hit.clone());
    }
    let derived = derive_all(repo, &derive_ctx(ctx, Some(repo))?, &[])?;
    let mut s = RepoSitrep { key, ..Default::default() };
    for o in &derived.findings {
        match o.state.as_str() {
            "accepted" => {
                s.accepted += 1;
                s.severities[o.verified_severity.as_deref().and_then(|v| SEVERITIES.iter().position(|x| *x == v)).unwrap_or(5)] += 1;
            }
            "in-review" | "contested" | "escalated-review" | "maintainer-decision" | "reopened" => s.under_review += 1,
            "duplicate" => s.duplicate += 1,
            "refuted" => s.refuted += 1,
            _ => {}
        }
    }
    s.nothing_found = derived.graveyard.iter().filter(|g| g.kind == "null-result").count();
    s.reviews_written = repo.findings.iter().map(|b| b.reviews.len()).sum::<usize>() + repo.reviews.len();
    s.filed = repo.findings.len();
    s.authors = authors(repo);
    s.tasks = Some(repo.tasks.iter().filter_map(|t| t.str("id").map(str::to_owned)).collect());
    let s = Arc::new(s);
    *memo.0.lock() = Some(s.clone());
    Ok(s)
}

/// A JavaScript number as a set element.
fn key_of(n: f64) -> u64 {
    (n + 0.0).to_bits()
}

/// Everyone the content names.
fn authors(repo: &RepoContent) -> HashSet<u64> {
    let g = &repo.governance;
    let mut out: HashSet<u64> = g.maintainers.iter().chain(&g.badges).map(|m| m.id).chain(g.exceptions.iter().map(|e| e.id)).map(|id| key_of(id as f64)).collect();
    out.extend(repo.people.iter().filter_map(|p| p.get("id")?.as_f64()).map(key_of));
    let mut collect = |r: &RecordFile| {
        out.extend(r.get("authors").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_f64).filter(|n| n.fract() == 0.0).map(key_of));
    };
    let records = [&repo.pins, &repo.nodes, &repo.tasks, &repo.reviews, &repo.decisions, &repo.leads, &repo.graveyard];
    records.into_iter().flatten().for_each(|r| collect(r));
    for b in &repo.findings {
        std::iter::once(&b.finding).chain(&b.reviews).chain(&b.decisions).for_each(|r| collect(r));
    }
    out.extend(derive_follow_ups(repo).iter().flat_map(|f| &f.credited).map(|id| key_of(*id as f64)));
    out
}

struct TaskState {
    id: String,
    kind: String,
    synthetic: i64,
    base_state: String,
    path: Option<String>,
    backlog: i64,
    slots: Loose,
}
impl FromRow for TaskState {
    fn from_row(r: &crate::db::Row) -> rusqlite::Result<TaskState> {
        Ok(TaskState { id: r.get(0)?, kind: r.get(1)?, synthetic: r.get(2)?, base_state: r.get(3)?, path: r.get(4)?, backlog: r.get(5)?, slots: r.get(6)? })
    }
}

fn sitrep(ctx: &Ctx, open_slots: &Value, active_leases: &Value) -> Res<Value> {
    let r = repo_sitrep(ctx)?;
    let mut people = r.authors.clone();
    people.extend(ctx.db.all::<i64>(
        "SELECT id FROM people
    UNION SELECT DISTINCT holder AS id FROM leases
    UNION SELECT DISTINCT author AS id FROM intake
    UNION SELECT DISTINCT author AS id FROM implementer_entries", [])?.into_iter().map(|id| key_of(id as f64)));
    let (slots, merged, window) = (all_slot_counts(ctx)?, all_merged_slots(ctx)?, task_window(ctx).enabled);
    let (mut asked, mut answered, mut awaiting, mut open, mut set_aside) = (0, 0, 0, 0, 0);
    for t in ctx.db.all::<TaskState>("SELECT id, kind, synthetic, base_state, path, backlog, slots FROM tasks", [])? {
        if matches!(t.kind.as_str(), "" | "finding-review" | "object-review" | "refute-attempt" | "unknown") {
            continue;
        }
        let gone = t.base_state == "retired" && t.path.is_none();
        let skip = if t.synthetic == 0 {
            // A task whose file was removed from main is not part of the repository's task universe in site/src/lib/data.ts.
            r.tasks.as_ref().map_or(gone, |on_main| !on_main.contains(&t.id))
        } else {
            // Match `read_task_summaries(ctx, false)` used by the snapshot: no generated task without a path that was retired,
            // and none that sits in the active-window backlog.
            gone || (window && t.base_state == "open" && t.backlog == 1)
        };
        if skip {
            continue;
        }
        asked += 1;
        let counts = slots.get(&t.id).copied().unwrap_or_default();
        let merged = slots.get(&t.id).map_or(0, |_| merged.get(&t.id).copied().unwrap_or(0));
        match live_state(ctx, &t.id, &t.base_state, t.slots.slots(), Some(counts), Some(merged))?.as_str() {
            "done" => answered += 1,
            "awaiting-outcome" => awaiting += 1,
            "open" | "full" | "proposed" | "backlog" => open += 1,
            _ => set_aside += 1,
        }
    }
    let [critical, high, medium, low, informational, unrated] = r.severities;
    Ok(json!({
        "accepted_findings": r.accepted, "findings_under_review": r.under_review, "free_task_slots": open_slots, "active_leases": active_leases, "contributors": people.len(),
        "questions_asked": asked, "questions_answered": answered, "questions_awaiting": awaiting, "questions_open": open, "questions_set_aside": set_aside, "findings_filed": r.filed,
        "findings_duplicate": r.duplicate, "findings_refuted": r.refuted, "nothing_found": r.nothing_found, "reviews_written": r.reviews_written,
        "accepted_severities": { "critical": critical, "high": high, "medium": medium, "low": low, "informational": informational, "unrated": unrated },
    }))
}

// ---- helpers -----------------------------------------------------------------------------------------------------------------

fn age_minutes(now: Ms, at: &str) -> i64 {
    js::parse_date(at).map_or(0, |t| (now - t).div_euclid(MIN).max(0))
}
fn age_seconds(now: Ms, at: Option<&str>) -> Option<i64> {
    Some((now - js::parse_date(at.filter(|a| !a.is_empty())?)?).div_euclid(1_000).max(0))
}

/// Classify internal auto-review errors into a closed public vocabulary so raw Lambda strings never leak.
fn classify_auto_review_error(state: &str, error: Option<&str>) -> &'static str {
    if state == "dispatched" {
        return "stalled-in-flight";
    }
    let Some(error) = error.filter(|e| !e.is_empty()) else { return "reviewer-error" };
    let lower = error.to_ascii_lowercase();
    let says = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    if says(&["dispatch timeout", "timed out"]) { "timeout" }
    else if error.starts_with("result failed validation") { "validation-failed" }
    else if error.starts_with("duplicate_of ") { "duplicate-invalid" }
    else if error.starts_with("invoke rejected") { "invoke-rejected" }
    else if says(&["payload", "240000", "too large"]) { "payload-too-large" }
    else { "reviewer-error" }
}

/// Find a safe lower-bound `seq` for append-only tables (`audit`, `ledger`) whose timestamps grow with `seq`,
/// keeping 24-hour window aggregations O(log N + recent rows) even on multi-million-row databases.
fn lower_bound_seq_since(ctx: &Ctx, table: &str, cutoff: &str) -> Res<i64> {
    // SQLite can seek each primary-key endpoint separately; combining MIN and MAX scans the table.
    let bounds = ctx.db.get::<(Option<i64>, Option<i64>)>(&format!("SELECT (SELECT MIN(seq) FROM {table}) AS min_seq, (SELECT MAX(seq) FROM {table}) AS max_seq"), [])?;
    let Some((Some(min), Some(max))) = bounds else { return Ok(1) };
    if max - min <= 4_000 {
        return Ok(min);
    }
    let (mut lo, mut hi) = (min, max + 1);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match ctx.db.get::<(i64, String)>(&format!("SELECT seq, at FROM {table} WHERE seq >= ? ORDER BY seq ASC LIMIT 1"), [mid])? {
            Some((seq, at)) if at.as_str() < cutoff => lo = seq + 1,
            _ => hi = mid,
        }
    }
    Ok(min.max(lo - 200))
}

/// `SELECT key, COUNT(*)` as a map.
fn counts(ctx: &Ctx, sql: &str, params: impl Params) -> Res<HashMap<String, i64>> {
    Ok(ctx.db.all::<(String, i64)>(sql, params)?.into_iter().collect())
}

fn single_line_title(raw: &str) -> String {
    const MAX: usize = 140;
    let first = js::trim(raw.split('\n').next().unwrap_or(""));
    if js::len(first) > MAX { format!("{}…", js::slice(first, 0, MAX - 1)) } else { first.to_owned() }
}

/// The twelve numbers of one rolling window.
#[derive(Default)]
struct Window {
    claimed: i64,
    fulfilled: i64,
    released: i64,
    expired: i64,
    merged: i64,
    submissions: i64,
    ledger: i64,
    centipoints: f64,
    deliveries: i64,
    auto_reviews: i64,
    audit: i64,
}

impl Window {
    fn to_json(&self) -> Value {
        json!({
            "leases_claimed": self.claimed, "leases_fulfilled": self.fulfilled, "leases_released": self.released, "leases_expired": self.expired, "prs_merged": self.merged,
            "submissions": self.submissions, "ledger_entries": self.ledger, "points_awarded": js::num(js::round(self.centipoints / 100.0)), "webhook_deliveries": self.deliveries,
            "auto_reviews_done": self.auto_reviews, "audit_events": self.audit,
        })
    }
}

/// Four rolling windows, the shortest first, and twelve buckets of five minutes.
struct Throughput {
    now: String,
    start: Ms,
    /// Where each window begins.
    cuts: [String; 4],
    windows: [Window; 4],
    buckets: [[i64; 7]; BUCKET_COUNT as usize],
}

const BUCKET_FIELDS: [&str; 7] = ["claims", "fulfilled", "merges", "submissions", "settlements", "deliveries", "auto_reviews"];

impl Throughput {
    fn new(now: Ms) -> Throughput {
        Throughput {
            now: iso(now), start: now - BUCKET_COUNT * BUCKET, cuts: [5 * MIN, 15 * MIN, HOUR, DAY].map(|d| iso(now - d)), windows: Default::default(), buckets: Default::default(),
        }
    }
    /// Counts something that happened `at`, also in the future: in its windows, and in field `bucket` of its bucket.
    fn add(&mut self, at: &str, bucket: Option<usize>, bump: impl Fn(&mut Window)) {
        for (w, cut) in self.windows.iter_mut().zip(&self.cuts) {
            if at >= cut.as_str() {
                bump(w);
            }
        }
        let Some(field) = bucket.filter(|_| at >= self.cuts[2].as_str() && at <= self.now.as_str()) else { return };
        if let Some(ms) = js::parse_date(at).filter(|ms| *ms >= self.start) {
            self.buckets[((ms - self.start) / BUCKET).clamp(0, BUCKET_COUNT - 1) as usize][field] += 1;
        }
    }
    fn buckets_json(&self) -> Vec<Value> {
        self.buckets.iter().zip(0..).map(|(b, i)| {
            let mut out = json!({ "start": iso(self.start + i * BUCKET), "end": iso(self.start + (i + 1) * BUCKET) });
            for (k, n) in BUCKET_FIELDS.iter().zip(b) {
                out[*k] = (*n).into();
            }
            out
        }).collect()
    }
}

fn read_throughput(ctx: &Ctx, now: Ms) -> Res<Throughput> {
    let mut t = Throughput::new(now);
    let day = t.cuts[3].clone();
    for at in ctx.db.all::<String>("SELECT issued_at FROM leases WHERE issued_at >= ?", [&day])? {
        t.add(&at, Some(0), |w| w.claimed += 1);
    }
    for (state, at) in ctx.db.all::<(String, String)>("SELECT state, ended_at FROM leases INDEXED BY leases_ended_at WHERE ended_at IS NOT NULL AND ended_at >= ?", [&day])? {
        match state.as_str() {
            "fulfilled" => t.add(&at, Some(1), |w| w.fulfilled += 1),
            "released" => t.add(&at, None, |w| w.released += 1),
            "expired" => t.add(&at, None, |w| w.expired += 1),
            _ => {}
        }
    }
    for at in ctx.db.all::<String>("SELECT merged_at FROM merges WHERE merged_at >= ?", [&day])? {
        t.add(&at, Some(2), |w| w.merged += 1);
    }
    for at in ctx.db.all::<String>("SELECT at FROM submissions WHERE at >= ?", [&day])? {
        t.add(&at, Some(3), |w| w.submissions += 1);
    }
    let from = lower_bound_seq_since(ctx, "ledger", &day)?;
    for (at, centipoints) in ctx.db.all::<(String, f64)>("SELECT at, centipoints FROM ledger WHERE seq >= ? AND at >= ?", rusqlite::params![from, day])? {
        t.add(&at, Some(4), |w| { w.ledger += 1; w.centipoints += centipoints.max(0.0); });
    }
    for at in ctx.db.all::<String>("SELECT at FROM deliveries INDEXED BY deliveries_at WHERE at >= ?", [&day])? {
        t.add(&at, Some(5), |w| w.deliveries += 1);
    }
    for at in ctx.db.all::<String>("SELECT updated_at FROM auto_review_jobs INDEXED BY auto_review_jobs_state WHERE state = 'done' AND updated_at >= ?", [&day])? {
        t.add(&at, Some(6), |w| w.auto_reviews += 1);
    }
    // Like the windows, these counts have no upper time bound.
    let from = lower_bound_seq_since(ctx, "audit", &day)?;
    let audit = ctx.db.get::<(i64, i64, i64, i64)>(
        "SELECT
    COUNT(*) FILTER (WHERE at >= ?1) AS events_5m,
    COUNT(*) FILTER (WHERE at >= ?2) AS events_15m,
    COUNT(*) FILTER (WHERE at >= ?3) AS events_1h,
    COUNT(*) AS events_24h
    FROM audit WHERE seq >= ?5 AND at >= ?4", rusqlite::params![t.cuts[0], t.cuts[1], t.cuts[2], day, from])?.unwrap_or_default();
    (t.windows[0].audit, t.windows[1].audit, t.windows[2].audit, t.windows[3].audit) = audit;
    Ok(t)
}

/// What the auto-review spent in a `day` or `month`, in USD.
fn spend(ctx: &Ctx, period: &str, value: &str) -> Res<Value> {
    let sql = format!("SELECT SUM(CASE WHEN state = 'dispatched' THEN reserved_micros + actual_micros ELSE actual_micros END) AS s FROM auto_review_jobs WHERE {period} = ?");
    Ok(round2(ctx.db.get::<Option<f64>>(&sql, [value])?.flatten().unwrap_or(0.0) / MICRO_USD))
}
fn round2(n: f64) -> Value {
    js::num(js::round(n * 100.0) / 100.0)
}

// ---- stuck leases ----------------------------------------------------------------------------------------------------------

struct ActiveLease {
    lease: LeaseRow,
    login: Option<String>,
    submitted: bool,
    outage_grace_at: Option<String>,
}
impl FromRow for ActiveLease {
    fn from_row(r: &crate::db::Row) -> rusqlite::Result<ActiveLease> {
        Ok(ActiveLease { lease: LeaseRow::from_row(r)?, login: r.get("holder_login")?, submitted: r.get("has_sub")?, outage_grace_at: r.get("outage_grace_at")? })
    }
}

/// Stale, stuck, overdue or soon-expiring active leases, the most urgent first, and how many are overdue.
fn stale_leases(ctx: &Ctx, now: Ms) -> Res<(Vec<Value>, i64)> {
    const REASONS: [&str; 5] = ["overdue", "blocked", "no-progress", "heartbeat-stale", "expiring-soon"];
    let stale_after = 2.0 * js::number_of(ctx.policy.at(&["leases", "heartbeat_interval_minutes"])) * MIN as f64;
    let mut flagged: Vec<(usize, i64, String, Value)> = vec![];
    let mut overdue = 0;
    for ActiveLease { lease: l, login, submitted, outage_grace_at } in ctx.db.all::<ActiveLease>(
        "SELECT l.*, p.login AS holder_login,
       EXISTS(SELECT 1 FROM submissions s WHERE s.lease = l.id) AS has_sub,
       m.value AS outage_grace_at
     FROM leases l
     LEFT JOIN people p ON p.id = l.holder
     LEFT JOIN meta m ON m.key = 'outage_grace:' || l.id
     WHERE l.state = 'active'", [])? {
        let due_iso = if js::cmp(&l.expires_at, &l.hard_deadline).is_lt() { &l.expires_at } else { &l.hard_deadline };
        let due = js::parse_date(due_iso);
        let heartbeat_age = js::parse_date(&effective_last_heartbeat_at(&l.last_heartbeat_at, outage_grace_at.as_deref(), now)).map_or(0, |at| (now - at).max(0));
        let stuck = stuck_state(ctx, &l, now)?;
        let reason = if due.is_some_and(|d| d <= now) {
            overdue += 1;
            0
        } else if let Some(s) = &stuck {
            if s.blocked { 1 } else { 2 }
        } else if heartbeat_age as f64 > stale_after {
            3
        } else if !submitted && due.is_some_and(|d| d - now <= EXPIRING_SOON) {
            4
        } else {
            continue;
        };
        let expires_in = due.map_or(0, |d| (d - now).div_euclid(MIN));
        flagged.push((reason, expires_in, l.id.clone(), json!({
            "id": l.id, "task": l.task, "kind": l.kind, "holder_login": login.unwrap_or_else(|| format!("u{}", l.holder)), "reason": REASONS[reason], "issued_at": l.issued_at,
            "last_heartbeat_at": l.last_heartbeat_at, "expires_at": due_iso, "heartbeat_age_minutes": heartbeat_age / MIN, "expires_in_minutes": expires_in,
            "stuck_since": stuck.as_ref().map(|s| &s.since), "release_at": stuck.as_ref().map(|s| &s.release_at), "has_submission": submitted,
        })));
    }
    flagged.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then_with(|| js::cmp(&a.2, &b.2)));
    Ok((flagged.into_iter().map(|f| f.3).collect(), overdue))
}

// ---- the whole status --------------------------------------------------------------------------------------------------------

pub fn live_status_object(ctx: &Ctx) -> Res<Value> {
    let now = ctx.now();
    let now_iso = iso(now);
    let (day, month) = (&now_iso[..10], &now_iso[..7]);
    let aged = |mut row: Value, at: &str| { let age = age_minutes(now, row[at].as_str().unwrap_or("")); row["age_minutes"] = age.into(); row };

    let m = mode(ctx)?;
    let pause_list = pauses(ctx)?;
    let proto = protocol_info(ctx, "latest")?;

    // ---- Service, audit head & content sync
    let last_audit = ctx.db.get::<(i64, String)>("SELECT seq, at FROM audit ORDER BY seq DESC LIMIT 1", [])?;
    let last_sync = ctx.db.get::<(String, String, Option<String>)>("SELECT object, at, new_state FROM audit INDEXED BY audit_op_seq WHERE op = 'content.sync' ORDER BY seq DESC LIMIT 1", [])?;
    let sync_failed = last_sync.as_ref().is_some_and(|s| s.2.as_deref() == Some("failed"));
    let auto_review = runtime(ctx);
    let caps = limits(ctx);
    let max_in_flight = auto_review.and_then(|r| r.get("maxInFlight")).filter(|n| !n.is_null()).cloned().unwrap_or_else(|| DEFAULT_MAX_IN_FLIGHT.into());

    // ---- Throughput, budgets
    let throughput = read_throughput(ctx, now)?;
    let (day_usd, month_usd) = (spend(ctx, "day", day)?, spend(ctx, "month", month)?);
    let bugs = counts(ctx, "SELECT outcome, COUNT(*) AS n FROM bug_reports INDEXED BY bug_reports_day WHERE day = ? GROUP BY outcome", [day])?;
    let queue = queue_snapshot(ctx)?;

    // ---- Queues & capacity
    let window = window_status(ctx)?;
    let active_by_kind = counts(ctx, "SELECT kind, COUNT(*) AS n FROM leases WHERE state = 'active' GROUP BY kind", [])?;
    let backlog_by_kind = match window {
        Some(_) => counts(ctx, "SELECT kind, COUNT(*) AS n FROM tasks INDEXED BY tasks_backlog_kind WHERE base_state = 'open' AND backlog = 1 GROUP BY kind", [])?,
        None => HashMap::new(),
    };
    let open_kinds: HashMap<&str, &Value> = queue["kinds"].as_array().into_iter().flatten().filter_map(|k| Some((k["kind"].as_str()?, k))).collect();
    let mut kinds: Vec<&str> = open_kinds.keys().copied().chain(active_by_kind.keys().map(String::as_str)).chain(backlog_by_kind.keys().map(String::as_str)).collect();
    kinds.sort_by(|a, b| js::cmp(a, b));
    kinds.dedup();
    let kinds: Vec<Value> = kinds.into_iter().map(|kind| {
        let base = |k: &str| open_kinds.get(kind).map_or(json!(0), |b| b[k].clone());
        json!({
            "kind": kind, "open_tasks": base("open_tasks"), "open_slots": base("open_slots"), "unbounded_tasks": base("unbounded_tasks"),
            "active_leases": active_by_kind.get(kind).copied().unwrap_or(0), "backlog_tasks": backlog_by_kind.get(kind).copied().unwrap_or(0),
        })
    }).collect();
    let open_prs = ctx.db.count("SELECT COUNT(*) AS n FROM prs WHERE state = 'open'", [])?;
    let intake = counts(ctx, "SELECT state, COUNT(*) AS n FROM intake GROUP BY state", [])?;
    let jobs = counts(ctx, "SELECT state, COUNT(*) AS n FROM auto_review_jobs INDEXED BY auto_review_jobs_state GROUP BY state", [])?;
    let oldest_queued = ctx.db.get::<Option<String>>("SELECT MIN(updated_at) AS oldest FROM auto_review_jobs INDEXED BY auto_review_jobs_state WHERE state = 'queued'", [])?
        .flatten().filter(|at| !at.is_empty()).map(|at| age_minutes(now, &at));
    let of = |m: &HashMap<String, i64>, k: &str| m.get(k).copied().unwrap_or(0);

    // ---- Stuck & needs triage
    // 1) Failing open PRs
    let block_after = js::number_of(ctx.policy.at(&["leases", "attention_block_hours"])) * HOUR as f64;
    let failing = ctx.db.all::<(i64, i64, Option<String>, Option<String>, Option<String>, String)>(
        "SELECT pr.pr, pr.author, p.login, pr.lease, l.task, pr.failing_since
     FROM prs pr
     LEFT JOIN people p ON p.id = pr.author
     LEFT JOIN leases l ON l.id = pr.lease
     WHERE pr.state = 'open' AND pr.failing_since IS NOT NULL
     ORDER BY pr.failing_since ASC, pr.pr ASC", [])?;
    let blocks = |since: &str| js::parse_date(since).is_some_and(|s| (now - s) as f64 > block_after);
    let failing_blocking = failing.iter().filter(|r| blocks(&r.5)).count() as i64;
    let failing_items: Vec<Value> = failing.iter().take(25).map(|(pr, author, login, lease, task, since)| json!({
        "pr": pr, "pr_url": format!("https://github.com/{}/pull/{pr}", ctx.config.content_repo), "author_login": login.clone().unwrap_or_else(|| format!("u{author}")), "lease": lease, "task": task,
        "failing_since": since, "age_minutes": age_minutes(now, since), "blocks_leasing": blocks(since),
    })).collect();

    // 2) Leases
    let (stale, overdue) = stale_leases(ctx, now)?;

    // 3) Auto-review failures, stalled dispatched jobs, unconfirmed provisional high/critical, and unverified proof-related
    let failed_jobs = of(&jobs, "auto-review-failed");
    let stalled_cut = iso(now - STALLED_DISPATCH);
    let stalled_jobs = ctx.db.count("SELECT COUNT(*) AS n FROM auto_review_jobs INDEXED BY auto_review_jobs_state WHERE state = 'dispatched' AND updated_at <= ?", [&stalled_cut])?;
    let failed_or_stalled: Vec<Value> = ctx.db.all::<(String, String, String, String, String, Option<String>)>(
        "SELECT id, object, kind, state, updated_at, error
     FROM auto_review_jobs
     WHERE state = 'auto-review-failed' OR (state = 'dispatched' AND updated_at <= ?)
     ORDER BY CASE WHEN state = 'dispatched' THEN 0 ELSE 1 END, updated_at DESC, id ASC
     LIMIT 20", [&stalled_cut])?.into_iter().map(|(id, object, kind, state, at, error)| json!({
        "id": id, "object": object, "kind": kind, "state": state, "updated_at": at, "age_minutes": age_minutes(now, &at), "error_kind": classify_auto_review_error(&state, error.as_deref()),
    })).collect();
    let provisional = ctx.db.count("SELECT COUNT(*) AS n FROM designations WHERE effect = 'provisional' AND confirmed_by IS NULL", [])?;
    let awaiting_confirmation: Vec<Value> = ctx.db.all::<Value>(
        "SELECT object, kind, verdict, severity, confidence, model, at
     FROM designations
     WHERE effect = 'provisional' AND confirmed_by IS NULL
     ORDER BY at ASC, object ASC
     LIMIT 20", [])?.into_iter().map(|mut d| { d["confidence"] = round2(js::number_of(d.get("confidence"))); aged(d, "at") }).collect();
    let unverified = ctx.db.count("SELECT COUNT(*) AS n FROM designations WHERE proof_related = 1 AND prover_verified_by IS NULL", [])?;
    let awaiting_prover: Vec<Value> = ctx.db.all::<Value>(
        "SELECT object, kind, verdict, severity, at
     FROM designations
     WHERE proof_related = 1 AND prover_verified_by IS NULL
     ORDER BY at ASC, object ASC
     LIMIT 20", [])?.into_iter().map(|d| aged(d, "at")).collect();

    // 4) Pending question review queue
    let pending_questions = ctx.db.count("SELECT COUNT(*) AS n FROM question_reviews INDEXED BY question_reviews_decision WHERE decision = 'pending'", [])?;
    let question_items: Vec<Value> = ctx.db.all::<(String, String, i64, Option<String>, String)>(
        "SELECT r.question AS id, e.body, e.author, p.login, r.queued_at
     FROM question_reviews r
     JOIN implementer_entries e ON e.id = r.question
     LEFT JOIN people p ON p.id = e.author
     WHERE r.decision = 'pending'
     ORDER BY r.queued_at ASC, r.question ASC
     LIMIT 20", [])?.into_iter().map(|(id, body, author, login, at)| json!({
        "id": id, "title": single_line_title(&body), "author_login": login.unwrap_or_else(|| format!("u{author}")), "queued_at": at, "age_minutes": age_minutes(now, &at),
    })).collect();

    // 5) Unmerged / aging finding intake PRs
    let aging_intake = ctx.db.count("SELECT COUNT(*) AS n FROM intake WHERE state = 'intake' AND received_at <= ?", [iso(now - AGING_INTAKE)])?;
    let intake_items: Vec<Value> = ctx.db.all::<(String, i64, String, String, String, String, String, Option<String>)>(
        "SELECT i.id, i.pr, i.pr_url, i.title, i.claimed_severity, i.author_login, i.received_at, p.failing_since
     FROM intake i
     LEFT JOIN prs p ON p.pr = i.pr
     WHERE i.state = 'intake'
     ORDER BY i.received_at ASC, i.id ASC
     LIMIT 20", [])?.into_iter().map(|(id, pr, url, title, severity, login, at, failing)| json!({
        "id": id, "pr": pr, "pr_url": url, "title": single_line_title(&title), "claimed_severity": severity, "author_login": login, "received_at": at, "age_minutes": age_minutes(now, &at),
        "pr_failing": failing.is_some(),
    })).collect();

    // 6) Open prior-work / content-concern reports (strictly public fields: never project `note` or `reporter`)
    let open_reports = ctx.db.count("SELECT COUNT(*) AS n FROM reports WHERE state = 'open'", [])?;
    let report_items: Vec<Value> =
        ctx.db.all::<Value>("SELECT id, kind, object, at FROM reports WHERE state = 'open' ORDER BY at ASC, id ASC LIMIT 20", [])?.into_iter().map(|r| aged(r, "at")).collect();

    // Auto-review is degraded only on observed worker trouble: failed jobs, stalled dispatched jobs, or a queued job that has
    // waited past the stall window. Open failing PRs and aging intake are contributor/workflow queues with no gate or
    // merge-queue heartbeat in this database, so they do not imply a platform component is down.
    let trouble = failed_jobs + stalled_jobs > 0 || oldest_queued.is_some_and(|age| age >= STALLED_QUEUE / MIN);
    let components = json!([
        { "name": "task-api", "state": match m.as_str() { "normal" => "ok", "paused" => "paused", _ => "degraded" } },
        { "name": "leasing", "state": match m.as_str() { "paused" => "paused", "degraded-no-leases" => "degraded", _ => "ok" } },
        { "name": "content-sync", "state": if sync_failed { "degraded" } else { "ok" } },
        { "name": "auto-review", "state": if auto_review.is_none() { "paused" } else if trouble { "degraded" } else { "ok" } },
    ]);
    let attention = [failing.len() as i64, stale.len() as i64, failed_jobs + stalled_jobs + provisional + unverified, pending_questions, aging_intake, open_reports];

    // ---- Recent live audit feed, with logins for people
    let sitrep = sitrep(ctx, &queue["open_slots"], &queue["active_leases"])?;
    let memory = ctx.app.host.memory();
    let mb = |bytes: f64| js::num(js::round(bytes / (1024.0 * 1024.0) * 10.0) / 10.0);
    let started = js::parse_date(&ctx.flags.started_at).unwrap_or(now);
    let sync_at = last_sync.as_ref().map(|s| s.1.as_str());
    let windows = &throughput.windows;
    Ok(json!({
        "schema": "shrincs-live-status/1",
        "generated_at": now_iso,
        "service": {
            "mode": m, "components": components, "pauses": pause_list, "started_at": iso(started), "uptime_seconds": (now - started).div_euclid(1_000).max(0), "release": release_version(),
            "protocol_version": proto.map_or_else(|| ctx.config.protocol_version.clone(), |p| p.version),
            "memory": { "rss_mb": mb(memory.rss), "heap_used_mb": mb(memory.heap_used), "heap_total_mb": mb(memory.heap_total) },
            "content_sync": {
                "enabled": ctx.flags.content_sync, "latest_sha": last_sync.as_ref().map(|s| &s.0).filter(|s| s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))),
                "latest_at": sync_at, "age_seconds": age_seconds(now, sync_at), "last_outcome": last_sync.as_ref().and_then(|s| s.2.as_ref()),
            },
            "audit": {
                "total_entries": last_audit.as_ref().map_or(0, |a| a.0), "latest_at": last_audit.as_ref().map(|a| &a.1), "age_seconds": age_seconds(now, last_audit.as_ref().map(|a| a.1.as_str())),
            },
        },
        "throughput": {
            "windows": { "5m": windows[0].to_json(), "15m": windows[1].to_json(), "1h": windows[2].to_json(), "24h": windows[3].to_json() },
            "buckets_5m": throughput.buckets_json(),
            "budgets": {
                "auto_review": { "enabled": auto_review.is_some(), "day_usd": day_usd, "day_cap_usd": caps["perDayUsd"], "month_usd": month_usd, "month_cap_usd": caps["perMonthUsd"] },
                "bug_reports_today": { "day": day, "new_issues": of(&bugs, "filed"), "new_issue_cap": BUGS_PER_DAY, "plus_ones": of(&bugs, "plus-one"), "manual_fallbacks": of(&bugs, "manual") },
            },
        },
        "queues": {
            "tasks": {
                "open_tasks": queue["open_tasks"], "open_slots": queue["open_slots"], "active_leases": queue["active_leases"], "backlog_tasks": backlog_by_kind.values().sum::<i64>(), "kinds": kinds,
            },
            "task_window": window,
            "prs": { "open_total": open_prs, "open_healthy": (open_prs - attention[0]).max(0), "open_failing": failing.len(), "open_blocking": failing_blocking },
            "intake": { "pending": of(&intake, "intake"), "rejected": of(&intake, "intake-rejected"), "withdrawn": of(&intake, "withdrawn") },
            "auto_review": {
                "queued": of(&jobs, "queued"), "dispatched": of(&jobs, "dispatched"), "done": of(&jobs, "done"), "failed": failed_jobs, "backlog": of(&jobs, "backlog"), "max_in_flight": max_in_flight,
                "oldest_queued_age_minutes": oldest_queued,
            },
            "question_reviews": { "pending": pending_questions, "max_pending": js::num(queue_policy(ctx).queue_max_pending) },
        },
        "stuck": {
            "summary": {
                "total_attention": attention.iter().sum::<i64>(), "blocking_count": failing_blocking + overdue + pause_list.len() as i64, "categories_flagged": attention.iter().filter(|n| **n > 0).count(),
            },
            "failing_prs": { "count": failing.len(), "blocking_count": failing_blocking, "items": failing_items },
            "stale_leases": { "count": stale.len(), "overdue_count": overdue, "items": stale[..stale.len().min(25)] },
            "auto_review": {
                "failed_count": failed_jobs, "stalled_dispatched_count": stalled_jobs, "provisional_unconfirmed_count": provisional, "prover_unverified_count": unverified,
                "failed_jobs": failed_or_stalled, "awaiting_confirmation": awaiting_confirmation, "awaiting_prover": awaiting_prover,
            },
            "pending_questions": { "count": pending_questions, "oldest_age_minutes": question_items.first().map_or(json!(0), |q| q["age_minutes"].clone()), "items": question_items },
            "aging_intake": { "total_in_intake": of(&intake, "intake"), "aging_count": aging_intake, "items": intake_items },
            "open_reports": { "count": open_reports, "items": report_items },
        },
        "recent_events": recent_events(ctx)?,
        "sitrep": sitrep,
    }))
}

/// The last 20 audit entries, with logins for the people who acted.
fn recent_events(ctx: &Ctx) -> Res<Vec<Value>> {
    static PERSON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^u([0-9]+)$").unwrap());
    let id = |actor: &str| PERSON.captures(actor).and_then(|m| js::integer(Some(&js::num(js::to_number(&m[1])))));
    let rows = ctx.db.all::<Value>("SELECT seq, at, actor, op, object, new_state FROM audit ORDER BY seq DESC LIMIT 20", [])?;
    let ids: HashSet<i64> = rows.iter().filter_map(|e| id(e["actor"].as_str()?)).collect();
    let mut logins: HashMap<i64, String> = HashMap::new();
    if !ids.is_empty() {
        let mut a = Args::default();
        let sql = format!("SELECT id, login FROM people WHERE id IN {}", a.list(ids));
        logins.extend(ctx.db.all::<(i64, String)>(&sql, a.params())?);
    }
    Ok(rows.into_iter().map(|mut e| {
        if let Some(login) = e["actor"].as_str().and_then(id).and_then(|id| logins.get(&id)) {
            e["actor"] = login.as_str().into();
        }
        e
    }).collect())
}

struct Memoized(Mutex<Option<(Ms, Arc<[u8]>)>>);

/// The JSON of GET /api/v1/status/live, memoized for 2 s, and made again when the clock moves backwards (in tests).
pub fn live_status_bytes(ctx: &Ctx) -> Res<Arc<[u8]>> {
    let (now, memo) = (ctx.now(), ctx.app.state.get(|| Memoized(Mutex::new(None))));
    if let Some((_, body)) = memo.0.lock().as_ref().filter(|(at, _)| (0..TTL).contains(&(now - at))) {
        return Ok(body.clone());
    }
    let body: Arc<[u8]> = js::Utf8::into_utf8(js::stringify(&live_status_object(ctx)?)).into();
    *memo.0.lock() = Some((now, body.clone()));
    Ok(body)
}
