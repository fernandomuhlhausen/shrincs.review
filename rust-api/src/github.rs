//! GitHub access goes only through these calls (sign-in App 0: device flow + web flow, no repo permissions).
//! Mirrors api/src/github.ts: first the calls, then the client behind them, `HttpGitHubClient`.
use crate::{
    context::{CallError, Ctx}, http_client::{Base, Fault, Http, read_json, send, within}, issuefiler::ReadCredential, js::{self, Ms}, util::{ApiError, Category, Object, Res},
};
use reqwest::{Method, header};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

/// GitHub device flow interval and expiry are in seconds.
#[derive(Deserialize)]
pub struct DeviceFlowStart {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub interval: i64,
    pub expires_in: i64,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum DeviceFlowPoll {
    Pending,
    SlowDown { interval: i64 },
    Denied,
    Expired,
    Ok { token: String },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Viewer {
    pub database_id: i64,
    pub login: String,
    /// ISO
    pub created_at: String,
    /// Public contribution counts (commits, PRs, issues, reviews) keyed by calendar month "YYYY-MM". Stored and shown as
    /// tier inputs; since tiers-3 they do not gate entry (only the account age does, policy/tiers.yaml `entry_bar`).
    pub contributions_by_month: Object,
}

pub fn start_device_flow(ctx: &Ctx) -> Res<DeviceFlowStart> {
    Ctx::decode(ctx.call("github", "startDeviceFlow", &[])?)
}
pub fn poll_device_flow(ctx: &Ctx, device_code: &str) -> Res<DeviceFlowPoll> {
    Ctx::decode(ctx.call("github", "pollDeviceFlow", &[device_code.into()])?)
}
/// Browser web flow (maintainers, badge confirmations): authorize URL for a given state value.
pub fn web_authorize_url(ctx: &Ctx, state: &str) -> Res<String> {
    Ctx::decode(ctx.call("github", "webAuthorizeUrl", &[state.into()])?)
}
/// The user token, or None when GitHub refuses the code.
pub fn exchange_web_code(ctx: &Ctx, code: &str) -> Res<Option<String>> {
    let v = ctx.call("github", "exchangeWebCode", &[code.into()])?;
    Ok(v.get("token").and_then(Value::as_str).map(str::to_owned))
}
/// GraphQL viewer query with contributionsCollection over the given window. The token is discarded after.
pub fn fetch_viewer(ctx: &Ctx, token: &str, from: Ms, to: Ms) -> Res<Viewer> {
    Ctx::decode(ctx.call("github", "fetchViewer", &[token.into(), json!(js::iso(from)), json!(js::iso(to))])?)
}
/// Public data for a known login (Recheck tier), with a server-side read credential and no user token (ADR 4004).
pub fn fetch_user(ctx: &Ctx, login: &str, from: Ms, to: Ms) -> Res<Viewer> {
    Ctx::decode(ctx.call("github", "fetchUser", &[login.into(), json!(js::iso(from)), json!(js::iso(to))])?)
}

// ---- the client -----------------------------------------------------------------------------------------------------------------

pub const GITHUB_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy)]
enum Operation {
    DeviceStart,
    DevicePoll,
    OauthExchange,
    Graphql,
}
impl Operation {
    fn name(self) -> &'static str {
        match self { Operation::DeviceStart => "device-start", Operation::DevicePoll => "device-poll", Operation::OauthExchange => "oauth-exchange", Operation::Graphql => "graphql" }
    }
    /// `github-<operation>-<reason>`: only safe diagnostics, never a request, token or answer.
    fn failed(self, reason: impl std::fmt::Display) -> ApiError {
        ApiError::new(Category::Unavailable, format!("github-{}-{reason}", self.name()))
    }
}

/// GitHub of sign-in App 0. One deadline covers the request and its body.
pub struct HttpGitHubClient {
    pub http: Http,
    /// https://github.com
    pub web: Base,
    /// https://api.github.com
    pub api: Base,
    pub client_id: String,
    pub client_secret: String,
    pub callback_url: String,
    /// For public reads by login (Recheck tier): in production a short-lived installation token (ADR 4004 amendment).
    pub app_token: Option<ReadCredential>,
    pub timeout: Duration,
}

/// `NonEmptyString`, trimmed. `Err` when the field is there with any other value.
fn oauth_value(o: &Object, key: &str) -> Result<Option<String>, ()> {
    match o.get(key) {
        None => Ok(None),
        Some(Value::String(s)) if !s.is_empty() && js::trim(s) == s => Ok(Some(s.clone())),
        Some(_) => Err(()),
    }
}

/// A positive whole number.
fn positive(v: Option<&Value>) -> Option<i64> {
    js::integer(v).filter(|n| *n > 0)
}

enum Token {
    Granted(String),
    Refused(String, Option<i64>),
}

/// Exactly one of `access_token` and `error`. Only an explicit OAuth error may end a poll without a token.
fn token_response(v: &Value) -> Option<Token> {
    let o = v.as_object()?;
    let (token, error) = (oauth_value(o, "access_token").ok()?, oauth_value(o, "error").ok()?);
    let interval = match o.get("interval") { None | Some(Value::Null) => None, v => Some(positive(v)?) };
    match (token, error) { (Some(t), None) => Some(Token::Granted(t)), (None, Some(e)) => Some(Token::Refused(e, interval)), _ => None }
}

