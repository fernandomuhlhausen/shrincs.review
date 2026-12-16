//! Routing, the rate limits and cache of public reads, and what every request passes through. Mirrors api/src/app.ts.
//!
//! Each `http_*.rs` file holds a table of its routes (`ROUTES`); `TABLES` below lists them. `App::route` finds the route,
//! `App::run` answers the request on a connection the caller chose by the route's lane.
use crate::{
    auth::{self, Auth}, checker::policy::Policy, http_internal, http_mcp, http_session_writes, context::{ApiSecrets, App, Ctx}, db::Db, http_boundary::{self as http, RawRequest, Reply, TaskRequest}, js, mutation_boundary::{self, Access, Command},
    people::{person_row, sync_exception}, latch::Latch, snapshot_service::{self, BuiltSnapshot, Look, SnapshotService}, throughput::{is_schnitzel, throughput}, turns::{Class, class_of}, util::{ApiError, Category, Error, MIN, Res, hmac_hex, not_found},
};
use parking_lot::Mutex;
use regex::Regex;
use std::{collections::{BTreeMap, HashMap, hash_map::Entry}, rc::Rc, sync::{Arc, LazyLock}};

/// Which connection a route needs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lane {
    /// A read-only connection from the pool. A write fails ("attempt to write a readonly database"), in the replay too.
    Read,
    /// The one writer. Also for a GET that can write: standing, throughput audit entries, settling a lease.
    Write,
    /// A read that writes in rare cases: an exception that was granted or has expired, the audit entry of a throughput grant, a lease
    /// that is over. It runs on a reader. When it tries to write there, it starts over on the writer.
    Try,
    /// `Try` for a request with credentials, `Read` for the others: those never write.
    Caller,
}

pub type Handler = fn(&Ctx, &TaskRequest) -> Res<Reply>;

#[derive(Clone, Copy)]
pub enum Kind {
    /// The handler does its own limits.
    Plain(Handler),
    /// A public read behind the per-address limit and the 15 s cache (`snapshotCache` in app.ts).
    Cached(Handler),
    /// An authenticated command with idempotency (`mutate(...)`).
    Mutation(Access, Command),
}

pub struct Route {
    pub method: &'static str,
    /// `/api/v1/tasks/:id`: a `:name` segment is a parameter.
    pub path: &'static str,
    pub lane: Lane,
    pub kind: Kind,
}

/// A read through the 15 s cache.
pub const fn cached(path: &'static str, lane: Lane, handler: Handler) -> Route {
    Route { method: "GET", path, lane, kind: Kind::Cached(handler) }
}
pub const fn plain(method: &'static str, path: &'static str, lane: Lane, handler: Handler) -> Route {
    Route { method, path, lane, kind: Kind::Plain(handler) }
}
pub const fn mutation(method: &'static str, path: &'static str, access: Access, command: Command) -> Route {
    Route { method, path, lane: Lane::Write, kind: Kind::Mutation(access, command) }
}

const TABLES: &[&[Route]] = &[
    crate::http_accounts::ROUTES, crate::http_admin_writes::ROUTES, crate::http_board::ROUTES, crate::http_catalog::ROUTES, crate::http_community::ROUTES,
    crate::http_community_writes::ROUTES, crate::http_graveyard_mission::ROUTES, crate::http_history::ROUTES, crate::http_internal::ROUTES,
    crate::http_issue_map::ROUTES, crate::http_lease_writes::ROUTES, crate::http_leases::ROUTES, crate::http_mcp::ROUTES, crate::http_public::ROUTES, crate::http_session_writes::ROUTES,
];

pub fn routes() -> impl Iterator<Item = &'static Route> {
    TABLES.iter().flat_map(|t| t.iter())
}

