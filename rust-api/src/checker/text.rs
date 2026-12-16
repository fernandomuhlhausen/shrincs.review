//! Text rules shared with the TypeScript checker. Each must give the same result as its original.
use regex::{Captures, Regex};
use std::{cmp::Ordering, sync::LazyLock};
use unicode_normalization::UnicodeNormalization;

/// `tokens()` of checker/src/follow-ups.ts: distinct words of three or more characters, in order.
pub fn tokens(s: &str) -> Vec<String> {
    static SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\p{L}\p{N}]+").unwrap());
    let norm = if s.is_ascii() { s.to_ascii_lowercase() } else { s.nfkc().collect::<String>().to_lowercase() };
    let mut out: Vec<String> = vec![];
    for w in SPLIT.split(&norm) {
        if w.chars().count() >= 3 && !out.iter().any(|x| x == w) {
            out.push(w.to_owned());
        }
    }
    out
}

fn word(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit()
}

/// `hasWord()` of api/src/mcp/corpus.ts: `tok` stands alone between characters that are not a-z or 0-9.
pub fn has_word(lower: &str, tok: &str) -> bool {
    let b = lower.as_bytes();
    lower.match_indices(tok).any(|(i, _)| (i == 0 || !word(b[i - 1])) && b.get(i + tok.len()).is_none_or(|c| !word(*c)))
}

/// Calls `f` with each run of ASCII letters and digits in lowercased text: the only words `has_word` can find for an ASCII token.
pub fn ascii_runs(lower: &str, mut f: impl FnMut(&[u8])) {
    for run in lower.as_bytes().split(|b| !word(*b)) {
        if !run.is_empty() {
            f(run);
        }
    }
}

/// `String.localeCompare` for ASCII, such as record IDs, dates and model names: white space, punctuation, digits, then letters
/// without regard to case; lowercase first when nothing else differs. Other control characters do not count.
pub fn locale_cmp(a: &str, b: &str) -> Ordering {
    // IDs and dates: here the order is that of the bytes.
    if a.bytes().chain(b.bytes()).all(|c| matches!(c, b'-' | b'0'..=b'9' | b'A'..=b'Z')) {
        return a.cmp(b);
    }
    fn rank(c: u8) -> Option<(u8, u8)> {
        const PUNCT: &[u8] = b"\t\n\x0b\x0c\r _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
        Some(match c {
            b'0'..=b'9' => (2, c),
            b'a'..=b'z' | b'A'..=b'Z' => (3, c.to_ascii_lowercase()),
            0..=8 | 14..=31 | 127 => return None,
            _ => (1, PUNCT.iter().position(|p| *p == c).map_or(255, |p| p as u8)),
        })
    }
    let letters = |s: &str| s.bytes().filter(u8::is_ascii_alphabetic).map(|c| c.is_ascii_uppercase()).collect::<Vec<_>>();
    a.bytes().filter_map(rank).cmp(b.bytes().filter_map(rank)).then_with(|| letters(a).cmp(&letters(b)))
}

/// `neutralizeForContext()` of checker/src/lint-content.ts.
pub fn neutralize(text: &str) -> String {
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            ("vulnerabilities", "specification discrepancies"), ("vulnerability", "specification discrepancy"), ("exploitability", "reachability"),
            ("exploitable", "reachable under specific inputs"), ("exploiting", "exercising"), ("exploited", "exercised"), ("exploits", "triggers"),
            ("exploit", "trigger"), ("weaponiz(?:e|es|ed|ing|ation)", "exercise"), ("attack vectors", "input conditions"), ("attack vector", "input condition"),
            ("attackers", "arbitrary-input callers"), ("attacker", "arbitrary-input caller"), ("adversaries", "arbitrary-input callers"),
            ("adversary", "arbitrary-input caller"), ("steal(?:ing)? funds", "cause an unauthorized spend"),
            ("remote code execution", "unintended code-path execution"), ("denial[- ]of[- ]service", "resource exhaustion"), ("DoS", "resource-bound"),
        ].iter().map(|(p, r)| (Regex::new(&format!(r"(?-u)\b{}{p}\b", if *p == "DoS" { "" } else { "(?i)" })).unwrap(), *r)).collect()
    });
    let mut out = text.to_owned();
    for (re, rep) in RULES.iter() {
        if !re.is_match(&out) {
            continue;
        }
        out = re.replace_all(&out, |c: &Captures| {
            let m = &c[0];
            if m.as_bytes()[0].is_ascii_uppercase() && !m.bytes().skip(1).any(|b| b.is_ascii_uppercase()) {
                format!("{}{}", rep[..1].to_ascii_uppercase(), &rep[1..])
            } else {
                (*rep).to_owned()
            }
        }).into_owned();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(tokens("The WOTS+C counter, the counter ab"), ["the", "wots", "counter"]);
        assert_eq!(tokens("naïve ﬁeld"), ["naïve", "field"]);
        assert!(has_word("a wots+c b", "wots") && !has_word("xwots", "wots") && has_word("éwots", "wots"));
    }

    #[test]
    fn order() {
        let mut v = ["TASK-10", "FND-2", "fnd-2", "LEAD-auto-A-1", "LEAD-9", "FND-10"];
        v.sort_by(|a, b| locale_cmp(a, b));
        assert_eq!(locale_cmp("2026-12-09", "2026-12-10"), Ordering::Less);
        assert_eq!(locale_cmp("SPC-1", "SPC-1-A"), Ordering::Less);
        assert_eq!(v, ["FND-10", "fnd-2", "FND-2", "LEAD-9", "LEAD-auto-A-1", "TASK-10"]);
    }

    #[test]
    fn neutral() {
        assert_eq!(neutralize("Attacker can exploit a DoS; EXPLOIT"), "Arbitrary-input caller can trigger a resource-bound; trigger");
    }
}
