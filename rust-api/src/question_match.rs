//! Exact duplicate-question identity for dispatch: the same question text, baseline and target set within one kind.
//! Record prose and title similarity are never consulted here; explicit task/lease provenance is handled separately.
//! The key preserves operators, punctuation and letter case, folding only leading question labels and whitespace.
//! Mirrors api/src/question-match.ts.
use crate::{checker::{follow_ups::follow_up_policy, model::RecordFile, policy::Policy, text::tokens}, js, tasks::TaskRow, util::{parse_json, strings}};
use serde_json::json;
use std::{collections::{HashMap, HashSet}, sync::LazyLock};

/// Exact question scope: baseline and target set; both must match for a duplicate (kind is scoped by the caller map).
#[derive(Clone, Debug, Default)]
pub struct QuestionScope {
    pub baseline: String,
    pub targets: Vec<String>,
}

impl QuestionScope {
    /// The exact scope of a task row, with its baseline and target IDs as they are.
    pub fn of_row(t: &TaskRow) -> QuestionScope {
        QuestionScope::new(t.baseline.clone(), strings(Some(&parse_json(Some(&t.targets)))))
    }

    /// The same of a task file. An absent baseline is "", not the one an import would fill in.
    pub fn of_file(f: &RecordFile) -> QuestionScope {
        // A `targets` that is text is read as JSON, as the column is.
        let targets = match f.str("targets") { Some(text) => strings(Some(&parse_json(Some(text)))), None => strings(f.get("targets")) };
        QuestionScope::new(f.str("baseline").unwrap_or("").to_owned(), targets)
    }

    fn new(baseline: String, mut targets: Vec<String>) -> QuestionScope {
        targets.retain(|t| !t.is_empty());
        QuestionScope { baseline, targets }
    }

    /// Canonical scope key: baseline is exact and targets compare as an order-insensitive set.
    pub fn key(&self) -> String {
        let mut targets: Vec<&String> = self.targets.iter().collect();
        targets.sort_by(|a, b| js::cmp(a, b));
        targets.dedup();
        js::stringify(&json!([self.baseline, targets]))
    }
}

/// Exact question text key: trims and collapses whitespace and removes a leading "Question:" / "Ask:" / "Q:" label.
/// Operators, punctuation and letter case are preserved verbatim so opposite conditions and code symbols never collide.
pub fn question_text_key(text: &str) -> String {
    let mut rest = js::trim(text);
    while let Some(after) = strip_label(rest) {
        rest = after;
    }
    rest.split(js::is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// `/^(?:question|ask|q)\s*:\s*/i`
fn strip_label(text: &str) -> Option<&str> {
    static WORD: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new("^(?i-u:question|ask|q)").unwrap());
    let word = WORD.find(text)?.end();
    let after = text[word..].trim_start_matches(js::is_space).strip_prefix(':')?;
    Some(after.trim_start_matches(js::is_space))
}

/// Index of the questions of one kind, keyed by baseline, target set and exact question text.
/// Matching requires every part to be equal; there is no token-similarity fallback and no record title indexing.
pub struct QuestionMatchIndex {
    min_tokens: f64,
    /// The IDs of the tasks that ask it, in the order they were added.
    by_key: HashMap<(String, String), Vec<String>>,
}

impl QuestionMatchIndex {
    pub fn new(policy: &Policy) -> QuestionMatchIndex {
        QuestionMatchIndex { min_tokens: follow_up_policy(policy).min_tokens, by_key: HashMap::new() }
    }

    /// The key of a text that is long enough to compare.
    fn text_key(&self, text: &str) -> Option<String> {
        Some(question_text_key(text)).filter(|k| !k.is_empty() && tokens(k).len() as f64 >= self.min_tokens)
    }

    /// Add the candidate question texts for one task under its exact scope, baseline and target set.
    pub fn add(&mut self, id: &str, texts: &[String], scope: &QuestionScope) -> bool {
        let scope = scope.key();
        let mut added = false;
        for key in texts.iter().filter_map(|t| self.text_key(t)).collect::<Vec<_>>() {
            self.by_key.entry((scope.clone(), key)).or_default().push(id.to_owned());
            added = true;
        }
        added
    }

    /// The first indexed task with the identical exact question, scope, baseline and target set.
    pub fn find(&self, texts: &[String], scope: &QuestionScope, exclude: Option<&str>) -> Option<&str> {
        let scope = scope.key();
        let mut seen = HashSet::new();
        texts.iter().filter_map(|t| self.text_key(t)).find_map(|key| {
            if !seen.insert(key.clone()) {
                return None;
            }
            self.by_key.get(&(scope.clone(), key))?.iter().map(String::as_str).find(|id| exclude != Some(*id))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_questions() {
        assert_eq!(question_text_key("  Question: Q :\u{a0}Is  a <= b\tat once? "), "Is a <= b at once?");
        assert_eq!(question_text_key("Questions: none"), "Questions: none");
        assert_eq!(question_text_key("Q:"), "");
        let scope = |t: &[&str]| QuestionScope::new("R1".into(), t.iter().map(|t| (*t).to_owned()).collect());
        let texts = |t: &str| [t.to_owned()];
        let mut i = QuestionMatchIndex::new(&Policy::default());
        assert!(!i.add("short", &texts("why so"), &scope(&[])));
        assert!(i.add("A", &texts("does the signer reuse the counter"), &scope(&["SPC-2", "SPC-1", "SPC-2"])));
        assert_eq!(i.find(&texts("Ask: does the signer  reuse the counter"), &scope(&["SPC-1", "SPC-2"]), None), Some("A"));
        assert_eq!(i.find(&texts("does the signer reuse the counter"), &scope(&["SPC-1", "SPC-2"]), Some("A")), None);
        assert_eq!(i.find(&texts("Does the signer reuse the counter"), &scope(&["SPC-1", "SPC-2"]), None), None);
        assert_eq!(i.find(&texts("does the signer reuse the counter"), &scope(&["SPC-1"]), None), None);
    }
}
