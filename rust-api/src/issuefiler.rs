//! Filing issues on GitHub, as the `issueFiler` dependency of the server: every call goes through `Ctx::try_call`, so without a
//! client nothing reaches GitHub. Mirrors the `IssueFiler` interface of api/src/bugreport.ts and, below, api/src/issuefiler.ts:
//! the broker's tokens (`Broker`) and the client (`BrokerIssueFiler`). The egress proxy is in http_client.rs, the Lambda call in
//! aws.rs.
use crate::{
    aws::{Lambda, system_now}, context::{CallError, Ctx}, http_client::{Base, Fault, Http, read_json, send}, js::{self, Ms}, util::{Error, Res},
};
use futures_util::{FutureExt, future::{BoxFuture, Shared, WeakShared}};
use parking_lot::Mutex;
use reqwest::{Method, header};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{sync::Arc, time::{Duration, Instant}};

/// Hard budget for the whole filing path (broker, duplicate search, create or comment); CloudFront's origin timeout is 30 s.
/// The client gets the deadline with each call and returns `CallError::Pending` by then (`Outbound::call_until`). An answer that
/// comes later than the deadline counts as none, as in TypeScript.
pub const FILING_BUDGET: Duration = Duration::from_millis(8_000);

#[derive(Deserialize)]
pub struct Issue {
    pub number: f64,
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub labels: Vec<String>,
}

/// Why nothing was filed, or may not have been. Never carries the provider's error, which may hold credentials.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FilingFailure {
    LacksIssuesWrite,
    Unavailable,
    GlobalPerDay,
}

/// One call. The inner error is the filer's, the outer one ours.
fn call<T: DeserializeOwned>(ctx: &Ctx, function: &str, args: &[Value], deadline: Instant) -> Res<Result<T, FilingFailure>> {
    if Instant::now() >= deadline {
        return Ok(Err(FilingFailure::Unavailable));
    }
    Ok(match ctx.try_call_until("issueFiler", function, args, deadline)? {
        Err(CallError::NotPorted(what)) => return Err(Error::NotPorted(what)),
        Err(_) => Err(FilingFailure::Unavailable),
        Ok(_) if Instant::now() >= deadline => Err(FilingFailure::Unavailable),
        Ok(v) => serde_json::from_value(v).map_err(|_| FilingFailure::Unavailable),
    })
}

/// Whether the installation token grants `issues: write`.
pub fn has_issues_write(ctx: &Ctx, deadline: Instant) -> Res<Result<bool, FilingFailure>> {
    call(ctx, "hasIssuesWrite", &[], deadline)
}

/// Open issues with the label "bug" or "enhancement", without pull requests. `searchOpenIssues` is optional in the interface:
/// without it TypeScript looks for a feature among the open bugs.
pub fn search_open_issues(ctx: &Ctx, label: &str, deadline: Instant) -> Res<Result<Vec<Issue>, FilingFailure>> {
    if label != "bug" && ctx.flags.issue_filer_searches_labels {
        return call(ctx, "searchOpenIssues", &[label.into()], deadline);
    }
    call(ctx, "searchOpenBugs", &[], deadline)
}

pub fn create(ctx: &Ctx, title: &str, body: &str, labels: &[String], deadline: Instant) -> Res<Result<Issue, FilingFailure>> {
    call(ctx, "create", &[title.into(), body.into(), json!(labels)], deadline)
}

/// Comments on an issue; gives the URL of the comment.
pub fn comment(ctx: &Ctx, issue: f64, body: &str, deadline: Instant) -> Res<Result<String, FilingFailure>> {
    #[derive(Deserialize)]
    struct Comment { url: String }
    Ok(call::<Comment>(ctx, "comment", &[crate::js::num(issue), body.into()], deadline)?.map(|c| c.url))
}

// ---- the broker's tokens ----------------------------------------------------------------------------------------------------------

pub const ISSUE_FILER_TIMEOUT: Duration = Duration::from_secs(10);

/// Invokes one Lambda function synchronously (JSON in, JSON out).
pub trait Invoker: Send + Sync {
    fn invoke(&self, function: &str, payload: Value) -> BoxFuture<'static, Result<Value, String>>;
}
impl Invoker for Arc<Lambda> {
    fn invoke(&self, function: &str, payload: Value) -> BoxFuture<'static, Result<Value, String>> {
        let (lambda, function) = (self.clone(), function.to_owned());
        async move { lambda.call(&function, &payload).await.map_err(|e| js::string_of(e.get("message"))) }.boxed()
    }
}

