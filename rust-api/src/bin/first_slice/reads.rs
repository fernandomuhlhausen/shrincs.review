//! Database reads. Each query and projection mirrors the TypeScript function named above it.
use crate::{repo::{Repo, strings}, text::locale_cmp};
use regex::{Regex, RegexBuilder};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, types::ValueRef};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Serialize, Serializer};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::LazyLock};

pub type Res<T> = rusqlite::Result<T>;

pub fn open(path: &Path) -> Res<Connection> {
    let c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.set_prepared_statement_cache_capacity(64);
    c.pragma_update(None, "mmap_size", 2i64 << 30)?;
    Ok(c)
}

/// A column as JSON. JavaScript prints 1.0 as `1`.
fn cell(r: &Row, i: usize) -> Res<Value> {
    Ok(match r.get_ref(i)? {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(n) => n.into(),
        ValueRef::Real(f) => js_number(f),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned().into(),
        ValueRef::Blob(_) => Value::Null,
    })
}

fn js_number(f: f64) -> Value {
    if f.fract() == 0.0 && f.abs() < 9e15 { (f as i64).into() } else { f.into() }
}

fn number<S: Serializer>(v: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    v.map(js_number).serialize(s)
}

/// The policy and content facts the reads need, computed once per content load.
pub struct Rules {
    pub window: bool,
    pub single_answer: FxHashSet<String>,
    pub grace_ms: i64,
    hold_after: i64,
    held_from: Option<Regex>,
    by_task: FxHashMap<String, Vec<String>>,
    by_lease: FxHashMap<String, Vec<String>>,
    task_of: FxHashMap<String, String>,
    authors_of: FxHashMap<String, Vec<i64>>,
    claimed: FxHashMap<String, Value>,
    finding_hash: FxHashMap<String, String>,
}

impl Rules {
    pub fn new(root: &Path, repo: &Repo) -> Result<Rules, String> {
        let yaml = |f: &str| -> Result<Value, String> {
            serde_yaml::from_str(&std::fs::read_to_string(root.join("policy").join(f)).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
        };
        let (dispatch, leases) = (yaml("dispatch.yaml")?, yaml("leases.yaml")?);
        let pattern = leases.pointer("/guardrail/held_from_model_pattern").and_then(Value::as_str)
            .unwrap_or("claude|opus|sonnet|haiku|fable|mythos|anthropic|gpt|codex|openai|(^|[^a-z0-9])o[1-9]([^a-z0-9]|$)");
        let mut rules = Rules {
            window: dispatch.pointer("/active_window/enabled") == Some(&Value::Bool(true)),
            single_answer: strings(dispatch.get("single_answer_kinds")).into_iter().collect(),
            grace_ms: leases["grace_minutes"].as_i64().unwrap_or(0) * 60_000,
            hold_after: leases.pointer("/guardrail/hold_after_releases").and_then(Value::as_i64).filter(|n| *n >= 0).unwrap_or(1),
            held_from: (!pattern.is_empty()).then(|| RegexBuilder::new(pattern).case_insensitive(true).build()).transpose().map_err(|e| e.to_string())?,
            by_task: Default::default(), by_lease: Default::default(), task_of: Default::default(), authors_of: Default::default(),
            claimed: Default::default(), finding_hash: Default::default(),
        };
        // answerIndex() of api/src/tasks.ts
        for g in &repo.graveyard {
            let own = Some(g.str("task")).filter(|t| t.starts_with("TASK-"));
            let subject = g.str("subject");
            let foreign = own.is_some_and(|o| subject.starts_with("TASK-") && subject != o);
            rules.answer(g, if foreign { "" } else { subject });
            if let Some(task) = own {
                rules.by_task.entry(task.to_owned()).or_default().push(g.id().to_owned());
                rules.task_of.insert(g.id().to_owned(), task.to_owned());
            }
        }
        for f in &repo.findings {
            if !f.withdrawn {
                rules.answer(&f.finding, f.finding.str("task"));
            }
            let r = &f.finding;
            rules.claimed.entry(r.id().to_owned()).or_insert_with(|| r.data.get("claimed_severity").cloned().unwrap_or(Value::Null));
            rules.finding_hash.insert(r.id().to_owned(), format!("{:x}", Sha256::digest(json!([r.path, r.data, r.body]).to_string())));
        }
        for c in &repo.coverage {
            rules.answer(c, c.str("task"));
        }
        Ok(rules)
    }

    fn answer(&mut self, r: &crate::repo::Record, task: &str) {
        let (id, lease) = (r.id(), r.str("lease"));
        if !task.is_empty() {
            self.by_task.entry(task.to_owned()).or_default().push(id.to_owned());
        }
        if !lease.is_empty() {
            self.by_lease.entry(lease.to_owned()).or_default().push(id.to_owned());
        }
        if task.starts_with("TASK-") {
            self.task_of.insert(id.to_owned(), task.to_owned());
        }
        if let Some(a) = r.data.get("authors").and_then(Value::as_array) {
            self.authors_of.insert(id.to_owned(), a.iter().filter_map(Value::as_i64).collect());
        }
    }

    /// releaseQualifiesForHold() of api/src/guardrail.ts
    fn holds(&self, agent: Option<String>) -> bool {
        let Some(re) = &self.held_from else { return true };
        let Some(a) = agent.and_then(|a| serde_json::from_str::<Value>(&a).ok()) else { return false };
        std::iter::once(&a["model"]).chain(a["subagents"].as_array().into_iter().flatten().map(|s| &s["model"]))
            .any(|m| m.as_str().is_some_and(|m| re.is_match(m)))
    }

    fn held_tasks(&self, rows: impl Iterator<Item = (String, i64, Option<String>)>) -> FxHashSet<String> {
        let mut holders: FxHashMap<String, FxHashSet<i64>> = Default::default();
        for (task, holder, agent) in rows {
            if self.holds(agent) {
                holders.entry(task).or_default().insert(holder);
            }
        }
        holders.into_iter().filter(|(_, h)| self.hold_after > 0 && h.len() as i64 >= self.hold_after).map(|(t, _)| t).collect()
    }
}

// ---- GET /internal/designations: effectiveDesignations() of api/src/autoreview.ts

#[derive(Serialize)]
struct Designation {
    object: String,
    verdict: String,
    severity: Option<String>,
    duplicate_of: Option<String>,
    effect: String,
    confirmed: bool,
    at: String,
    proof_related: bool,
    prover_verified: bool,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "number")]
    confidence: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unverified_execution: Option<bool>,
}

