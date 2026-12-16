//! Automatic review designations (ADR 0035). Mirrors checker/src/auto-review.ts.
//! Not ported: prompts and the panel's vote, which only the Lambda uses.
use super::model::{RecordFile, SEVERITIES};
use crate::{js, util::{Error, Res, strings}};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{borrow::Cow, collections::HashMap, sync::LazyLock};

pub const AUTO_REVIEW_VERDICTS: [&str; 5] = ["valid", "invalid", "duplicate", "needs-info", "out-of-scope"];

/// A validated answer of the panel, or of one of its members.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoReviewOutput {
    pub verdict: String,
    pub severity: Option<String>,
    #[serde(serialize_with = "js::serialize_num")]
    pub confidence: f64,
    pub citations: Vec<Value>,
    pub duplicate_of: Option<String>,
    pub reasoning: String,
    /// The record depends on a formal proof or claims one is wrong, incomplete or unrepresentative (prover rule).
    pub proof_related: bool,
}

pub const CITATION_CHECKS: [&str; 3] = ["supports", "contradicts", "not-found"];
pub const REASONING_MAX_WORDS: usize = 300;

/// How conservative a citation judgement is: when one file is judged twice, the higher rank wins.
fn check_rank(check: &str) -> u8 {
    match check { "contradicts" => 2, "not-found" => 1, _ => 0 }
}

/// Keep only bounded, conflicting panel counts from a signed result or snapshot.
pub fn citation_panel_counts(raw: Option<&Value>, panel_size: usize) -> Option<Value> {
    let raw = raw?.as_object().filter(|_| panel_size >= 2)?;
    let mut counts = [0.0; 3];
    for (n, key) in counts.iter_mut().zip(CITATION_CHECKS) {
        *n = raw.get(key)?.as_f64().filter(|n| n.fract() == 0.0 && *n >= 0.0)?;
    }
    if counts.iter().filter(|n| **n > 0.0).count() < 2 || counts.iter().sum::<f64>() > panel_size.min(32) as f64 {
        return None;
    }
    let [supports, contradicts, not_found] = counts.map(|n| n as i64);
    Some(json!({ "supports": supports, "contradicts": contradicts, "not-found": not_found }))
}

/// Strict validation. Unknown keys, wrong types or out-of-range values fail. A single ```json fence is tolerated.
/// The inner error is `error` of `{ ok: false, error }`. `kind` is "finding" or "object"; `citations` are the job's `CitationRef`s.
/// `panel_size` is 0 by default: model parsing never supplies one, so a model cannot author its own vote counts.
pub fn parse_auto_review_output(text: &str, kind: &str, citations: &[Value], panel_size: usize) -> Res<Result<AutoReviewOutput, String>> {
    match check_output(text, kind, citations, panel_size) {
        Ok(v) => Ok(Ok(v)),
        Err(Some(error)) => Ok(Err(error)),
        Err(None) => Err(Error::Internal("TypeError: an input citation is null".into())),
    }
}

