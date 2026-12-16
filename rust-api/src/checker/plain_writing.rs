//! The plain-writing rule (owner decision 2026-12-12, ADR 0038). Mirrors checker/src/plain-writing.ts.
//! From PLAIN_WRITING_FROM on, the body of every finding opens with five fixed sections written for a reader who knows the
//! cited source and nothing about this project. This file holds the checks the gate can make mechanically.
//! Not ported: `checkPlainWritingAll`, for the gate.
use super::issues::{Issue, err, flag};
use crate::js;
use regex::Regex;
use std::sync::LazyLock;

/// Findings created on or after this day (their `created` field) must follow the rule. Earlier ones are exempt.
pub const PLAIN_WRITING_FROM: &str = "2026-12-14";
/// The four reader sections, in order. Headings are matched exactly (case-insensitive).
pub const PLAIN_SECTIONS: [&str; 4] = ["What the text says", "The issue", "Does it matter", "What would fix it"];
/// The fifth heading. A finder writes the first; a maintainer's reading note about someone else's finding the second.
pub const PLAIN_WORDS_HEADINGS: [&str; 2] = ["Words I introduce", "Words the finder uses"];
pub const PLAIN_MIN_WORDS: usize = 40;
pub const PLAIN_MAX_WORDS: usize = 250;
pub const PLAIN_TITLE_MAX: usize = 110;

/// Project identifiers a reader outside the project cannot resolve.
static PROJECT_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u:\b)(?:FND|SPC|COD|CON|PIN|PRF|TASK|LSE|REV|DEC|COV|LEAD|GRV|IMN|EXP)-[A-Za-z0-9][A-Za-z0-9-]*").unwrap());

pub struct PlainSections {
    /// The four reader sections, Markdown without their headings.
    pub sections: Vec<String>,
    /// The "Words ..." section, Markdown without its heading.
    pub words: String,
    /// The body after the five sections.
    pub rest: String,
}

fn words_of(s: &str) -> impl Iterator<Item = &str> {
    s.split(js::is_space).filter(|w| !w.is_empty())
}

/// A heading for comparison: no `?`, `:` or `.` at its end, single spaces, lowercase.
fn norm(h: &str) -> String {
    words_of(js::trim(h).trim_end_matches(['?', ':', '.'])).collect::<Vec<_>>().join(" ").to_lowercase()
}

/// `/\r\n?/g` to `\n`, in lines.
fn lines_of(body: &str) -> Vec<String> {
    body.replace("\r\n", "\n").replace('\r', "\n").split('\n').map(str::to_owned).collect()
}

/// The five opening sections of a body, or None when the body does not open with them. An optional single `# title` line
/// and blank lines may come first; then the five `## ` headings in order with nothing else between them.
pub fn parse_plain_sections(body: &str) -> Option<PlainSections> {
    let lines = lines_of(body);
    let blank = |i: &mut usize| while lines.get(*i).is_some_and(|l| js::trim(l).is_empty()) { *i += 1 };
    let mut i = 0;
    blank(&mut i);
    if lines.get(i).is_some_and(|l| l.strip_prefix("# ").is_some_and(|rest| !rest.starts_with('#'))) {
        i += 1;
        blank(&mut i);
    }
    // Fenced code is opaque: a "## " line inside a fence is not a heading.
    let section = |i: &mut usize| {
        let (from, mut fence) = (*i, None);
        while let Some(line) = lines.get(*i) {
            let start = line.trim_start_matches(js::is_space);
            if let Some(mark) = ['`', '~'].into_iter().find(|c| start.starts_with(&c.to_string().repeat(3))) {
                fence = match fence { None => Some(mark), Some(open) if open == mark => None, open => open };
            } else if fence.is_none() && (line.starts_with("# ") || line.starts_with("## ")) {
                break;
            }
            *i += 1;
        }
        js::trim(&lines[from..*i].join("\n")).to_owned()
    };
    // `^## (.+)$`: `.` matches no U+2028 and no U+2029.
    let heading = |i: &mut usize| {
        let h = lines.get(*i)?.strip_prefix("## ").filter(|h| !h.is_empty() && !h.contains(['\u{2028}', '\u{2029}']))?;
        *i += 1;
        Some(norm(h))
    };
    let mut sections = vec![];
    for s in PLAIN_SECTIONS {
        if heading(&mut i)? != norm(s) {
            return None;
        }
        sections.push(section(&mut i));
    }
    let h = heading(&mut i)?;
    if !PLAIN_WORDS_HEADINGS.iter().any(|w| norm(w) == h) {
        return None;
    }
    let words = section(&mut i);
    Some(PlainSections { sections, words, rest: js::trim(&lines[i..].join("\n")).to_owned() })
}