pub fn designations(db: &Connection, rules: &Rules) -> Res<Vec<u8>> {
    static CAVEAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?-u:\b)(could not (be )?verif|cannot (be )?verif|can't (be )?verif|unable to (verif|execut|run)|not independently (verif|execut)|without (running|executing|verifying) (the )?(harness|vectors|adapter|tests?)|harness( output)? (could|can) ?not be|(test )?vectors (could|can) ?not be)(?-u:\b)").unwrap());
    let mut out: Vec<Designation> = vec![];
    let mut seen = FxHashSet::default();
    let mut q = db.prepare_cached("SELECT object, kind, verdict, severity, confidence, duplicate_of, reasoning, effect, confirmed_by, at, proof_related, prover_verified_by, finding_hash FROM designations")?;
    let mut rows = q.query([])?;
    while let Some(r) = rows.next()? {
        let object: String = r.get(0)?;
        seen.insert(object.clone());
        let bound: Option<String> = r.get(12)?;
        if r.get_ref(1)?.as_str()? == "finding" && bound.is_some_and(|h| !h.is_empty() && rules.finding_hash.get(&object).is_some_and(|now| *now != h)) {
            continue;
        }
        let (verdict, severity, confidence, effect): (String, Option<String>, f64, String) = (r.get(2)?, r.get(3)?, r.get(4)?, r.get(7)?);
        let caveat = CAVEAT.is_match(r.get_ref(6)?.as_str()?);
        let serious = severity.as_deref().or_else(|| rules.claimed.get(&object).and_then(Value::as_str)).is_some_and(|s| s == "high" || s == "critical");
        let runs = object.starts_with("TVS-") || object.starts_with("ADP-");
        let confirm = effect == "provisional" || verdict == "valid" && (serious || runs && (caveat || confidence < 0.75));
        out.push(Designation {
            object, verdict, severity, duplicate_of: r.get(5)?, effect: if confirm { "provisional".into() } else { effect },
            confirmed: r.get::<_, Option<String>>(8)?.is_some(), at: r.get(9)?, proof_related: r.get::<_, i64>(10)? == 1,
            prover_verified: r.get::<_, Option<String>>(11)?.is_some(), confidence: Some(confidence), unverified_execution: Some(caveat),
        });
    }
    let mut q = db.prepare_cached("SELECT grv_id, COALESCE(promoted_at, decided_at, created_at) FROM misalignments WHERE state = 'promoted'")?;
    let mut rows = q.query([])?;
    while let Some(r) = rows.next()? {
        let object: String = r.get(0)?;
        if !seen.contains(&object) {
            out.push(Designation {
                object, verdict: "invalid".into(), severity: None, duplicate_of: None, effect: "decides".into(), confirmed: true, at: r.get(1)?,
                proof_related: false, prover_verified: false, confidence: None, unverified_execution: None,
            });
        }
    }
    out.sort_by(|a, b| locale_cmp(&a.object, &b.object));
    #[derive(Serialize)]
    struct Body {
        designations: Vec<Designation>,
    }
    Ok(serde_json::to_vec(&Body { designations: out }).unwrap())
}