pub struct Matched {
    pub route: &'static Route,
    params: Vec<(&'static str, String)>,
}

/// FindMyWay with `strictConfig` and `decodeStaticPath`: exact case and slashes; a static segment wins over a parameter.
fn find(method: &str, encoded: &str, gate: impl Fn(&Route) -> bool) -> Option<Matched> {
    static TABLE: LazyLock<Vec<(&'static Route, Vec<&'static str>)>> = LazyLock::new(|| {
        let mut t: Vec<_> = routes().map(|r| (r, r.path.split('/').collect::<Vec<_>>())).collect();
        // With every route in this order, the first that fits is the one the router's backtracking finds.
        t.sort_by_key(|(_, segments)| segments.iter().map(|s| s.starts_with(':')).collect::<Vec<_>>());
        t
    });
    let decoded = if encoded.contains('%') { js::decode_uri(&encoded.replace("%25", "%2525"))? } else { encoded.to_owned() };
    let given: Vec<&str> = decoded.split('/').collect();
    let fits = |(route, want): &&(&'static Route, Vec<&'static str>)| {
        route.method == method && want.len() == given.len() && want.iter().zip(&given).all(|(w, g)| w.starts_with(':') || w == g) && gate(route)
    };
    let (route, want) = TABLE.iter().find(fits)?;
    let params = want.iter().zip(&given).filter_map(|(w, g)| Some((w.strip_prefix(':')?, param(g)))).collect();
    Some(Matched { route, params })
}

/// The second decoding pass: the escapes `decodeURI` leaves.
fn param(s: &str) -> String {
    static ESCAPE: LazyLock<Regex> = LazyLock::new(|| Regex::new("%[0-9A-Fa-f]{2}").unwrap());
    ESCAPE.replace_all(s, |c: &regex::Captures| js::decode_uri_component(&c[0]).unwrap_or_else(|| c[0].to_owned())).into_owned()
}

impl App {
    /// The route for a request, or None (404). A HEAD falls back to its GET.
    pub fn route(&self, method: &str, path: &str) -> Option<Matched> {
        let controls = self.config.read().admin_http_controls;
        // ADR 0030: disabled control paths must miss routing altogether.
        let gate = |r: &Route| controls || !matches!(r.path, "/api/v1/admin/control" | "/api/v1/admin/controls");
        let encoded = http::routing_path(path);
        find(method, &encoded, gate).or_else(|| if method == "HEAD" { find("GET", &encoded, gate) } else { None })
    }

    /// Finds out what a request asks for. Needs neither its body nor the database: the rate limit of `/internal` and unknown routes end here.
    pub fn begin(&self, matched: Option<Matched>, raw: RawRequest) -> Result<Call, Reply> {
        let (path, query) = (http::request_path(&raw.path), js::search_params(&raw.query));
        // The first draw of every request.
        let request_id = format!("req_{}", crate::util::base64url(&self.host.random_bytes(9)));
        let mut c = TaskRequest { raw, path, query, request_id, params: vec![], charged: false };
        let route = (|| {
            // Apply the internal rate limit before any body read, even on a route miss.
            if c.path == "/internal" || c.path.starts_with("/internal/") {
                take_unauth(self, &self.content.read().policy, &self.secrets.read(), self.host.now(), &c, "internal")?;
            }
            let Some(m) = matched else { return Err(not_found("route")) };
            c.params = m.params;
            if c.params.iter().any(|(_, v)| v.is_empty()) {
                return Err(not_found("route"));
            }
            Ok(m.route)
        })();
        match route { Ok(route) => Ok(Call { c, route, signed_in: false }), Err(e) => Err(finish(&c, Err(e))) }
    }

    /// Answers one request. `db` must match its lane.
    pub fn run(self: &Arc<App>, matched: Option<Matched>, raw: RawRequest, db: Db) -> Reply {
        match self.enter(matched, raw, db) { Ok((call, db)) => self.answer(call, db), Err(reply) => reply }
    }

    /// A request with its body, as far as `front` and `check` let it. The server takes the same steps one by one.
    pub fn enter(self: &Arc<App>, matched: Option<Matched>, raw: RawRequest, db: Db) -> Result<(Call, Db), Reply> {
        let mut call = self.begin(matched, raw)?;
        let ctx = self.ctx(db);
        if let Err(e) = front_headers(self, &call).and_then(|()| front(&ctx, &mut call)).and_then(|()| check(&ctx, &mut call)) {
            return Err(refusal(&call.c, e));
        }
        Ok((call, ctx.into_db().expect("only this context")))
    }

    /// Answers on a connection that matches the lane of the request, or starts over on the writer.
    pub fn answer(self: &Arc<App>, Call { c, route, .. }: Call, db: Db) -> Reply {
        let ctx = self.ctx(db);
        let _current = http::Current::new(&c, route.method, route.path);
        finish(&c, answer(&ctx, &c, route))
    }

    /// The same for `Lane::Try`, with a reader as `db`. When the request turns out to write, nothing has been written and the reader is
    /// free again: then `answer` it on the writer.
    pub fn try_read(self: &Arc<App>, call: Call, db: Db) -> Result<Reply, Call> {
        read(&self.ctx(db), call).map_err(|stopped| match stopped { Stopped::Write(call) | Stopped::Wait(call, _) => call })
    }

