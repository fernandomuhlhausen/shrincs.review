//! The one AWS call the API makes: invoking a Lambda function. The API host uses it for `broker-reporter` (tokens) and for the
//! automatic reviewer. TypeScript uses `@aws-sdk/client-lambda` for this; the requests are the same but for headers that only
//! describe the SDK.
//!
//! Credentials are the ones the configuration names: fixed keys, or the instance role from a metadata service whose address is
//! set. Nothing looks for them in `~/.aws`, and no address has a default (http_client.rs).
use crate::{http_client::{Base, Fault, Http, read, send, within}, js::{self, Ms, Utf8}, util::hex};
use hmac::{Hmac, Mac};
use parking_lot::Mutex;
use reqwest::Method;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{sync::Arc, time::{Duration, SystemTime, UNIX_EPOCH}};

#[derive(Clone)]
pub struct Keys {
    pub id: String,
    pub secret: String,
    pub session: Option<String>,
}

pub enum KeySource {
    Fixed(Arc<Keys>),
    /// The role of the instance, kept until five minutes before it expires.
    Instance { metadata: Base, cached: Mutex<Option<(Arc<Keys>, Ms)>> },
}

pub fn system_now() -> Ms {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as Ms
}

impl KeySource {
    async fn get(&self, http: &Http) -> Result<Arc<Keys>, ()> {
        let (metadata, cached) = match self { KeySource::Fixed(k) => return Ok(k.clone()), KeySource::Instance { metadata, cached } => (metadata, cached) };
        if let Some((keys, until)) = &*cached.lock() && system_now() < *until {
            return Ok(keys.clone());
        }
        let text = |r| async { Ok::<_, Fault>(js::from_utf8(&read(r).await?).into_owned()) };
        let fetched = within(Duration::from_secs(5), async {
            let ok = |r: reqwest::Response| if r.status().is_success() { Ok(r) } else { Err(Fault::Body) };
            let token = http.request_direct(Method::PUT, &metadata.at("/latest/api/token")).header("x-aws-ec2-metadata-token-ttl-seconds", "21600");
            let token = text(ok(send(token).await?)?).await?;
            let get = |path: String| send(http.request_direct(Method::GET, &metadata.at(&path)).header("x-aws-ec2-metadata-token", token.trim()));
            let role = text(ok(get("/latest/meta-data/iam/security-credentials/".into()).await?)?).await?;
            let role = js::encode_uri_component(role.lines().next().unwrap_or("").trim());
            let body = text(ok(get(format!("/latest/meta-data/iam/security-credentials/{role}")).await?)?).await?;
            js::parse(&body).ok_or(Fault::Body)
        }).await.map_err(drop)?;
        let field = |k: &str| fetched.get(k).and_then(Value::as_str).filter(|v| !v.is_empty()).map(str::to_owned);
        // The keys of a role are temporary and worth nothing without their session token.
        let keys = Arc::new(Keys { id: field("AccessKeyId").ok_or(())?, secret: field("SecretAccessKey").ok_or(())?, session: Some(field("Token").ok_or(())?) });
        let until = field("Expiration").and_then(|e| js::parse_date(&e)).ok_or(())? - 5 * 60_000;
        *cached.lock() = Some((keys.clone(), until));
        Ok(keys)
    }

    /// After AWS refused them: the next call asks the metadata service again. Otherwise keys that a changed role or clock made useless
    /// would be used for up to six hours.
    fn invalidate(&self, refused: &Arc<Keys>) {
        if let KeySource::Instance { cached, .. } = self {
            cached.lock().take_if(|(keys, _)| Arc::ptr_eq(keys, refused));
        }
    }
}

/// The errors that say that the credentials, not the request, are refused.
fn refuses_credentials(e: &InvokeError) -> bool {
    matches!(e["name"].as_str(), Some("ExpiredTokenException" | "UnrecognizedClientException" | "InvalidClientTokenId" | "ExpiredToken"))
}

fn hmac(key: &[u8], text: &str) -> Vec<u8> {
    let mut m = Hmac::<Sha256>::new_from_slice(key).expect("any length");
    m.update(text.as_bytes());
    m.finalize().into_bytes().to_vec()
}

/// What one signature covers. `headers`: names in lower case, sorted.
struct Signed<'a> {
    method: &'a str,
    /// Encoded once more than in the request, as every service but S3 wants it.
    path: String,
    query: &'a str,
    headers: &'a [(&'a str, String)],
    payload_sha256: &'a str,
}