/// Words of Markdown text: links count by their text, code spans and list markers do not add words of their own.
pub fn plain_word_count(md: &str) -> usize {
    static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\[\]]*)\]\([^()]*\)").unwrap());
    let text = LINK.replace_all(md, "$1").replace(['`', '*', '_', '>', '#', '|'], " ");
    words_of(&text).filter(|w| w.bytes().any(|b| b.is_ascii_alphanumeric())).count()
}

/// The mechanical checks on one finding's title and body. `created` is the record's `created` field.
pub fn check_plain_writing(path: &str, created: &str, title: &str, body: &str) -> Vec<Issue> {
    if !is_date(created) || &created[..10] < PLAIN_WRITING_FROM {
        return vec![];
    }
    let mut out = vec![];
    let how = "see \"Writing the finding: plain words first\" in your task template";
    match parse_plain_sections(body) {
        None => {
            let headings: Vec<String> = PLAIN_SECTIONS.iter().chain(&PLAIN_WORDS_HEADINGS[..1]).map(|h| format!("\"## {h}\"")).collect();
            out.push(err(path, "finding.plain-sections", format!(
                "the body must open with these five sections, with exactly these headings, in this order: {}; your detailed write-up follows them ({how})", headings.join(", "),
            )));
        }
        Some(p) => {
            for (heading, _) in PLAIN_SECTIONS.iter().zip(&p.sections).filter(|(_, text)| text.is_empty()) {
                out.push(err(path, "finding.plain-empty", format!("section \"## {heading}\" is empty ({how})")));
            }
            if p.words.is_empty() {
                out.push(err(path, "finding.plain-empty", format!(
                    "section \"## {}\" is empty: list every term the cited source does not use, with its meaning, or write \"None.\" ({how})", PLAIN_WORDS_HEADINGS[0],
                )));
            }
            let n: usize = p.sections.iter().map(|t| plain_word_count(t)).sum();
            if !(PLAIN_MIN_WORDS..=PLAIN_MAX_WORDS).contains(&n) {
                out.push(err(path, "finding.plain-length", format!("the first four sections have {n} words together; write {PLAIN_MIN_WORDS} to {PLAIN_MAX_WORDS} ({how})")));
            }
            let four = p.sections.join("\n");
            let ids: indexmap::IndexSet<&str> = PROJECT_ID.find_iter(&four).map(|m| m.as_str()).collect();
            if !ids.is_empty() {
                out.push(err(path, "finding.plain-ids", format!(
                    "the first four sections name project identifiers ({}): a reader outside the project cannot resolve them; name the document, file and lines instead ({how})",
                    ids.into_iter().take(5).collect::<Vec<_>>().join(", "),
                )));
            }
            if four.contains("```") || four.contains("~~~") {
                out.push(err(path, "finding.plain-code", format!("the first four sections contain a code block: say it in words there and keep code for the write-up ({how})")));
            }
        }
    }
    let length = js::len(title);
    if length > PLAIN_TITLE_MAX {
        out.push(flag(path, "finding.title-long", format!("the title has {length} characters; say what is wrong in at most {PLAIN_TITLE_MAX} ({how})")));
    }
    if let Some(id) = PROJECT_ID.find(title) {
        out.push(flag(path, "finding.title-id", format!("the title names a project identifier ({}); name the document or code instead ({how})", id.as_str())));
    }
    out
}

/// `/^\d{4}-\d{2}-\d{2}/`.
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10 && b[..10].iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}
