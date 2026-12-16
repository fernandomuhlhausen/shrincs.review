//! minisign signature verification (03 §2.3 A, Q-I16), so that the API only reports a protocol signature that verifies
//! against the exact bytes it serves. Never fails: malformed keys or signatures do not verify. Mirrors checker/src/minisign.ts.
//!
//! Formats: public key = base64("Ed" || key_id(8, little-endian) || ed25519_pk(32)).
//! .minisig = "untrusted comment: ..." / base64(alg(2) || key_id(8) || sig(64)) / "trusted comment: ..." /
//! base64(global_sig(64)). alg "Ed" signs the file bytes; "ED" signs BLAKE2b-512 of them. The global signature
//! covers sig(64) || trusted comment text.
use crate::js;
use blake2::{Blake2b512, Digest};
use ed25519_dalek::{Signature, VerifyingKey};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub struct MinisignResult {
    /// Why it does not verify.
    pub result: Result<(), &'static str>,
    /// Key ID of the public key, upper-case hex (as minisign prints it), when the key parses.
    pub key_id: Option<String>,
    pub trusted_comment: Option<String>,
}

/// Bytes 2 to 10 as minisign prints them.
fn printed_id(bytes: &[u8]) -> String {
    bytes[2..10].iter().rev().map(|b| format!("{b:02X}")).collect()
}

fn public_key(pubkey: &str) -> Option<Vec<u8>> {
    Some(js::base64_decode(js::trim(pubkey))).filter(|b| b.len() == 42 && b.starts_with(b"Ed"))
}

/// Key ID (upper-case hex) of a minisign public key line, or None when it does not parse.
pub fn minisign_key_id(pubkey: &str) -> Option<String> {
    public_key(pubkey).map(|b| printed_id(&b))
}

pub fn minisign_verify(message: &[u8], signature_file: &str, pubkey: &str) -> MinisignResult {
    let Some(key) = public_key(pubkey) else { return MinisignResult { result: Err("bad-public-key"), key_id: None, trusted_comment: None } };
    let text = signature_file.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let line = |i: usize| lines.get(i).copied().unwrap_or("");
    let (sig, global) = (js::base64_decode(line(1)), js::base64_decode(line(3)));
    let mut trusted_comment = None;
    let result = (|| {
        let trusted = line(2).strip_prefix("trusted comment: ").filter(|_| sig.len() == 74 && global.len() == 64).ok_or("bad-signature-file")?;
        let signed = match &sig[..2] { b"Ed" => message.to_vec(), b"ED" => Blake2b512::digest(message).to_vec(), _ => return Err("bad-algorithm") };
        if sig[2..10] != key[2..10] {
            return Err("key-id-mismatch");
        }
        trusted_comment = Some(trusted.to_owned());
        let verifying = VerifyingKey::from_bytes(key[10..].try_into().unwrap()).map_err(|_| "signature-mismatch")?;
        let verifies = |message: &[u8], signature: &[u8]| {
            use ed25519_dalek::Verifier;
            Signature::from_slice(signature).is_ok_and(|s| verifying.verify(message, &s).is_ok())
        };
        if !verifies(&signed, &sig[10..]) {
            return Err("signature-mismatch");
        }
        if verifies(&[&sig[10..], trusted.as_bytes()].concat(), &global) { Ok(()) } else { Err("trusted-comment-mismatch") }
    })();
    MinisignResult { result, key_id: Some(printed_id(&key)), trusted_comment }
}

// ---------------------------------------------------------------- keyring (ADR 0028, key rotation 2026-12-11)

/// One protocol signing key from `protocol/signing-keys.json`. Dates are UTC `YYYY-MM-DD`, inclusive.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinisignKey {
    pub key_id: String,
    pub pubkey: String,
    /// "current" | "retired"
    pub status: String,
    #[serde(default)]
    pub valid_from: Option<String>,
    #[serde(default)]
    pub valid_until: Option<String>,
}

/// Parse `protocol/signing-keys.json`. Entries whose key does not parse, or whose key_id disagrees with it, are dropped.
pub fn parse_keyring(json: &str) -> Vec<MinisignKey> {
    static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$").unwrap());
    let raw = js::parse(json).unwrap_or_default();
    raw.get("keys").and_then(Value::as_array).into_iter().flatten().filter_map(|k| {
        let text = |name: &str| k.get(name).and_then(Value::as_str);
        let date = |name: &str| text(name).filter(|d| DATE.is_match(d)).map(str::to_owned);
        let pubkey = text("pubkey")?;
        let key_id = minisign_key_id(pubkey).filter(|id| text("key_id") == Some(id))?;
        let status = text("status").filter(|s| matches!(*s, "current" | "retired"))?;
        Some(MinisignKey { key_id, pubkey: js::trim(pubkey).into(), status: status.into(), valid_from: date("valid_from"), valid_until: date("valid_until") })
    }).collect()
}

/// Key ID named inside a .minisig file (upper-case hex), or None.
pub fn minisign_signature_key_id(signature_file: &str) -> Option<String> {
    let text = signature_file.replace("\r\n", "\n");
    Some(js::base64_decode(text.split('\n').nth(1).unwrap_or(""))).filter(|s| s.len() == 74).map(|s| printed_id(&s))
}

