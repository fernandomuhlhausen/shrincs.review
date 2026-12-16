//! Sessions and project tokens (REQ-521, REQ-522; 01 §6.1; 03 §2.3 A). Mirrors api/src/auth.ts.
//! Only SHA-256 hashes of tokens are stored. GitHub tokens are used once and discarded.
//!
//! Not here: cancellation. TypeScript stops an outbound call when the client disconnects or the server drains; these
//! handlers finish what they started.
use crate::{
    audit::{AuditInput, append_audit}, context::Ctx, github::{self, DeviceFlowPoll}, js,
    onboarding::{max_rechecks_per_day, parse_recheck_count, standing},
    people::{entry_bar, is_maintainer, person_row, refresh_tier, require_person, upsert_from_viewer},
    util::{ApiError, Category, DAY, Error, HOUR, MIN, Ms, Object, Res, fail, invalid, iso, safe_equal, sha256, utc_day},
};
use parking_lot::Mutex;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::{BTreeMap, HashMap, HashSet}, sync::LazyLock};

crate::row! {
    pub struct SessionRow {
        pub id: String,
        pub person: i64,
        /// "contributor" | "maintainer" | "orchestrator"
        pub role: String,
        /// "device" | "browser" | "run"
        pub channel: String,
        pub access_hash: String,
        pub access_expires: String,
        pub refresh_hash: Option<String>,
        pub refresh_expires: Option<String>,
        pub prev_refresh_hash: Option<String>,
        pub csrf_hash: Option<String>,
        pub run_id: Option<String>,
        pub created_at: String,
        pub authenticated_at: String,
        pub revoked_at: Option<String>,
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Auth {
    pub session: SessionRow,
    pub person: i64,
    pub via_cookie: bool,
}

pub const ACCESS_TTL: Ms = 24 * HOUR;
pub const REFRESH_TTL: Ms = 30 * DAY;

#[derive(Clone)]
pub struct IssuedTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub access_expires_at: String,
    pub refresh_expires_at: Option<String>,
    pub session_id: String,
    pub csrf_token: Option<String>,
}

impl IssuedTokens {
    pub fn to_object(&self) -> Object {
        let mut o = Object::new();
        o.insert("access_token".into(), self.access_token.as_str().into());
        o.insert("refresh_token".into(), json!(self.refresh_token));
        o.insert("access_expires_at".into(), self.access_expires_at.as_str().into());
        o.insert("refresh_expires_at".into(), json!(self.refresh_expires_at));
        o.insert("session_id".into(), self.session_id.as_str().into());
        if let Some(t) = &self.csrf_token {
            o.insert("csrf_token".into(), t.as_str().into());
        }
        o
    }
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionOptions {
    pub run_id: Option<String>,
    #[serde(rename = "ttlMs")]
    pub ttl: Option<Ms>,
}

pub fn create_session(ctx: &Ctx, person: i64, role: &str, channel: &str, opts: SessionOptions) -> Res<IssuedTokens> {
    let now = ctx.now();
    let t = IssuedTokens {
        access_token: format!("shr_at_{}", ctx.random_token(32)),
        refresh_token: (channel != "run").then(|| format!("shr_rt_{}", ctx.random_token(32))),
        csrf_token: (channel == "browser").then(|| ctx.random_token(24)),
        session_id: format!("ses_{}", ctx.random_token(12)),
        access_expires_at: iso(now + opts.ttl.unwrap_or(ACCESS_TTL)),
        refresh_expires_at: (channel != "run").then(|| iso(now + REFRESH_TTL)),
    };
    ctx.db.run(
        "INSERT INTO sessions (id, person, role, channel, access_hash, access_expires, refresh_hash, refresh_expires, csrf_hash, run_id, created_at, authenticated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            t.session_id, person, role, channel, sha256(&t.access_token), t.access_expires_at, t.refresh_token.as_ref().map(sha256), t.refresh_expires_at,
            t.csrf_token.as_ref().map(sha256), opts.run_id, iso(now), iso(now)
        ],
    )?;
    Ok(t)
}

pub fn session_by_access(ctx: &Ctx, token: &str) -> Res<Option<SessionRow>> {
    ctx.db.get("SELECT * FROM sessions WHERE access_hash = ?", [sha256(token)])
}

/// The value of a `__Host-shrincs_*` cookie.
pub fn cookie(header: Option<&str>, name: &'static str) -> Option<String> {
    static COOKIES: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?:^|;[\s\x{feff}]*)(__Host-shrincs_[a-z]+)=([^;]+)").unwrap());
    COOKIES.captures_iter(header?).find(|m| &m[1] == name).map(|m| m[2].to_owned())
}

