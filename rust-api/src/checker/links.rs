//! Typed links (01 §11.3–§11.5, REQ-1101–REQ-1103, policy/link-types.yaml). Mirrors checker/src/links.ts.
//! Not ported: `checkLinks`, which reads the whole repository for the gate. The rules for one draft are in mcp/tools.rs.
use crate::util::strings;
use serde_json::Value;

/// Whether a rule of `policy.linkTypes.types` lets a node of type `src` point at one of type `dst`.
pub fn link_allowed(rule: &Value, src: &str, dst: &str) -> bool {
    // "Any content node" (refines). ADR-1003: content = everything a contributor writes about the subject matter, i.e. all
    // node types except process records and baseline pins.
    let content = !matches!(src, "task" | "review" | "decision" | "coverage" | "baseline-pin");
    // Families for `part-of` (ADR-1003). Spec sections are part of other sections or of their spec pin's root (§11.4); code
    // locations are part of an implementation (or a section of code, or the pin); others contain only their own type.
    let family = || dst == src || match src {
        "spec-section" | "implementation" => dst == "baseline-pin",
        "code-location" => matches!(dst, "implementation" | "baseline-pin"),
        _ => false,
    };
    strings(rule.get("from")).iter().any(|g| match g.as_str() { "any" => true, "any-content" => content, g => g == src })
        && strings(rule.get("to")).iter().any(|g| match g.as_str() { "any" => true, "same" => dst == src, "same-family" => family(), g => g == dst })
}
