//! Profile, reports, ledger, admin controls, badge actions and internal (HMAC) operations. Mirrors api/src/ops.ts.
//! `report`, `confirmHuman` and `acceptAnswer` go into ops_community.rs (part 7).
use crate::{
    audit::{AuditInput, append_audit}, autoreview::apply_result, checker::internal_hmac::{HmacHeaders, RequestBinding, verify_internal}, context::Ctx,
    controls::{delete_control, get_control, set_control}, db::{bind, number},
    implementers::{offer_for, operator_audit, operator_audit_entries, pending_roster, reservations, reserve, verify_fixed}, internal::release_on_close, js, ledger_reads::{read_ledger_entries, read_ledger_watermark},
    leases::{in_grace, lease_public, lease_row, link_submission, void_foreign_submissions}, onboarding::standing,
    people::{
        REVERSAL_EVENT, effective_tier, is_badge, is_maintainer, limits, limits_key, on_probation, person_row, public_exception, public_implementer, refresh_tier, require_person, sync_exception,
    },
    questions::review_questions, tasks::{closed_as_decided, import_repo, record_review_history, retired_as_answered, settle_answered}, throughput::{EMERGENCY_MAX_DAYS, throughput},
    util::{
        ApiError, Category, DAY, Error, HOUR, Object, Res, aliased, canonical, invalid, iso, not_found, parse_object, sha256, string_array, strings, tier_rank, utc_day,
    },
};
use regex::Regex;
use rusqlite::params;
use serde_json::{Value, json};
use std::sync::LazyLock;

/// Fields the capability profile no longer accepts (ADR 0019: no employer, funder or author-tie self-declarations).
const DROPPED_PROFILE_FIELDS: [&str; 3] = ["employers", "funders", "shrincs_author_ties"];
/// The names the capability fields are accepted under.
const PROFILE_NAMES: [&str; 5] = ["tracks", "skill_tracks", "tools", "time_budget_minutes", "languages"];
const PROFILE_HELP: &str = "send tracks, skill_tracks, tools, time_budget_minutes, languages (top level or inside capability)";

/// PUT /me/profile: the capability profile only (tracks, tools, time budget, languages). The fields are accepted
/// inside `capability` (the original shape) or at the top level, and `skill_tracks` (protocol.txt 3.6) is another
/// name for `tracks`. A body with no recognised field, an unknown top-level key or a wrongly typed field is refused.
pub fn update_profile(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let dropped: Vec<&str> = DROPPED_PROFILE_FIELDS.into_iter().filter(|f| body.contains_key(*f)).collect();
    if !dropped.is_empty() {
        return invalid(format!("{}: no longer collected (ADR 0019); send capability only", dropped.join(", ")));
    }
    let unknown: Vec<_> = body.keys().filter(|k| *k != "capability" && !PROFILE_NAMES.contains(&k.as_str())).take(5).map(|k| js::slice(k, 0, 40)).collect();
    if !unknown.is_empty() {
        return invalid(format!("unknown profile field: {}; {PROFILE_HELP}", unknown.join(", ")));
    }
    let empty = Object::new();
    let nested = match body.get("capability") {
        None | Some(Value::Null) => &empty,
        Some(Value::Object(o)) => o,
        Some(_) => return invalid(format!("capability must be an object; {PROFILE_HELP}")),
    };
    // One flat view: "capability.<name>" for the nested fields, "<name>" for the top-level ones.
    let mut sent: Object = PROFILE_NAMES.iter().filter_map(|n| Some((format!("capability.{n}"), nested.get(*n)?.clone()))).collect();
    sent.extend(body.iter().filter(|(k, _)| *k != "capability").map(|(k, v)| (k.clone(), v.clone())));
    let list = |names: &[&str], name: &str| -> Res<Option<Vec<String>>> {
        let Some(v) = aliased(&sent, names)? else { return Ok(None) };
        match string_array(Some(v)).filter(|v| v.len() <= 32 && v.iter().all(|s| js::len(s) <= 64)) {
            Some(v) => Ok(Some(v)),
            None => invalid(format!("{name} must be a list of strings (at most 32 items, <= 64 chars each)")),
        }
    };
    let tracks = list(&["capability.tracks", "capability.skill_tracks", "tracks", "skill_tracks"], "tracks")?;
    let tools = list(&["capability.tools", "tools"], "tools")?;
    let languages = list(&["capability.languages", "languages"], "languages")?;
    let budget = aliased(&sent, &["capability.time_budget_minutes", "time_budget_minutes"])?;
    if budget.is_some_and(|b| !b.as_f64().is_some_and(|n| (0.0..=100_800.0).contains(&n))) {
        return invalid("time_budget_minutes must be a number (finite, in 0..100800)");
    }
    if tracks.is_none() && tools.is_none() && languages.is_none() && budget.is_none() {
        return invalid(format!("no profile field; {PROFILE_HELP}"));
    }
    let capability = json!({
        "tracks": tracks.unwrap_or_default(), "tools": tools.unwrap_or_default(), "time_budget_minutes": budget, "languages": languages.unwrap_or_default(),
    });
    ctx.db.tx(|| {
        let p = require_person(ctx, person)?;
        ctx.db.run("UPDATE people SET capability = ?, updated_at = ? WHERE id = ?", params![js::stringify(&capability), ctx.now_iso(), person])?;
        append_audit(ctx, AuditInput {
            at: ctx.now_iso(), actor: format!("u{person}"), op: "person.profile", object: format!("u{person}"),
            prior_state: Some(canonical(&parse_object(&p.capability).into())), new_state: Some(canonical(&capability)), request_id: request_id.into(),
            data: json!({ "capability": capability }), ..Default::default()
        })?;
        Ok(json!({ "capability": capability }))
    })
}

/// GET /me.
pub fn me(ctx: &Ctx, person: i64, request_id: &str) -> Res<Value> {
    let p = sync_exception(ctx, require_person(ctx, person)?, request_id)?;
    let since = iso(ctx.now() - 24 * HOUR);
    let active = ctx.db.count("SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND state = 'active'", [p.id])?;
    let non_submitted = ctx.db.count(
        "SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND state = 'released' AND release_reason != 'submitted' AND ended_at >= ?", params![p.id, since],
    )?;
    let fulfilled = ctx.db.count("SELECT COUNT(*) AS n FROM leases WHERE holder = ? AND state = 'fulfilled'", [p.id])?;
    let on_probation = on_probation(ctx, &p)?;
    let capability = parse_object(&p.capability);
    let tracks: Vec<String> = std::iter::once("general".to_owned()).chain(strings(capability.get("tracks")).into_iter().filter(|t| t != "general")).collect();
    let mut out = Object::new();
    out.insert("id".into(), p.id.into());
    out.insert("login".into(), p.login.as_str().into());
    out.extend(standing(ctx, &p)?);
    let rest = json!({
        "effective_tier": effective_tier(ctx, &p), "tier_inputs": Value::Object(parse_object(&p.tier_inputs)), "probation": on_probation,
        "limits": limits(ctx, &p, Some(on_probation))?.to_json(),
        "counters": { "active_leases": active, "non_submitted_releases_24h": non_submitted, "fulfilled_leases": fulfilled },
        "cooldown_until": p.cooldown_until, "badge": is_badge(ctx, p.id), "maintainer": is_maintainer(ctx, p.id), "exception": public_exception(ctx, p.id),
        "capability": capability, "eligible_tracks": tracks, "implementer": public_implementer(ctx, p.id)?,
        // A quiet, optional offer when a maintainer reserved the role for this person (ADR 0025). Ignoring it does nothing.
        "implementer_offer": offer_for(ctx, p.id)?,
    });
    if let Value::Object(rest) = rest {
        out.extend(rest);
    }
    Ok(out.into())
}

