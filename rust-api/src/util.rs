//! Errors, hashing and small helpers. Mirrors api/src/util.ts.
use crate::js;
pub use crate::js::{DAY, HOUR, MIN, Ms, iso, utc_day};
use hmac::{Hmac, Mac};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// A JSON object.
pub type Object = Map<String, Value>;

/// Error categories exactly as 01 §6.3.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Unauthenticated, NotEligible, NoWork, SlotTaken, TaskNotOpen, LimitReached, AttentionRequired, Paused, InvalidInput,
    IdempotencyConflict, RateLimited, Unavailable,
}

impl Category {
    const ALL: [(Category, &str, u16); 12] = [
        (Category::Unauthenticated, "unauthenticated", 401), (Category::NotEligible, "not-eligible", 403), (Category::NoWork, "no-work", 404),
        (Category::SlotTaken, "slot-taken", 409), (Category::TaskNotOpen, "task-not-open", 409), (Category::LimitReached, "limit-reached", 403),
        (Category::AttentionRequired, "attention-required", 409), (Category::Paused, "paused", 503), (Category::InvalidInput, "invalid-input", 400),
        (Category::IdempotencyConflict, "idempotency-conflict", 409), (Category::RateLimited, "rate-limited", 429), (Category::Unavailable, "unavailable", 503),
    ];
    fn entry(self) -> &'static (Category, &'static str, u16) {
        Self::ALL.iter().find(|e| e.0 == self).unwrap()
    }
    pub fn text(self) -> &'static str {
        self.entry().1
    }
    /// HTTP status per category (ADR 4001).
    pub fn status(self) -> u16 {
        self.entry().2
    }
    pub fn parse(s: &str) -> Option<Category> {
        Self::ALL.iter().find(|e| e.1 == s).map(|e| e.0)
    }
}

/// A refusal the client sees.
#[derive(Clone, Debug)]
pub struct ApiError {
    pub category: Category,
    pub reason: Option<String>,
    pub retry_after: Option<f64>,
    pub status: u16,
    pub alternatives: Vec<Value>,
}

impl ApiError {
    pub fn new(category: Category, reason: impl Into<String>) -> ApiError {
        ApiError { reason: Some(reason.into()), ..ApiError::bare(category) }
    }
    /// Without a reason.
    pub fn bare(category: Category) -> ApiError {
        ApiError { category, reason: None, retry_after: None, status: category.status(), alternatives: vec![] }
    }
    pub fn retry(mut self, seconds: f64) -> ApiError {
        self.retry_after = Some(seconds);
        self
    }
    pub fn status(mut self, status: u16) -> ApiError {
        self.status = status;
        self
    }
    pub fn with_alternatives(mut self, alternatives: Vec<Value>) -> ApiError {
        self.alternatives = alternatives;
        self
    }
    /// `error.message`.
    pub fn message(&self) -> String {
        self.reason.as_ref().map_or(self.category.text().to_owned(), |r| format!("{}: {r}", self.category.text()))
    }
    pub fn to_json(&self) -> Value {
        let mut out = Object::new();
        out.insert("error".into(), self.category.text().into());
        if let Some(r) = &self.reason { out.insert("reason".into(), r.as_str().into()); }
        if let Some(s) = self.retry_after { out.insert("retry_after".into(), js::num(s)); }
        if !self.alternatives.is_empty() { out.insert("alternatives".into(), self.alternatives.clone().into()); }
        out.into()
    }
}

/// Why a handler stopped. `?` passes all three on. Code that mirrors `catch (e) { if (e instanceof ApiError) ... }`
/// must match `Error::Api` only, so that the other two always reach the client.
#[derive(Clone, Debug)]
pub enum Error {
    Api(Box<ApiError>),
    /// Anything else TypeScript would throw: the client sees `unavailable: internal-error`, the log sees the text.
    Internal(String),
    /// Not ported yet: 501.
    NotPorted(&'static str),
}
pub type Res<T = ()> = Result<T, Error>;

impl From<ApiError> for Error {
    fn from(e: ApiError) -> Error {
        Error::Api(Box::new(e))
    }
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Error {
        Error::Internal(format!("sqlite: {e}"))
    }
}
/// `throw new ApiError(category, reason)`.
pub fn fail<T>(category: Category, reason: impl Into<String>) -> Res<T> {
    Err(ApiError::new(category, reason).into())
}
pub fn invalid<T>(reason: impl Into<String>) -> Res<T> {
    fail(Category::InvalidInput, reason)
}
pub fn not_found(what: &str) -> Error {
    ApiError::new(Category::InvalidInput, format!("not-found: {what}")).status(404).into()
}
/// Marks a function or branch that is not ported. Name the TypeScript function.
pub fn not_ported<T>(what: &'static str) -> Res<T> {
    Err(Error::NotPorted(what))
}

pub fn hex(b: &[u8]) -> String {
    b.iter().fold(String::with_capacity(b.len() * 2), |mut s, x| {
        s.push(char::from_digit(u32::from(x >> 4), 16).unwrap());
        s.push(char::from_digit(u32::from(x & 15), 16).unwrap());
        s
    })
}
pub fn sha256(s: impl js::Utf8) -> String {
    hex(&Sha256::digest(s.utf8()))
}
pub fn hmac_hex(key: &str, s: impl js::Utf8) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(&js::Utf8::utf8(key)).unwrap();
    mac.update(&s.utf8());
    hex(&mac.finalize().into_bytes())
}
pub fn base64url(b: &[u8]) -> String {
    base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, b)
}
/// Constant-time comparison: `timingSafeEqual`. Not a loop of our own, which the compiler may turn into one that ends early.
pub fn safe_equal(a: &str, b: &str) -> bool {
    let (a, b) = (js::to_utf8(a), js::to_utf8(b));
    a.as_bytes().ct_eq(b.as_bytes()).into()
}