pub fn authenticate(ctx: &Ctx, authorization: Option<&str>, cookies: Option<&str>) -> Res<Option<Auth>> {
    let (token, via_cookie) = match authorization.and_then(|a| a.strip_prefix("Bearer ")) {
        Some(t) => (Some(js::trim(t).to_owned()), false),
        None => (cookie(cookies, "__Host-shrincs_session"), true),
    };
    let Some(token) = token.filter(|t| !t.is_empty()) else { return Ok(None) };
    let Some(s) = session_by_access(ctx, &token)? else { return Ok(None) };
    if s.revoked_at.is_some() || s.access_expires <= ctx.now_iso() {
        return Ok(None);
    }
    let p = person_row(ctx, s.person)?;
    if s.role != "orchestrator" && p.is_none_or(|p| p.suspended_reason.is_some_and(|r| !r.is_empty())) {
        return Ok(None);
    }
    Ok(Some(Auth { person: s.person, session: s, via_cookie }))
}

/// Maintainer token checks (01 §6.1): role, roster, ≤15 min fresh browser sign-in.
pub fn check_maintainer_fresh(ctx: &Ctx, a: &Auth) -> Res {
    if a.session.role != "maintainer" || !is_maintainer(ctx, a.person) {
        return fail(Category::NotEligible, "maintainer-role-required");
    }
    // An unreadable date is NaN in TypeScript: never too old.
    if js::parse_date(&a.session.authenticated_at).is_some_and(|at| ctx.now() - at > ctx.config.maintainer_fresh_minutes * MIN) {
        return fail(Category::Unauthenticated, "maintainer-sign-in-stale");
    }
    Ok(())
}

/// CSRF defence for cookie-authenticated mutations: exact Origin match plus the session's CSRF token.
pub fn check_origin_and_csrf(ctx: &Ctx, a: &Auth, origin: Option<&str>, csrf_token: Option<&str>) -> Res {
    if !a.via_cookie {
        return Ok(());
    }
    if origin != Some(ctx.config.site_origin.as_str()) {
        return fail(Category::Unauthenticated, "origin-mismatch");
    }
    match (csrf_token.filter(|t| !t.is_empty()), &a.session.csrf_hash) {
        (Some(t), Some(h)) if safe_equal(&sha256(t), h) => Ok(()),
        _ => fail(Category::Unauthenticated, "csrf-token-invalid"),
    }
}

// ---- device flow -----------------------------------------------------------------------------

/// Successful poll/refresh responses are kept in memory only (never persisted) so a client whose response got lost
/// can retry. ADR 5060: the window is 60 s (it used to be 10 min, during which anyone holding an already-rotated
/// refresh token got the current tokens), and a refresh response is replayed at most once.
#[derive(Default)]
struct Replays {
    entries: HashMap<String, Replay>,
    order: BTreeMap<u64, String>,
    writes: u64,
}
#[derive(Clone)]
struct Replay {
    at: Ms,
    body: Object,
    replayed: bool,
    write: u64,
}
pub const REPLAY_MS: Ms = 60_000;
const MAX_REPLAY: usize = 5_000;
/// Rotated-out refresh hashes are remembered this long (≥ REFRESH_TTL) for reuse detection.
pub const RETIRED_KEEP_MS: Ms = REFRESH_TTL + DAY;

impl Replays {
    fn get(&mut self, key: &str, now: Ms) -> Option<Replay> {
        let r = self.entries.get(key)?.clone();
        if now - r.at > REPLAY_MS {
            self.delete(key);
            return None;
        }
        Some(r)
    }
    fn set(&mut self, key: String, now: Ms, body: Object) {
        self.delete(&key);
        self.writes += 1;
        self.order.insert(self.writes, key.clone());
        self.entries.insert(key, Replay { at: now, body, replayed: false, write: self.writes });
        while let Some(oldest) = self.order.values().next().cloned() {
            if now - self.entries[&oldest].at <= REPLAY_MS && self.entries.len() <= MAX_REPLAY {
                break;
            }
            self.delete(&oldest);
        }
    }
    fn delete(&mut self, key: &str) {
        if let Some(r) = self.entries.remove(key) {
            self.order.remove(&r.write);
        }
    }
    fn mark(&mut self, key: &str) {
        if let Some(r) = self.entries.get_mut(key) {
            r.replayed = true;
        }
    }
}