/// The error None is the exception that TypeScript throws at an input citation that is null.
fn check_output(text: &str, kind: &str, citations: &[Value], panel_size: usize) -> Result<AutoReviewOutput, Option<String>> {
    static FINDING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^FND-[0-9]{6,}$").unwrap());
    let refuse = |error: &str| Err(Some(error.to_owned()));
    let mut t = js::trim(text);
    if let Some(body) = js::regex(r"^```(?:json)?\s*\n([\s\S]*?)\n```$", "").unwrap().find(t).and_then(|m| m.group(1)) {
        t = js::trim(&t[body]);
    }
    let Some(v) = js::parse(t) else { return refuse("not JSON") };
    let Some(o) = v.as_object() else { return refuse("not an object") };
    const ALLOWED: [&str; 7] = ["verdict", "severity", "confidence", "citations", "duplicate_of", "reasoning", "proof_related"];
    if let Some(k) = o.keys().find(|k| !ALLOWED.contains(&k.as_str())) {
        return refuse(&format!("unknown key {k}"));
    }
    let given = |key: &str| o.get(key).filter(|v| !v.is_null());
    let one_of = |v: Option<&Value>, list: &[&'static str]| v.and_then(Value::as_str).and_then(|s| list.iter().copied().find(|x| *x == s));
    let Some(verdict) = one_of(o.get("verdict"), &AUTO_REVIEW_VERDICTS) else { return refuse("verdict") };
    let mut severity = one_of(given("severity"), &SEVERITIES);
    if severity.is_none() && given("severity").is_some() {
        return refuse("severity");
    }
    if kind == "finding" && verdict == "valid" && severity.is_none() {
        return refuse("severity required for a valid finding");
    }
    if kind == "object" {
        severity = None;
    }
    let Some(confidence) = o.get("confidence").and_then(Value::as_f64).filter(|c| (0.0..=1.0).contains(c)) else { return refuse("confidence") };
    let Some(judged) = o.get("citations").and_then(Value::as_array) else { return refuse("citations") };
    // A record may cite one file at several line ranges, so the input can hold the same pin and path more than once.
    // The output may list a pin and path at most as often as the input does (matching on line ranges would reject a
    // model that writes "765-787" as "L765-L787").
    let mut allowance: HashMap<(Cow<str>, Cow<str>), usize> = HashMap::new();
    for c in citations {
        if c.is_null() {
            return Err(None);
        }
        *allowance.entry((js::text_of(c.get("pin")), js::text_of(c.get("path")))).or_default() += 1;
    }
    let mut cits: Vec<Value> = vec![];
    let same = |x: &Value, r: &Value| x.get("pin") == r.get("pin") && x.get("path") == r.get("path");
    for r in judged {
        if !(r.is_object() || r.is_array()) {
            return refuse("citation");
        }
        let text = |key: &str| r.get(key).and_then(Value::as_str);
        let (Some(pin), Some(path), Some(check)) = (text("pin"), text("path"), one_of(r.get("check"), &CITATION_CHECKS)) else { return refuse("citation fields") };
        // A citation that was not in the input was never fetched, so it cannot be checked: drop it. Rejecting the whole
        // output for it left findings with no designation at all (production 2026-12-13..15: findings with `pins: []`
        // or more than 20 pins, where models cite files named in the record's text; panel "no votes").
        let Some(left) = allowance.get_mut(&(pin.into(), path.into())) else { continue };
        if *left == 0 {
            // Models often judge one file twice. Rejecting the whole output for that left hundreds of findings with no
            // designation at all (production 2026-12-13..15: "duplicate citation", panel "no votes"). Fold the extra
            // judgement into the earlier one instead, keeping the more conservative check so a "contradicts" is never lost.
            if let Some(prev) = cits.iter_mut().rev().find(|x| same(x, r)) && check_rank(check) > check_rank(prev["check"].as_str().unwrap_or("")) {
                prev["check"] = check.into();
            }
            continue;
        }
        *left -= 1;
        let mut c = json!({ "pin": pin, "path": path });
        if let Some(lines) = text("lines") { c["lines"] = lines.into() }
        c["check"] = check.into();
        if let Some(note) = text("note") { c["note"] = js::slice(note, 0, 500).into() }
        if let Some(counts) = citation_panel_counts(r.get("panel_counts"), panel_size) { c["panel_counts"] = counts }
        cits.push(c);
    }
    // Every cited excerpt must be judged.
    if let Some(c) = citations.iter().find(|c| !cits.iter().any(|x| same(x, c))) {
        return refuse(&format!("citation {} {} not judged", js::text_of(c.get("pin")), js::text_of(c.get("path"))));
    }
    let duplicate_of = given("duplicate_of").and_then(Value::as_str).filter(|d| FINDING.is_match(d));
    if given("duplicate_of").is_some() {
        if duplicate_of.is_none() {
            return refuse("duplicate_of");
        }
        if verdict != "duplicate" {
            return refuse("duplicate_of is only valid when verdict is duplicate");
        }
    }
    if verdict == "duplicate" && duplicate_of.is_none() {
        return refuse("duplicate verdict needs duplicate_of");
    }
    let Some(reasoning) = o.get("reasoning").and_then(Value::as_str).map(js::trim).filter(|r| (1..=REASONING_MAX_WORDS).contains(&r.split(js::is_space).filter(|w| !w.is_empty()).count())) else {
        return refuse("reasoning");
    };
    let proof_related = match o.get("proof_related") { None => false, Some(Value::Bool(b)) => *b, Some(_) => return refuse("proof_related") };
    Ok(AutoReviewOutput {
        verdict: verdict.into(), severity: severity.map(str::to_owned), confidence, citations: cits, duplicate_of: duplicate_of.map(str::to_owned), reasoning: reasoning.into(), proof_related,
    })
}

/// Minimum model confidence for an unconfirmed `valid` designation on a TVS-* or ADP-* deliverable to auto-accept.
pub const DELIVERABLE_CONFIRM_MIN_CONFIDENCE: f64 = 0.75;

/// Whether auto-review reasoning explicitly admits that vectors, adapters, or harness execution could not be verified.
pub fn has_unverified_execution_caveat(reasoning: &str) -> bool {
    static CAVEAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!(
        r"(?i-u)\b(could not (be )?verif|cannot (be )?verif|can't (be )?verif|unable to (verif|execut|run)|not independently (verif|execut)",
        r"|without (running|executing|verifying) (the )?(harness|vectors|adapter|tests?)|harness( output)? (could|can) ?not be|(test )?vectors (could|can) ?not be)\b",
    )).unwrap());
    CAVEAT.is_match(reasoning)
}

/// Whether `object` is a cross-test vector set (`TVS-*`) or adapter (`ADP-*`) whose execution requires verification.
pub fn is_execution_deliverable(object: &str) -> bool {
    object.starts_with("TVS-") || object.starts_with("ADP-")
}