fn lookup_failed(category: Category, reason: &str) -> ApiError {
    ApiError::new(category, reason)
}

/// `{ databaseId, login, createdAt, contributionsByMonth }`. Errors count before a possibly partial user, above all NOT_FOUND.
fn decode_viewer(v: &Value, login: Option<&str>) -> Result<Value, ApiError> {
    let malformed = || Operation::Graphql.failed("invalid-json");
    let o = v.as_object().ok_or_else(malformed)?;
    if let Some(errors) = o.get("errors") {
        let errors = errors.as_array().ok_or_else(malformed)?;
        if errors.iter().any(|e| !e.is_object() || e.get("type").is_some_and(|t| !t.is_string())) {
            return Err(malformed());
        }
        if !errors.is_empty() {
            let missing = login.is_some_and(|l| !l.is_empty()) && errors.iter().any(|e| e["type"] == "NOT_FOUND");
            return Err(if missing { lookup_failed(Category::InvalidInput, "login-not-found") } else { lookup_failed(Category::Unavailable, "github-graphql-errors") });
        }
    }
    let empty = || lookup_failed(Category::Unavailable, "github-graphql-empty");
    let user = match o.get("data") { None | Some(Value::Null) => None, Some(Value::Object(d)) => d.get("u").filter(|u| !u.is_null()), Some(_) => return Err(malformed()) }.ok_or_else(empty)?;
    let text = |k: &str| user.get(k).and_then(Value::as_str);
    let id = positive(user.get("databaseId")).ok_or_else(malformed)?;
    let name = text("login").filter(|l| !l.is_empty()).ok_or_else(malformed)?;
    let created = text("createdAt").filter(|c| js::parse_date(c).is_some()).ok_or_else(malformed)?;
    // Each level may be absent or null; any other type is malformed.
    let object = |v: Option<&Value>, k: &str| match v.and_then(|v| v.get(k)) { None | Some(Value::Null) => Ok(None), Some(v) if v.is_object() => Ok(Some(v.clone())), Some(_) => Err(malformed()) };
    let list = |v: Option<&Value>, k: &str| match v.and_then(|v| v.get(k)) { None | Some(Value::Null) => Ok(None), Some(Value::Array(a)) => Ok(Some(a.clone())), Some(_) => Err(malformed()) };
    let calendar = object(object(Some(user), "contributionsCollection")?.as_ref(), "contributionCalendar")?;
    let weeks = list(calendar.as_ref(), "weeks")?;
    let mut by_month = Object::new();
    for week in weeks.iter().flatten() {
        if !week.is_object() {
            return Err(malformed());
        }
        for day in list(Some(week), "contributionDays")?.unwrap_or_default() {
            let date = day.get("date").and_then(Value::as_str).filter(|d| d.len() == 10 && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })).ok_or_else(malformed)?;
            let count = js::integer(day.get("contributionCount")).ok_or_else(malformed)?;
            if count > 0 {
                let month = by_month.entry(&date[..7]).or_insert(json!(0));
                *month = json!(month.as_i64().unwrap_or(0) + count);
            }
        }
    }
    if weeks.is_none() {
        return Err(empty());
    }
    Ok(json!({ "databaseId": id, "login": name, "createdAt": created, "contributionsByMonth": by_month }))
}