fn replays(ctx: &Ctx) -> std::sync::Arc<Mutex<Replays>> {
    ctx.app.state.get(Mutex::<Replays>::default)
}

/// Replay at most once, and only while the tokens it hands back are still the session's current ones.
fn still_current(r: &Replay, s: Option<&SessionRow>) -> bool {
    let hash = |k: &str| r.body.get(k).and_then(Value::as_str).filter(|t| !t.is_empty()).map(sha256);
    !r.replayed && s.is_some_and(|s| s.revoked_at.is_none() && hash("refresh_token").is_some_and(|h| s.refresh_hash == Some(h)) && hash("access_token").is_some_and(|h| s.access_hash == h))
}

fn session_by_id(ctx: &Ctx, id: &str) -> Res<Option<SessionRow>> {
    ctx.db.get("SELECT * FROM sessions WHERE id = ?", [id])
}

/// Store the device flow and its redacted audit entry together.
pub fn device_start(ctx: &Ctx, request_id: &str) -> Res<Value> {
    let d = github::start_device_flow(ctx)?;
    let poll = format!("shr_pt_{}", ctx.random_token(32));
    let now = ctx.now();
    let poll_hash = sha256(&poll);
    ctx.db.tx(|| {
        ctx.db.run(
            "INSERT INTO device_flows (poll_hash, device_code, interval, expires_at, created_at) VALUES (?, ?, ?, ?, ?)",
            params![poll_hash, d.device_code, d.interval, iso(now + d.expires_in * 1000), iso(now)],
        )?;
        append_audit(ctx, AuditInput {
            at: iso(now), actor: "public".into(), op: "auth.device.start", object: format!("device:{}", &poll_hash[..16]), new_state: Some("pending".into()),
            request_id: request_id.into(), reason: Some("device_code redacted".into()), ..Default::default()
        })
    })?;
    Ok(json!({ "user_code": d.user_code, "verification_uri": d.verification_uri, "poll_token": poll, "interval": d.interval, "expires_in": d.expires_in }))
}

/// Polls that wait for GitHub now, by poll hash.
#[derive(Default)]
struct ActivePolls(Mutex<HashSet<String>>);

/// Perform one client-driven poll; GitHub's slow_down changes the next interval.
pub fn device_poll(ctx: &Ctx, poll_token: &str, request_id: &str) -> Res<Object> {
    let poll_hash = sha256(poll_token);
    let active = ctx.app.state.get(ActivePolls::default);
    if !active.0.lock().insert(poll_hash.clone()) {
        // The owner may already have consumed the code. Leave its one replay for a later retry.
        return match ctx.db.get::<i64>("SELECT interval FROM device_flows WHERE poll_hash = ?", [&poll_hash])? {
            Some(interval) => Ok(object(json!({ "status": "pending", "interval": interval }))),
            None => invalid("unknown-poll-token"),
        };
    }
    struct Release<'a>(&'a ActivePolls, &'a str);
    impl Drop for Release<'_> {
        fn drop(&mut self) {
            self.0.0.lock().remove(self.1);
        }
    }
    let _release = Release(&active, &poll_hash);
    poll(ctx, &poll_hash, request_id)
}

fn object(v: Value) -> Object {
    match v { Value::Object(o) => o, _ => Object::new() }
}

crate::row! {
    struct DeviceFlow { device_code: String, interval: i64, expires_at: String, done: i64 }
}