/// The whole ledger in sequence order, including reversals. Only the public snapshot asks for it.
pub fn ledger_entries(ctx: &Ctx) -> Res<Vec<Value>> {
    read_ledger_entries(ctx, None)
}

/// GET /me/ledger: entries in sequence order. Reversals are signed entries and contribute to the same balance.
pub fn my_ledger(ctx: &Ctx, person: i64) -> Res<Value> {
    let entries = read_ledger_entries(ctx, Some(person))?;
    let (count, max_seq) = read_ledger_watermark(ctx)?;
    let total: f64 = entries.iter().filter_map(|e| e["centipoints"].as_f64()).sum();
    Ok(json!({
        "generated_at": ctx.now_iso(), "ledger_entry_count": count, "ledger_max_seq": max_seq, "entries": entries, "total_centipoints": js::num(total), "holds": [],
        "policy_version": ctx.policy.at(&["points", "version"]),
    }))
}

// ---- ledger (REQ-901–903) ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct LedgerInput {
    pub person: i64,
    pub centipoints: f64,
    pub event: String,
    pub subject: String,
    pub agent: Value,
}

/// Post one ledger entry. SEAM: amounts come from the outcome engine (checker points rules) via /internal/events.
pub fn post_ledger(ctx: &Ctx, e: &LedgerInput, actor: &str, request_id: &str, reverses: Option<i64>) -> Res<i64> {
    ctx.db.tx(|| {
        if e.centipoints.fract() != 0.0 {
            return invalid("centipoints must be an integer");
        }
        let seq = ctx.db.count("SELECT MAX(seq) AS m FROM ledger", [])? + 1;
        let at = ctx.now_iso();
        let version = ctx.policy.at(&["points", "version"]).cloned().unwrap_or_default();
        let agent = js::truthy(Some(&e.agent)).then(|| js::stringify(&e.agent));
        ctx.db.run(
            "INSERT INTO ledger (seq, person, centipoints, event, subject, policy_version, at, agent, reverses) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![seq, e.person, number(e.centipoints), e.event, e.subject, version.as_str(), at, agent, reverses],
        )?;
        append_audit(ctx, AuditInput {
            at: at.clone(), actor: actor.into(), op: "ledger.post", object: e.subject.clone(), new_state: Some(js::number_text(e.centipoints)), reason: Some(e.event.clone()),
            request_id: request_id.into(),
            data: json!({
                "seq": seq, "person": e.person, "centipoints": js::num(e.centipoints), "event": e.event, "subject": e.subject, "policy_version": version, "at": at,
                "agent": e.agent, "reverses": reverses,
            }), ..Default::default()
        })?;
        if person_row(ctx, e.person)?.is_some() {
            let t = refresh_tier(ctx, e.person, None, "system")?;
            if t.prior != t.tier {
                append_audit(ctx, AuditInput {
                    at, actor: "system:tier".into(), op: "person.tier", object: format!("u{}", e.person), prior_state: Some(t.prior), new_state: Some(t.tier),
                    reason: Some("outcome".into()), request_id: request_id.into(), data: json!({ "inputs": t.inputs }),
                })?;
            }
        }
        Ok(seq)
    })
}

pub fn reverse_ledger(ctx: &Ctx, seq: i64, actor: &str, request_id: &str) -> Res<i64> {
    let Some((person, centipoints, subject)) = ctx.db.get::<(i64, f64, String)>("SELECT person, centipoints, subject FROM ledger WHERE seq = ?", [seq])? else { return Err(not_found("ledger entry")) };
    if ctx.db.exists("SELECT 1 AS x FROM ledger WHERE reverses = ?", [seq])? {
        return invalid("already-reversed");
    }
    // Subtracting gives 0 for 0, where negating gives -0.
    let back = LedgerInput { person, centipoints: 0.0 - centipoints, event: REVERSAL_EVENT.into(), subject, agent: Value::Null };
    post_ledger(ctx, &back, actor, request_id, Some(seq))
}

// ---- admin (maintainer / orchestrator) ------------------------------------------------------------------