    /// Answers a request of `Lane::Read` or `Lane::Try` on a reader, for a caller that waits for others outside: with the reader and the
    /// thread free. `waited_out`: what it waited for has not come in time.
    pub fn read(self: &Arc<App>, call: Call, waited_out: bool, db: Db) -> Result<Reply, Stopped> {
        let mut ctx = self.ctx(db);
        (ctx.waits_for, ctx.waited_out) = (Some(Rc::default()), waited_out);
        read(&ctx, call)
    }
}

/// A request whose route is known.
pub struct Call {
    pub c: TaskRequest,
    pub route: &'static Route,
    /// An MCP call with the token of a session. Known after `front`.
    signed_in: bool,
}

fn read(ctx: &Ctx, mut call: Call) -> Result<Reply, Stopped> {
    let _current = http::Current::new(&call.c, call.route.method, call.route.path);
    let trying = (call.route.lane != Lane::Read).then(http::Trying::new);
    let out = answer(ctx, &call.c, call.route);
    drop(trying);
    let wait = ctx.waits_for.as_ref().and_then(|w| w.borrow_mut().take());
    if wait.is_some() || (call.route.lane != Lane::Read && ctx.db.write_wanted()) {
        // It starts over, and its limits are charged.
        call.c.charged = true;
        return Err(match wait { Some(latch) => Stopped::Wait(call, latch), None => Stopped::Write(call) });
    }
    Ok(finish(&call.c, out))
}

/// Why a reader did not answer a request.
pub enum Stopped {
    /// It has to write.
    Write(Call),
    /// Somebody else makes the answer.
    Wait(Call, Arc<Latch>),
}

// ---- before a request may cost something ---------------------------------------------------------------------------
//
// In TypeScript the limits and the credentials come before the body too. Here they also come before a turn at the writer, so that
// nobody without a session or the key of `/internal` can take one. The handlers look again: what they find is decisive.

/// Routes that answer 401 without a session, before anything else.
fn needs_session(route: &Route) -> bool {
    matches!(route.kind, Kind::Mutation(..)) || route.path.starts_with("/api/v1/missions/graveyard/") || route.path == "/api/v1/admin/controls"
}
fn is_mcp(route: &Route) -> bool {
    route.path == MCP_PATH && route.method == "POST"
}
const MCP_PATH: &str = "/api/v1/mcp";

/// Before the body, from the headers alone.
pub fn front_headers(app: &App, call: &Call) -> Res {
    let raw = &call.c.raw;
    if needs_session(call.route) && !raw.has("authorization") && !raw.has("cookie") {
        return Err(ApiError::bare(Category::Unauthenticated).into());
    }
    if call.route.lane == Lane::Write { http_internal::check_headers(&app.secrets.read(), app.host.now(), &call.c, call.route.path) } else { Ok(()) }
}

/// Whether `front` has something to do.
pub fn has_front(route: &Route) -> bool {
    needs_session(route) || is_mcp(route)
}

/// Before the body, with a reader.
pub fn front(ctx: &Ctx, call: &mut Call) -> Res {
    let _current = http::Current::new(&call.c, call.route.method, call.route.path);
    let c = &mut call.c;
    let authorization = c.header("authorization");
    if needs_session(call.route) && http::attempt(auth::authenticate(ctx, authorization.as_deref(), c.header("cookie").as_deref()))?.is_none() {
        return Err(ApiError::bare(Category::Unauthenticated).into());
    }
    if is_mcp(call.route) {
        http::attempt(http_mcp::limits(ctx, c))?;
        c.charged = true;
        call.signed_in = authorization.is_some() && http::attempt(auth::authenticate(ctx, authorization.as_deref(), None))?.is_some();
    }
    Ok(())
}

/// Whether `check` has something to do.
pub fn has_check(route: &Route) -> bool {
    route.lane == Lane::Write && (http_internal::is_signed(route.path) || http_session_writes::is_limited(route.path))
}

/// After the body and before a turn at the writer, with a reader.
pub fn check(ctx: &Ctx, call: &mut Call) -> Res {
    if !has_check(call.route) {
        return Ok(());
    }
    let _current = http::Current::new(&call.c, call.route.method, call.route.path);
    if http_internal::is_signed(call.route.path) {
        return http_internal::check_signature(ctx, &call.c, call.route.path);
    }
    http_session_writes::limits(ctx, &call.c, call.route.path)?;
    call.c.charged = true;
    Ok(())
}

/// The answer to a request that never reaches its handler, in the form of its route.
pub fn refusal(c: &TaskRequest, e: Error) -> Reply {
    match e {
        Error::Api(e) if c.raw.method == "POST" && c.path == MCP_PATH => http::response_headers(c, http_mcp::rpc_error(e.status, -32000, &e.message(), e.retry_after)),
        e => finish(c, Err(e)),
    }
}

fn answer(ctx: &Ctx, c: &TaskRequest, route: &'static Route) -> Res<Reply> {
    match route.kind {
        Kind::Plain(handler) => handler(ctx, c),
        Kind::Cached(handler) => snapshot_cache(ctx, c, handler),
        Kind::Mutation(access, command) => mutation_boundary::mutate(ctx, c, access, command, class_of(route.method, route.path) != Class::Other),
    }
}

fn finish(c: &TaskRequest, out: Res<Reply>) -> Reply {
    let mut reply = http::response_headers(c, out.unwrap_or_else(|e| http::failure(e, c)));
    if reply.encoded {
        let n = reply.body.len().to_string();
        reply = reply.header("content-length", n);
    }
    if c.raw.method == "HEAD" {
        reply.body = [].into();
    }
    reply
}

/// The lane of a request after `front`: `Read`, `Write` or `Try`.
pub fn lane(app: &App, call: &Call) -> Lane {
    let raw = &call.c.raw;
    match call.route.lane {
        // Two tools write, for signed-in callers only.
        _ if is_mcp(call.route) => if !call.signed_in { Lane::Read } else if crate::mcp::tools::is_write_call(&raw.body) { Lane::Write } else { Lane::Try },
        // Built beside the requests, the snapshot takes its own connections.
        _ if call.route.path == SNAPSHOT_PATH && app.snapshots.get().is_some() => Lane::Read,
        Lane::Caller if raw.has("authorization") || raw.has("cookie") => Lane::Try,
        Lane::Caller => Lane::Read,
        lane => lane,
    }
}
const SNAPSHOT_PATH: &str = "/api/v1/snapshot";

// ---- who is calling -----------------------------------------------------------------------------------------------

/// Collapse IPv6 addresses to their /64 prefix so one host allocation cannot rotate host bits past per-address limits.
fn normalize_addr(raw: &str) -> String {
    static MAPPED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:0{0,4}:){0,5}:?ffff:([0-9]{1,3}(?:\.[0-9]{1,3}){3})$").unwrap());
    let clean = raw.strip_prefix('[').unwrap_or(raw);
    let clean = clean.strip_suffix(']').unwrap_or(clean).split('%').next().unwrap_or("");
    if !clean.contains(':') {
        return clean.to_owned();
    }
    // An IPv4-mapped address keeps its own key; without this every one of them would share the all-zero /64.
    if let Some(m) = MAPPED.captures(clean) {
        return m[1].to_owned();
    }
    let mut halves = clean.split("::");
    let mut groups = || halves.next().unwrap_or("").split(':').filter(|g| !g.is_empty()).map(str::to_owned).collect::<Vec<_>>();
    let (mut full, right) = (groups(), groups());
    full.resize(full.len().max(8usize.saturating_sub(right.len())), "0".into());
    full.extend(right);
    let prefix: Vec<String> = full.iter().take(4).map(|g| format!("{g:0>4}").to_lowercase()).collect();
    format!("{}::/64", prefix.join(":"))
}