/// The `Date: YYYY-MM-DD` header of a protocol text, or None.
pub fn protocol_date(text: &str) -> Option<String> {
    static DATE: LazyLock<std::sync::Arc<js::Regex>> = LazyLock::new(|| js::regex(r"^Date:\s*(\d{4}-\d{2}-\d{2})\s*$", "m").unwrap());
    let head = text.split('\n').take(12).collect::<Vec<_>>().join("\n");
    DATE.find(&head).map(|m| head[m.group(1).unwrap()].to_owned())
}

/// Verify a protocol version's signature against the key valid for it: the keyring key the signature names, if the
/// version's date lies inside that key's window. An unknown key, or a key outside its window, never verifies.
/// Returns the key ID of the signature (`signedBy`), or the reason.
pub fn minisign_verify_keyring(message: &[u8], signature_file: &str, keys: &[MinisignKey], version_date: Option<&str>) -> Result<String, &'static str> {
    let signed_by = minisign_signature_key_id(signature_file).ok_or("bad-signature-file")?;
    let key = keys.iter().find(|k| k.key_id == signed_by).ok_or("unknown-key")?;
    let in_window = version_date.is_some_and(|d| key.valid_from.as_deref().is_none_or(|from| from.is_empty() || d >= from) && key.valid_until.as_deref().is_none_or(|until| until.is_empty() || d <= until));
    if !in_window {
        return Err("key-not-valid-for-version");
    }
    minisign_verify(message, signature_file, &key.pubkey).result.map(|()| signed_by)
}

/// The keyring in effect: the repo's keys, plus a configured current key (e.g. MINISIGN_PUBKEY) if the repo lacks it.
/// A configured key not in the repo gets an open window and status "current".
pub fn effective_keyring(repo_keys: Vec<MinisignKey>, configured: Option<&str>) -> Vec<MinisignKey> {
    let mut keys = repo_keys;
    if let Some(configured) = configured && let Some(id) = minisign_key_id(configured) && !keys.iter().any(|k| k.key_id == id) {
        keys.insert(0, MinisignKey { key_id: id, pubkey: js::trim(configured).into(), status: "current".into(), valid_from: None, valid_until: None });
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn b64(b: &[u8]) -> String {
        base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b)
    }

    #[test]
    fn keyring() {
        let secret = SigningKey::from_bytes(&[7; 32]);
        let id = [1, 2, 3, 4, 5, 6, 7, 8];
        let pubkey = b64(&[b"Ed", &id[..], secret.verifying_key().as_bytes()].concat());
        let message = b"shrincs\nDate: 2026-12-11\n";
        let file = |alg: &[u8], signed: &[u8]| {
            let sig = secret.sign(signed).to_bytes();
            let global = secret.sign(&[&sig[..], b"note"].concat()).to_bytes();
            format!("untrusted comment: x\n{}\ntrusted comment: note\n{}\n", b64(&[alg, &id[..], &sig[..]].concat()), b64(&global))
        };
        let (plain, hashed) = (file(b"Ed", message), file(b"ED", &Blake2b512::digest(message)));
        let keys = effective_keyring(vec![], Some(&pubkey));
        let date = protocol_date(std::str::from_utf8(message).unwrap());
        assert_eq!((date.as_deref(), keys[0].key_id.as_str()), (Some("2026-12-11"), "0807060504030201"));
        for f in [&plain, &hashed] {
            assert_eq!(minisign_verify_keyring(message, f, &keys, date.as_deref()).as_deref(), Ok("0807060504030201"));
            assert_eq!(minisign_verify_keyring(b"other", f, &keys, date.as_deref()), Err("signature-mismatch"));
            assert_eq!(minisign_verify_keyring(message, &f.replace(": note", ": nota"), &keys, date.as_deref()), Err("trusted-comment-mismatch"));
            assert_eq!(minisign_verify_keyring(message, f, &keys, None), Err("key-not-valid-for-version"));
            assert_eq!(minisign_verify_keyring(message, f, &[], date.as_deref()), Err("unknown-key"));
        }
        let ring = format!(r#"{{"keys":[{{"key_id":"0807060504030201","pubkey":"{pubkey}","status":"retired","valid_from":null,"valid_until":"2026-12-10"}},{{"key_id":"X","pubkey":"{pubkey}","status":"current"}}]}}"#);
        let ring = parse_keyring(&ring);
        assert_eq!((ring.len(), minisign_verify_keyring(message, &plain, &ring, date.as_deref())), (1, Err("key-not-valid-for-version")));
        // A key that is no point of the curve: Bun 1.4.5 takes it, and nothing verifies against it. It is no "bad-public-key".
        let mut wrong = b64(&[b"Ed", &id[..], &[2; 32]].concat());
        let r = minisign_verify(message, &plain, &wrong);
        assert!(VerifyingKey::from_bytes(&[2; 32]).is_err());
        assert_eq!((r.result, r.trusted_comment.as_deref()), (Err("signature-mismatch"), Some("note")));
        wrong.truncate(20);
        assert_eq!(minisign_verify(message, &plain, &wrong).result, Err("bad-public-key"));
    }
}
