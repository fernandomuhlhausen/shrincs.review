//! Requests and replies, without a server: the replay and axum both use these. Mirrors api/src/http-boundary.ts.
use crate::{js, util::{ApiError, Category, Error, Object, Res, invalid}};
use serde_json::{Value, json};
use std::{cell::RefCell, sync::LazyLock};

pub const PUBLIC_BODY_LIMIT: usize = 64 * 1024;
pub const INTERNAL_BODY_LIMIT: usize = 512 * 1024;

/// A request as it arrives.
pub struct RawRequest {
    pub method: String,
    /// The path as sent, still percent-encoded, and the query without its "?".
    pub path: String,
    pub query: String,
    /// Names in lower case.
    pub headers: Vec<(String, String)>,
    /// The server may stop reading after INTERNAL_BODY_LIMIT + 1 bytes: every limit is at or below that.
    pub body: Vec<u8>,
}

/// Request metadata shared by the rate limiter, cache and authenticated handlers.
pub struct TaskRequest {
    pub raw: RawRequest,
    /// The decoded path: for cache and idempotency keys, never for routing.
    pub path: String,
    pub query: Vec<(String, String)>,
    pub request_id: String,
    /// Path parameters, decoded, in the order of the pattern.
    pub params: Vec<(&'static str, String)>,
    /// The limits of its route are charged: before its body was read, or before it started over elsewhere.
    pub charged: bool,
}

impl RawRequest {
    /// As `Headers.get`: all headers of that name together.
    pub fn header(&self, name: &str) -> Option<String> {
        let all: Vec<&str> = self.headers.iter().filter(|(k, _)| k == name).map(|(_, v)| v.as_str()).collect();
        (!all.is_empty()).then(|| all.join(if name == "cookie" { "; " } else { ", " }))
    }
    pub fn has(&self, name: &str) -> bool {
        self.headers.iter().any(|(k, _)| k == name)
    }
}

impl TaskRequest {
    /// `c.headers[name]`; repeated headers are joined as `Headers.get` does.
    pub fn header(&self, name: &str) -> Option<String> {
        self.raw.header(name)
    }
    /// `c.query.get(name)`: the first value.
    pub fn query(&self, name: &str) -> Option<&str> {
        self.query.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
    /// `c.query.getAll(name)`.
    pub fn query_all(&self, name: &str) -> impl Iterator<Item = &str> {
        self.query.iter().filter(move |(k, _)| k == name).map(|(_, v)| v.as_str())
    }
    /// A path parameter. Its absence is a mistake in the route table.
    pub fn param(&self, name: &str) -> &str {
        self.params.iter().find(|(k, _)| *k == name).map(|(_, v)| v.as_str()).expect("path parameter")
    }
    /// `rawPathWithQuery`, which the HMAC of internal calls covers.
    pub fn raw_path_with_query(&self) -> String {
        if self.raw.query.is_empty() { self.raw.path.clone() } else { format!("{}?{}", self.raw.path, self.raw.query) }
    }
}

#[derive(Clone)]
pub struct Reply {
    pub status: u16,
    /// Names in lower case. `set-cookie` may repeat.
    pub headers: Vec<(String, String)>,
    pub body: std::sync::Arc<[u8]>,
    /// Encoded by the TypeScript framework rather than by our code: such a body is sent with Content-Length, and the
    /// 15 s cache stores it. `json` makes these, `json_reply` does not.
    pub encoded: bool,
}

impl Reply {
    pub fn new(status: u16, content_type: &str, body: impl js::Utf8) -> Reply {
        let r = Reply { status, headers: vec![], body: body.into_utf8().into(), encoded: false };
        if content_type.is_empty() { r } else { r.header("content-type", content_type) }
    }
    /// `jsonReply(body)`: no implicit Content-Length or charset. Never stored by the 15 s cache.
    pub fn json_reply(body: &Value) -> Reply {
        Reply::new(200, "application/json", js::stringify(body))
    }
    /// `HttpServerResponse.jsonUnsafe(body)`, `publicProjectionJson(endpoint, body)` and values an HttpApi handler
    /// returns or fails with. Use this one for the cached public reads.
    pub fn json(status: u16, body: &Value) -> Reply {
        Reply { encoded: true, ..Reply::new(status, "application/json", js::stringify(body)) }
    }
    /// Sets a header, replacing any earlier value.
    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Reply {
        self.headers.retain(|(k, _)| k != name);
        self.headers.push((name.to_owned(), value.into()));
        self
    }
    pub fn append(mut self, name: &'static str, value: impl Into<String>) -> Reply {
        self.headers.push((name.to_owned(), value.into()));
        self
    }
}

pub fn error_response(e: &ApiError) -> Reply {
    let r = Reply::new(e.status, "application/json", js::stringify(&e.to_json()));
    match e.retry_after { Some(s) => r.header("retry-after", js::number_text(s)), None => r }
}

/// What the client sees of a failure.
pub fn failure(e: Error, c: &TaskRequest) -> Reply {
    match e {
        Error::Api(e) => error_response(&e),
        Error::Internal(text) => {
            if let Some(line) = failure_line("failure", &text, Some(&c.request_id)) {
                eprintln!("{line}");
            }
            error_response(&internal())
        }
        Error::NotPorted(what) => Reply::new(501, "application/json", js::stringify(&json!({ "error": "not-ported", "reason": what }))).header("x-not-ported", what),
    }
}

thread_local! {
    /// The request that this thread answers: its ID, and the method and path of its route.
    static CURRENT: RefCell<Option<(String, &'static str, &'static str)>> = const { RefCell::new(None) };
}
/// While it lives, failures on this thread are logged with the request.
pub struct Current;
impl Current {
    pub fn new(c: &TaskRequest, method: &'static str, route: &'static str) -> Current {
        CURRENT.set(Some((c.request_id.clone(), method, route)));
        Current
    }
}
impl Drop for Current {
    fn drop(&mut self) {
        CURRENT.set(None);
    }
}

/// `errorIdentity`: what kind of failure it was, and its code. Never its text: that can hold stored data, parameters or an answer from
/// outside.
fn identity(text: &str) -> (&'static str, Option<&'static str>) {
    if let Some(text) = text.strip_prefix("sqlite: ") {
        const CODES: [(&str, &str); 10] = [
            ("database is locked", "SQLITE_BUSY"), ("database table is locked", "SQLITE_LOCKED"), ("database or disk is full", "SQLITE_FULL"), ("disk I/O error", "SQLITE_IOERR"),
            ("database disk image is malformed", "SQLITE_CORRUPT"), ("file is not a database", "SQLITE_NOTADB"), ("attempt to write a readonly database", "SQLITE_READONLY"),
            ("unable to open database file", "SQLITE_CANTOPEN"), ("cannot commit", "SQLITE_ERROR"), ("no such", "SQLITE_ERROR"),
        ];
        let code = CODES.iter().find(|(start, _)| text.starts_with(start)).map(|c| c.1);
        return ("SqliteError", code.or_else(|| text.contains("constraint failed").then_some("SQLITE_CONSTRAINT")));
    }
    let kinds = [("outbound answer", "DecodeError"), ("export: ", "FileError"), ("gzip: ", "FileError"), ("command panicked", "Panic")];
    (kinds.iter().find(|(start, _)| text.starts_with(start)).map_or("InternalError", |k| k.1), None)
}

/// The line of a failure. None for one that is none: the request goes on elsewhere.
fn failure_line(source: &str, text: &str, request: Option<&str>) -> Option<String> {
    if text == WAITS || (TRYING.get() && text.contains("attempt to write a readonly database")) {
        return None;
    }
    let (kind, code) = identity(text);
    let mut line = Object::new();
    let (id, method, route) = CURRENT.with_borrow(|c| c.as_ref().map_or((None, None, None), |c| (Some(c.0.clone()), Some(c.1), Some(c.2))));
    for (k, v) in [("requestId", id.as_deref().or(request)), ("source", Some(source)), ("method", method), ("route", route)] {
        if let Some(v) = v {
            line.insert(k.into(), v.into());
        }
    }
    line.insert("error".into(), kind.into());
    if let Some(code) = code {
        line.insert("code".into(), code.into());
    }
    Some(format!("http.unexpected_failure {}", js::stringify(&line.into())))
}
pub fn log_failure(source: &str, text: &str) {
    if let Some(line) = failure_line(source, text, None) {
        eprintln!("{line}");
    }
}
/// The error of a handler that waits outside (`Ctx::wait_for`).
pub const WAITS: &str = "waits outside";

fn internal() -> ApiError {
    ApiError::new(Category::Unavailable, "internal-error")
}

thread_local! {
    /// This thread answers a request that starts over on the writer when it tries to write (`Lane::Try`): that failure is none.
    static TRYING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
pub struct Trying;
impl Trying {
    pub fn new() -> Trying {
        TRYING.set(true);
        Trying
    }
}
impl Drop for Trying {
    fn drop(&mut self) {
        TRYING.set(false);
    }
}

/// `attemptSync`: inside it, an unexpected error has already become `unavailable: internal-error`. Use it where the
/// TypeScript looks at the `ApiError` of a step (the mutation runner, MCP).
pub fn attempt<T>(r: Res<T>) -> Res<T> {
    r.map_err(|e| match e {
        Error::Internal(text) => {
            log_failure("sync", &text);
            internal().into()
        }
        e => e,
    })
}

/// The exact text for HMAC and idempotency, including whitespace and key order.
pub fn read_body(c: &TaskRequest, limit: usize) -> Res<String> {
    let too_large = || ApiError::new(Category::InvalidInput, format!("body larger than {limit} bytes")).status(413);
    if js::to_number(&c.header("content-length").unwrap_or_default()) > limit as f64 || c.raw.body.len() > limit {
        return Err(too_large().into());
    }
    let text = String::from_utf8_lossy(&c.raw.body);
    // TextDecoder drops a byte order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    // Invalid UTF-8 can expand to three-byte replacement characters.
    if text.len() > limit { Err(too_large().into()) } else { Ok(js::from_utf8(text.as_bytes()).into_owned()) }
}

/// Blank bodies mean {}; preserve unknown keys for alias conflicts and domain diagnostics.
pub fn parse_json_object(text: &str) -> Res<Object> {
    if js::trim(text).is_empty() {
        return Ok(Object::new());
    }
    match js::parse(text) { Some(Value::Object(o)) => Ok(o), _ => invalid("body must be a JSON object") }
}

/// True for the public single-lease detail path (`GET /api/v1/leases/:id`), which bypasses the snapshot cache.
pub fn is_lease_detail_path(path: &str) -> bool {
    path.strip_prefix("/api/v1/leases/").is_some_and(|id| !id.is_empty() && !id.contains('/'))
}

/// Headers of every reply, by path.
pub fn response_headers(c: &TaskRequest, reply: Reply) -> Reply {
    let path = c.path.as_str();
    let private = ["/api/v1/auth", "/auth", "/internal", "/api/v1/missions/graveyard"].iter().any(|p| path.starts_with(p))
        || (path == "/api/v1/leases" && c.query("include_grace") == Some("1"))
        || (c.raw.method == "GET" && is_lease_detail_path(path));
    let mut r = reply.header("x-request-id", c.request_id.as_str()).header("x-content-type-options", "nosniff");
    if private || path.starts_with("/api/v1/me") || path.starts_with("/api/v1/admin") {
        r = r.header("cache-control", "no-store").header("x-frame-options", "DENY").header("referrer-policy", "no-referrer");
    }
    if c.raw.method != "GET" || private {
        r = r.header("x-robots-tag", "noindex, nofollow"); // REQ-605
    }
    r
}

/// Runs of `%XX`, or a lone `%`, with what lies between them: `(is_escape, text)`.
fn runs(path: &str) -> impl Iterator<Item = (bool, &str)> {
    static RUN: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?:%[0-9A-Fa-f]{2})+|%").unwrap());
    let mut last = 0;
    let mut out = vec![];
    for m in RUN.find_iter(path) {
        out.push((false, &path[last..m.start()]));
        out.push((true, m.as_str()));
        last = m.end();
    }
    out.push((false, &path[last..]));
    out.into_iter().filter(|(_, s)| !s.is_empty())
}

/// Preserve literal malformed escapes in parameter values instead of rejecting the whole route.
pub fn routing_path(path: &str) -> String {
    if js::decode_uri(path).is_some() {
        return path.to_owned();
    }
    runs(path).map(|(esc, s)| if esc && js::decode_uri(s).is_none() { s.replace('%', "%25") } else { s.to_owned() }).collect()
}

/// Keep encoded separators and percent signs intact in cache and idempotency keys.
pub fn request_path(path: &str) -> String {
    if !path.contains('%') {
        return path.to_owned();
    }
    let mut parts: Vec<String> = vec![];
    let mut bare: Vec<(usize, usize)> = vec![];
    let mut length = 0;
    for (esc, s) in runs(path) {
        let text = if s == "%" {
            bare.push((parts.len(), length));
            s.to_owned()
        } else if esc {
            js::decode_uri(&s.replace("%25", "%2525")).unwrap_or_else(|| s.replace('%', "%25"))
        } else {
            s.to_owned()
        };
        length += text.len();
        parts.push(text);
    }
    // Escape any bare '%' that synthesizes a %XX escape with adjacent decoded text without re-merging runs.
    let decoded = parts.concat();
    for (index, offset) in bare {
        if decoded.as_bytes().get(offset + 1..offset + 3).is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit)) {
            parts[index] = "%25".to_owned();
        }
    }
    parts.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// api/test/http-diagnostics.test.ts: the kind and code of a failure with the request, never its text.
    #[test]
    fn failures_in_the_log() {
        let c = TaskRequest { raw: RawRequest { method: "POST".into(), path: "/x/private".into(), query: "private".into(), headers: vec![], body: b"private".into() }, path: "/x/private".into(), query: vec![], request_id: "req_1".into(), params: vec![], charged: false };
        for (text, want) in [
            ("sqlite: database is locked private", r#""error":"SqliteError","code":"SQLITE_BUSY""#), ("sqlite: UNIQUE constraint failed: private", r#""error":"SqliteError","code":"SQLITE_CONSTRAINT""#),
            ("sqlite: Invalid column type Text at index: 0, name: private", r#""error":"SqliteError""#), ("outbound answer: invalid type: string \"private\"", r#""error":"DecodeError""#),
            ("private: RangeError", r#""error":"InternalError""#),
        ] {
            let current = Current::new(&c, "POST", "/x/:id");
            assert_eq!(failure_line("sync", text, None).unwrap(), format!(r#"http.unexpected_failure {{"requestId":"req_1","source":"sync","method":"POST","route":"/x/:id",{want}}}"#));
            drop(current);
            assert_eq!(failure_line("failure", text, Some("req_2")).unwrap(), format!(r#"http.unexpected_failure {{"requestId":"req_2","source":"failure",{want}}}"#));
        }
        assert!(failure_line("sync", WAITS, None).is_none());
        let trying = Trying::new();
        assert!(failure_line("sync", "sqlite: attempt to write a readonly database", None).is_none());
        drop(trying);
        assert!(failure_line("sync", "sqlite: attempt to write a readonly database", None).is_some());
    }

    #[test]
    fn paths() {
        assert_eq!(request_path("/%61uth/a%2Fb%25"), "/auth/a%2Fb%25");
        assert_eq!(request_path("/Q%%32%331"), "/Q%25231");
        assert_eq!(request_path("/Q%c0x"), "/Q%25c0x");
        assert_eq!(routing_path("/a%41/%ZZ"), "/a%41/%25ZZ");
        assert_eq!(routing_path("/a%41"), "/a%41");
    }
}