/// Keyed hash of the caller's address (REQ-1318). Key on the LAST X-Forwarded-For hop: CloudFront appends the real viewer
/// address to it, and every earlier hop is viewer-controlled.
pub fn addr_key_of(secrets: &ApiSecrets, forwarded_for: Option<&str>) -> String {
    let last = forwarded_for.unwrap_or("").split(',').map(js::trim).rfind(|s| !s.is_empty()).unwrap_or("unknown").to_owned();
    let mut h = hmac_hex(&secrets.address_hash_key, normalize_addr(&last));
    h.truncate(32);
    h
}
pub fn addr_key(ctx: &Ctx, c: &TaskRequest) -> String {
    addr_key_of(&ctx.secrets, c.header("x-forwarded-for").as_deref())
}

pub fn require_auth(ctx: &Ctx, c: &TaskRequest) -> Res<Auth> {
    let a = auth::authenticate(ctx, c.header("authorization").as_deref(), c.header("cookie").as_deref())?.ok_or(ApiError::bare(Category::Unauthenticated))?;
    // ADR 0019: an exception that expired (or was granted) since the last refresh takes effect on the next call.
    if let Some(p) = person_row(ctx, a.person)? {
        sync_exception(ctx, p, "auth-sync")?;
    }
    Ok(a)
}

