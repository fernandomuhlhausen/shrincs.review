//! The HMAC of `/internal/*` (ADR 0007, owner decision 2026-12-10; 01 §6.1, 03 §2.3 A). Mirrors checker/src/internal-hmac.ts.
//! Signed string: `<timestamp>.<delivery>.<body>`; HMAC-SHA256, lowercase hex, header value `sha256=<hex>`.
//! Not ported: signing, which only the callers of the API do.
use crate::{js::Ms, util::{hmac_hex, safe_equal}};

pub const HEADER_TIMESTAMP: &str = "x-shrincs-timestamp";
pub const HEADER_DELIVERY: &str = "x-shrincs-delivery";
pub const HEADER_SIGNATURE: &str = "x-shrincs-signature-256";
pub const HEADER_SIGNATURE_V2: &str = "x-shrincs-signature-v2-256";

/// Replay window in seconds.
pub const REPLAY_WINDOW_S: f64 = 300.0;

/// The four headers as received.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HmacHeaders {
    pub timestamp: Option<String>,
    pub delivery: Option<String>,
    pub signature: Option<String>,
    pub signature_v2: Option<String>,
}

/// What the v2 signature binds besides the body.
#[derive(Clone, Copy)]
pub struct RequestBinding<'a> {
    pub method: &'a str,
    pub path_with_query: &'a str,
}

/// Verify headers and body: the delivery ID, or the reason of the refusal. The replay window is checked after the
/// signature. With `req`, the v2 signature is required too; it binds the request to its method and path with query, against
/// replay on another endpoint and against stripping the header within the 300 s window.
pub fn verify_internal<'a>(secret: &str, h: &'a HmacHeaders, body: &str, now: Ms, req: Option<RequestBinding>) -> Result<&'a str, &'static str> {
    const MISSING: &str = "missing-signature-headers";
    let given = |v: &'a Option<String>| v.as_deref().filter(|v| !v.is_empty()).ok_or(MISSING);
    let (timestamp, delivery, signature) = (given(&h.timestamp)?, given(&h.delivery)?, given(&h.signature)?);
    let bound = match req { Some(r) => Some((r, given(&h.signature_v2)?)), None => None };
    let seconds = (9..=12).contains(&timestamp.len()) && timestamp.bytes().all(|b| b.is_ascii_digit());
    let id = (1..=100).contains(&delivery.len()) && delivery.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if !seconds || !id {
        return Err("malformed-signature-headers");
    }
    let payload = format!("{timestamp}.{delivery}.{body}");
    let matches = |text: &str, given: &str| safe_equal(&format!("sha256={}", hmac_hex(secret, text)), given);
    if !matches(&payload, signature) || bound.is_some_and(|(r, v2)| !matches(&format!("{}\n{}\n{payload}", r.method.to_uppercase(), r.path_with_query), v2)) {
        return Err("bad-signature");
    }
    if (now as f64 / 1000.0 - timestamp.parse::<f64>().unwrap()).abs() > REPLAY_WINDOW_S {
        return Err("outside-replay-window");
    }
    Ok(delivery)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures() {
        let sign = |text: &str| Some(format!("sha256={}", hmac_hex("k", text)));
        let mut h = HmacHeaders { timestamp: Some("1765000000".into()), delivery: Some("d-1".into()), signature: sign("1765000000.d-1.{}"), signature_v2: None };
        let at = 1_765_000_000_000;
        let req = Some(RequestBinding { method: "post", path_with_query: "/internal/x?a=1" });
        assert_eq!(verify_internal("k", &h, "{}", at + 300_000, None), Ok("d-1"));
        assert_eq!(verify_internal("k", &h, "{}", at + 300_001, None), Err("outside-replay-window"));
        assert_eq!(verify_internal("k", &h, "{} ", at, None), Err("bad-signature"));
        assert_eq!(verify_internal("k", &h, "{}", at, req), Err("missing-signature-headers"));
        h.signature_v2 = sign("POST\n/internal/x?a=1\n1765000000.d-1.{}");
        assert_eq!(verify_internal("k", &h, "{}", at, req), Ok("d-1"));
        assert_eq!(verify_internal("k", &h, "{}", at, Some(RequestBinding { method: "GET", path_with_query: "/internal/x?a=1" })), Err("bad-signature"));
        h.delivery = Some("d.1".into());
        assert_eq!(verify_internal("k", &h, "{}", at, req), Err("malformed-signature-headers"));
    }
}