/// Signature Version 4: the `Authorization` header. `at` is `YYYYMMDDTHHMMSSZ`.
fn sign(r: &Signed, keys: &Keys, region: &str, service: &str, at: &str) -> String {
    let day = &at[..8];
    let names = r.headers.iter().map(|h| h.0).collect::<Vec<_>>().join(";");
    let headers: String = r.headers.iter().map(|(k, v)| format!("{k}:{}\n", v.trim())).collect();
    let canonical = format!("{}\n{}\n{}\n{headers}\n{names}\n{}", r.method, r.path, r.query, r.payload_sha256);
    let scope = format!("{day}/{region}/{service}/aws4_request");
    let text = format!("AWS4-HMAC-SHA256\n{at}\n{scope}\n{}", hex(&Sha256::digest(canonical)));
    let key = [region, service, "aws4_request"].iter().fold(hmac(format!("AWS4{}", keys.secret).as_bytes(), day), |k, part| hmac(&k, part));
    format!("AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={names}, Signature={}", keys.id, hex(&hmac(&key, &text)))
}

pub struct Lambda {
    pub http: Http,
    /// https://lambda.<region>.amazonaws.com
    pub base: Base,
    pub region: String,
    pub keys: KeySource,
}

/// An answer, read whole.
struct Answer {
    status: u16,
    /// The function itself failed: "Unhandled".
    function_error: Option<String>,
    body: Vec<u8>,
}

/// An error as the SDK throws it: `{ name, message, code, $metadata }`. `message` is left out when the error itself could not be
/// read.
pub type InvokeError = Value;

impl Lambda {
    async fn send(&self, function: &str, kind: &str, payload: Vec<u8>) -> Result<Answer, InvokeError> {
        let keys = self.keys.get(&self.http).await.map_err(|()| json!({ "name": "CredentialsProviderError", "message": "Could not load credentials" }))?;
        let path = format!("/2015-03-31/functions/{}/invocations", js::encode_uri_component(function));
        let iso = js::iso(system_now());
        let at = format!("{}Z", iso[..19].replace(['-', ':'], ""));
        let digest = hex(&Sha256::digest(&payload));
        let mut headers = vec![
            ("content-type", "application/octet-stream".to_owned()), ("host", self.base.host()), ("x-amz-content-sha256", digest.clone()), ("x-amz-date", at.clone()),
            ("x-amz-invocation-type", kind.to_owned()),
        ];
        headers.extend(keys.session.clone().map(|s| ("x-amz-security-token", s)));
        let signed = Signed { method: "POST", path: path.replace('%', "%25"), query: "", headers: &headers, payload_sha256: &digest };
        let authorization = sign(&signed, &keys, &self.region, "lambda", &at);
        let mut request = self.http.request(Method::POST, &self.base.at(&path)).header("authorization", authorization);
        for (k, v) in headers.iter().filter(|h| h.0 != "host") {
            request = request.header(*k, v);
        }
        let transport = |f: Fault, status: Option<u16>| {
            let code = match f { Fault::Transport(code) if !code.is_empty() => code, Fault::Transport(_) | Fault::Body => "ECONNRESET", Fault::Timeout => "ETIMEDOUT", Fault::Redirect => "ERR_UNSUPPORTED_REDIRECT" };
            match status {
                None => json!({ "name": "TypeError", "message": format!("{code}: the invoke got no answer"), "code": code, "$metadata": { "attempts": 1 } }),
                // The status came, what it means did not.
                Some(s) => json!({ "name": "TypeError", "code": code, "$metadata": { "httpStatusCode": s, "attempts": 1 } }),
            }
        };
        let response = send(request.body(payload)).await.map_err(|f| transport(f, None))?;
        let status = response.status().as_u16();
        let header = |name: &str| response.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_owned);
        let (function_error, error_type) = (header("x-amz-function-error"), header("x-amzn-errortype"));
        let body = read(response).await.map_err(|f| transport(f, Some(status)))?;
        if status < 300 {
            return Ok(Answer { status, function_error, body });
        }
        let error = service_error(status, error_type, &body);
        if refuses_credentials(&error) {
            self.keys.invalidate(&keys);
        }
        Err(error)
    }

    /// Runs the function and gives its answer (InvocationType RequestResponse).
    pub async fn call(&self, function: &str, payload: &Value) -> Result<Value, InvokeError> {
        let a = self.send(function, "RequestResponse", js::stringify(payload).into_utf8()).await?;
        if let Some(e) = a.function_error {
            return Err(json!({ "name": "Error", "message": format!("{function}: {e}") }));
        }
        if a.body.is_empty() {
            return Ok(Value::Null);
        }
        js::parse(&js::from_utf8(&a.body)).ok_or_else(|| json!({ "name": "SyntaxError", "message": "the function's answer is not JSON" }))
    }

    /// Queues the event and does not wait for the function (InvocationType Event): `asyncLambdaInvoker` of api/src/autoreview.ts.
    pub async fn queue(&self, function: &str, payload: &Value) -> Result<(), InvokeError> {
        let a = self.send(function, "Event", js::stringify(payload).into_utf8()).await?;
        if a.status != 202 {
            return Err(json!({ "name": "Error", "message": format!("{function}: async invoke status {}", a.status), "$metadata": { "httpStatusCode": a.status, "attempts": 1 } }));
        }
        Ok(())
    }
}