// ---- GET /internal/leases/verify: verifyLease() of api/src/ops.ts

fn column(db: &Connection, sql: &str, key: &dyn rusqlite::ToSql) -> Res<Vec<String>> {
    db.prepare_cached(sql)?.query_map([key], |r| r.get(0))?.collect()
}

/// `Err` when the lease is active: the TypeScript route settles it first, which writes. Writes are not ported.
pub fn verify_lease(db: &Connection, rules: &Rules, now: i64, id: &str, holder: Option<&str>, finding: Option<&str>) -> Res<Result<Value, ()>> {
    let Some((task, owner, kind, state, reason, ended)) = db.prepare_cached("SELECT task, holder, kind, state, release_reason, ended_at FROM leases WHERE id = ?")?
        .query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, Option<String>>(4)?, r.get::<_, Option<String>>(5)?)))
        .optional()? else { return Ok(Ok(json!({ "lease": id, "valid": false, "reason": "unknown-lease" }))) };
    if state == "active" {
        return Ok(Err(()));
    }
    let late = state == "expired" || state == "released" && reason.as_deref() == Some("submitted");
    let grace = late && (ended.as_deref().and_then(crate::parse_iso).is_some_and(|e| now <= e + rules.grace_ms)
        || db.prepare_cached("SELECT 1 FROM prs WHERE lease = ?1 AND author = ?2 AND state IN ('open', 'closed') UNION SELECT 1 FROM submissions WHERE lease = ?1 LIMIT 1")?.exists((id, owner))?);
    let mut valid = state == "fulfilled" || grace;
    let mut why = if valid { "ok".to_owned() } else { format!("lease-{state}") };
    let mut fail = |cond: bool, reason: &str| if valid && cond { valid = false; why = reason.to_owned() };
    fail(holder.is_some_and(|h| !h.is_empty() && h.trim().parse() != Ok(owner)), "holder-mismatch");
    let reserved = column(db, "SELECT id FROM lease_ids WHERE lease = ?", &id)?;
    let person = db.prepare_cached("SELECT tier, suspended_reason FROM people WHERE id = ?")?.query_row([owner], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))).optional()?;
    fail(person.as_ref().is_some_and(|p| p.1.as_deref().is_some_and(|s| !s.is_empty())), "holder-suspended");
    fail(finding.is_some_and(|f| !f.is_empty() && !reserved.iter().any(|r| r == f)), "finding-id-not-reserved");
    let subject = db.prepare_cached("SELECT subject, subject_round FROM tasks WHERE id = ?")?.query_row([&task], |r| Ok((cell(r, 0)?, cell(r, 1)?))).optional()?.unwrap_or_default();
    Ok(Ok(json!({
        "lease": id, "valid": valid, "reason": why, "state": state, "in_grace": grace, "holder": owner, "holder_tier": person.map_or("T0".into(), |p| p.0), "kind": kind,
        "task": task, "reserved_ids": reserved, "holder_reserved_ids": column(db, "SELECT id FROM lease_ids WHERE person = ? ORDER BY id", &owner)?,
        "subject": subject.0, "subject_round": subject.1,
    })))
}

// ---- GET /api/v1/audit: readAuditPage() of api/src/audit.ts