pub fn format_id(prefix: &str, n: i64) -> String {
    format!("{prefix}-{n:06}")
}
/// `^[A-Z]+-(\d{6,})$`
pub fn parse_id_number(id: &str) -> Option<i64> {
    let (p, n) = id.split_once('-')?;
    (!p.is_empty() && p.bytes().all(|b| b.is_ascii_uppercase()) && n.len() >= 6 && n.bytes().all(|b| b.is_ascii_digit())).then(|| n.parse().ok()).flatten()
}

/// Stable JSON (sorted keys) for hashing.
pub fn canonical(v: &Value) -> String {
    fn put(v: &Value, out: &mut String) {
        match v {
            Value::Array(a) => {
                out.push('[');
                for (i, x) in a.iter().enumerate() {
                    if i > 0 { out.push(',') }
                    put(x, out);
                }
                out.push(']');
            }
            Value::Object(o) => {
                let mut keys: Vec<&String> = o.keys().collect();
                keys.sort_by(|a, b| js::cmp(a, b));
                out.push('{');
                for (i, k) in keys.into_iter().enumerate() {
                    if i > 0 { out.push(',') }
                    js::quote(k, out);
                    out.push(':');
                    put(&o[k], out);
                }
                out.push('}');
            }
            _ => js::write(v, out),
        }
    }
    let mut out = String::with_capacity(256);
    put(v, &mut out);
    out
}

/// `parseJson(s, fallback)`: the fallback (null here) for an absent, empty or malformed text.
pub fn parse_json(s: Option<&str>) -> Value {
    s.filter(|s| !s.is_empty()).and_then(js::parse).unwrap_or(Value::Null)
}
/// `parseJson(s, fallback)` where a stored `null` is not the fallback.
pub fn parse_json_or(s: &str, fallback: Value) -> Value {
    Some(s).filter(|s| !s.is_empty()).and_then(js::parse).unwrap_or(fallback)
}
/// `parseJson(s, {})`, for callers that only look keys up.
pub fn parse_object(s: &str) -> Object {
    match parse_json(Some(s)) { Value::Object(o) => o, _ => Object::new() }
}

/// `TIER_RANK[t] ?? 0`.
pub fn tier_rank(t: &str) -> i64 {
    ["T0", "T1", "T2", "T3", "T4", "T5"].iter().position(|x| *x == t).unwrap_or(0) as i64
}
/// `SEV_RANK[s] ?? 0`.
pub fn sev_rank(s: &str) -> i64 {
    ["informational", "low", "medium", "high", "critical"].iter().position(|x| *x == s).unwrap_or(0) as i64
}

/// The strings of an array, when the value is an array of strings only.
pub fn string_array(v: Option<&Value>) -> Option<Vec<String>> {
    v?.as_array()?.iter().map(|x| x.as_str().map(str::to_owned)).collect()
}
/// `Array.isArray(v) ? v.filter((x) => typeof x === "string") : []`.
pub fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}
/// `Array.isArray(v) ? v.filter((x) => typeof x === "number") : []`, for whole numbers such as person IDs.
pub fn numbers(v: Option<&Value>) -> Vec<i64> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default()
}

/// One request field that has more than one accepted name (the API's own name and the name protocol.txt gives).
/// Returns the value sent, or None when none of the names is present (null counts as absent). When several
/// names are sent with different values the request is refused instead of one being picked silently.
pub fn aliased<'a>(body: &'a Object, names: &[&str]) -> Res<Option<&'a Value>> {
    let mut sent = names.iter().filter_map(|n| body.get(*n).filter(|v| !v.is_null()).map(|v| (*n, v)));
    let Some((first, value)) = sent.next() else { return Ok(None) };
    let text = canonical(value);
    match sent.find(|(_, v)| canonical(v) != text) {
        Some((other, _)) => invalid(format!("{first} and {other} are the same field and were sent with different values; send one")),
        None => Ok(Some(value)),
    }
}

/// Release reason of a lease the holder gave up because their model refused the work (ADR 0043).
pub const GUARDRAIL_REASON: &str = "guardrail";

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonical_text() {
        assert_eq!(canonical(&json!({ "b": [1.0, { "z": null, "a": "é" }], "a": 0.5 })), r#"{"a":0.5,"b":[1,{"a":"é","z":null}]}"#);
    }

    #[test]
    fn aliases() {
        let body = json!({ "a": null, "b": 1, "c": 1, "d": 2 });
        let o = body.as_object().unwrap();
        assert_eq!(aliased(o, &["a", "b", "c"]).unwrap(), Some(&json!(1)));
        assert!(aliased(o, &["b", "d"]).is_err() && aliased(o, &["a"]).unwrap().is_none());
    }

    #[test]
    fn hashes() {
        assert_eq!(sha256("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!((parse_id_number("TASK-000012"), parse_id_number("TASK-12")), (Some(12), None));
    }
}