#[derive(Debug)]
pub struct BrokerToken {
    pub token: String,
    expires_at: Ms,
    /// Whether the token grants `issues: write`.
    pub issues_write: bool,
}

type Asking = BoxFuture<'static, Result<Arc<BrokerToken>, String>>;

#[derive(Default)]
struct BrokerState {
    cached: Option<Arc<BrokerToken>>,
    /// The request under way. Callers share it, and it ends with the last of them: nothing else keeps it.
    pending: Option<WeakShared<Asking>>,
}

/// Installation tokens of `broker-reporter`, each kept until five minutes before it expires or an HTTP 401.
pub struct Broker {
    invoker: Arc<dyn Invoker>,
    function: String,
    timeout: Duration,
    now: fn() -> Ms,
    state: Arc<Mutex<BrokerState>>,
}

fn token_of(v: &Value) -> Option<BrokerToken> {
    let token = v.get("token")?.as_str().filter(|t| !t.is_empty())?.to_owned();
    let expires_at = js::parse_date(v.get("expires_at")?.as_str()?)?;
    let permissions = match v.get("permissions") { None => None, Some(Value::Object(p)) if p.values().all(Value::is_string) => Some(p), Some(_) => return None };
    Some(BrokerToken { token, expires_at, issues_write: permissions.is_some_and(|p| p.get("issues").is_some_and(|i| i == "write")) })
}

impl Broker {
    pub fn new(invoker: Arc<dyn Invoker>, function: &str, timeout: Duration) -> Broker {
        Broker { invoker, function: function.to_owned(), timeout, now: system_now, state: Arc::default() }
    }

    /// The lock is never held while the broker is asked.
    pub async fn get(&self) -> Result<Arc<BrokerToken>, String> {
        let refresh: Shared<Asking> = {
            let mut s = self.state.lock();
            if let Some(t) = s.cached.as_ref().filter(|t| t.expires_at - 5 * 60_000 > (self.now)()) {
                return Ok(t.clone());
            }
            match s.pending.as_ref().and_then(WeakShared::upgrade) {
                Some(p) => p,
                None => {
                    let (ask, state, timeout) = (self.invoker.invoke(&self.function, json!({ "action": "token" })), self.state.clone(), self.timeout);
                    let refresh = async move {
                        let answer = tokio::time::timeout(timeout, ask).await.unwrap_or_else(|_| Err("broker-reporter: timed out".into()));
                        let token = answer.and_then(|v| token_of(&v).map(Arc::new).ok_or_else(|| "broker-reporter: malformed token response".into()));
                        let mut s = state.lock();
                        s.pending = None;
                        if let Ok(t) = &token {
                            s.cached = Some(t.clone());
                        }
                        token
                    }.boxed().shared();
                    s.pending = refresh.downgrade();
                    refresh
                }
            }
        };
        refresh.await
    }

    /// After an HTTP 401: the next call asks for a new token.
    pub fn invalidate(&self, token: &str) {
        let mut s = self.state.lock();
        if s.cached.as_ref().is_some_and(|c| c.token == token) {
            s.cached = None;
        }
    }
}

/// Credential for public GitHub reads (content sync, pull requests, Recheck tier; ADR 4004 amendment): a fixed token, or the
/// broker's. The queries read public data only; the `issues: write` scope of the broker's token is not used.
#[derive(Clone)]
pub enum ReadCredential {
    Fixed(String),
    Broker(Arc<Broker>),
}
impl ReadCredential {
    pub async fn get(&self) -> Result<String, String> {
        match self { ReadCredential::Fixed(t) => Ok(t.clone()), ReadCredential::Broker(b) => b.get().await.map(|t| t.token.clone()) }
    }
    pub fn invalidate(&self, token: &str) {
        if let ReadCredential::Broker(b) = self {
            b.invalidate(token);
        }
    }
}

// ---- the client -----------------------------------------------------------------------------------------------------------------

/// Files issues with an installation token of the bot App, whose fixed scope is `issues: write` on the content repository. The API
/// sends no scope; the broker's own configuration fixes it.
pub struct BrokerIssueFiler {
    pub http: Http,
    /// https://api.github.com
    pub api: Base,
    pub repo: String,
    pub broker: Arc<Broker>,
    pub timeout: Duration,
}

fn failed(message: impl Into<String>) -> CallError {
    CallError::Other(json!({ "name": "Error", "message": message.into() }))
}

