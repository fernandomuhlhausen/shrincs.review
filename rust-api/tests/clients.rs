//! The clients of GitHub and AWS against fake servers on 127.0.0.1. The cases are those of api/test/github.test.ts,
//! github-auth-effect, issuefiler, issuefiler-effect, broker-token-effect, pr-reconcile and contentsync-fetch.
mod common;
use common::{Answer, Fake, ok, status, wait};
use futures_util::{FutureExt, future::BoxFuture};
use serde_json::{Value, json};
use shrincs_api::{
    aws::{KeySource, Keys, Lambda}, context::CallError, contentsync::{CommitInfo, ContentFetcher, GitHubContentFetcher}, github::HttpGitHubClient, http_client::{Base, Http, Stop},
    issuefiler::{Broker, BrokerIssueFiler, Invoker, ReadCredential}, pr_reconcile::GitHubPullReader,
};
use std::{collections::HashMap, sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}}, time::{Duration, Instant}};

const CALLBACK: &str = "https://example.test/callback";
const FROM: &str = "2025-12-01T00:00:00.000Z";
const TO: &str = "2026-12-01T00:00:00.000Z";
const LONG: Duration = Duration::from_secs(10);

fn github(f: &Fake, credential: Option<ReadCredential>, timeout: Duration) -> HttpGitHubClient {
    HttpGitHubClient { http: f.http(), web: f.at(), api: f.at(), client_id: "id".into(), client_secret: "secret".into(), callback_url: CALLBACK.into(), app_token: credential, timeout }
}
fn device() -> Value {
    json!({ "device_code": "dc", "user_code": "ABCD-1234", "verification_uri": "https://github.com/login/device", "interval": 5, "expires_in": 900 })
}
fn viewer(weeks: Value) -> Value {
    json!({ "data": { "u": { "databaseId": 42, "login": "Alice", "createdAt": "2020-01-01T00:00:00Z", "contributionsCollection": { "contributionCalendar": { "weeks": weeks } } } } })
}
async fn refused(work: impl Future<Output = Result<Value, shrincs_api::util::ApiError>>) -> (u16, String) {
    let e = work.await.unwrap_err();
    (e.status, e.reason.unwrap())
}

type Reply = BoxFuture<'static, Result<Value, String>>;
/// Counts its calls and answers with the function.
struct Asked(AtomicUsize, Mutex<Box<dyn FnMut(usize) -> Reply + Send>>);
impl Invoker for Asked {
    fn invoke(&self, function: &str, payload: Value) -> BoxFuture<'static, Result<Value, String>> {
        assert_eq!((function, payload), ("broker", json!({ "action": "token" })));
        let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        (self.1.lock().unwrap())(n)
    }
}
fn asked(answer: impl FnMut(usize) -> BoxFuture<'static, Result<Value, String>> + Send + 'static) -> Arc<Asked> {
    Arc::new(Asked(AtomicUsize::new(0), Mutex::new(Box::new(answer))))
}
fn token(n: usize) -> Value {
    json!({ "token": format!("tok-{n}"), "expires_at": "2099-01-01T00:00:00Z", "permissions": { "issues": "write" } })
}
fn minting() -> Arc<Asked> {
    asked(|n| async move { Ok(token(n)) }.boxed())
}
fn broker(a: &Arc<Asked>, timeout: Duration) -> Arc<Broker> {
    Arc::new(Broker::new(a.clone(), "broker", timeout))
}

// ---- sign-in --------------------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn sends_the_client_secret_only_on_web_exchange() {
    let f = Fake::replies(vec![ok(device()), ok(json!({ "access_token": "user" })), ok(json!({ "access_token": "web" }))]).await;
    let c = github(&f, None, LONG);
    // The text is what `URL` of Bun 1.4.5 writes.
    assert_eq!(c.web_authorize_url("a&b c*~'!"), format!("{}/login/oauth/authorize?client_id=id&redirect_uri=https%3A%2F%2Fexample.test%2Fcallback&state=a%26b+c*%7E%27%21", f.base));
    assert_eq!(c.start_device_flow().await.unwrap(), device());
    assert_eq!(c.poll_device_flow("dc").await.unwrap(), json!({ "status": "ok", "token": "user" }));
    assert_eq!(c.exchange_web_code("code").await.unwrap(), json!({ "token": "web" }));
    let seen: Vec<_> = f.requests().into_iter().map(|r| {
        assert_eq!((r.method.as_str(), r.header("accept"), r.header("content-type"), r.header("authorization")), ("POST", Some("application/json"), Some("application/json"), None));
        assert!(r.header("traceparent").is_none() && r.header("b3").is_none());
        (r.path.clone(), r.json())
    }).collect();
    assert_eq!(seen, [
        ("/login/device/code".to_owned(), json!({ "client_id": "id" })),
        ("/login/oauth/access_token".to_owned(), json!({ "client_id": "id", "device_code": "dc", "grant_type": "urn:ietf:params:oauth:grant-type:device_code" })),
        ("/login/oauth/access_token".to_owned(), json!({ "client_id": "id", "client_secret": "secret", "code": "code", "redirect_uri": CALLBACK })),
    ]);
}

