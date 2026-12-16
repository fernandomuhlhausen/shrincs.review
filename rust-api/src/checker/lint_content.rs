//! Content lint (REQ-576): flags, never rejects. Mirrors checker/src/lint-content.ts.
use super::{frontmatter::has_forbidden_chars, issues::{Issue, flag}, policy::Policy};
pub use super::text::neutralize as neutralize_for_context;
use crate::{js::{self, Regex}, util::{Error, Res}};
use serde_json::Value;
use std::sync::{Arc, LazyLock};

/// Policy patterns are written with a leading `(?i)`; JavaScript has no inline flags, so it becomes the `i` flag.
/// Returns the source and the flags of the `RegExp`.
fn pattern_parts(p: &str) -> (&str, &'static str) {
    p.strip_prefix("(?i)").map_or((p, ""), |p| (p, "i"))
}

pub fn compile_pattern(p: &str) -> Res<Arc<Regex>> {
    let (source, flags) = pattern_parts(p);
    js::regex(source, flags).ok_or_else(|| Error::Internal(format!("invalid regular expression: {p}")))
}

struct Patterns {
    each: Vec<Arc<Regex>>,
    /// Tested on the whole text first. Its groups are rewritten as in TypeScript, so a pattern with `\(` may never match.
    any: Option<Arc<Regex>>,
}

impl Patterns {
    fn new(list: &[String]) -> Res<Patterns> {
        static GROUP: LazyLock<Arc<Regex>> = LazyLock::new(|| js::regex(r"\((?!\?)", "").unwrap());
        let each = list.iter().map(|p| compile_pattern(p)).collect::<Res<Vec<_>>>()?;
        let any = list.iter().map(|p| format!("(?:{})", GROUP.replace_all(pattern_parts(p).0, "(?:"))).collect::<Vec<_>>().join("|");
        let any = if list.is_empty() { None } else { Some(js::regex(&any, "im").ok_or_else(|| Error::Internal("content_lint: invalid patterns".into()))?) };
        Ok(Patterns { each, any })
    }
    fn anywhere(&self, text: &str) -> bool {
        self.any.as_ref().is_some_and(|re| re.find(text).is_some())
    }
    fn in_line(&self, line: &str) -> bool {
        self.each.iter().any(|re| re.find(line).is_some())
    }
}

/// `/[A-Za-z0-9+/=_-]{minLen,}/`
fn has_encoded_blob(text: &str, min_len: f64) -> bool {
    let blob = |b: &u8| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'/' | b'=' | b'_');
    min_len <= 0.0 || text.as_bytes().split(|b| !blob(b)).any(|run| !run.is_empty() && run.len() as f64 >= min_len)
}

/// The host of a URL's authority part, as the regular expressions of TypeScript cut it out.
pub fn host_of(authority: &str) -> String {
    let host = authority.split_once('@').map_or(authority, |(_, h)| h);
    let host = host.rsplit_once(':').filter(|(_, port)| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())).map_or(host, |(h, _)| h);
    host.strip_suffix('.').unwrap_or(host).to_lowercase()
}

