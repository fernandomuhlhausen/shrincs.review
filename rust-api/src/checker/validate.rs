//! The rules on single records that the MCP tool `validate_draft` uses. Mirrors the helpers of checker/src/validate.ts.
//! Not ported: `validateContent` and the checks over the whole repository, which are the gate's.
use super::plain_writing::is_date;
use crate::js;
use indexmap::IndexSet;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

/// Records created on or after this date (or declaring protocol_version >= 0.3.5) must carry `agent.guardrail_encountered`.
pub const GUARDRAIL_DISCLOSURE_FROM: &str = "2026-12-16";
/// Records created on or after this date (or declaring protocol_version >= 0.3.7) on a target that already has earlier
/// non-withdrawn findings or graveyard null-results must cite at least one prior record (`FND-*`, `GRV-*`, or `COV-*`) on
/// that target so new swarm work explicitly builds upon existing swarm knowledge.
pub const PRIOR_WORK_CITATION_FROM: &str = "2026-12-17";

/// Parse MAJOR.MINOR.PATCH numerically and test whether `version >= min`.
pub fn is_protocol_at_least(version: Option<&Value>, min: &str) -> bool {
    fn parse(s: &str) -> Option<[f64; 3]> {
        let parts: Vec<&str> = js::trim(s).split('.').collect();
        let number = |p: &str| if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) { p.parse().ok() } else { None };
        let [a, b, c] = parts[..] else { return None };
        Some([number(a)?, number(b)?, number(c)?])
    }
    matches!((version.and_then(Value::as_str).and_then(parse), parse(min)), (Some(a), Some(b)) if a >= b)
}

fn required(agent: Option<&Value>, created: Option<&Value>, from: &str, version: &str) -> bool {
    created.and_then(Value::as_str).is_some_and(|c| is_date(c) && &c[..10] >= from) || is_protocol_at_least(agent.and_then(|a| a.get("protocol_version")), version)
}

/// Whether a record's agent declaration must carry `guardrail_encountered` (true | false).
pub fn requires_guardrail_disclosure(agent: Option<&Value>, created: Option<&Value>) -> bool {
    required(agent, created, GUARDRAIL_DISCLOSURE_FROM, "0.3.5")
}

pub fn requires_prior_work_citation(agent: Option<&Value>, created: Option<&Value>) -> bool {
    required(agent, created, PRIOR_WORK_CITATION_FROM, "0.3.7")
}

fn links(data: &Value) -> &[Value] {
    data.get("links").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The findings, null results and coverage notes that a record names in its links, its texts or its body.
pub fn extract_mentioned_prior_ids(data: &Value, body: &str) -> IndexSet<String> {
    static PRIOR_RECORD_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u:\b)(?:FND-[0-9]{4,}|GRV-[0-9]{4,}|COV-[A-Za-z0-9-]+)(?-u:\b)").unwrap());
    let in_links = links(data).iter().flat_map(|l| [l.get("target"), l.get("note")]);
    let in_texts = ["prior_art", "summary", "claim", "what_was_tried", "where_it_broke", "reusable_parts", "subject"].into_iter().map(|k| data.get(k));
    in_links.chain(in_texts).flatten().filter_map(Value::as_str).chain([body]).flat_map(|t| PRIOR_RECORD_ID.find_iter(t)).map(|m| m.as_str().to_owned()).collect()
}

/// The specification, code, concept and proof nodes a record is about; without one, its implementations and pins.
pub fn record_target_anchors(data: &Value) -> IndexSet<&str> {
    let targets = data.get("targets").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
    let about = links(data).iter().filter(|l| matches!(l.get("type").and_then(Value::as_str), Some("about" | "refutes"))).filter_map(|l| l.get("target")?.as_str());
    let raw: Vec<&str> = targets.chain(data.get("subject").and_then(Value::as_str)).chain(about).collect();
    let of = |prefixes: &[&str]| raw.iter().copied().filter(|t| prefixes.iter().any(|p| t.starts_with(p))).collect::<IndexSet<&str>>();
    let specific = of(&["SPC-", "COD-", "CON-", "PRF-"]);
    if specific.is_empty() { of(&["IMP-", "PIN-"]) } else { specific }
}

pub fn prefix_of_record_id(id: &str) -> &str {
    id.split_once('-').filter(|(p, _)| !p.is_empty()).map_or(id, |(p, _)| p)
}

/// The number at the end of an ID, or the largest one.
pub fn seq_of_record_id(id: &str) -> f64 {
    id.rsplit_once('-').map(|(_, n)| n).filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).and_then(|n| n.parse().ok()).unwrap_or(9_007_199_254_740_991.0)
}
