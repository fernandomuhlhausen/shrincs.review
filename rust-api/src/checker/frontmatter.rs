//! Front matter and YAML. Mirrors checker/src/frontmatter.ts.
//! `yaml` replaces both parsers of the TypeScript: Bun's, and the `yaml` package where Bun's is too lenient.
use super::yaml::{self, NonFinite};
use serde_json::Value;

/// `FORBIDDEN_CHARS`: control, invisible and bidirectional characters.
pub fn has_forbidden_chars(text: &str) -> bool {
    text.chars().any(|c| matches!(c,
        '\u{0}'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{7F}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}'
        | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{FFFE}' | '\u{FFFF}'))
}

/// A YAML document as JSON, with JavaScript's numbers.
pub fn parse_yaml(text: &str) -> Result<Value, String> {
    yaml::parse(text)
}

/// The front matter and the body of a record. Error texts name `path`.
pub fn parse_front_matter(text: &str, path: &str) -> Result<(Value, String), String> {
    parse_front_matter_marked(text, path).map(|(data, body, _)| (data, body))
}

/// `parse_front_matter` for a draft that is to be checked: also the `.nan` and `.inf` in it, which the data holds as null.
pub fn parse_front_matter_marked(text: &str, path: &str) -> Result<(Value, String, NonFinite), String> {
    let normal;
    let text = if text.contains('\r') {
        normal = text.replace("\r\n", "\n").replace('\r', "\n");
        &normal
    } else {
        text
    };
    let rest = text.strip_prefix("---\n").ok_or_else(|| format!("{path}: missing front matter"))?;
    let end = rest.find("\n---").ok_or_else(|| format!("{path}: unterminated front matter"))?;
    if has_forbidden_chars(&rest[..end]) {
        return Err(format!("{path}: control or bidirectional characters in front matter"));
    }
    // With its line end, so that a block scalar on the last line keeps its final newline as in Bun's parser.
    let (data, non_finite) = yaml::parse_marked(&rest[..=end]).map_err(|e| format!("{path}: invalid YAML: {e}"))?;
    if !data.is_object() {
        return Err(format!("{path}: front matter is not a mapping"));
    }
    let body = rest[end + 1..].find('\n').map(|i| rest[end + 1 + i + 1..].to_owned()).unwrap_or_default();
    Ok((data, body, non_finite))
}