fn poll(ctx: &Ctx, poll_hash: &str, request_id: &str) -> Res<Object> {
    let replays = replays(ctx);
    let key = format!("poll:{poll_hash}");
    let replay = replays.lock().get(&key, ctx.now());
    if let Some(r) = replay {
        let s = match r.body.get("session_id").and_then(Value::as_str) { Some(id) => session_by_id(ctx, id)?, None => None };
        if still_current(&r, s.as_ref()) {
            replays.lock().mark(&key);
            return Ok(r.body);
        }
        replays.lock().delete(&key);
        return invalid("poll-token-already-exchanged");
    }
    let Some(flow) = ctx.db.get::<DeviceFlow>("SELECT * FROM device_flows WHERE poll_hash = ?", [poll_hash])? else { return invalid("unknown-poll-token") };
    if flow.done != 0 {
        return invalid("poll-token-already-exchanged");
    }
    let finish = || ctx.db.run("UPDATE device_flows SET done = 1, device_code = '' WHERE poll_hash = ?", [poll_hash]);
    if flow.expires_at <= ctx.now_iso() {
        finish()?;
        return Ok(object(json!({ "status": "expired" })));
    }
    let token = match github::poll_device_flow(ctx, &flow.device_code)? {
        DeviceFlowPoll::Pending => return Ok(object(json!({ "status": "pending", "interval": flow.interval }))),
        DeviceFlowPoll::SlowDown { interval } => {
            ctx.db.run("UPDATE device_flows SET interval = ? WHERE poll_hash = ?", params![interval, poll_hash])?;
            return Ok(object(json!({ "status": "pending", "interval": interval })));
        }
        DeviceFlowPoll::Denied => {
            finish()?;
            return Ok(object(json!({ "status": "denied" })));
        }
        DeviceFlowPoll::Expired => {
            finish()?;
            return Ok(object(json!({ "status": "expired" })));
        }
        DeviceFlowPoll::Ok { token } => token,
    };
    let body = sign_in(ctx, &token, "device", request_id, Some(poll_hash))?;
    replays.lock().set(key, ctx.now(), body.clone());
    Ok(body)
}

/// Exchange a GitHub user token for a project session. The GitHub token goes out of scope here (discarded).
pub fn sign_in(ctx: &Ctx, github_token: &str, channel: &str, request_id: &str, poll_hash: Option<&str>) -> Res<Object> {
    let now = ctx.now();
    let viewer = github::fetch_viewer(ctx, github_token, now - 365 * DAY, now)?;
    let entry = entry_bar(ctx, &viewer, now);
    ctx.db.tx(|| {
        if let Some(h) = poll_hash {
            ctx.db.run("UPDATE device_flows SET done = 1, device_code = '' WHERE poll_hash = ?", [h])?;
        }
        let created = upsert_from_viewer(ctx, &viewer)?;
        if require_person(ctx, viewer.database_id)?.suspended_reason.is_some_and(|r| !r.is_empty()) {
            return fail(Category::Unauthenticated, "account-suspended");
        }
        let t = refresh_tier(ctx, viewer.database_id, Some(entry.clone()), request_id)?;
        let role = if channel == "browser" && is_maintainer(ctx, viewer.database_id) { "maintainer" } else { "contributor" };
        let tokens = create_session(ctx, viewer.database_id, role, channel, SessionOptions::default())?;
        let actor = format!("u{}", viewer.database_id);
        if created || t.prior != t.tier {
            append_audit(ctx, AuditInput {
                at: iso(now), actor: actor.clone(), op: "person.tier", object: actor.clone(), prior_state: (!created).then_some(t.prior), new_state: Some(t.tier),
                reason: Some("sign-in".into()), request_id: request_id.into(), data: json!({ "login": viewer.login, "inputs": t.inputs }),
            })?;
        }
        append_audit(ctx, AuditInput {
            at: iso(now), actor, op: "auth.session.create", object: tokens.session_id.clone(), new_state: Some(role.into()), reason: Some(channel.into()),
            request_id: request_id.into(), ..Default::default()
        })?;
        // ADR 0019: the same standing fields as GET /me, so the agent can show the result and one next action.
        let standing = standing(ctx, &require_person(ctx, viewer.database_id)?)?;
        let mut out = object(json!({ "status": "ok" }));
        out.extend(tokens.to_object());
        out.extend(standing);
        out.insert("role".into(), role.into());
        out.insert("person".into(), json!({ "id": viewer.database_id, "login": viewer.login }));
        Ok(out)
    })
}