#[tokio::test]
async fn oauth_denials_expiry_and_polling_are_no_transport_failures() {
    let polls = [
        (json!({ "error": "authorization_pending" }), json!({ "status": "pending" })), (json!({ "error": "slow_down" }), json!({ "status": "slow_down", "interval": 10 })),
        (json!({ "error": "slow_down", "interval": 15 }), json!({ "status": "slow_down", "interval": 15 })), (json!({ "error": "slow_down", "interval": null }), json!({ "status": "slow_down", "interval": 10 })),
        (json!({ "error": "access_denied" }), json!({ "status": "denied" })), (json!({ "error": "expired_token" }), json!({ "status": "expired" })),
        (json!({ "error": "incorrect_device_code" }), json!({ "status": "expired" })), (json!({ "error": "bad_verification_code" }), json!({ "status": "expired" })),
    ];
    let f = Fake::replies(polls.iter().map(|p| ok(p.0.clone())).collect()).await;
    let c = github(&f, None, LONG);
    for (_, want) in &polls {
        assert_eq!(&c.poll_device_flow("dc").await.unwrap(), want);
    }
    let codes = ["bad_verification_code", "incorrect_client_credentials", "redirect_uri_mismatch", "access_denied"];
    let f = Fake::replies(codes.iter().map(|e| ok(json!({ "error": e }))).collect()).await;
    let c = github(&f, None, LONG);
    for _ in codes {
        assert_eq!(c.exchange_web_code("bad").await.unwrap(), Value::Null);
    }
}

#[tokio::test]
async fn unknown_and_malformed_oauth_answers_are_retryable() {
    for (reply, reason) in [
        (json!({ "error": "temporarily_unavailable" }), "unavailable"), (json!({ "error": "server_error" }), "unavailable"), (json!([]), "invalid-json"), (json!({}), "invalid-json"),
        (json!({ "access_token": "" }), "invalid-json"), (json!({ "error": " " }), "invalid-json"), (json!({ "access_token": "user", "error": "access_denied" }), "invalid-json"),
        (json!({ "error": "slow_down", "interval": "15" }), "invalid-json"), (json!({ "access_token": ["private"] }), "invalid-json"), (json!({ "access_token": null, "error": "slow_down" }), "invalid-json"),
    ] {
        let f = Fake::replies(vec![ok(reply.clone()), ok(reply.clone())]).await;
        let c = github(&f, None, LONG);
        assert_eq!(refused(c.poll_device_flow("dc")).await, (503, format!("github-device-poll-{reason}")), "{reply}");
        assert_eq!(refused(c.exchange_web_code("code")).await, (503, format!("github-oauth-exchange-{reason}")), "{reply}");
    }
    let mut bad = device();
    bad["interval"] = "5".into();
    let f = Fake::replies(vec![ok(bad), status(502)]).await;
    let c = github(&f, None, LONG);
    assert_eq!(refused(c.start_device_flow()).await.1, "github-device-start-invalid-json");
    assert_eq!(refused(c.start_device_flow()).await.1, "github-device-start-502");
}

#[tokio::test]
async fn looks_up_people_with_the_right_credential() {
    let weeks = json!([
        { "contributionDays": [{ "date": "2026-09-30", "contributionCount": 0 }, { "date": "2026-10-01", "contributionCount": 2 }] }, { "contributionDays": null },
        { "contributionDays": [{ "date": "2026-10-15", "contributionCount": 3 }] },
    ]);
    let f = Fake::new(move |_| ok(viewer(weeks.clone()))).await;
    let b = minting();
    let c = github(&f, Some(ReadCredential::Broker(broker(&b, LONG))), LONG);
    let want = json!({ "databaseId": 42, "login": "Alice", "createdAt": "2020-01-01T00:00:00Z", "contributionsByMonth": { "2026-10": 5 } });
    assert_eq!(c.fetch_viewer("user", FROM, TO).await.unwrap(), want);
    assert_eq!(c.fetch_user("alice", FROM, TO).await.unwrap(), want);
    let seen = f.requests();
    assert_eq!((seen[0].path.as_str(), seen[0].header("authorization"), seen[1].header("authorization")), ("/graphql", Some("bearer user"), Some("bearer tok-1")));
    assert_eq!(seen[0].json()["variables"], json!({ "from": FROM, "to": TO }));
    assert_eq!(seen[1].json()["variables"], json!({ "login": "alice", "from": FROM, "to": TO }));
    assert!(seen[0].body.contains("u: viewer {") && seen[1].body.contains("query($login: String!, $from") && seen[1].body.contains("u: user(login: $login)"));
    // GitHub refuses a request without one.
    assert_eq!(seen[0].header("user-agent"), Some("shrincs-review-api"));
}