/// The person behind a session that may be absent (`optionalPerson`).
pub fn optional_person(ctx: &Ctx, c: &TaskRequest) -> Res<Option<i64>> {
    let a = auth::authenticate(ctx, c.header("authorization").as_deref(), c.header("cookie").as_deref())?;
    let Some(a) = a.filter(|a| a.session.role != "orchestrator") else { return Ok(None) };
    if let Some(p) = person_row(ctx, a.person)? {
        sync_exception(ctx, p, "auth-sync")?;
    }
    Ok(Some(a.person))
}

// ---- limits --------------------------------------------------------------------------------------------------------

/// A per-person rate limit: the resolved tier and profile default, so T4/T5/M tier rates apply without a profile (ADR 0020).
/// `key` is contributor_mutations_per_minute or next_task_min_interval_seconds.
pub fn person_limit(ctx: &Ctx, person: i64, key: &str, fallback: f64) -> Res<f64> {
    let Some(p) = person_row(ctx, person)? else { return Ok(fallback) };
    Ok(throughput(ctx, &p, false, None)?.limits.get(key).unwrap_or(fallback))
}

/// Spends one token of the person's mutation bucket, shared by HTTP and MCP.
pub fn contributor_mutation(ctx: &Ctx, person: i64) -> Res {
    let per_min = person_limit(ctx, person, "contributor_mutations_per_minute", ctx.policy.rate("contributor_mutations_per_minute", 30.0))?;
    ctx.app.limiter.lock().take(&format!("mut:{person}"), per_min, per_min / 60_000.0, ctx.now(), "contributor-mutations")
}

pub fn is_schnitzel_bearer(ctx: &Ctx, authorization: Option<&str>) -> Res<bool> {
    let Some(authorization) = authorization.filter(|a| !a.is_empty()) else { return Ok(false) };
    match auth::authenticate(ctx, Some(authorization), None)? {
        Some(a) if a.session.role != "orchestrator" => is_schnitzel(ctx, a.person),
        _ => Ok(false),
    }
}

pub fn public_read(ctx: &Ctx, c: &TaskRequest) -> Res {
    if c.charged {
        return Ok(());
    }
    if is_schnitzel_bearer(ctx, c.header("authorization").as_deref())? {
        return Ok(());
    }
    let (burst, per_min) = (ctx.policy.rate("public_burst", 30.0), ctx.policy.rate("public_reads_per_minute", 120.0));
    ctx.app.ip_limiter.lock().take(&format!("read:{}", addr_key(ctx, c)), burst, per_min / 60_000.0, ctx.now(), "public-reads")
}

/// Unauthenticated routes outside `public_read` (OAuth start, HMAC-gated internal calls): per-address bucket.
pub fn unauth_call(ctx: &Ctx, c: &TaskRequest, kind: &str) -> Res {
    if c.charged { Ok(()) } else { take_unauth(&ctx.app, &ctx.policy, &ctx.secrets, ctx.now(), c, kind) }
}
fn take_unauth(app: &App, policy: &Policy, secrets: &ApiSecrets, now: i64, c: &TaskRequest, kind: &str) -> Res {
    let per_min = policy.rate(&format!("{kind}_per_minute_per_address"), 60.0);
    let reason = format!("{}-per-address", kind.replace('_', "-"));
    app.ip_limiter.lock().take(&format!("{kind}:{}", addr_key_of(secrets, c.header("x-forwarded-for").as_deref())), per_min, per_min / 60_000.0, now, &reason)
}

// ---- the 15 s cache of public reads (REQ-604) ------------------------------------------------------------------------

pub const CACHE_MS: i64 = 15_000;
const CACHE_MAX: usize = 2_000;
const CACHE_MAX_BYTES: usize = 256 * 1024 * 1024;

const VALID_TASK_KINDS: [&str; 17] = [
    "area-review", "finding-review", "object-review", "reproduce", "refute-attempt", "crosstest-vectors", "crosstest-adapter", "model-section", "proof-recheck",
    "proof-new", "statement-check", "lead-research", "explainer-module", "graph-curation", "triage", "baseline-update", "unsolicited-finding",
];
const VALID_TASK_STATES: [&str; 9] = ["proposed", "open", "backlog", "full", "awaiting-outcome", "done", "stale-baseline", "paused", "retired"];