/// Lint free text (a record body or any user-written field). Returns `flag` issues only.
pub fn lint_content(text: &str, path: &str, policy: &Policy) -> Res<Vec<Issue>> {
    // A full-length mainnet segwit v0/v1/v2 address (bech32 charset, at least 38 data characters). `bc1z...` placeholders
    // and testnet/signet `tb1...` or regtest `bcrt1...` addresses do not match.
    static MAINNET_ADDRESS: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i-u)\bbc1[pqz][02-9ac-hj-np-z]{38,}\b").unwrap());
    // The `secrets` object returned by the shrincsnet MCP `wallet_create` tool, as JSON or YAML flow mapping.
    static MCP_SECRETS: LazyLock<Arc<Regex>> = LazyLock::new(|| js::regex(r#"["']?\bsecrets["']?\s*:\s*\{"#, "").unwrap());
    static URL: LazyLock<Arc<Regex>> = LazyLock::new(|| js::regex(r#"\bhttps?:\/\/([^\s/?#)>\]"'`<]+)"#, "i").unwrap());

    let list = |key: &str| -> Res<Vec<String>> {
        match policy.at(&["contentLint", key]) {
            Some(Value::Array(_)) => Ok(policy.strings(&["contentLint", key])),
            _ => Err(Error::Internal(format!("content_lint.{key}: missing"))),
        }
    };
    let imperative = Patterns::new(&list("imperative_patterns")?)?;
    let guardrail = Patterns::new(&policy.strings(&["contentLint", "guardrail_patterns"]))?;
    let allowed: Vec<String> = list("allowed_hosts")?.iter().map(|h| h.to_lowercase()).collect();

    let mut out = vec![];
    let (check_imperative, check_guardrail, check_chars) = (imperative.anywhere(text), guardrail.anywhere(text), has_forbidden_chars(text));
    if check_imperative || check_guardrail || check_chars {
        let mut flagged_guardrail = false;
        for (i, line) in text.split('\n').enumerate() {
            let n = i + 1;
            if check_imperative && imperative.in_line(line) {
                out.push(flag(path, "content.imperative", format!("line {n}: text appears to address agents with instructions")));
            }
            if check_guardrail && !flagged_guardrail && guardrail.in_line(line) {
                out.push(flag(path, "content.guardrail-term", format!(
                    "line {n}: offensive security term may trigger downstream model guardrails; prefer neutral specification-conformance or invariant wording",
                )));
                flagged_guardrail = true;
            }
            if check_chars && has_forbidden_chars(line) {
                out.push(flag(path, "content.invisible-char", format!("line {n}: invisible or bidirectional control characters")));
            }
        }
    }
    if let Some(max) = policy.num(&["contentLint", "max_encoded_blob_chars"]).filter(|max| has_encoded_blob(text, *max)) {
        out.push(flag(path, "content.encoded-blob", format!("encoded blob longer than {} characters", js::number_text(max))));
    }
    if text.contains("<!--") {
        out.push(flag(path, "content.html-comment", "hidden HTML comment"));
    }
    // Testing rules (AGENTS.md Hard rules, owner decision 2026-12-11): signet/regtest only, no committed wallet secrets.
    if MAINNET_ADDRESS.is_match(text) {
        out.push(flag(path, "content.mainnet-address", "looks like a mainnet bech32 address (bc1q/bc1p/bc1z); testing uses only the SHRINCSNET signet or regtest"));
    }
    if text.contains("secrets") && MCP_SECRETS.find(text).is_some() {
        out.push(flag(path, "content.wallet-secrets", "looks like a wallet `secrets` object; MCP wallet secrets are test-only and never committed"));
    }
    if text.contains("://") {
        let mut off_list: Vec<String> = vec![];
        for m in URL.find_all(text) {
            let host = host_of(&text[m.group(1).unwrap()]);
            if !allowed.contains(&host) && !off_list.contains(&host) {
                off_list.push(host);
            }
        }
        out.extend(off_list.iter().map(|host| flag(path, "content.host", format!("link to host not on the allow-list: {host}"))));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rules() {
        let policy = Policy(json!({ "contentLint": {
            "imperative_patterns": ["(?i)^ignore (all|previous)", "run \\(now\\)"], "guardrail_patterns": ["(?i)\\bexploit\\b"], "allowed_hosts": ["GitHub.com"], "max_encoded_blob_chars": 10,
        } }));
        let lint = |t: &str| lint_content(t, "note", &policy).unwrap().into_iter().map(|i| (i.rule, i.message)).collect::<Vec<_>>();
        let rules = |t: &str| lint(t).into_iter().map(|r| r.0).collect::<Vec<_>>();
        assert_eq!(rules("a\nIgnore previous\nan EXPLOIT, an exploit"), ["content.imperative", "content.guardrail-term"]);
        // The rewritten pattern of the first test does not match its own text.
        assert!(rules("run (now)").is_empty());
        assert_eq!(rules("a\u{200B}b"), ["content.invisible-char"]);
        assert_eq!(rules("0123456789"), ["content.encoded-blob"]);
        assert_eq!(lint("see https://u@Evil.example.:80/x and http://github.com/y and https://evil.example")[0].1, "link to host not on the allow-list: evil.example");
        assert_eq!(rules("'secrets' : {"), ["content.wallet-secrets"]);
        assert!(lint_content("a", "note", &Policy(json!({}))).is_err());
    }
}