pub fn audit(db: &Connection, after: i64, limit: i64, object: Option<&str>, op: Option<&str>) -> Res<Vec<u8>> {
    let mut q = db.prepare_cached(match (object, op) {
        (None, None) => "SELECT * FROM audit WHERE seq > ?1 AND ?3 IS NULL AND ?4 IS NULL ORDER BY seq LIMIT ?2",
        (Some(_), None) => "SELECT * FROM audit WHERE seq > ?1 AND object = ?3 AND ?4 IS NULL ORDER BY seq LIMIT ?2",
        (None, Some(_)) => "SELECT * FROM audit WHERE seq > ?1 AND ?3 IS NULL AND op = ?4 ORDER BY seq LIMIT ?2",
        (Some(_), Some(_)) => "SELECT * FROM audit WHERE seq > ?1 AND object = ?3 AND op = ?4 ORDER BY seq LIMIT ?2",
    })?;
    let names: Vec<String> = q.column_names().map(|s| s.to_string()).collect();
    let mut rows = q.query((after, limit, object, op))?;
    let (mut entries, mut last) = (vec![], Value::Null);
    while let Some(r) = rows.next()? {
        let mut e = Map::new();
        for (i, n) in names.iter().enumerate() {
            let v = cell(r, i)?;
            e.insert(n.clone(), if n == "data" { v.as_str().and_then(|s| serde_json::from_str(s).ok()).unwrap_or(Value::Null) } else { v });
        }
        last = e["seq"].clone();
        entries.push(Value::Object(e));
    }
    let next = if entries.len() as i64 == limit { last } else { Value::Null };
    Ok(serde_json::to_vec(&json!({ "entries": entries, "next_after": next })).unwrap())
}

// ---- GET /api/v1/tasks and /api/v1/tasks/:id: readTaskCatalog() and taskPublic() of api/src/tasks.ts

#[derive(Serialize)]
struct Holder {
    id: i64,
    login: String,
    lease: String,
}

#[derive(Serialize)]
struct Task {
    id: String,
    kind: String,
    title: String,
    state: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    backlog: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    withheld: Option<&'static str>,
    slots: Value,
    active: i64,
    fulfilled: i64,
    holders: Vec<Holder>,
    flagged: bool,
    skill_track: String,
    min_tier: String,
    tools_needed: Vec<String>,
    priority: Value,
    points_basis: String,
    targets: Vec<String>,
    baseline: String,
    synthetic: bool,
    subject: Option<String>,
    available_at: String,
    path: Option<String>,
}

const MERGED: &str = "l.state = 'fulfilled'
  AND EXISTS (SELECT 1 FROM submissions s JOIN prs p ON p.pr = s.pr WHERE s.lease = l.id AND s.closing = 1 AND p.state = 'merged')
  AND NOT EXISTS (SELECT 1 FROM submissions s JOIN prs p ON p.pr = s.pr WHERE s.lease = l.id AND p.state = 'open')";
const LIVE: &str = "l.state = 'active' AND l.expires_at > ?1 AND l.hard_deadline > ?1";

#[derive(Default)]
struct Withheld {
    answered: FxHashSet<String>,
    review: FxHashSet<String>,
    held: FxHashSet<String>,
    /// Held by a reservation. A single task shows this whatever its kind.
    reserved: bool,
    guardrail: FxHashSet<String>,
}

fn display_title(synthetic: bool, kind: &str, subject: Option<&str>, title: String) -> String {
    static ASK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(ASK-[0-9]+)#question$").unwrap());
    static FOCUS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(IMN-[0-9]+)#focus$").unwrap());
    static LEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^LEAD-auto-[A-Z]+-[A-Za-z0-9-]+-[0-9]+$").unwrap());
    if let (true, "lead-research", Some(s)) = (synthetic, kind, subject) {
        if let Some(m) = ASK.captures(s) { return format!("Question: {}", &m[1]) }
        if let Some(m) = FOCUS.captures(s) { return format!("Implementer focus: {}", &m[1]) }
        if LEAD.is_match(s) { return format!("Follow-up: {s}") }
    }
    title
}