/// Route path plus only the parameters this route reads, in a fixed order, so ignored query strings share one entry.
pub fn cache_key(c: &TaskRequest) -> String {
    let allowed: &[&str] = match c.path.as_str() {
        "/api/v1/tasks" => &["claimable", "kind", "state", "limit", "cursor"],
        "/api/v1/audit" => &["after", "limit", "object", "op"],
        "/api/v1/misalignments" => &["state"],
        "/api/v1/follow-ups" => &["limit", "offset", "target"],
        "/api/v1/questions" => &["target"],
        _ => &[],
    };
    let parts: Vec<String> = allowed.iter().filter_map(|p| {
        let v = c.query(p)?;
        let v = match (c.path.as_str(), *p) {
            ("/api/v1/tasks", "claimable") => if v == "true" || v == "1" { "1" } else { "0" },
            ("/api/v1/tasks", "kind") if !v.is_empty() && !VALID_TASK_KINDS.contains(&v) => "__none__",
            ("/api/v1/tasks", "state") if !v.is_empty() && !VALID_TASK_STATES.contains(&v) => "__none__",
            _ => v,
        };
        Some(format!("{p}={}", js::encode_uri_component(v)))
    }).collect();
    if parts.is_empty() { c.path.clone() } else { format!("{}?{}", c.path, parts.join("&")) }
}

struct Stored {
    at: i64,
    bytes: usize,
    used: u64,
    status: u16,
    body: Arc<[u8]>,
}

/// Bounded LRU cache with entry count, byte budget, and expired-entry sweeping.
#[derive(Default)]
pub struct SnapshotCache {
    entries: HashMap<String, Stored>,
    order: BTreeMap<u64, String>,
    total: usize,
    uses: u64,
    pruned_at: Option<i64>,
}

impl SnapshotCache {
    fn remove(&mut self, key: &str) -> Option<Stored> {
        let e = self.entries.remove(key)?;
        self.order.remove(&e.used);
        self.total -= e.bytes;
        Some(e)
    }
    fn insert(&mut self, key: &str, mut e: Stored) {
        self.uses += 1;
        e.used = self.uses;
        self.total += e.bytes;
        self.order.insert(self.uses, key.to_owned());
        self.entries.insert(key.to_owned(), e);
    }
    fn prune(&mut self, now: i64) {
        self.pruned_at = Some(now);
        let stale: Vec<String> = self.entries.iter().filter(|(_, e)| now - e.at >= CACHE_MS).map(|(k, _)| k.clone()).collect();
        stale.iter().for_each(|k| drop(self.remove(k)));
    }
    /// The stored reply and how long it stays fresh.
    fn get(&mut self, key: &str, now: i64) -> Option<(u16, Arc<[u8]>, i64)> {
        if !self.entries.is_empty() && self.pruned_at.is_none_or(|at| (now - at).abs() >= 1_000) {
            self.prune(now);
        }
        let e = self.remove(key)?;
        let remaining = CACHE_MS - (now - e.at);
        if remaining <= 0 {
            return None;
        }
        let out = (e.status, e.body.clone(), remaining);
        self.insert(key, e);
        Some(out)
    }
    fn set(&mut self, key: &str, status: u16, body: Arc<[u8]>, now: i64) {
        self.prune(now);
        self.remove(key);
        // Two bytes per character of the key, as the TypeScript counts.
        let bytes = js::len(key) * 2 + body.len();
        if bytes > CACHE_MAX_BYTES {
            return;
        }
        while self.entries.len() >= CACHE_MAX || self.total + bytes > CACHE_MAX_BYTES {
            let Some(oldest) = self.order.values().next().cloned() else { break };
            self.remove(&oldest);
        }
        self.insert(key, Stored { at: now, bytes, used: 0, status, body });
    }
}

/// The answers that are being made, by key.
#[derive(Default)]
struct Flights(Mutex<HashMap<String, Arc<Latch>>>);

struct Landing<'a> {
    flights: &'a Flights,
    key: &'a str,
}
impl Drop for Landing<'_> {
    fn drop(&mut self) {
        if let Some(latch) = self.flights.0.lock().remove(self.key) {
            latch.open();
        }
    }
}

/// For a request that has waited long enough for an answer that others make.
fn still_building() -> ApiError {
    ApiError::new(Category::Unavailable, "still-building").retry(5.0)
}

const SHARED_BODY_MIN_BYTES: usize = 1 << 20;

/// `shareLargeBody`: TypeScript sends a large body as a stream over one shared buffer, with its length in a header. Here every
/// body is shared; the header is what remains.
pub fn share_large_body(r: Reply) -> Reply {
    let n = r.body.len();
    if n < SHARED_BODY_MIN_BYTES { r } else { r.header("content-length", n.to_string()) }
}