#[tokio::test]
async fn graphql_errors_and_malformed_fields() {
    let missing = json!({ "errors": [{ "type": "NOT_FOUND" }], "data": { "u": { "login": "partial" } } });
    let f = Fake::replies(vec![ok(missing.clone()), ok(missing), ok(json!({ "data": { "u": null } })), ok(json!({ "data": null })), ok(json!({ "errors": null }))]).await;
    let c = github(&f, Some(ReadCredential::Fixed("app".into())), LONG);
    assert_eq!(refused(c.fetch_viewer("user", FROM, TO)).await, (503, "github-graphql-errors".into()));
    assert_eq!(refused(c.fetch_user("alice", FROM, TO)).await, (400, "login-not-found".into()));
    assert_eq!(refused(c.fetch_user("alice", FROM, TO)).await.1, "github-graphql-empty");
    assert_eq!(refused(c.fetch_user("alice", FROM, TO)).await.1, "github-graphql-empty");
    assert_eq!(refused(c.fetch_user("alice", FROM, TO)).await.1, "github-graphql-invalid-json");
    for (field, value) in [
        ("databaseId", json!("42")), ("databaseId", json!(42.5)), ("login", Value::Null), ("createdAt", json!("invalid")),
        ("contributionsCollection", json!({ "contributionCalendar": { "weeks": [{ "contributionDays": [{ "date": "2026-10-01", "contributionCount": "3" }] }] } })),
    ] {
        let mut v = viewer(json!([]));
        v["data"]["u"][field] = value;
        let f = Fake::replies(vec![ok(v)]).await;
        assert_eq!(refused(github(&f, None, LONG).fetch_viewer("user", FROM, TO)).await, (503, "github-graphql-invalid-json".into()), "{field}");
    }
    let f = Fake::replies(vec![]).await;
    assert_eq!(refused(github(&f, None, LONG).fetch_user("alice", FROM, TO)).await.1, "github-app-credential-unconfigured");
    assert!(f.requests().is_empty());
}

#[tokio::test]
async fn one_deadline_covers_the_answer_and_its_body_and_closes_the_connection() {
    let short = Duration::from_millis(200);
    for answer in [Answer::Hang, Answer::Stall(b"{\"device".to_vec()), Answer::After(Duration::from_millis(150), Box::new(Answer::Stall(vec![])))] {
        let f = Fake::replies(vec![answer]).await;
        let t = Instant::now();
        assert_eq!(refused(github(&f, None, short).start_device_flow()).await, (503, "github-device-start-timeout".into()));
        assert!((200..1000).contains(&t.elapsed().as_millis()), "{:?}", t.elapsed());
        f.wait_cut(1).await;
    }
}