/// readCatalogWithheldSets(), or the single-task rules of withheld() and isGuardrailHeld() when `id` is given.
fn withheld(db: &Connection, rules: &Rules, now: &str, id: Option<&str>) -> Res<Withheld> {
    let mut w = Withheld::default();
    let one = |alias: &str| if id.is_some() { format!("AND {alias}task = ?1") } else { "AND ?1 IS NULL".into() };
    let mut each = |sql: String, f: &mut dyn FnMut(&mut Withheld, &Row) -> Res<()>| -> Res<()> {
        let mut q = db.prepare_cached(&sql)?;
        let mut rows = q.query([id])?;
        while let Some(r) = rows.next()? { f(&mut w, r)? }
        Ok(())
    };
    each(format!("SELECT task FROM leases WHERE state = 'active' {}", one("")), &mut |w, r| { w.held.insert(r.get(0)?); Ok(()) })?;
    each(format!("SELECT task, expires_at FROM lease_reservations WHERE state = 'pending' {}", one("")), &mut |w, r| {
        if r.get_ref(1)?.as_str()? > now { w.held.insert(r.get(0)?); w.reserved = id.is_some(); }
        Ok(())
    })?;
    let mut pr = |w: &mut Withheld, r: &Row| -> Res<()> {
        let set = if r.get::<_, bool>(1)? { &mut w.answered } else { &mut w.review };
        set.insert(r.get(0)?);
        Ok(())
    };
    each(format!("SELECT l.task, COALESCE(p.state, 'open') = 'merged' FROM leases l JOIN submissions s ON l.id = s.lease LEFT JOIN prs p ON p.pr = s.pr
        WHERE (s.closing = 1 OR s.finding_id IS NOT NULL) AND COALESCE(p.state, 'open') IN ('open', 'merged') {}", one("l.")), &mut pr)?;
    each(format!("SELECT l.task, p.state = 'merged' FROM leases l JOIN prs p ON l.id = p.lease WHERE p.state IN ('open', 'merged') {}", one("l.")), &mut pr)?;
    if rules.hold_after > 0 {
        let mut rows = vec![];
        each(format!("SELECT l.task, l.holder, l.agent FROM leases l LEFT JOIN people p ON p.id = l.holder WHERE l.state = 'released' AND l.release_reason = 'guardrail'
            AND COALESCE(p.probation_started, '') = '' AND COALESCE(p.suspended_reason, '') = '' {}", one("l.")), &mut |_, r| { rows.push((r.get(0)?, r.get(1)?, r.get(2)?)); Ok(()) })?;
        let held = rules.held_tasks(rows.into_iter());
        w.guardrail = held;
    }
    match id {
        None => {
            w.answered.extend(rules.by_task.keys().cloned());
            let mut q = db.prepare_cached("SELECT task FROM leases WHERE id = ?")?;
            for (lease, records) in &rules.by_lease {
                if let Some(task) = q.query_row([lease], |r| r.get::<_, String>(0)).optional()?
                    && records.iter().any(|r| rules.task_of.get(r).is_none_or(|t| *t == task)) {
                    w.answered.insert(task);
                }
            }
        }
        Some(id) => {
            let mut answered = rules.by_task.contains_key(id);
            let mut q = db.prepare_cached("SELECT id, holder FROM leases WHERE task = ?")?;
            let mut rows = q.query([id])?;
            while let Some(r) = rows.next()? {
                let holder: i64 = r.get(1)?;
                answered |= rules.by_lease.get(r.get_ref(0)?.as_str()?).into_iter().flatten().any(|rec| match rules.task_of.get(rec) {
                    Some(t) => t == id,
                    None => rules.authors_of.get(rec).is_some_and(|a| a.contains(&holder)),
                });
            }
            if answered { w.answered.insert(id.to_owned()); }
        }
    }
    Ok(w)
}

fn tasks(db: &Connection, rules: &Rules, now: &str, id: Option<&str>) -> Res<Vec<Task>> {
    let only = |col: &str| if id.is_some() { format!("AND {col} = ?2") } else { "AND ?2 IS NULL".into() };
    let mut counts: FxHashMap<String, (i64, i64, i64)> = Default::default();
    let mut q = db.prepare_cached(&format!("SELECT l.task, SUM({LIVE}), SUM(l.state = 'fulfilled'), SUM({MERGED}) FROM leases l WHERE l.state IN ('active', 'fulfilled') {} GROUP BY l.task", only("l.task")))?;
    let mut rows = q.query((now, id))?;
    while let Some(r) = rows.next()? {
        counts.insert(r.get(0)?, (r.get(1)?, r.get(2)?, r.get(3)?));
    }
    let mut holders: FxHashMap<String, Vec<Holder>> = Default::default();
    let mut q = db.prepare_cached(&format!("SELECT l.task, l.holder, COALESCE(p.login, ''), l.id FROM leases l LEFT JOIN people p ON p.id = l.holder WHERE {LIVE} {} ORDER BY l.task, l.slot", only("l.task")))?;
    let mut rows = q.query((now, id))?;
    while let Some(r) = rows.next()? {
        holders.entry(r.get(0)?).or_default().push(Holder { id: r.get(1)?, login: r.get(2)?, lease: r.get(3)? });
    }
    let w = withheld(db, rules, now, id)?;
    let mut q = db.prepare_cached(&format!("SELECT id, base_state, slots, flagged, backlog, kind, title, skill_track, min_tier, priority, targets, synthetic, subject, tools, points_basis, baseline, available_at, path
        FROM tasks WHERE ?1 IS NULL {} ORDER BY id", only("id")))?;
    let mut rows = q.query((None::<i64>, id))?;
    let mut out = vec![];
    while let Some(r) = rows.next()? {
        let (id, base, kind, subject): (String, String, String, Option<String>) = (r.get(0)?, r.get(1)?, r.get(5)?, r.get(12)?);
        let (slots, synthetic) = (cell(r, 2)?, r.get::<_, i64>(11)? == 1);
        let (active, fulfilled, merged) = counts.get(&id).copied().unwrap_or_default();
        let backlog = base == "open" && r.get::<_, i64>(4)? == 1 && rules.window;
        let n = slots.as_i64().unwrap_or(0);
        let state = if backlog { "backlog" } else if base != "open" { &base } else if n == 0 { "open" }
            else if fulfilled >= n { if merged >= n { "done" } else { "awaiting-outcome" } }
            else if active + fulfilled >= n { "full" } else { "open" }.to_owned();
        let misalignment = synthetic && subject.as_deref().is_some_and(|s| s.ends_with("#misalignment"));
        let mut why = None;
        if state == "open" {
            if !misalignment && rules.single_answer.contains(&kind) {
                why = [(&w.answered, "answered"), (&w.review, "answer-in-review"), (&w.held, "in-progress")].into_iter().find(|(s, _)| s.contains(&id)).map(|x| x.1);
            } else if w.reserved && !rules.single_answer.contains(&kind) {
                why = Some("in-progress");
            }
            if why.is_none() && (w.guardrail.contains(&id) || misalignment && rules.held_from.is_some()) {
                why = Some("guardrail-held");
            }
        }
        let list = |i: usize| -> Res<Vec<String>> { Ok(serde_json::from_str(r.get_ref(i)?.as_str()?).unwrap_or_default()) };
        out.push(Task {
            title: display_title(synthetic, &kind, subject.as_deref(), r.get(6)?), state, backlog, withheld: why, slots, active, fulfilled,
            holders: holders.remove(&id).unwrap_or_default(), flagged: r.get::<_, i64>(3)? == 1, skill_track: r.get(7)?, min_tier: r.get(8)?, tools_needed: list(13)?,
            priority: cell(r, 9)?, points_basis: r.get(14)?, targets: list(10)?, baseline: r.get(15)?, synthetic, subject, available_at: r.get(16)?, path: r.get(17)?, id, kind,
        });
    }
    Ok(out)
}

pub fn task_list(db: &Connection, rules: &Rules, now: &str) -> Res<Vec<u8>> {
    #[derive(Serialize)]
    struct Body<'a> {
        generated_at: &'a str,
        tasks: Vec<Task>,
    }
    Ok(serde_json::to_vec(&Body { generated_at: now, tasks: tasks(db, rules, now, None)? }).unwrap())
}

pub fn task(db: &Connection, rules: &Rules, now: &str, id: &str) -> Res<Option<Vec<u8>>> {
    Ok(tasks(db, rules, now, Some(id))?.first().map(|t| serde_json::to_vec(t).unwrap()))
}

/// State of each repo task, which the corpus takes from the database when it is built.
pub fn task_states(db: &Connection) -> Res<FxHashMap<String, String>> {
    db.prepare("SELECT id, base_state FROM tasks WHERE synthetic = 0")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
}