pub fn refresh_session(ctx: &Ctx, refresh_token: &str, request_id: &str) -> Res<Object> {
    let h = sha256(refresh_token);
    let now = ctx.now();
    let key = format!("refresh:{h}");
    let replays = replays(ctx);
    let bad = || ApiError::new(Category::Unauthenticated, "refresh-token-invalid");
    // Reuse of a rotated refresh token outside the one allowed quick retry: revoke the whole session, i.e. the token
    // family (RFC 9700 §4.14.2; token theft signal). ADR 5060.
    let revoke_for_reuse = |s: Option<SessionRow>| -> Res {
        replays.lock().delete(&key);
        let Some(s) = s.filter(|s| s.revoked_at.is_none()) else { return Ok(()) };
        ctx.db.run("UPDATE sessions SET revoked_at = ? WHERE id = ?", [&iso(now), &s.id])?;
        append_audit(ctx, AuditInput {
            at: iso(now), actor: "system:auth".into(), op: "auth.session.revoke", object: s.id, prior_state: Some("active".into()), new_state: Some("revoked".into()),
            reason: Some("refresh-token-reuse".into()), request_id: request_id.into(), ..Default::default()
        }).map(drop)
    };
    let replay = replays.lock().get(&key, now);
    if let Some(r) = replay {
        return ctx.db.tx(|| {
            let s = session_by_id(ctx, r.body.get("session_id").and_then(Value::as_str).unwrap_or(""))?;
            // Only once, and only while the tokens it hands back are still the session's current ones (not rotated again).
            if still_current(&r, s.as_ref()) {
                let s = s.as_ref().unwrap();
                let refuse = |why: &str| {
                    replays.lock().delete(&key);
                    fail(Category::Unauthenticated, why)
                };
                if s.refresh_expires.as_ref().is_none_or(|e| e.is_empty() || *e <= iso(now)) {
                    return refuse("refresh-token-expired");
                }
                if person_row(ctx, s.person)?.is_some_and(|p| p.suspended_reason.is_some_and(|r| !r.is_empty())) {
                    return refuse("account-suspended");
                }
                replays.lock().mark(&key);
                return Ok(Some(r.body.clone()));
            }
            revoke_for_reuse(s)?;
            Ok(None)
        })?.ok_or_else(|| bad().into());
    }
    // Fast read-only pre-check so invalid/garbage refresh tokens never acquire a SQLite BEGIN IMMEDIATE write lock.
    let known = ctx.db.exists("SELECT id FROM sessions WHERE refresh_hash = ?", [&h])? || ctx.db.exists("SELECT session FROM refresh_retired WHERE hash = ?", [&h])?
        || ctx.db.exists("SELECT id FROM sessions WHERE prev_refresh_hash = ?", [&h])?;
    if !known {
        return Err(bad().into());
    }
    let res = ctx.db.tx(|| {
        let Some(s) = ctx.db.get::<SessionRow>("SELECT * FROM sessions WHERE refresh_hash = ?", [&h])? else {
            // Any earlier generation of this session's refresh token (prev_refresh_hash: rotated before refresh_retired).
            let reused = match ctx.db.get::<String>("SELECT session FROM refresh_retired WHERE hash = ?", [&h])? {
                Some(session) => session_by_id(ctx, &session)?,
                None => ctx.db.get("SELECT * FROM sessions WHERE prev_refresh_hash = ?", [&h])?,
            };
            revoke_for_reuse(reused)?;
            return Ok(None);
        };
        if s.revoked_at.is_some() {
            return fail(Category::Unauthenticated, "refresh-token-revoked");
        }
        if s.refresh_expires.as_ref().is_none_or(|e| *e <= iso(now)) {
            return fail(Category::Unauthenticated, "refresh-token-expired");
        }
        // `suspend` revokes the person's sessions itself (ops.ts); this refuses a session that predates that rule.
        if person_row(ctx, s.person)?.is_some_and(|p| p.suspended_reason.is_some_and(|r| !r.is_empty())) {
            return fail(Category::Unauthenticated, "account-suspended");
        }
        let t = IssuedTokens {
            access_token: format!("shr_at_{}", ctx.random_token(32)), refresh_token: Some(format!("shr_rt_{}", ctx.random_token(32))),
            access_expires_at: iso(now + ACCESS_TTL), refresh_expires_at: s.refresh_expires, session_id: s.id, csrf_token: None,
        };
        ctx.db.run(
            "UPDATE sessions SET access_hash = ?, access_expires = ?, prev_refresh_hash = refresh_hash, refresh_hash = ? WHERE id = ?",
            params![sha256(&t.access_token), t.access_expires_at, t.refresh_token.as_ref().map(sha256), t.session_id],
        )?;
        ctx.db.run("INSERT OR IGNORE INTO refresh_retired (hash, session, at) VALUES (?, ?, ?)", [&h, &t.session_id, &iso(now)])?;
        ctx.db.run("DELETE FROM refresh_retired WHERE at < ?", [iso(now - RETIRED_KEEP_MS)])?;
        append_audit(ctx, AuditInput {
            at: iso(now), actor: format!("u{}", s.person), op: "auth.session.refresh", object: t.session_id.clone(), new_state: Some("active".into()),
            request_id: request_id.into(), ..Default::default()
        })?;
        let body = t.to_object();
        replays.lock().set(key.clone(), now, body.clone());
        Ok(Some(body))
    })?;
    res.ok_or_else(|| bad().into())
}