/// What Bun 1.4.5 gives for the same broken servers (scratch script, see PORTING.md).
#[tokio::test]
async fn broken_connections() {
    let cut = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{\"sha\"".to_vec();
    let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\n{\"sha".to_vec();
    for (raw, sign_in, sync) in [
        (vec![], "network", "Transport error: ECONNRESET"), (b"nonsense\r\n\r\n".to_vec(), "network", "Transport error: ECONNRESET"), (cut, "invalid-json", "invalid response body or JSON"),
        (chunked, "invalid-json", "invalid response body or JSON"), (b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\n<html>".to_vec(), "invalid-json", "invalid response body or JSON"),
    ] {
        let f = Fake::new(move |_| Answer::Raw(raw.clone())).await;
        assert_eq!(refused(github(&f, None, LONG).start_device_flow()).await.1, format!("github-device-start-{sign_in}"));
        assert_eq!(content(&f, None, LONG).latest().await.unwrap_err().message, format!("commits/main: {sync}"));
    }
    let f = Fake::new(|_| status(200)).await;
    let nobody = Base::parse("X", "http://127.0.0.1:1", false, false).unwrap();
    let c = GitHubContentFetcher::new(f.http(), nobody, "o/r", None, LONG);
    assert_eq!(c.latest().await.unwrap_err().message, "commits/main: Transport error: ECONNREFUSED");
    // A server that speaks no TLS.
    let plain = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tls = Base::parse("X", &format!("https://{}", plain.local_addr().unwrap()), false, false).unwrap();
    tokio::spawn(async move {
        let (mut s, _) = plain.accept().await.unwrap();
        tokio::io::AsyncWriteExt::write_all(&mut s, b"HTTP/1.1 400 Bad Request\r\n\r\n").await.unwrap();
        tokio::time::sleep(LONG).await;
    });
    let c = GitHubContentFetcher::new(f.http(), tls, "o/r", None, LONG);
    assert_eq!(c.latest().await.unwrap_err().message, "commits/main: Transport error: TLS failure");
}

// ---- the broker's token ---------------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn callers_share_one_refresh_and_a_cancelled_one_does_not_end_it() {
    let a = asked(|n| async move { tokio::time::sleep(Duration::from_millis(100)).await; Ok(token(n)) }.boxed());
    let b = broker(&a, LONG);
    let first = tokio::spawn({ let b = b.clone(); async move { b.get().await.map(|t| t.token.clone()) } });
    wait(|| a.0.load(Ordering::SeqCst) == 1).await;
    let second = tokio::spawn({ let b = b.clone(); async move { b.get().await.map(|t| t.token.clone()) } });
    tokio::time::sleep(Duration::from_millis(20)).await;
    first.abort();
    assert_eq!(second.await.unwrap().unwrap(), "tok-1");
    assert_eq!(b.get().await.unwrap().token, "tok-1");
    assert_eq!(a.0.load(Ordering::SeqCst), 1);
    // Only the token in use is dropped.
    b.invalidate("tok-0");
    assert_eq!(b.get().await.unwrap().token, "tok-1");
    b.invalidate("tok-1");
    assert_eq!(b.get().await.unwrap().token, "tok-2");
}

#[tokio::test]
async fn the_refresh_ends_with_its_last_caller() {
    struct Dropped(Arc<AtomicUsize>);
    impl Drop for Dropped { fn drop(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); } }
    let dropped = Arc::new(AtomicUsize::new(0));
    let d = dropped.clone();
    let a = asked(move |n| { let d = Dropped(d.clone()); async move { let _d = d; if n == 1 { std::future::pending::<()>().await } Ok(token(n)) }.boxed() });
    let b = broker(&a, LONG);
    assert!(tokio::time::timeout(Duration::from_millis(50), b.get()).await.is_err());
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
    assert_eq!(b.get().await.unwrap().token, "tok-2");
}

#[tokio::test]
async fn broker_failures_are_not_kept() {
    let soon = shrincs_api::js::iso(shrincs_api::aws::system_now() + 4 * 60_000);
    let a = asked(move |n| { let soon = soon.clone(); async move { match n {
        1 => Err("AccessDeniedException".into()),
        2 => Ok(json!({ "token": "x", "expires_at": "not-a-date" })),
        3 => { std::future::pending::<()>().await; unreachable!() }
        // Expires in less than five minutes: used once, asked again next time.
        4 => Ok(json!({ "token": "short", "expires_at": soon })),
        n => Ok(token(n)),
    } }.boxed() });
    let b = broker(&a, Duration::from_millis(100));
    assert_eq!(b.get().await.unwrap_err(), "AccessDeniedException");
    assert_eq!(b.get().await.unwrap_err(), "broker-reporter: malformed token response");
    assert_eq!(b.get().await.unwrap_err(), "broker-reporter: timed out");
    assert_eq!(b.get().await.unwrap().token, "short");
    assert_eq!(b.get().await.unwrap().token, "tok-5");
}

/// A 401 in any client drops the token for all of them, and nothing is sent twice.
#[tokio::test]
async fn a_refused_token_is_replaced_in_every_client() {
    let f = Fake::new(|r| if r.header("authorization").is_some_and(|a| a.to_lowercase().contains("tok-1") || a.contains("tok-2") || a.contains("tok-3")) { status(401) }
        else if r.path == "/graphql" { ok(viewer(json!([]))) } else { ok(json!({ "sha": "b".repeat(40), "state": "open" })) }).await;
    let a = minting();
    let credential = ReadCredential::Broker(broker(&a, LONG));
    let c = github(&f, Some(credential.clone()), LONG);
    assert_eq!(refused(c.fetch_user("alice", FROM, TO)).await, (503, "github-graphql-401".into()));
    let sync = content(&f, Some(credential.clone()), LONG);
    assert_eq!(sync.latest().await.unwrap_err().message, "commits/main: HTTP 401");
    let pulls = pulls(&f, credential, LONG);
    assert_eq!(reason(pulls.pull(1).await), "HTTP 401");
    assert!(pulls.pull(1).await.is_ok() && sync.latest().await.is_ok() && c.fetch_user("alice", FROM, TO).await.is_ok());
    assert_eq!(a.0.load(Ordering::SeqCst), 4);
    assert_eq!(f.requests().len(), 6);
}

#[tokio::test]
async fn a_credential_that_never_comes_is_bounded_and_not_named() {
    let f = Fake::replies(vec![]).await;
    let a = asked(|_| std::future::pending().boxed());
    let c = github(&f, Some(ReadCredential::Broker(broker(&a, LONG))), Duration::from_millis(100));
    assert_eq!(refused(c.fetch_user("alice", FROM, TO)).await.1, "github-app-credential-unavailable");
    let sync = content(&f, Some(ReadCredential::Broker(broker(&a, LONG))), Duration::from_millis(100));
    assert_eq!(sync.latest().await.unwrap_err().message, "commits/main: request timed out");
    let a = asked(|_| async { Err("secret provider payload".into()) }.boxed());
    let sync = content(&f, Some(ReadCredential::Broker(broker(&a, LONG))), LONG);
    assert_eq!(sync.latest().await.unwrap_err().message, "commits/main: GitHub read credential unavailable");
    assert!(f.requests().is_empty());
}

// ---- issues ---------------------------------------------------------------------------------------------------------------------------

const REPO: &str = "shrincsnet/shrincs.review";
fn filer(f: &Fake, a: &Arc<Asked>) -> BrokerIssueFiler {
    BrokerIssueFiler { http: f.http(), api: f.at(), repo: REPO.into(), broker: broker(a, LONG), timeout: LONG }
}
fn reason(r: Result<Value, CallError>) -> String {
    match r { Err(CallError::Other(e)) => e["message"].as_str().unwrap().to_owned(), Err(CallError::Pending) => "pending".into(), _ => panic!("no refusal") }
}
trait Done { fn done(self) -> Value; }
impl Done for Result<Value, CallError> {
    fn done(self) -> Value { self.unwrap_or_else(|e| panic!("{}", reason(Err(e)))) }
}

#[tokio::test]
async fn searches_files_and_comments() {
    let issue = json!({ "number": 7, "html_url": "u7", "title": "Bug", "labels": [{ "name": "bug" }, "plain", {}] });
    let mut pull = issue.clone();
    pull["pull_request"] = json!({});
    let (a, list) = (minting(), json!([pull, issue]));
    let f = Fake::new(move |r| if r.method == "GET" { ok(list.clone()) } else if r.path.ends_with("/comments") { ok(json!({ "html_url": "c1" })) } else { ok(json!({ "number": 42, "html_url": "u42", "more": 1 })) }).await;
    let c = filer(&f, &a);
    assert_eq!(c.call("hasIssuesWrite", &[], None).await.done(), json!(true));
    assert_eq!(c.call("searchOpenBugs", &[], None).await.done(), json!([{ "number": 7, "url": "u7", "title": "Bug", "labels": ["bug", "plain", ""] }]));
    c.call("searchOpenIssues", &[json!("enhancement")], None).await.done();
    assert_eq!(c.call("create", &[json!("T"), json!("B"), json!(["bug"])], None).await.done(), json!({ "number": 42, "url": "u42" }));
    assert_eq!(c.call("comment", &[json!(7), json!("+1")], None).await.done(), json!({ "url": "c1" }));
    let seen: Vec<_> = f.requests().iter().map(|r| {
        assert_eq!((r.header("authorization"), r.header("accept"), r.header("x-github-api-version")), (Some("Bearer tok-1"), Some("application/vnd.github+json"), Some("2022-11-28")));
        (format!("{} {}", r.method, r.path), r.json())
    }).collect();
    assert_eq!(seen, [
        (format!("GET /repos/{REPO}/issues?state=open&labels=bug&per_page=100"), Value::Null), (format!("GET /repos/{REPO}/issues?state=open&labels=enhancement&per_page=100"), Value::Null),
        (format!("POST /repos/{REPO}/issues"), json!({ "title": "T", "body": "B", "labels": ["bug"] })), (format!("POST /repos/{REPO}/issues/7/comments"), json!({ "body": "+1" })),
    ]);
    assert_eq!(a.0.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_refused_write_is_not_retried_and_the_deadline_ends_it() {
    let f = Fake::replies(vec![status(401), status(403), Answer::Hang, ok(json!({ "number": "x" })), ok(json!([{ "number": 1 }]))]).await;
    let a = minting();
    let c = filer(&f, &a);
    let post = |d: Option<Instant>| { let c = &c; async move { reason(c.call("create", &[json!("T"), json!("B"), json!([])], d).await) } };
    assert_eq!(post(None).await, format!("github: POST /repos/{REPO}/issues -> 401"));
    assert_eq!(f.requests().len(), 1);
    assert_eq!(post(None).await, format!("github: POST /repos/{REPO}/issues -> 403"));
    assert_eq!(a.0.load(Ordering::SeqCst), 2);
    let t = Instant::now();
    assert_eq!(post(Some(t + Duration::from_millis(150))).await, "pending");
    assert!(t.elapsed() < Duration::from_millis(1000));
    f.wait_cut(1).await;
    assert_eq!(post(None).await, "github: malformed issue");
    assert_eq!(reason(c.call("searchOpenBugs", &[], None).await), "github: malformed issues");
    // A deadline that has passed sends nothing.
    assert_eq!(post(Some(Instant::now())).await, "pending");
    assert_eq!(f.requests().len(), 5);
}

// ---- pull requests --------------------------------------------------------------------------------------------------------------------

fn pulls(f: &Fake, credential: ReadCredential, timeout: Duration) -> GitHubPullReader {
    GitHubPullReader { http: f.http(), api: f.at(), repo: "o/r".into(), credential, timeout }
}

#[tokio::test]
async fn reads_pull_requests() {
    let f = Fake::replies(vec![
        ok(json!({ "state": "closed", "merged": true, "merged_at": "2026-12-13T05:56:39Z", "title": "ignored" })), ok(json!({ "state": "open", "merged": false, "merged_at": null, "user": { "id": 4242 } })),
        status(404), status(403), ok(json!({ "state": "draft" })), Answer::Hang,
    ]).await;
    let c = pulls(&f, ReadCredential::Fixed("tok".into()), Duration::from_millis(300));
    assert_eq!(c.pull(3392).await.done(), json!({ "state": "closed", "merged": true, "merged_at": "2026-12-13T05:56:39Z" }));
    assert_eq!(c.pull(2).await.done(), json!({ "state": "open", "merged": false, "merged_at": null, "author_id": 4242 }));
    assert_eq!(c.pull(1).await.done(), Value::Null);
    assert_eq!(reason(c.pull(1).await), "HTTP 403");
    assert_eq!(reason(c.pull(1).await), "unexpected pull request state");
    assert_eq!(reason(c.pull(1).await), "timed out");
    f.wait_cut(1).await;
    let first = &f.requests()[0];
    assert_eq!((first.path.as_str(), first.header("authorization")), ("/repos/o/r/pulls/3392", Some("Bearer tok")));
}

#[tokio::test]
async fn lists_open_pull_requests_page_by_page() {
    let page: Value = (1..=100).map(|n| json!({ "number": n })).collect();
    let f = Fake::replies(vec![ok(page), ok(json!([{ "number": 101 }, { "number": "x" }, null])), status(500)]).await;
    let c = pulls(&f, ReadCredential::Fixed("tok".into()), LONG);
    assert_eq!(c.open_pull_numbers().await.done().as_array().unwrap().len(), 101);
    assert_eq!(c.open_pull_numbers().await.done(), Value::Null);
    assert!(f.requests()[1].path.ends_with("pulls?state=open&sort=created&direction=asc&per_page=100&page=2"));
    // Without end: no listing rather than a partial one.
    let page: Value = (1..=100).map(|n| json!({ "number": n })).collect();
    let f = Fake::new(move |_| ok(page.clone())).await;
    assert_eq!(pulls(&f, ReadCredential::Fixed("tok".into()), LONG).open_pull_numbers().await.done(), Value::Null);
    assert_eq!(f.requests().len(), 40);
}

// ---- content --------------------------------------------------------------------------------------------------------------------------

fn content(f: &Fake, credential: Option<ReadCredential>, timeout: Duration) -> GitHubContentFetcher {
    GitHubContentFetcher::new(f.http(), f.at(), "o/r", credential, timeout)
}

#[tokio::test]
async fn reads_commits_and_keeps_the_etag_only_when_settled() {
    let sha = "b".repeat(40);
    let commit = json!({ "sha": sha, "commit": { "committer": { "date": "2026-12-14T00:00:00Z" } } });
    let f = Fake::new(move |r| if r.header("if-none-match") == Some("\"e\"") { Answer::Http(304, vec![], vec![]) } else { Answer::Http(200, vec![("etag", "\"e\"".into())], commit.to_string().into()) }).await;
    let c = content(&f, None, LONG);
    let sha = "b".repeat(40);
    let want = CommitInfo { sha: sha.clone(), date: "2026-12-14T00:00:00Z".into() };
    for ok in [false, true] {
        assert_eq!(c.latest().await.unwrap().as_ref(), Some(&want));
        c.settle(ok);
    }
    assert_eq!(c.latest().await.unwrap(), None);
    c.settle(true);
    assert_eq!(c.latest().await.unwrap(), None);
    c.settle(false); // The next poll asks again.
    assert_eq!(c.latest().await.unwrap().as_ref(), Some(&want));
    assert_eq!(c.commit(&sha).await.unwrap(), want);
    let last = f.requests().pop().unwrap();
    assert_eq!((last.path, last.headers.get("if-none-match")), (format!("/repos/o/r/commits/{sha}"), None));
}

#[tokio::test]
async fn refuses_malformed_commits_and_comparisons() {
    let (a, b) = ("a".repeat(40), "b".repeat(40));
    let f = Fake::replies(vec![
        Answer::Http(304, vec![], vec![]), ok(json!({ "sha": [b] })), ok(json!({ "sha": b, "commit": { "committer": { "date": 123 } } })), ok(json!({ "sha": b, "commit": { "committer": null } })),
        status(404), ok(json!({ "status": "ahead" })), ok(json!({ "status": "identical" })), ok(json!({ "status": "behind" })), ok(json!({ "status": "diverged" })), ok(json!({ "status": "unknown" })), status(403),
    ]).await;
    let c = content(&f, None, LONG);
    // Only main has a conditional request.
    assert_eq!(c.commit(&b).await.unwrap_err().message, format!("commits/{b}: HTTP 304"));
    assert_eq!(c.latest().await.unwrap_err().message, "commits/main: no sha or invalid commit metadata");
    assert_eq!(c.latest().await.unwrap_err().message, "commits/main: no sha or invalid commit metadata");
    assert_eq!(c.latest().await.unwrap().unwrap().date, "");
    for want in [false, true, true, false, false] {
        assert_eq!(c.contains(&a, &b).await.unwrap(), Some(want));
    }
    assert_eq!(c.contains(&a, &b).await.unwrap_err().message, format!("compare/{b}...{a}: invalid response"));
    assert_eq!(c.contains(&a, &b).await.unwrap_err().message, format!("compare/{b}...{a}: HTTP 403"));
}

#[tokio::test]
async fn the_tarball_follows_the_redirect_without_the_token() {
    let downloads = Fake::new(|_| Answer::Http(200, vec![], vec![1, 2, 3, 0, 255])).await;
    let to = downloads.base.clone();
    let f = Fake::new(move |_| Answer::Http(302, vec![("location", format!("{to}/archive"))], vec![])).await;
    let (t, stop, b) = (common::Temp::new(), Stop::default(), "b".repeat(40));
    let fetch = |http: Http| GitHubContentFetcher::new(http, f.at(), "o/r", Some(ReadCredential::Fixed("tok".into())), LONG);
    let dest = t.join("x.tgz");
    fetch(Http::new(vec![f.at(), downloads.at()], HashMap::new()).unwrap()).tarball_to_file(&b, &dest, &stop).await.unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), [1, 2, 3, 0, 255]);
    assert_eq!(f.requests()[0].header("authorization"), Some("Bearer tok"));
    assert_eq!((downloads.requests()[0].path.as_str(), downloads.requests()[0].header("authorization")), ("/archive", None));
    // To a host that is not configured: nothing is sent.
    let e = fetch(Http::new(vec![f.at()], HashMap::new()).unwrap()).tarball_to_file(&b, &dest, &stop).await.unwrap_err();
    assert_eq!(e.message, format!("tarball/{b}: request failed"));
    assert_eq!(downloads.requests().len(), 1);
}

#[tokio::test]
async fn a_tarball_has_four_times_as_long_and_a_stop_cuts_it() {
    let f = Fake::new(|_| Answer::Stall(vec![7; 1000])).await;
    let (t, b) = (common::Temp::new(), "b".repeat(40));
    let dest = t.join("x.tgz");
    let c = content(&f, None, Duration::from_millis(100));
    let at = Instant::now();
    assert_eq!(c.tarball_to_file(&b, &dest, &Stop::default()).await.unwrap_err().message, format!("tarball/{b}: request timed out"));
    assert!((400..1500).contains(&at.elapsed().as_millis()));
    let (stop, c) = (Stop::default(), content(&f, None, LONG));
    let (out, ()) = tokio::join!(c.tarball_to_file(&b, &dest, &stop), async { tokio::time::sleep(Duration::from_millis(100)).await; stop.stop() });
    assert_eq!(out.unwrap_err().message, format!("tarball/{b}: aborted"));
    f.wait_cut(2).await;
    // A file that cannot be written.
    let f = Fake::new(|_| Answer::Http(200, vec![], vec![0; 100_000])).await;
    let e = content(&f, None, LONG).tarball_to_file(&b, &t.join("no/such/dir"), &Stop::default()).await.unwrap_err();
    assert_eq!(e.message, format!("tarball/{b}: request failed"));
}

// ---- Lambda ---------------------------------------------------------------------------------------------------------------------------

fn lambda(f: &Fake, keys: KeySource) -> Lambda {
    Lambda { http: f.http(), base: f.at(), region: "us-east-1".into(), keys }
}
fn example_keys() -> KeySource {
    KeySource::Fixed(Arc::new(Keys { id: "AKIDTEST".into(), secret: "dummysecret".into(), session: Some("dummysession".into()) }))
}

#[tokio::test]
async fn invokes_functions() {
    let f = Fake::replies(vec![
        status(202), status(200), Answer::Http(403, vec![("x-amzn-errortype", "AccessDeniedException".into())], b"{\"Message\":\"no\"}".to_vec()), Answer::Raw(vec![]),
        Answer::Raw(b"HTTP/1.1 400 X\r\nContent-Length: 50\r\n\r\n{\"mess".to_vec()), ok(json!({ "token": "t" })), Answer::Http(200, vec![("x-amz-function-error", "Unhandled".into())], b"{}".to_vec()),
        Answer::Http(200, vec![], vec![]),
    ]).await;
    let l = lambda(&f, example_keys());
    l.queue("fn:alias", &json!({ "a": 1, "t": "é" })).await.unwrap();
    assert_eq!(l.queue("fn", &json!({})).await.unwrap_err(), json!({ "name": "Error", "message": "fn: async invoke status 200", "$metadata": { "httpStatusCode": 200, "attempts": 1 } }));
    assert_eq!(l.queue("fn", &json!({})).await.unwrap_err(), json!({ "name": "AccessDeniedException", "message": "no", "$metadata": { "httpStatusCode": 403, "attempts": 1 } }));
    let e = l.queue("fn", &json!({})).await.unwrap_err();
    assert_eq!((e["code"].as_str(), e["$metadata"].clone()), (Some("ECONNRESET"), json!({ "attempts": 1 })));
    // The status came, the reason did not: no message, so that nobody guesses one.
    let e = l.queue("fn", &json!({})).await.unwrap_err();
    assert_eq!((e.get("message"), e["$metadata"]["httpStatusCode"].as_i64()), (None, Some(400)));
    assert_eq!(l.call("fn", &json!({ "action": "token" })).await.unwrap(), json!({ "token": "t" }));
    assert_eq!(l.call("fn", &json!({})).await.unwrap_err()["message"], "fn: Unhandled");
    assert_eq!(l.call("fn", &json!({})).await.unwrap(), Value::Null);
    let seen = f.requests();
    let h = |n: &str| seen[0].header(n);
    assert_eq!((seen[0].method.as_str(), seen[0].path.as_str(), seen[0].body.as_str()), ("POST", "/2015-03-31/functions/fn%3Aalias/invocations", "{\"a\":1,\"t\":\"é\"}"));
    assert_eq!((h("x-amz-invocation-type"), h("content-type"), h("x-amz-security-token")), (Some("Event"), Some("application/octet-stream"), Some("dummysession")));
    assert_eq!(h("x-amz-content-sha256"), Some("3103db2657a10ebdc4537d54a08114498db55ed4ab5e4e6955ed26b3e2dbc2fd")); // as the SDK sent it
    assert_eq!(seen[5].header("x-amz-invocation-type"), Some("RequestResponse"));
}

#[tokio::test]
async fn takes_the_instance_role_from_the_configured_metadata_service_once() {
    let metadata = Fake::new(|r| match (r.method.as_str(), r.path.as_str()) {
        ("PUT", "/latest/api/token") => Answer::Http(200, vec![], b"session".to_vec()),
        _ if r.header("x-aws-ec2-metadata-token") != Some("session") => status(401),
        ("GET", "/latest/meta-data/iam/security-credentials/") => Answer::Http(200, vec![], b"api-role".to_vec()),
        ("GET", "/latest/meta-data/iam/security-credentials/api-role") => ok(json!({ "AccessKeyId": "AKIDROLE", "SecretAccessKey": "s", "Token": "t", "Expiration": "2099-01-01T00:00:00Z" })),
        _ => status(404),
    }).await;
    let f = Fake::new(|_| status(202)).await;
    let l = lambda(&f, KeySource::Instance { metadata: metadata.at(), cached: Default::default() });
    l.queue("fn", &json!({})).await.unwrap();
    l.queue("fn", &json!({})).await.unwrap();
    assert!(f.requests()[1].header("authorization").unwrap().starts_with("AWS4-HMAC-SHA256 Credential=AKIDROLE/"));
    assert_eq!(metadata.requests().len(), 3);
    let none = Fake::replies(vec![]).await;
    let l = lambda(&f, KeySource::Instance { metadata: none.at(), cached: Default::default() });
    assert_eq!(l.queue("fn", &json!({})).await.unwrap_err()["name"], "CredentialsProviderError");
    assert_eq!(f.requests().len(), 2);
}

/// A metadata service that gives another key each time, and can leave fields out.
async fn role(without: &'static str) -> Fake {
    let n = AtomicUsize::new(0);
    Fake::new(move |r| match r.path.as_str() {
        "/latest/api/token" => Answer::Http(200, vec![], b"session\n".to_vec()),
        _ if r.header("x-aws-ec2-metadata-token") != Some("session") => status(401),
        "/latest/meta-data/iam/security-credentials/" => Answer::Http(200, vec![], b"api-role".to_vec()),
        _ => {
            let mut keys = json!({ "AccessKeyId": format!("AKID{}", n.fetch_add(1, Ordering::SeqCst)), "SecretAccessKey": "s", "Token": "t", "Expiration": "2099-01-01T00:00:00Z" });
            keys.as_object_mut().unwrap().remove(without);
            ok(keys)
        }
    }).await
}

/// Up to six hours of failures otherwise.
#[tokio::test]
async fn asks_for_new_credentials_when_aws_refuses_them() {
    let refusal = |name: &str| Answer::Http(403, vec![("x-amzn-errortype", name.into())], b"{}".to_vec());
    let f = Fake::replies(vec![status(202), refusal("AccessDeniedException"), refusal("ExpiredTokenException"), refusal("UnrecognizedClientException:http://x/"), status(202), status(202)]).await;
    let metadata = role("").await;
    let l = lambda(&f, KeySource::Instance { metadata: metadata.at(), cached: Default::default() });
    for _ in 0..6 {
        let _ = l.queue("fn", &json!({})).await;
    }
    let used: Vec<_> = f.requests().iter().map(|r| r.header("authorization").unwrap().split(['=', '/']).nth(1).unwrap().to_owned()).collect();
    // What the role may not do is not the fault of its keys.
    assert_eq!(used, ["AKID0", "AKID0", "AKID0", "AKID1", "AKID2", "AKID2"]);
}

#[tokio::test]
async fn refuses_role_credentials_without_a_session_token() {
    let (f, metadata) = (Fake::replies(vec![]).await, role("Token").await);
    let l = lambda(&f, KeySource::Instance { metadata: metadata.at(), cached: Default::default() });
    for asked in [3, 6] {
        assert_eq!(l.queue("fn", &json!({})).await.unwrap_err()["name"], "CredentialsProviderError");
        assert_eq!((metadata.requests().len(), f.requests().len()), (asked, 0)); // And they are not kept.
    }
}

/// NO_PROXY does not name the metadata service here. Its name does not exist, so nothing leaves this machine.
#[tokio::test]
async fn never_asks_a_proxy_for_credentials() {
    let (proxy, f) = (role("").await, Fake::replies(vec![]).await);
    let http = Http::new(vec![], HashMap::from([("HTTPS_PROXY".to_owned(), proxy.base.clone())])).unwrap();
    let metadata = Base::parse("X", "http://metadata.invalid", true, true).unwrap();
    let l = Lambda { http, base: f.at(), region: "us-east-1".into(), keys: KeySource::Instance { metadata, cached: Default::default() } };
    assert_eq!(l.queue("fn", &json!({})).await.unwrap_err()["name"], "CredentialsProviderError");
    assert_eq!(proxy.requests().len(), 0);
}

/// Through a proxy as the API host has one (ADR 0034). The name does not exist; the fake proxy sees it and opens nothing.
#[tokio::test]
async fn names_the_proxy_for_every_address_but_this_machine() {
    let proxy = Fake::new(|_| status(403)).await;
    let env = HashMap::from([("HTTPS_PROXY".to_owned(), proxy.base.clone())]);
    let outside = Base::parse("X", "https://api.github.invalid", true, false).unwrap();
    let c = GitHubContentFetcher::new(Http::new(vec![], env.clone()).unwrap(), outside, "o/r", None, LONG);
    assert!(c.latest().await.unwrap_err().message.starts_with("commits/main: Transport error"));
    let seen = proxy.requests();
    assert_eq!((seen.len(), seen[0].method.as_str(), seen[0].path.as_str()), (1, "CONNECT", "api.github.invalid:443"));
    let f = Fake::new(|_| ok(json!({ "sha": "b".repeat(40) }))).await;
    GitHubContentFetcher::new(Http::new(vec![], env).unwrap(), f.at(), "o/r", None, LONG).latest().await.unwrap();
    assert_eq!(proxy.requests().len(), 1);
}