/// Public reads are served from a 15 s cache: bounded LRU, stale entries dropped on access.
fn snapshot_cache(ctx: &Ctx, c: &TaskRequest, handler: Handler) -> Res<Reply> {
    if c.path == "/api/v1/leases" && c.query("include_grace") == Some("1") {
        return handler(ctx, c);
    }
    public_read(ctx, c)?;
    // A single-lease read always reflects the latest write; the list and every other public read stay cached (REQ-604).
    if http::is_lease_detail_path(&c.path) {
        return handler(ctx, c);
    }
    if c.path == SNAPSHOT_PATH && ctx.app.snapshots.get().is_some() {
        let body = |s: &BuiltSnapshot| Ok(snapshot_service::reply(s, c.header("accept-encoding").as_deref(), ctx.now()));
        let mut waited = c.charged;
        loop {
            match SnapshotService::look(&ctx.app, waited) {
                Look::Body(s) => return body(&s),
                Look::Building(_, good) if ctx.waited_out => return good.map_or_else(|| Err(still_building().into()), |s| body(&s)),
                // A build takes one of the connections, perhaps this one.
                Look::Building(latch, _) => ctx.wait_for(latch)?,
                // No build and nothing to serve: build it here, as without the service.
                Look::Failed => break,
            }
            waited = true;
        }
    }
    let key = cache_key(c);
    let reply = |status, body: Arc<[u8]>, age: i64| share_large_body(Reply {
        status, headers: vec![("content-type".into(), "application/json".into()), ("cache-control".into(), format!("public, max-age={age}"))], body, encoded: false,
    });
    let hit = || ctx.app.cache.lock().get(&key, ctx.now()).map(|(status, body, remaining)| reply(status, body, remaining.div_euclid(1000)));
    if let Some(r) = hit() {
        return Ok(r);
    }
    // `inFlightSnapshots`: one request makes the answer and the others wait for it, without the database. Each answer would take
    // the time and memory of the first again, and the largest has more than 100 MB.
    let flights = ctx.app.state.get(Flights::default);
    loop {
        let latch = match flights.0.lock().entry(key.clone()) {
            Entry::Occupied(flight) => flight.get().clone(),
            Entry::Vacant(none) => { none.insert(Arc::default()); break }
        };
        if ctx.waited_out {
            return Err(still_building().into());
        }
        ctx.wait_for(latch)?;
        if let Some(r) = hit() {
            return Ok(r);
        }
    }
    let _landing = Landing { flights: &flights, key: &key };
    if let Some(r) = hit() {
        return Ok(r);
    }
    let r = handler(ctx, c)?;
    // Cache only the encoded JSON, never the per-request headers.
    if !r.encoded {
        return Ok(r);
    }
    ctx.app.cache.lock().set(&key, r.status, r.body.clone(), ctx.now());
    Ok(reply(r.status, r.body, CACHE_MS / 1000))
}

/// `/healthz` probes one address may make: a health checker asks a few times a minute.
const HEALTHZ_BURST: f64 = 20.0;
const HEALTHZ_PER_MINUTE: f64 = 60.0;