fn lower_hex(s: &str) -> bool {
    s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn reason_of(body: &Object) -> Res<String> {
    match body.get("reason").and_then(Value::as_str).map(js::trim).filter(|r| js::len(r) >= 3) {
        Some(r) => Ok(js::slice(r, 0, 1000).into_owned()),
        None => invalid("reason string required"),
    }
}

pub fn reassign(ctx: &Ctx, actor: &str, id: &str, body: &Object, request_id: &str) -> Res<Value> {
    let reason = reason_of(body)?;
    ctx.db.tx(|| {
        let l = lease_row(ctx, id)?.ok_or_else(|| not_found(id))?;
        let mut out = json!({ "lease": id, "task": l.task, "slot": l.slot, "state": "requeued" });
        if l.reassigned_at.is_some_and(|at| !at.is_empty()) {
            out["replayed"] = true.into();
            return Ok(out);
        }
        if l.state != "expired" && l.state != "released" {
            return invalid(format!("lease-{}: only expired or released slots can be reassigned", l.state));
        }
        let now = ctx.now_iso();
        ctx.db.run("UPDATE leases SET reassigned_at = ? WHERE id = ?", [&now, id])?;
        // A review task the import closed because its subject is decided stays closed: the freed slot is not offered again.
        // So does a question retired as answered (ADR 0037 amendment, dispatch-3).
        if !closed_as_decided(ctx, &l.task)? && !retired_as_answered(ctx, &l.task)? {
            ctx.db.run("UPDATE tasks SET base_state = 'open' WHERE id = ? AND base_state = 'done'", [&l.task])?;
        }
        append_audit(ctx, AuditInput {
            at: now, actor: actor.into(), op: "lease.reassign", object: id.into(), prior_state: Some(l.state.clone()), new_state: Some(l.state), reason: Some(reason.clone()),
            request_id: request_id.into(), data: json!({ "task": l.task, "slot": l.slot }),
        })?;
        Ok(out)
    })
}

pub fn revoke(ctx: &Ctx, actor: &str, id: &str, body: &Object, request_id: &str) -> Res<Value> {
    let reason = reason_of(body)?;
    ctx.db.tx(|| {
        let l = lease_row(ctx, id)?.ok_or_else(|| not_found(id))?;
        if l.state == "revoked" {
            return Ok(json!({ "lease": lease_public(ctx, &l, None)?, "replayed": true }));
        }
        if l.state != "active" {
            return invalid(format!("lease-{}: only active leases can be revoked", l.state));
        }
        let now = ctx.now_iso();
        ctx.db.run("UPDATE leases SET state = 'revoked', ended_at = ?, public_reason = ? WHERE id = ?", [&now, &reason, id])?;
        audit_revoked(ctx, actor, id, &now, &reason, request_id)?;
        let l = lease_row(ctx, id)?.ok_or_else(|| not_found(id))?;
        Ok(json!({ "lease": lease_public(ctx, &l, None)? }))
    })
}

fn audit_revoked(ctx: &Ctx, actor: &str, lease: &str, now: &str, reason: &str, request_id: &str) -> Res {
    append_audit(ctx, AuditInput {
        at: now.into(), actor: actor.into(), op: "lease.revoke", object: lease.into(), prior_state: Some("active".into()), new_state: Some("revoked".into()), reason: Some(reason.into()),
        request_id: request_id.into(), data: json!({ "ended_at": now }),
    }).map(drop)
}

/// `pr` is `Number(...)` of the path parameter.
pub fn approve_runner(ctx: &Ctx, person: i64, pr: f64, body: &Object, request_id: &str) -> Res<Value> {
    let reason = reason_of(body)?;
    let Some(sha) = body.get("head_sha").and_then(Value::as_str).filter(|s| matches!(s.len(), 40 | 64) && lower_hex(s)) else {
        return invalid("head_sha (40 or 64 hex)");
    };
    if pr.fract() != 0.0 || pr.is_nan() || pr.is_infinite() || pr < 1.0 {
        return invalid("pr");
    }
    ctx.db.tx(|| {
        let now = ctx.now_iso();
        let added = ctx.db.run("INSERT OR IGNORE INTO runner_approvals (pr, head_sha, by, reason, at) VALUES (?, ?, ?, ?, ?)", params![number(pr), sha, person, reason, now])?;
        if added > 0 {
            append_audit(ctx, AuditInput {
                at: now, actor: format!("u{person}"), op: "runner.approve", object: format!("PR#{}", js::number_text(pr)), new_state: Some(sha.into()), reason: Some(reason.clone()),
                request_id: request_id.into(), ..Default::default()
            })?;
        }
        Ok(json!({ "pr": js::num(pr), "head_sha": sha, "approved": true }))
    })
}

const CONTROL_ACTIONS: [&str; 16] = [
    "pause", "resume", "mode", "cap", "uncap", "redact", "flag-cluster", "unflag-cluster", "suspend", "unsuspend", "reimport", "throughput", "clear-lease-penalty",
    "implementer-reserve", "verify-fixed", "question-review",
];

/// Who runs a control action: a signed-in maintainer over HTTP, or an operator actor name such as `operator:ssm` (host CLI, ADR 0030).
#[derive(Clone, Copy)]
pub enum ControlActor<'a> {
    Person(i64),
    Operator(&'a str),
}

/// `OPERATOR_ACTOR_RE`.
fn is_operator(actor: &str) -> bool {
    static ACTOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^operator:[a-z0-9][a-z0-9-]{0,31}$").unwrap());
    ACTOR.is_match(actor)
}

/// The control actions behind POST /api/v1/admin/control. Same validation on both paths. `verify-fixed` writes an implementer
/// entry authored by a maintainer and `question-review` (ADR 0041) decides queued questions in a maintainer's name: on the
/// operator path the body names that maintainer in `maintainer` (a person id on the maintainer roster).
pub fn control(ctx: &Ctx, actor: ControlActor, body: &Object, request_id: &str) -> Res<Value> {
    if let ControlActor::Operator(name) = actor && !is_operator(name) {
        return invalid("actor: operator:<name>");
    }
    let reason = reason_of(body)?;
    let Some(action) = body.get("action").and_then(Value::as_str).filter(|a| CONTROL_ACTIONS.contains(a)) else {
        return invalid(format!("action must be one of {}", CONTROL_ACTIONS.join(",")));
    };
    let by = match actor { ControlActor::Person(id) => format!("u{id}"), ControlActor::Operator(name) => name.to_owned() };
    let maintainer = || {
        let id = match actor { ControlActor::Person(id) => Some(id), ControlActor::Operator(_) => js::integer(body.get("maintainer")) };
        match id.filter(|id| is_maintainer(ctx, *id)) { Some(id) => Ok(id), None => invalid("maintainer: person id of a maintainer (operator path)") }
    };
    // `{ action, ...result }`.
    let with_action = |result: Value| {
        let mut out = Object::new();
        out.insert("action".into(), action.into());
        if let Value::Object(o) = result {
            out.extend(o);
        }
        Value::Object(out)
    };
    match action {
        "reimport" => Ok(with_action(json!(ctx.replacing(|ctx| import_repo(ctx, request_id, &by, None, true))?))),
        // Private: stored in the API database and the operator audit only; never in the public log (ADR 0025).
        "implementer-reserve" => reserve(ctx, &by, body, &reason, request_id),
        "verify-fixed" => verify_fixed(ctx, maintainer()?, body, &reason, request_id),
        // ADR 0041: approve or reject questions waiting in the review queue. Same rule for the acting maintainer.
        "question-review" => Ok(with_action(review_questions(ctx, maintainer()?, body, request_id)?)),
        _ => ctx.db.tx(|| change_control(ctx, &Change { action, body, by: &by, reason: &reason, request_id, now: ctx.now_iso() }).map(with_action)),
    }
}

struct Change<'a> {
    action: &'a str,
    body: &'a Object,
    by: &'a str,
    reason: &'a str,
    request_id: &'a str,
    now: String,
}

/// `ctx.policy.throughput.profiles` has this name.
fn is_profile(ctx: &Ctx, name: &str) -> bool {
    ctx.policy.at(&["throughput", "profiles"]).and_then(Value::as_object).is_some_and(|p| p.contains_key(name))
}