pub fn list_sessions(ctx: &Ctx, person: i64, current: &str) -> Res<Value> {
    let now = ctx.now_iso();
    let rows = ctx.db.all::<SessionRow>(
        "SELECT * FROM sessions WHERE person = ? AND revoked_at IS NULL AND (refresh_expires > ? OR access_expires > ?) ORDER BY created_at",
        params![person, now, now],
    )?;
    Ok(rows.into_iter().map(|s| json!({
        "session_id": s.id, "role": s.role, "channel": s.channel, "created_at": s.created_at, "access_expires_at": s.access_expires,
        "refresh_expires_at": s.refresh_expires, "current": s.id == current,
    })).collect())
}

pub fn revoke_session(ctx: &Ctx, person: i64, session: &str, request_id: &str) -> Res<Value> {
    ctx.db.tx(|| {
        let s = ctx.db.get::<SessionRow>("SELECT * FROM sessions WHERE id = ? AND person = ?", params![session, person])?.ok_or_else(|| {
            ApiError::new(Category::InvalidInput, "not-found: session (use session_id from device/poll or GET /api/v1/auth/sessions, or DELETE /api/v1/auth/sessions/current)").status(404)
        })?;
        if s.revoked_at.is_none() {
            let at = ctx.now_iso();
            ctx.db.run("UPDATE sessions SET revoked_at = ? WHERE id = ?", [&at, &s.id])?;
            append_audit(ctx, AuditInput {
                at, actor: format!("u{person}"), op: "auth.session.revoke", object: s.id.clone(), prior_state: Some("active".into()), new_state: Some("revoked".into()),
                request_id: request_id.into(), ..Default::default()
            })?;
        }
        Ok(json!({ "session_id": s.id, "state": "revoked" }))
    })
}

/// Recheck tier, at most `recheck_per_day` times per identity per UTC day (policy/tiers.yaml, REQ-211). Re-queries public
/// GitHub data by login.
pub fn recheck_tier(ctx: &Ctx, person: i64, request_id: &str) -> Res<Value> {
    let p = person_row(ctx, person)?.ok_or(ApiError::bare(Category::Unauthenticated))?;
    let now = ctx.now();
    let today = utc_day(now);
    let key = format!("recheck:{person}:{today}");
    let max = max_rechecks_per_day(ctx);
    let count = || Ok::<f64, Error>(parse_recheck_count(ctx.db.get_meta(&key)?.as_deref()));
    // Atomically reserve a daily slot before external GitHub I/O so parallel requests cannot fan out N GraphQL calls.
    ctx.db.tx(|| {
        let n = count()?;
        if n >= max {
            let tomorrow = now - now.rem_euclid(DAY) + DAY;
            let wait = ((tomorrow - now) as f64 / 1000.0).ceil();
            return Err(ApiError::new(Category::RateLimited, format!("recheck-tier-{}-per-day", js::number_text(max))).retry(wait).into());
        }
        ctx.db.set_meta(&key, &js::number_text(n + 1.0))
    })?;
    let release = || ctx.db.tx(|| {
        let n = count()?;
        if n <= 1.0 { ctx.db.run("DELETE FROM meta WHERE key = ?", [&key]).map(drop) } else { ctx.db.set_meta(&key, &js::number_text(n - 1.0)) }
    });
    let v = match github::fetch_user(ctx, &p.login, now - 365 * DAY, now) {
        Ok(v) => v,
        Err(e) => {
            release()?;
            return Err(e);
        }
    };
    if v.database_id != person {
        release()?;
        return invalid("login-now-belongs-to-another-account");
    }
    let entry = entry_bar(ctx, &v, ctx.now());
    ctx.db.tx(|| {
        let t = refresh_tier(ctx, person, Some(entry), request_id)?;
        if t.prior != t.tier {
            append_audit(ctx, AuditInput {
                at: ctx.now_iso(), actor: format!("u{person}"), op: "person.tier", object: format!("u{person}"), prior_state: Some(t.prior.clone()), new_state: Some(t.tier.clone()),
                reason: Some("recheck-tier".into()), request_id: request_id.into(), data: json!({ "inputs": t.inputs }),
            })?;
        }
        let mut out = object(json!({ "prior": t.prior, "changed": t.prior != t.tier, "inputs": t.inputs }));
        out.extend(standing(ctx, &require_person(ctx, person)?)?);
        Ok(out.into())
    })
}