/// How the SDK reads a refusal: the name from the header or the body, without a namespace or an address behind it.
fn service_error(status: u16, header: Option<String>, body: &[u8]) -> InvokeError {
    let metadata = json!({ "httpStatusCode": status, "attempts": 1 });
    let text = js::from_utf8(body);
    let parsed = if text.is_empty() { Some(json!({})) } else { js::parse(&text) };
    let Some(parsed) = parsed else {
        let first = text.trim_start().chars().next().unwrap_or(' ');
        let message = format!("JSON Parse error: Unrecognized token '{first}'\n  Deserialization error: to see the raw response, inspect the hidden field {{error}}.$response on this object.");
        return json!({ "name": "SyntaxError", "message": message, "$metadata": metadata });
    };
    let field = |names: &[&str]| names.iter().find_map(|n| parsed.get(*n)?.as_str()).map(str::to_owned);
    let name = header.or_else(|| field(&["code", "__type"])).map(|n| {
        let n = n.split(',').next().unwrap_or("").split(':').next().unwrap_or("");
        n.rsplit('#').next().unwrap_or("").to_owned()
    });
    json!({ "name": name.unwrap_or("Unknown".into()), "message": field(&["message", "Message"]).unwrap_or("UnknownError".into()), "$metadata": metadata })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example of AWS's documentation ("GET iam ListUsers", 2015-08-30), with its published example keys.
    #[test]
    fn documented_signature() {
        let keys = Keys { id: "AKIDEXAMPLE".into(), secret: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY".into(), session: None };
        let headers = [("content-type", "application/x-www-form-urlencoded; charset=utf-8".to_owned()), ("host", "iam.amazonaws.com".into()), ("x-amz-date", "20150830T123600Z".into())];
        let r = Signed { method: "GET", path: "/".into(), query: "Action=ListUsers&Version=2010-05-08", headers: &headers, payload_sha256: &hex(&Sha256::digest("")) };
        assert!(sign(&r, &keys, "us-east-1", "iam", "20150830T123600Z").ends_with("Signature=5d672d79c15b13162d9279b0855cfba6789a8edb4c82c400e06b5924a6f2b5d7"));
    }

    /// What `@aws-sdk/client-lambda` 3.1188.0 throws under Bun 1.4.5 for the same answers.
    #[test]
    fn refusals_as_the_sdk_reads_them() {
        let e = |status, header: Option<&str>, body: &str| {
            let e = service_error(status, header.map(str::to_owned), body.as_bytes());
            (e["name"].as_str().unwrap().to_owned(), e["message"].as_str().unwrap().to_owned())
        };
        let want = |n: &str, m: &str| (n.to_owned(), m.to_owned());
        assert_eq!(e(403, Some("AccessDeniedException"), r#"{"Message":"User: x is not authorized"}"#), want("AccessDeniedException", "User: x is not authorized"));
        assert_eq!(e(403, Some("AccessDeniedException:http://internal.amazon.com/coral/"), r#"{"message":"low"}"#), want("AccessDeniedException", "low"));
        assert_eq!(e(400, None, r#"{"__type":"com.amazonaws#InvalidRequestContentException","message":"m"}"#), want("InvalidRequestContentException", "m"));
        assert_eq!(e(502, None, ""), want("Unknown", "UnknownError"));
        assert!(e(500, None, "<html>bad</html>").1.starts_with("JSON Parse error: Unrecognized token '<'"));
    }
}