impl BrokerIssueFiler {
    async fn gh(&self, path: String, body: Option<Value>) -> Result<Value, CallError> {
        let credential = self.broker.get().await.map_err(failed)?;
        let method = if body.is_some() { Method::POST } else { Method::GET };
        let shown = format!("github: {method} {}", path.split('?').next().unwrap_or(""));
        let mut request = self.http.request(method, &self.api.at(&path)).header(header::AUTHORIZATION, format!("Bearer {}", credential.token))
            .header(header::ACCEPT, "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(body) = body {
            request = request.header(header::CONTENT_TYPE, "application/json").body(js::Utf8::into_utf8(js::stringify(&body)));
        }
        let answer = async {
            let response = send(request).await?;
            let status = response.status();
            Ok(if status.is_success() { Ok(read_json(response).await?) } else { Err(status.as_u16()) })
        }.await;
        match answer {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(status)) => {
                if status == 401 {
                    self.broker.invalidate(&credential.token);
                }
                Err(failed(format!("{shown} -> {status}")))
            }
            Err(Fault::Body) => Err(failed(format!("{shown}: invalid answer"))),
            Err(_) => Err(failed(format!("{shown}: no answer"))),
        }
    }

    async fn search_open_issues(&self, label: &str) -> Result<Value, CallError> {
        let rows = self.gh(format!("/repos/{}/issues?state=open&labels={}&per_page=100", self.repo, js::encode_uri_component(label)), None).await?;
        let issue = |i: &Value| {
            let labels = i.get("labels")?.as_array()?.iter().map(|l| match l {
                Value::String(s) => Some(s.clone()),
                Value::Object(o) => match o.get("name") { None => Some(String::new()), Some(n) => n.as_str().map(str::to_owned) },
                _ => None,
            }).collect::<Option<Vec<_>>>()?;
            let shown = json!({ "number": i.get("number")?.as_number()?, "url": i.get("html_url")?.as_str()?, "title": i.get("title")?.as_str()?, "labels": labels });
            // A pull request is an issue too.
            Some((!js::truthy(i.get("pull_request"))).then_some(shown))
        };
        let rows = rows.as_array().and_then(|r| r.iter().map(issue).collect::<Option<Vec<_>>>()).ok_or_else(|| failed("github: malformed issues"))?;
        Ok(rows.into_iter().flatten().collect())
    }

    async fn run(&self, function: &str, args: &[Value]) -> Result<Value, CallError> {
        let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
        match function {
            "hasIssuesWrite" => Ok(self.broker.get().await.map_err(failed)?.issues_write.into()),
            "searchOpenBugs" => self.search_open_issues("bug").await,
            "searchOpenIssues" => self.search_open_issues(args.first().and_then(Value::as_str).unwrap_or("bug")).await,
            "create" => {
                let r = self.gh(format!("/repos/{}/issues", self.repo), Some(json!({ "title": arg(0), "body": arg(1), "labels": arg(2) }))).await?;
                let (Some(number), Some(url)) = (r.get("number").filter(|n| n.is_number()), r.get("html_url").filter(|u| u.is_string())) else { return Err(failed("github: malformed issue")) };
                Ok(json!({ "number": number, "url": url }))
            }
            "comment" => {
                let r = self.gh(format!("/repos/{}/issues/{}/comments", self.repo, js::string_of(args.first())), Some(json!({ "body": arg(1) }))).await?;
                let Some(url) = r.get("html_url").filter(|u| u.is_string()) else { return Err(failed("github: malformed comment")) };
                Ok(json!({ "url": url }))
            }
            _ => Err(CallError::NotPorted("issue filer client")),
        }
    }

    /// The `issueFiler` dependency, as `ctx.call` names it. One deadline covers the token, the request and the answer.
    pub async fn call(&self, function: &str, args: &[Value], deadline: Option<Instant>) -> Result<Value, CallError> {
        let limit = deadline.map_or(self.timeout, |d| d.saturating_duration_since(Instant::now()).min(self.timeout));
        if limit.is_zero() {
            return Err(CallError::Pending); // Nothing may be sent any more: the caller has told the person that it was not filed.
        }
        tokio::time::timeout(limit, self.run(function, args)).await.unwrap_or(Err(CallError::Pending))
    }
}

/// On unless ISSUE_FILER=0; needs BROKER_REPORTER_FUNCTION_NAME.
pub fn issue_filer_enabled<'a>(issue_filer: Option<&str>, broker: Option<&'a str>) -> Option<&'a str> {
    if issue_filer == Some("0") { None } else { broker.filter(|b| !b.is_empty()) }
}