/// The actions that only change rows, inside the caller's transaction. Returns the answer without `action`.
fn change_control(ctx: &Ctx, c: &Change) -> Res<Value> {
    static PAUSE_SCOPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(global|kind:[a-z-]+|task:[A-Za-z0-9-]+)$").unwrap());
    static CAP_SCOPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(tier:(T[0-5]|E|M)|person:[0-9]+)$").unwrap());
    let (body, now) = (c.body, c.now.as_str());
    let text = |key: &str| body.get(key).and_then(Value::as_str);
    let audit = |object: &str, prior: Option<&str>, next: &str, data: Value| append_audit(ctx, AuditInput {
        at: now.into(), actor: c.by.into(), op: &format!("control.{}", c.action), object: object.into(), prior_state: prior.map(str::to_owned), new_state: Some(next.into()),
        reason: Some(c.reason.into()), request_id: c.request_id.into(), data,
    });
    let set = |scope: &str, value: &Value| set_control(ctx, scope, value, c.reason, c.by);
    // Any number, as in TypeScript: the rows of such a person do not exist.
    let person = || match body.get("person").and_then(Value::as_f64) { Some(p) => Ok(p), None => invalid("person") };
    match c.action {
        "pause" | "resume" => {
            let pause = c.action == "pause";
            let scope = text("scope").unwrap_or("global");
            if !PAUSE_SCOPE.is_match(scope) {
                return invalid("scope: global | kind:<kind> | task:<id>");
            }
            let key = format!("pause:{scope}");
            if pause { set(&key, &json!({ "paused": true }))? } else { delete_control(ctx, &key)? }
            if let Some(task) = scope.strip_prefix("task:") {
                ctx.db.run("UPDATE tasks SET base_state = ? WHERE id = ? AND base_state IN ('open','paused')", [if pause { "paused" } else { "open" }, task])?;
            }
            let (prior, next) = if pause { ("running", "paused") } else { ("paused", "running") };
            audit(scope, Some(prior), next, Value::Null)?;
            Ok(json!({ "scope": scope }))
        }
        "mode" => {
            let Some(mode) = text("mode").filter(|m| matches!(*m, "normal" | "degraded-no-leases")) else { return invalid("mode: normal | degraded-no-leases") };
            set("mode", &json!({ "mode": mode }))?;
            audit("mode", None, mode, Value::Null)?;
            Ok(json!({ "mode": mode }))
        }
        "cap" | "uncap" => {
            let Some(scope) = text("scope").filter(|s| CAP_SCOPE.is_match(s)) else { return invalid("scope: tier:<T> | person:<id>") };
            if c.action == "uncap" {
                delete_control(ctx, &format!("cap:{scope}"))?;
                audit(scope, Some("capped"), "default", Value::Null)?;
                return Ok(json!({ "scope": scope }));
            }
            let Some(leases) = js::integer(body.get("leases")).filter(|n| *n >= 0) else { return invalid("leases") };
            set(&format!("cap:{scope}"), &json!({ "leases": leases }))?;
            audit(scope, None, &leases.to_string(), json!({ "leases": leases }))?;
            Ok(json!({ "scope": scope, "leases": leases }))
        }
        "throughput" => {
            // Temporary emergency grant (ADR 0020); governance/throughput.yaml is the primary path. `days: 0` clears it.
            let days = js::integer(body.get("days")).filter(|d| (0..=EMERGENCY_MAX_DAYS).contains(d));
            let (Some(target), Some(days)) = (body.get("person").and_then(Value::as_f64), days) else {
                return invalid(format!("person, days (0-{EMERGENCY_MAX_DAYS}; 0 clears), profile"));
            };
            let (key, object) = (format!("throughput:{}", js::number_text(target)), format!("u{}", js::number_text(target)));
            let prior = get_control(ctx, &key)?.map(|p| format!("{} until {}", js::string_of(p.value.get("profile")), js::string_of(p.value.get("expires"))));
            let prior = prior.as_deref().unwrap_or("default");
            if days == 0 {
                delete_control(ctx, &key)?;
                audit(&object, Some(prior), "default", Value::Null)?;
                return Ok(json!({ "person": js::num(target), "profile": null }));
            }
            let Some(profile) = text("profile").filter(|p| is_profile(ctx, p)) else { return invalid("profile: a name in policy/throughput.yaml") };
            let expires = iso(ctx.now() + days * DAY);
            set(&key, &json!({ "profile": profile, "expires": expires, "reason": c.reason, "by": c.by }))?;
            audit(&object, Some(prior), &format!("{profile} until {expires}"), json!({ "profile": profile, "expires": expires, "days": days }))?;
            Ok(json!({ "person": js::num(target), "profile": profile, "expires": expires }))
        }
        "clear-lease-penalty" => {
            // Early lift of hoarding `lease_penalty` (and any active review cooldown) without altering historical leases.
            let Some(target) = js::integer(body.get("person")).filter(|p| *p > 0) else { return invalid("person") };
            let key = format!("penalty-reset:{target}");
            let since = get_control(ctx, &key)?.and_then(|p| p.value.get("since").filter(|s| js::truthy(Some(s))).map(|s| format!("reset:{}", js::string_of(Some(s)))));
            let cooldown = person_row(ctx, target)?.and_then(|p| p.cooldown_until).is_some_and(|c| !c.is_empty());
            set(&key, &json!({ "since": now }))?;
            if cooldown {
                ctx.db.run("UPDATE people SET cooldown_until = NULL WHERE id = ?", [target])?;
            }
            let data = json!({ "person": target, "since": now, "cleared_cooldown": cooldown });
            audit(&format!("u{target}"), Some(since.as_deref().unwrap_or("none")), &format!("reset:{now}"), data.clone())?;
            Ok(data)
        }
        "suspend" => {
            let target = person()?;
            let id = number(target);
            let leases = ctx.db.all::<String>("SELECT id FROM leases WHERE holder = ? AND state = 'active' ORDER BY id", [&id])?;
            ctx.db.run("UPDATE people SET suspended_reason = ? WHERE id = ?", params![c.reason, id])?;
            ctx.db.run("UPDATE sessions SET revoked_at = ? WHERE person = ? AND revoked_at IS NULL", params![now, id])?;
            ctx.db.run("UPDATE leases SET state = 'revoked', ended_at = ?, public_reason = 'account-suspended' WHERE holder = ? AND state = 'active'", params![now, id])?;
            leases.iter().try_for_each(|l| audit_revoked(ctx, c.by, l, now, "account-suspended", c.request_id))?;
            audit(&format!("u{}", js::number_text(target)), Some("active"), "suspended", json!({ "revoked_leases": leases }))?;
            Ok(json!({ "person": js::num(target), "revoked_leases": leases }))
        }
        "unsuspend" => {
            let target = person()?;
            ctx.db.run("UPDATE people SET suspended_reason = NULL WHERE id = ?", [number(target)])?;
            audit(&format!("u{}", js::number_text(target)), Some("suspended"), "active", Value::Null)?;
            Ok(json!({ "person": js::num(target) }))
        }
        "flag-cluster" => {
            let members = body.get("members").and_then(Value::as_array).filter(|m| m.len() >= 2 && m.iter().all(|x| js::integer(Some(x)).is_some()));
            let Some(members) = members else { return invalid("members") };
            // `sort()` compares numbers as text.
            let mut sorted = members.clone();
            sorted.sort_by_cached_key(|m| js::string_of(Some(m)));
            let id = sha256(canonical(&json!(sorted)))[..12].to_owned();
            set(&format!("cluster:{id}"), &json!({ "members": members }))?;
            audit(&format!("cluster:{id}"), None, "flagged", json!({ "members": members }))?;
            Ok(json!({ "cluster": id, "members": members }))
        }
        "unflag-cluster" => {
            let Some(id) = text("cluster").filter(|c| c.len() == 12 && lower_hex(c)) else { return invalid("cluster") };
            let scope = format!("cluster:{id}");
            delete_control(ctx, &scope)?;
            audit(&scope, Some("flagged"), "cleared", Value::Null)?;
            Ok(json!({ "cluster": id }))
        }
        "redact" => {
            let category = text("category").filter(|c| matches!(*c, "illegal-content" | "pii" | "license-violation"));
            let (Some(object), Some(category)) = (text("object"), category) else { return invalid("object, category: illegal-content | pii | license-violation") };
            let row = ctx.db.get::<(String, String, String, String)>("SELECT title, claim, body, state FROM intake WHERE id = ?", [object])?;
            let (title, claim, text, state) = row.ok_or_else(|| not_found(object))?;
            let hash = sha256(canonical(&json!({ "title": title, "claim": claim, "body": text })));
            let redaction = js::stringify(&json!({ "category": category, "content_sha256": hash, "reason": c.reason, "at": now }));
            ctx.db.run("UPDATE intake SET state = 'redacted', title = '[redacted]', claim = '', body = '', redaction = ? WHERE id = ?", [&redaction, object])?;
            audit(object, Some(&state), "redacted", json!({ "category": category, "content_sha256": hash }))?;
            Ok(json!({ "object": object, "category": category, "content_sha256": hash }))
        }
        _ => invalid("action"),
    }
}