/// Whether a `/healthz` probe from this address is within its rate. A probe with no `X-Forwarded-For` did not come through
/// the CDN (the host's own check) and is never limited.
/// Needs no connection: a probe above its rate must not wait for one.
pub fn healthz_allowed(app: &App, forwarded_for: Option<&str>) -> bool {
    let Some(xff) = forwarded_for.filter(|x| !x.is_empty()) else { return true };
    let key = format!("healthz:{}", addr_key_of(&app.secrets.read(), Some(xff)));
    app.ip_limiter.lock().take(&key, HEALTHZ_BURST, HEALTHZ_PER_MINUTE / MIN as f64, app.host.now(), "healthz").is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(normalize_addr("203.0.113.7"), "203.0.113.7");
        assert_eq!(normalize_addr("[2001:DB8::1]"), "2001:0db8:0000:0000::/64");
        assert_eq!(normalize_addr("::ffff:10.0.0.1"), "10.0.0.1");
        assert_eq!(normalize_addr("fe80::1%eth0"), "fe80:0000:0000:0000::/64");
        assert_eq!(normalize_addr("1:2:3:4:5:6:7:8"), "0001:0002:0003:0004::/64");
    }

    #[test]
    fn matching() {
        let at = |m: &str, p: &str| find(m, &http::routing_path(p), |_| true).map(|x| (x.route.path, x.params.into_iter().map(|p| p.1).collect::<Vec<_>>()));
        let one = |p, v: &str| Some((p, vec![v.to_owned()]));
        assert_eq!(at("GET", "/api/v1/tasks/map"), Some(("/api/v1/tasks/map", vec![])));
        assert_eq!(at("GET", "/api/v1/tasks/x"), one("/api/v1/tasks/:id", "x"));
        assert_eq!(at("GET", "/api/v1/%6de"), Some(("/api/v1/me", vec![])));
        assert_eq!(at("GET", "/api/v1/implementer/subjects/a%2Fb"), one("/api/v1/implementer/subjects/:id", "a/b"));
        assert_eq!(at("GET", "/api/v1/implementer/subjects/a%252Fb"), one("/api/v1/implementer/subjects/:id", "a%2Fb"));
        assert_eq!(at("GET", "/api/v1/implementer/subjects/%ZZ"), one("/api/v1/implementer/subjects/:id", "%ZZ"));
        assert_eq!(at("GET", "/api/v1/status/"), None);
        assert_eq!(at("GET", "/api/v1/Status"), None);
        assert_eq!(at("DELETE", "/auth/sessions/current"), one("/auth/sessions/:id", "current"));
    }

    /// Twenty requests for one answer at once, and again after it is too old.
    #[test]
    fn one_request_makes_the_answer() {
        use crate::{checker::loader, context::{ApiConfig, ApiSecrets, CallError, Content, DiskLoader, Flags, Host, Outbound}, db::{open_db, open_reader}};
        use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering::SeqCst};
        static MADE: AtomicUsize = AtomicUsize::new(0);
        static NOW: AtomicI64 = AtomicI64::new(1_797_300_000_000);
        struct Nothing;
        impl Host for Nothing {
            fn now(&self) -> i64 { NOW.load(SeqCst) }
            fn random(&self) -> f64 { 0.0 }
            fn random_bytes(&self, n: usize) -> Vec<u8> { vec![0; n] }
        }
        impl Outbound for Nothing {
            fn call(&self, _: &str, _: &str, _: &[serde_json::Value]) -> Result<serde_json::Value, CallError> { unreachable!() }
        }
        fn slow(_: &Ctx, _: &TaskRequest) -> Res<Reply> {
            std::thread::sleep(std::time::Duration::from_millis(100));
            Ok(Reply::json(200, &serde_json::json!({ "made": MADE.fetch_add(1, SeqCst) })))
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let content = Content { policy: loader::load_policy(root).unwrap().into(), governance: loader::load_governance(root).unwrap().into(), repo: None, repo_root: "".into() };
        let app = Arc::new(App::new(Box::new(Nothing), Box::new(Nothing), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets::default(), Flags::default(), content));
        let file = std::env::temp_dir().join(format!("shrincs-flights-{}", std::process::id()));
        let _writer = open_db(Some(&file)).unwrap();
        let readers = [open_reader(&file).unwrap(), open_reader(&file).unwrap()];
        for round in 0..2 {
            std::thread::scope(|s| for n in 0..20 {
                let (app, reader) = (&app, &readers[n % 2]);
                s.spawn(move || {
                    let raw = RawRequest { method: "GET".into(), path: "/api/v1/status".into(), query: String::new(), headers: vec![("x-forwarded-for".into(), format!("10.0.{round}.{n}"))], body: vec![] };
                    let c = TaskRequest { path: raw.path.clone(), raw, query: vec![], request_id: String::new(), params: vec![], charged: false };
                    let r = snapshot_cache(&app.ctx(Db::hold_reader(reader)), &c, slow).unwrap();
                    assert_eq!(*r.body, *format!("{{\"made\":{round}}}").as_bytes());
                });
            });
            assert_eq!((MADE.load(SeqCst), app.state.get(Flights::default).0.lock().len()), (round + 1, 0));
            NOW.fetch_add(CACHE_MS, SeqCst);
        }
        // In the server, whoever waits for the answer of another lets go of its reader.
        app.state.get(Flights::default).0.lock().insert("/api/v1/status".into(), Arc::default());
        let raw = RawRequest { method: "GET".into(), path: "/api/v1/status".into(), query: String::new(), headers: vec![("x-forwarded-for".into(), "10.0.9.9".into())], body: vec![] };
        let Ok(call) = app.begin(app.route("GET", "/api/v1/status"), raw) else { panic!("a route") };
        assert!(matches!(app.read(call, false, Db::hold_reader(&readers[0])), Err(Stopped::Wait(..))) && !readers[0].is_locked());
        for end in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{end}", file.display())); }
    }

    /// Two routes of one method and path would hide each other.
    #[test]
    fn no_duplicates() {
        let mut seen = std::collections::HashSet::new();
        assert!(routes().all(|r| seen.insert((r.method, r.path))));
    }
}
