//! REQ-576 content lint for lease notes, with the checker's rules (REQ-565). Control and bidi characters are refused: the
//! protocol forbids them in any submitted text. Mirrors api/src/lint.ts.
use crate::{checker::{frontmatter::has_forbidden_chars, lint_content::lint_content, policy::Policy}, util::Res};

pub struct LintResult {
    /// The reason when the text is refused.
    pub reject: Option<&'static str>,
    pub flags: Vec<String>,
}

pub fn lint_text(policy: &Policy, text: &str) -> Res<LintResult> {
    if has_forbidden_chars(text) {
        return Ok(LintResult { reject: Some("control-or-bidi-characters"), flags: vec!["control-chars".into()] });
    }
    let mut flags: Vec<String> = vec![];
    for issue in lint_content(text, "note", policy)? {
        if !flags.contains(&issue.rule) {
            flags.push(issue.rule);
        }
    }
    Ok(LintResult { reject: None, flags })
}