/// Operator path (ADR 0030): the same control functions as POST /api/v1/admin/control, run on the API host by
/// `hostctl control` over AWS SSM. Every call, accepted or refused by validation, leaves an operator_audit row whose
/// actor is the operator path (e.g. `operator:ssm`) with the reason; accepted actions also write their usual audit.
pub fn operator_control(ctx: &Ctx, actor: &str, body: &Object, request_id: &str) -> Res<Value> {
    if !is_operator(actor) {
        return invalid("actor: operator:<name>");
    }
    let action = body.get("action").and_then(Value::as_str).filter(|a| (1..=32).contains(&a.len()) && a.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
    let op = format!("operator.control.{}", action.unwrap_or("invalid"));
    let reason = body.get("reason").and_then(Value::as_str).map(|r| js::slice(r, 0, 2000));
    let given: Object = body.iter().filter(|(k, _)| *k != "reason" && *k != "action").map(|(k, v)| (k.clone(), v.clone())).collect();
    let first = |keys: &[&str]| keys.iter().find_map(|k| body.get(*k).filter(|v| !v.is_null()));
    let record = |object: &str, data: Value| operator_audit(ctx, actor, &op, object, reason.as_deref(), &data, request_id);
    let error = match control(ctx, ControlActor::Operator(actor), body, request_id) {
        Ok(result) => {
            let object = match (body.get("scope"), body.get("person")) {
                (Some(Value::String(scope)), _) => scope.clone(),
                (_, Some(Value::Number(n))) => format!("u{}", js::string_of(Some(&Value::Number(n.clone())))),
                _ => js::string_of(first(&["object", "finding"]).or(body.get("action"))),
            };
            record(&object, json!({ "params": given, "outcome": "ok" }))?;
            return Ok(result);
        }
        Err(e) => e,
    };
    let (code, detail) = match &error {
        Error::Api(e) => (e.category.text(), e.message()),
        Error::Internal(text) => ("error", text.strip_prefix("sqlite: ").unwrap_or(text).to_owned()),
        Error::NotPorted(_) => return Err(error),
    };
    let object = first(&["action"]).map_or_else(|| "-".to_owned(), |a| js::string_of(Some(a)));
    record(&object, json!({ "params": given, "outcome": "refused", "error": code, "detail": js::slice(&detail, 0, 200) }))?;
    Err(error)
}

/// The controls listing behind GET /api/v1/admin/controls (and `hostctl controls`). Private data: never public.
pub fn list_controls(ctx: &Ctx) -> Res<Value> {
    Ok(json!({
        "controls": ctx.db.all::<Value>("SELECT * FROM controls ORDER BY scope", [])?, "implementer_reservations": reservations(ctx)?,
        "implementer_roster_pending": pending_roster(ctx)?, "operator_audit": operator_audit_entries(ctx)?,
    }))
}

// ---- internal (HMAC) ---------------------------------------------------------------------------------

/// Claims a signed delivery ID; a second one with the same ID is refused.
pub fn record_delivery(ctx: &Ctx, delivery: &str) -> Res {
    if ctx.db.run("INSERT OR IGNORE INTO deliveries (id, at) VALUES (?, ?)", [delivery, &ctx.now_iso()])? == 0 {
        return Err(ApiError::new(Category::IdempotencyConflict, "duplicate-delivery").into());
    }
    Ok(())
}

/// Verify the internal HMAC headers (ADR 0007/4002). Returns the delivery ID; `dedupe` also claims it. Every caller binds the
/// request: pass `req` with the method and the raw path and query.
pub fn verify_hmac(ctx: &Ctx, h: &HmacHeaders, body: &str, dedupe: bool, req: Option<RequestBinding>) -> Res<String> {
    let delivery = verify_internal(&ctx.secrets.internal_hmac_key, h, body, ctx.now(), req).map_err(|reason| ApiError::new(Category::Unauthenticated, reason))?;
    if dedupe {
        record_delivery(ctx, delivery)?;
    }
    Ok(delivery.to_owned())
}

/// One webhook or Lambda event: POST /internal/events. Deliveries can arrive twice (the route claims the delivery ID) and out of
/// order, so each event says what it may change.
pub fn handle_event(ctx: &Ctx, ev: &Object, request_id: &str) -> Res<Value> {
    let int = |key: &str| match js::integer(ev.get(key)) { Some(n) => Ok(n), None => invalid(key) };
    let text = |key: &str| js::string_of(ev.get(key));
    let kind = ev.get("type").and_then(Value::as_str);
    match kind {
        Some("pr.opened" | "pr.synchronized") => pr_opened(ctx, ev, int("pr")?, int("author")?, request_id),
        Some(kind @ ("pr.closed" | "pr.merged")) => pr_ended(ctx, ev, int("pr")?, kind == "pr.merged", request_id),
        Some("pr.checks") => {
            let pr = int("pr")?;
            // Only an open pull request can be failing (protocol 5.2: the remedies are fix or close).
            ctx.db.run(
                "UPDATE prs SET failing_since = CASE WHEN state = 'open' AND ?1 = 'failure' THEN COALESCE(failing_since, ?2) ELSE NULL END, updated_at = CASE WHEN state = 'open' THEN ?2 ELSE updated_at END WHERE pr = ?3",
                params![text("conclusion"), ctx.now_iso(), pr],
            )?;
            Ok(json!({ "pr": pr }))
        }
        Some("lease.link") => {
            let lease = match ev.get("lease").and_then(Value::as_str) { Some(id) => lease_row(ctx, id)?, None => None };
            link_submission(ctx, WEBHOOK, &lease.ok_or_else(|| not_found("lease"))?, ev, request_id)
        }
        Some("push") => {
            if ev.get("ref").and_then(Value::as_str) != Some("refs/heads/main") {
                return Ok(json!({ "ignored": true }));
            }
            // ADR 0031: fetch the pushed commit of main, verify, import, swap. Without a sync (tests, dev) re-import in place.
            let after = ev.get("after").and_then(Value::as_str).filter(|s| s.len() == 40 && lower_hex(s));
            if ctx.flags.content_sync {
                return Ok(json!({ "sync": ctx.call("contentSync", "trigger", &[json!(after)])? }));
            }
            Ok(json!({ "reimported": ctx.replacing(|ctx| import_repo(ctx, request_id, "internal:push", None, true))? }))
        }
        Some("ledger.post") => {
            let entry = LedgerInput {
                person: int("person")?, centipoints: int("centipoints")? as f64, event: text("event"), subject: text("subject"), agent: ev.get("agent").cloned().unwrap_or_default(),
            };
            Ok(json!({ "seq": post_ledger(ctx, &entry, OUTCOME, request_id, None)? }))
        }
        Some("ledger.reverse") => Ok(json!({ "seq": reverse_ledger(ctx, int("seq")?, OUTCOME, request_id)? })),
        Some("review.result") => review_result(ctx, ev, int("reviewer")?, &text("subject"), request_id),
        Some("auto-review.result") => apply_result(ctx, ev, request_id),
        Some("question.needs-expert") => {
            ctx.db.run("INSERT OR IGNORE INTO advisory (kind, object, at) VALUES ('needs-expert', ?, ?)", [text("object"), ctx.now_iso()])?;
            Ok(json!({ "recorded": true }))
        }
        Some("orchestrator.run") => {
            let run = ev.get("run");
            let Some((run, id)) = run.and_then(|r| Some((r, r.get("id")?.as_str()?))) else { return invalid("run") };
            let now = ctx.now_iso();
            ctx.db.tx(|| {
                ctx.db.run("INSERT OR REPLACE INTO orchestrator_runs (id, at, data) VALUES (?, ?, ?)", [id, &now, &js::stringify(run)])?;
                append_audit(ctx, AuditInput {
                    at: now.clone(), actor: "orchestrator".into(), op: "orchestrator.run", object: id.into(), new_state: Some("recorded".into()), request_id: request_id.into(), ..Default::default()
                })
            })?;
            Ok(json!({ "recorded": true }))
        }
        _ => invalid(format!("unknown event type {}", text("type"))),
    }
}

const WEBHOOK: &str = "internal:webhook";
const OUTCOME: &str = "internal:outcome";

fn intake_state(ctx: &Ctx, finding: Option<&Value>) -> Res<Option<String>> {
    // `runSqlRead` takes no NULL and no boolean, so an event without a finding ID fails here.
    if !finding.is_some_and(|f| f.is_string() || f.is_number()) {
        return Err(Error::Internal("SQLite reads support only prepared SELECTs with text or finite number parameters".into()));
    }
    ctx.db.get("SELECT state FROM intake WHERE id = ?", [bind(finding)?])
}

fn audit_intake(ctx: &Ctx, op: &str, finding: &str, prior: Option<String>, next: &str, data: Value, request_id: &str) -> Res {
    append_audit(ctx, AuditInput {
        at: ctx.now_iso(), actor: WEBHOOK.into(), op, object: finding.into(), prior_state: prior, new_state: Some(next.into()), request_id: request_id.into(), data, ..Default::default()
    }).map(drop)
}

fn pr_opened(ctx: &Ctx, ev: &Object, pr: i64, author: i64, request_id: &str) -> Res<Value> {
    let named = ev.get("lease").and_then(Value::as_str).filter(|l| !l.is_empty());
    let text = |key: &str| ev.get(key).and_then(Value::as_str);
    let failing = text("checks") == Some("failing");
    let now = ctx.now_iso();
    ctx.db.tx(|| {
        // The lease comes from the head branch name, which anyone can choose. Record it only when the PR author
        // holds it: otherwise a fork PR on `t/<task>/<someone else's lease>` would withhold that task and later let
        // the sweeper's stale close release the victim's lease.
        let lease = match named { Some(id) => lease_row(ctx, id)?.filter(|l| l.holder == author), None => None };
        // A merged pull request stays merged: a gate run that started before the merge can post its event after
        // `pr.merged`, and that late event must not put the pull request back on the author's attention list, take
        // the task back to awaiting-outcome or reset its intake page (issues 16785, 17658, 20850). GitHub cannot
        // reopen a merged pull request, so nothing is lost by ignoring the event.
        if ctx.db.get::<String>("SELECT state FROM prs WHERE pr = ?", [pr])?.as_deref() == Some("merged") {
            return Ok(json!({ "pr": pr, "recorded": false, "state": "merged" }));
        }
        ctx.db.run(
            "INSERT INTO prs (pr, author, state, failing_since, lease, updated_at) VALUES (?, ?, 'open', ?, ?, ?)
              ON CONFLICT(pr) DO UPDATE SET state = 'open', lease = excluded.lease, updated_at = excluded.updated_at,
              failing_since = CASE WHEN ? = 1 THEN COALESCE(prs.failing_since, excluded.updated_at) ELSE NULL END",
            params![pr, author, failing.then_some(&now), lease.as_ref().map(|l| &l.id), now, failing],
        )?;
        // Links to this PR from anyone but its author are void, and so is a fulfilment such a link caused.
        void_foreign_submissions(ctx, pr, author, request_id, WEBHOOK)?;
        let mut out = Object::new();
        out.insert("pr".into(), pr.into());
        out.insert("recorded".into(), true.into());
        let Some(f) = ev.get("finding").filter(|f| js::truthy(Some(f))) else { return Ok(out.into()) };
        let id = f.get("id");
        // The audit entry needs the ID, and its column takes no NULL.
        let finding = || id.and_then(Value::as_str).ok_or_else(|| Error::Internal("event: finding.id is not text".into()));
        match text("submission_gate") {
            // REQ-1211 intake page only once submission-gate has passed.
            Some("passed") => {
                let pr_url = text("pr_url").map_or_else(|| format!("https://github.com/{}/pull/{pr}", ctx.config.content_repo), str::to_owned);
                let prior = intake_state(ctx, id)?;
                if prior.as_deref() != Some("redacted") {
                    let cut = |key: &str, cap: usize| js::slice(&js::string_of(f.get(key)), 0, cap).into_owned();
                    let or_empty = |v: Option<&Value>| v.filter(|v| !v.is_null()).map_or_else(String::new, |v| js::string_of(Some(v)));
                    let body = or_empty(f.get("body"));
                    ctx.db.run(
                        "INSERT INTO intake (id, pr, pr_url, title, claim, body, finding_type, claimed_severity, author, author_login, received_at, state)
                  VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'intake')
                  ON CONFLICT(id) DO UPDATE SET title = excluded.title, claim = excluded.claim, body = excluded.body, finding_type = excluded.finding_type, claimed_severity = excluded.claimed_severity, state = 'intake'",
                        params![
                            bind(id)?, pr, pr_url, cut("title", 300), cut("claim", 5000), js::slice(&body, 0, 256 * 1024), bind(f.get("finding_type"))?, bind(f.get("claimed_severity"))?,
                            author, or_empty(ev.get("author_login")), now,
                        ],
                    )?;
                    audit_intake(ctx, "intake.record", finding()?, prior, "intake", json!({ "pr": pr }), request_id)?;
                    out.insert("intake".into(), finding()?.into());
                }
                // Read again: voiding a link above may have changed it.
                let lease = match &lease { Some(l) => lease_row(ctx, &l.id)?.filter(|l| l.holder == author), None => None };
                if let Some(l) = &lease {
                    let given = |key: &str, default: Value| f.get(key).filter(|v| !v.is_null()).cloned().unwrap_or(default);
                    let mut link = Object::new();
                    link.insert("pr".into(), pr.into());
                    link.insert("pr_url".into(), pr_url.into());
                    if let Some(claim) = f.get("claim") {
                        link.insert("claim".into(), claim.clone());
                    }
                    link.insert("evidence".into(), given("evidence", "".into()));
                    link.insert("targets".into(), given("targets", json!([])));
                    if let Some(id) = id {
                        link.insert("finding_id".into(), id.clone());
                    }
                    out.insert("link".into(), link_submission(ctx, WEBHOOK, l, &link, request_id)?);
                }
            }
            Some("failed") if intake_state(ctx, id)?.as_deref() == Some("intake") => {
                ctx.db.run("UPDATE intake SET state = 'intake-rejected' WHERE id = ?", [bind(id)?])?;
                audit_intake(ctx, "intake.state", finding()?, Some("intake".into()), "intake-rejected", Value::Null, request_id)?;
            }
            _ => {}
        }
        Ok(out.into())
    })
}