impl HttpGitHubClient {
    async fn post_json(&self, op: Operation, body: Value, token: Option<&str>) -> Result<Value, ApiError> {
        let url = match op {
            Operation::DeviceStart => self.web.at("/login/device/code"), Operation::DevicePoll | Operation::OauthExchange => self.web.at("/login/oauth/access_token"),
            Operation::Graphql => self.api.at("/graphql"),
        };
        let request = self.http.request(Method::POST, &url).header(header::CONTENT_TYPE, "application/json").body(js::Utf8::into_utf8(js::stringify(&body)));
        let request = match token { None => request.header(header::ACCEPT, "application/json"), Some(t) => request.header(header::AUTHORIZATION, format!("bearer {t}")) };
        let answer = within(self.timeout, async {
            let response = send(request).await?;
            let status = response.status();
            Ok(if status.is_success() { Ok(read_json(response).await?) } else { Err(status.as_u16()) })
        }).await;
        match answer {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(status)) => Err(op.failed(status)),
            Err(Fault::Timeout) => Err(op.failed("timeout")),
            Err(Fault::Transport(_) | Fault::Redirect) => Err(op.failed("network")),
            Err(Fault::Body) => Err(op.failed("invalid-json")),
        }
    }

    pub async fn start_device_flow(&self) -> Result<Value, ApiError> {
        let op = Operation::DeviceStart;
        let v = self.post_json(op, json!({ "client_id": self.client_id }), None).await?;
        let mut out = Object::new();
        for k in ["device_code", "user_code", "verification_uri"] {
            let s = v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or_else(|| op.failed("invalid-json"))?;
            out.insert(k.into(), s.into());
        }
        for k in ["interval", "expires_in"] {
            out.insert(k.into(), positive(v.get(k)).ok_or_else(|| op.failed("invalid-json"))?.into());
        }
        Ok(out.into())
    }

    pub async fn poll_device_flow(&self, device_code: &str) -> Result<Value, ApiError> {
        let op = Operation::DevicePoll;
        let body = json!({ "client_id": self.client_id, "device_code": device_code, "grant_type": "urn:ietf:params:oauth:grant-type:device_code" });
        let v = self.post_json(op, body, None).await?;
        Ok(match token_response(&v).ok_or_else(|| op.failed("invalid-json"))? {
            Token::Granted(t) => json!({ "status": "ok", "token": t }),
            Token::Refused(e, interval) => match e.as_str() {
                "authorization_pending" => json!({ "status": "pending" }),
                "slow_down" => json!({ "status": "slow_down", "interval": interval.unwrap_or(10) }),
                "access_denied" => json!({ "status": "denied" }),
                "expired_token" | "incorrect_device_code" | "bad_verification_code" => json!({ "status": "expired" }),
                _ => return Err(op.failed("unavailable")),
            },
        })
    }

    pub fn web_authorize_url(&self, state: &str) -> String {
        let mut q = url::form_urlencoded::Serializer::new(String::new());
        q.append_pair("client_id", &self.client_id).append_pair("redirect_uri", &self.callback_url).append_pair("state", state);
        self.web.at(&format!("/login/oauth/authorize?{}", q.finish()))
    }

    pub async fn exchange_web_code(&self, code: &str) -> Result<Value, ApiError> {
        let op = Operation::OauthExchange;
        let body = json!({ "client_id": self.client_id, "client_secret": self.client_secret, "code": code, "redirect_uri": self.callback_url });
        let v = self.post_json(op, body, None).await?;
        match token_response(&v).ok_or_else(|| op.failed("invalid-json"))? {
            Token::Granted(t) => Ok(json!({ "token": t })),
            Token::Refused(e, _) if ["bad_verification_code", "incorrect_client_credentials", "redirect_uri_mismatch", "access_denied"].contains(&e.as_str()) => Ok(Value::Null),
            Token::Refused(..) => Err(op.failed("unavailable")),
        }
    }

    /// `from` and `to` are ISO times.
    pub async fn fetch_viewer(&self, token: &str, from: &str, to: &str) -> Result<Value, ApiError> {
        self.query(token, from, to, None).await
    }

    pub async fn fetch_user(&self, login: &str, from: &str, to: &str) -> Result<Value, ApiError> {
        let Some(credential) = &self.app_token else { return Err(lookup_failed(Category::Unavailable, "github-app-credential-unconfigured")) };
        let token = tokio::time::timeout(self.timeout, credential.get()).await.ok().and_then(Result::ok).filter(|t| !t.is_empty())
            .ok_or_else(|| lookup_failed(Category::Unavailable, "github-app-credential-unavailable"))?;
        let out = self.query(&token, from, to, Some(login)).await;
        if out.as_ref().is_err_and(|e| e.reason.as_deref() == Some("github-graphql-401")) {
            credential.invalidate(&token);
        }
        out
    }

    async fn query(&self, token: &str, from: &str, to: &str, login: Option<&str>) -> Result<Value, ApiError> {
        let (root, vars) = (if login.is_some() { "user(login: $login)" } else { "viewer" }, if login.is_some_and(|l| !l.is_empty()) { "$login: String!, " } else { "" });
        let query = format!("query({vars}$from: DateTime!, $to: DateTime!) {{ u: {root} {{ databaseId login createdAt
      contributionsCollection(from: $from, to: $to) {{ contributionCalendar {{ weeks {{ contributionDays {{ date contributionCount }} }} }} }} }} }}");
        let mut variables = Object::new();
        if let Some(l) = login {
            variables.insert("login".into(), l.into());
        }
        variables.insert("from".into(), from.into());
        variables.insert("to".into(), to.into());
        decode_viewer(&self.post_json(Operation::Graphql, json!({ "query": query, "variables": variables }), Some(token)).await?, login)
    }

    /// The `github` dependency, as `ctx.call` names it.
    pub async fn call(&self, function: &str, args: &[Value]) -> Result<Value, CallError> {
        let arg = |i: usize| args.get(i).and_then(Value::as_str).unwrap_or("");
        match function {
            "startDeviceFlow" => self.start_device_flow().await,
            "pollDeviceFlow" => self.poll_device_flow(arg(0)).await,
            "webAuthorizeUrl" => Ok(self.web_authorize_url(arg(0)).into()),
            "exchangeWebCode" => self.exchange_web_code(arg(0)).await,
            "fetchViewer" => self.fetch_viewer(arg(0), arg(1), arg(2)).await,
            "fetchUser" => self.fetch_user(arg(0), arg(1), arg(2)).await,
            _ => return Err(CallError::NotPorted("github client")),
        }.map_err(CallError::Api)
    }
}