fn needs_confirmation_at(severity: Option<&str>) -> bool {
    matches!(severity, Some("high" | "critical"))
}

/// "decides" or "provisional". `opts` of TypeScript: `object`, `claimed_severity`, `confidence`, `reasoning`.
pub fn designation_effect(
    kind: &str, severity: Option<&str>, verdict: &str, object: Option<&str>, claimed_severity: Option<&str>, confidence: Option<f64>, reasoning: Option<&str>,
) -> &'static str {
    let provisional = verdict == "valid" && if kind == "object" {
        object.is_some_and(is_execution_deliverable)
            && (reasoning.is_some_and(has_unverified_execution_caveat) || confidence.is_some_and(|c| c < DELIVERABLE_CONFIRM_MIN_CONFIDENCE))
    } else {
        needs_confirmation_at(severity.or(claimed_severity))
    };
    if provisional { "provisional" } else { "decides" }
}

/// Prover rule detection from the record alone: any target or link to a proof node (PRF-*), any reference to a
/// `PIN-*-sa-lean-*` pin, or a `PIN-*-libshrincs` pin cited at a proof path. The caller adds the model's own flag.
pub fn is_proof_related(record: &RecordFile) -> bool {
    /// A pinned proof path: `.v` / `.lean` files or a proof directory.
    static PROOF_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i-u)(^|/)(proofs?|lean|rocq|coq|theories)(/|$)|\.(v|lean)$").unwrap());
    static SA_LEAN_PIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^PIN-[A-Za-z0-9]+-sa-lean-").unwrap());
    static LIBSHRINCS_PIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^PIN-[A-Za-z0-9]+-libshrincs(?-u:\b)").unwrap());
    let items = |key: &str| record.get(key).and_then(Value::as_array).into_iter().flatten();
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let mut ids = strings(record.get("targets")).into_iter().chain(items("links").filter_map(|l| text(l, "target")));
    ids.any(|id| id.starts_with("PRF-") || SA_LEAN_PIN.is_match(&id)) || items("pins").any(|p| text(p, "pin").is_some_and(|pin| {
        SA_LEAN_PIN.is_match(&pin) || (LIBSHRINCS_PIN.is_match(&pin) && text(p, "path").is_some_and(|path| PROOF_PATH.is_match(&path)))
    }))
}

/// Designation as derive.ts sees it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Designation {
    pub object: String,
    pub verdict: String,
    pub severity: Option<String>,
    pub duplicate_of: Option<String>,
    /// "decides" | "provisional"
    pub effect: String,
    pub confirmed: bool,
    /// ISO time of the designation (start of the overturn window).
    pub at: String,
    /// ISO time of the first designation in the current unbroken run of accepting designations for this object
    /// (a re-designation after an edit keeps it; a clear or a non-accepting designation ends the run). Absent = `at`.
    /// Only settlement sets it: it dates the acceptance for the daily graph cap (issue #584).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted_since: Option<String>,
    /// Prover rule: advisory until prover_verified.
    pub proof_related: bool,
    pub prover_verified: bool,
    /// Model confidence in [0, 1] when supplied (used to gate unconfirmed TVS/ADP deliverables).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// Whether the model's reasoning admitted vectors/harness/execution could not be independently verified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unverified_execution: Option<bool>,
}

/// Advisory = shown, but sets no outcome (prover rule, before a prover verification is recorded).
pub fn designation_advisory(d: &Designation) -> bool {
    d.proof_related && !d.prover_verified
}

/// Whether a designation requires maintainer confirmation (`d.confirmed`) before deciding an accepted outcome:
/// 1. Any designation explicitly marked `effect == "provisional"`;
/// 2. Any `valid` designation whose designated (or fallback claimed) severity is `high` or `critical`;
/// 3. Any `valid` designation on a `TVS-*` or `ADP-*` deliverable with confidence < 0.75 or an unverified-execution caveat.
pub fn designation_requires_confirmation(d: &Designation, claimed_severity: Option<&str>) -> bool {
    d.effect == "provisional" || (d.verdict == "valid" && (needs_confirmation_at(d.severity.as_deref().or(claimed_severity))
        || (is_execution_deliverable(&d.object) && (d.unverified_execution == Some(true) || d.confidence.is_some_and(|c| c < DELIVERABLE_CONFIRM_MIN_CONFIDENCE)))))
}

/// The finding state a designation sets ("accepted", "refuted", "duplicate"), or None when it sets none.
pub fn designation_state(d: &Designation, claimed_severity: Option<&str>) -> Option<&'static str> {
    if designation_advisory(d) || (designation_requires_confirmation(d, claimed_severity) && !d.confirmed) {
        return None;
    }
    match d.verdict.as_str() {
        "valid" => Some("accepted"),
        "invalid" | "out-of-scope" => Some("refuted"),
        "duplicate" if d.duplicate_of.as_ref().is_some_and(|o| !o.is_empty()) => Some("duplicate"),
        _ => None, // needs-info
    }
}