fn pr_ended(ctx: &Ctx, ev: &Object, pr: i64, merged: bool, request_id: &str) -> Res<Value> {
    let now = ctx.now_iso();
    ctx.db.tx(|| {
        let state = if merged { "merged" } else { "closed" };
        ctx.db.run("UPDATE prs SET state = ?, failing_since = NULL, updated_at = ? WHERE pr = ?", params![state, now, pr])?;
        let intake = ctx.db.get::<(String, String)>("SELECT id, state FROM intake WHERE pr = ?", [pr])?;
        if let Some((id, prior)) = intake.as_ref().filter(|i| i.1 != "redacted") {
            let next = if merged { "merged" } else { "withdrawn" };
            ctx.db.run("UPDATE intake SET state = ? WHERE id = ?", [next, id])?;
            audit_intake(ctx, "intake.state", id, Some(prior.clone()), next, Value::Null, request_id)?;
        }
        let subject = ev.get("subject").and_then(Value::as_str).or(intake.as_ref().map(|i| i.0.as_str()));
        if let Some(subject) = subject.filter(|s| merged && !s.is_empty()) {
            ctx.db.run("INSERT OR IGNORE INTO merges (subject, merged_at) VALUES (?, ?)", [subject, ev.get("merged_at").and_then(Value::as_str).unwrap_or(&now)])?;
        }
        let mut out = Object::new();
        out.insert("pr".into(), pr.into());
        out.insert("state".into(), state.into());
        if merged {
            let tasks = ctx.db.all::<String>(
                "SELECT DISTINCT l.task FROM submissions s JOIN leases l ON l.id = s.lease WHERE s.pr = ?1 AND (s.closing = 1 OR s.finding_id IS NOT NULL)
                UNION
                SELECT DISTINCT l.task FROM prs p JOIN leases l ON l.id = p.lease WHERE p.pr = ?1", [pr],
            )?;
            for task in tasks {
                settle_answered(ctx, &task, request_id, "system:dispatcher", None)?;
            }
        } else if let Some(released) = release_on_close(ctx, pr, ev, request_id)? {
            // Sweeper closes (§7.5) carry `lease_release` (e.g. "time-exhausted" for `stale`) and a close `reason`.
            out.insert("lease_release".into(), released);
        }
        Ok(out.into())
    })
}

fn review_result(ctx: &Ctx, ev: &Object, reviewer: i64, subject: &str, request_id: &str) -> Res<Value> {
    let authors = ev.get("authors").and_then(Value::as_array).cloned().unwrap_or_default();
    // `INSERT OR IGNORE` drops a null author. Anything else that is no whole number is refused (see PORTING.md, differences kept).
    let ids = authors.iter().filter(|a| !a.is_null()).map(|a| js::integer(Some(a))).collect::<Option<Vec<i64>>>();
    let ids = ids.ok_or_else(|| Error::Internal("event: authors are not person IDs".into()))?;
    let matched = ev.get("matched").and_then(Value::as_bool);
    let violation = ev.get("violation") == Some(&Value::Bool(true));
    let now = ctx.now_iso();
    ctx.db.tx(|| {
        record_review_history(ctx, Some(reviewer), &ids, subject, ev.get("at").and_then(Value::as_str).unwrap_or(&now), "outcome", None)?;
        ctx.db.run("UPDATE review_history SET matched = ?, violation = ? WHERE reviewer = ? AND subject = ?", params![matched, violation, reviewer, subject])?;
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: OUTCOME.into(), op: "review.result", object: subject.into(),
            new_state: Some(match matched { Some(true) => "matched", Some(false) => "mismatched", None => "counted" }.into()), request_id: request_id.into(),
            data: json!({ "reviewer": reviewer, "authors": authors, "matched": ev.get("matched"), "violation": violation }), ..Default::default()
        })?;
        if person_row(ctx, reviewer)?.is_some() {
            refresh_tier(ctx, reviewer, None, "system")?;
        }
        Ok(json!({ "reviewer": reviewer }))
    })
}

/// GET /internal/leases/verify: whether the gate may accept work under a lease. The three are the query fields as sent.
pub fn verify_lease(ctx: &Ctx, lease: Option<&str>, holder: Option<&str>, finding: Option<&str>) -> Res<Value> {
    let Some(lease) = lease.filter(|l| !l.is_empty()) else { return invalid("lease") };
    let Some(l) = lease_row(ctx, lease)? else { return Ok(json!({ "lease": lease, "valid": false, "reason": "unknown-lease" })) };
    let submitted = l.state == "expired" || (l.state == "released" && l.release_reason.as_deref() == Some("submitted"));
    let grace = submitted && (in_grace(ctx, &l, ctx.now()) || ctx.db.exists(
        "SELECT 1 AS x FROM prs WHERE lease = ?1 AND author = ?2 AND state IN ('open', 'closed')
          UNION
          SELECT 1 AS x FROM submissions WHERE lease = ?1
          LIMIT 1", params![l.id, l.holder],
    )?);
    let reserved = ctx.db.all::<String>("SELECT id FROM lease_ids WHERE lease = ?", [&l.id])?;
    let person = ctx.db.get::<(String, Option<String>)>("SELECT tier, suspended_reason FROM people WHERE id = ?", [l.holder])?;
    let suspended = person.as_ref().is_some_and(|p| p.1.as_ref().is_some_and(|r| !r.is_empty()));
    let finding = finding.filter(|f| !f.is_empty());
    // The first rule that fails gives the reason.
    let reason = if !(l.state == "active" || l.state == "fulfilled" || grace) {
        format!("lease-{}", l.state)
    } else if holder.is_some_and(|h| !h.is_empty() && js::to_number(h) != l.holder as f64) {
        "holder-mismatch".into()
    } else if suspended {
        "holder-suspended".into()
    } else if finding.is_some_and(|f| !reserved.iter().any(|r| r == f)) {
        "finding-id-not-reserved".into()
    } else {
        "ok".into()
    };
    let (subject, round) = ctx.db.get::<(Option<String>, Option<i64>)>("SELECT subject, subject_round FROM tasks WHERE id = ?", [&l.task])?.unwrap_or_default();
    Ok(json!({
        "lease": l.id, "valid": reason == "ok", "reason": reason, "state": l.state, "in_grace": grace, "holder": l.holder, "holder_tier": person.map_or("T0".into(), |p| p.0),
        "kind": l.kind, "task": l.task, "reserved_ids": reserved,
        // Issue 1166: the gate checks that each new record's ID was reserved to this lease or its holder.
        "holder_reserved_ids": ids_held_by(ctx, l.holder)?, "subject": subject, "subject_round": round,
    }))
}

fn ids_held_by(ctx: &Ctx, person: i64) -> Res<Vec<String>> {
    ctx.db.all("SELECT id FROM lease_ids WHERE person = ? ORDER BY id", [person])
}

/// GET /internal/ids/held. Issue #36053: IDs reserved to a person under any lease or none (`POST /api/v1/ids/reserve`), for lease-free PRs.
pub fn held_ids(ctx: &Ctx, holder: Option<&str>) -> Res<Value> {
    let id = holder.filter(|h| h.bytes().all(|b| b.is_ascii_digit())).and_then(|h| h.parse::<i64>().ok()).filter(|n| (1..=9_007_199_254_740_991).contains(n));
    let Some(id) = id else { return invalid("holder") };
    Ok(json!({ "holder": id, "reserved_ids": ids_held_by(ctx, id)? }))
}

/// Per-person runner job quota: the host default, raised (never lowered) by an active throughput profile or an explicit
/// tier_rates job quota (T4/T5/M). Tiers with no tier_rates entry keep the host default.
fn job_quota(ctx: &Ctx, person: i64) -> Res<f64> {
    let base = ctx.config.job_quota_per_day as f64;
    let Some(p) = person_row(ctx, person)? else { return Ok(base) };
    let th = throughput(ctx, &p, false, None)?;
    let tier_quota = ctx.policy.at(&["tiers", "tier_rates", &limits_key(ctx, &p), "job_quota_per_day"]).is_some_and(Value::is_number);
    Ok(if th.profile.is_some() || tier_quota { base.max(th.limits.get("job_quota_per_day").unwrap_or(0.0)) } else { base })
}

pub fn consume_quota(ctx: &Ctx, body: &Object, request_id: &str) -> Res<Value> {
    let (Some(job), Some(person)) = (body.get("job_id").and_then(Value::as_str).filter(|j| !j.is_empty()), body.get("person").and_then(Value::as_f64)) else {
        return invalid("job_id, person");
    };
    // Nobody has an ID that is no whole number, but the refusal is recorded under it.
    let (id, holder) = (number(person), js::integer(body.get("person")));
    let job_type = body.get("job_type").and_then(Value::as_str).unwrap_or("harness-untrusted");
    ctx.db.tx(|| {
        let previous = ctx.db.get::<(i64, String)>("SELECT allowed, reason FROM quota_jobs WHERE job_id = ?", [job])?;
        let day = utc_day(ctx.now());
        let quota = holder.map_or(Ok(ctx.config.job_quota_per_day as f64), |p| job_quota(ctx, p))?;
        let used = || Ok::<f64, Error>(ctx.db.count("SELECT COUNT(*) AS n FROM quota_jobs WHERE person = ? AND day = ? AND allowed = 1", params![id, day])? as f64);
        if let Some((allowed, reason)) = previous {
            return Ok(json!({ "job_id": job, "allowed": allowed == 1, "reason": reason, "remaining": js::num((quota - used()?).max(0.0)), "replayed": true }));
        }
        let p = match holder { Some(p) => person_row(ctx, p)?, None => None };
        let approved = match (body.get("pr").and_then(Value::as_f64), body.get("head_sha").and_then(Value::as_str)) {
            (Some(pr), Some(sha)) => ctx.db.exists("SELECT 1 AS x FROM runner_approvals WHERE pr = ? AND head_sha = ?", params![number(pr), sha])?,
            _ => false,
        };
        let (allowed, reason) = if approved {
            (true, "maintainer-approved-sha")
        } else if p.as_ref().is_some_and(|p| p.suspended_reason.as_ref().is_some_and(|r| !r.is_empty())) {
            (false, "suspended")
        } else if p.is_none_or(|p| tier_rank(&p.tier) < 1) {
            (false, "below-entry-bar")
        } else if used()? >= quota {
            (false, "quota-exhausted")
        } else {
            (true, "ok")
        };
        ctx.db.run(
            "INSERT INTO quota_jobs (job_id, person, job_type, day, allowed, reason, at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![job, id, job_type, day, allowed, reason, ctx.now_iso()],
        )?;
        append_audit(ctx, AuditInput {
            at: ctx.now_iso(), actor: "internal:dispatcher".into(), op: "quota.consume", object: format!("job:{job}"),
            new_state: Some(if allowed { "allowed" } else { "denied" }.into()), reason: Some(reason.into()), request_id: request_id.into(),
            data: json!({ "person": js::num(person), "job_type": job_type }), ..Default::default()
        })?;
        Ok(json!({ "job_id": job, "allowed": allowed, "reason": reason, "remaining": js::num((quota - used()?).max(0.0)) }))
    })
}
