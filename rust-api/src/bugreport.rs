//! Platform bug reports: POST /api/v1/reports/bug and the MCP `report_bug` tool share this code path. Validate and cap, redact,
//! format Markdown, look for an open duplicate, then file (or +1) through the issue filer, or return Markdown and a prefilled form
//! URL when no filer with `issues: write` is configured. Filing only ever targets `config.content_repo` (F4).
//! Mirrors api/src/bugreport.ts. Everything that leaves the process goes through issuefiler.rs.
use crate::{
    audit::{AuditInput, append_audit}, checker::governance::active_trusted_reporter, context::Ctx, issuefiler::{self, FILING_BUDGET, FilingFailure, Issue}, js, release::release_version,
    snapshot::protocol_info, util::{ApiError, Category, DAY, Error, Ms, Object, Res, fail, invalid, utc_day},
};
use parking_lot::Mutex;
use rusqlite::params;
use serde_json::{Value, json};
use std::{borrow::Cow, collections::{HashMap, HashSet}, sync::{Arc, LazyLock}, time::Instant};

pub const BUG_KINDS: [&str; 2] = ["bug", "feature"];
pub const BUG_COMPONENTS: [&str; 10] = ["site", "api", "mcp", "gate", "merge-queue", "leases", "auth", "docs", "protocol", "other"];
pub const BUG_SEVERITIES: [&str; 4] = ["blocker", "major", "minor", "cosmetic"];
pub const BUG_FREQUENCIES: [&str; 4] = ["always", "sometimes", "once", "unknown"];
/// `BUG_LIMITS`.
pub const BUGS_PER_PERSON_PER_DAY: i64 = 25;
pub const BUGS_PER_DAY: i64 = 500;
pub const PLUS_ONE_PER_PERSON_PER_DAY: i64 = 25;
const TRUSTED_REPORTER_LABEL: &str = "trusted-reporter";

struct Field {
    name: &'static str,
    /// For a list: how many strings.
    items: Option<usize>,
    max: usize,
    required: bool,
    /// The only values, unless empty.
    values: &'static [&'static str],
    description: &'static str,
}
/// One schema for the API and the MCP tool, mirrored by .github/ISSUE_TEMPLATE/bug.yml.
#[rustfmt::skip]
const BUG_FIELDS: &[Field] = &[
    Field { name: "kind", items: None, max: 10, required: false, values: &BUG_KINDS, description: "bug (default: something broken) or feature (a platform improvement or workflow bottleneck suggestion)." },
    Field { name: "title", items: None, max: 120, required: true, values: &[], description: "One line: what is broken or what workflow improvement is proposed, e.g. 'POST /leases/claim returns 500 for a review task'. No 'bug:' or 'feature:' prefix." },
    Field { name: "component", items: None, max: 20, required: true, values: &BUG_COMPONENTS, description: "Which part of the platform: site, api, mcp, gate (PR checks), merge-queue, leases, auth (sign-in), docs, protocol (the document, not SHRINCS), other." },
    Field { name: "severity", items: None, max: 10, required: true, values: &BUG_SEVERITIES, description: "blocker: no work possible; major: a workflow is broken, no workaround; minor: workaround exists; cosmetic: wording or layout." },
    Field { name: "steps", items: None, max: 4000, required: false, values: &[], description: "What you did, as numbered steps someone else can repeat (exact calls, task kind, inputs). Required when kind is 'bug'; optional context when kind is 'feature'." },
    Field { name: "expected", items: None, max: 2000, required: false, values: &[], description: "What you expected to happen (required when kind is 'bug', or provide suggestion when kind is 'feature')." },
    Field { name: "actual", items: None, max: 4000, required: false, values: &[], description: "What happened instead (quote the error; required when kind is 'bug', or provide suggestion when kind is 'feature')." },
    Field { name: "suggestion", items: None, max: 4000, required: false, values: &[], description: "Proposed platform improvement or workflow unblock (when kind is 'feature', may be provided in place of expected/actual)." },
    Field { name: "request_ids", items: Some(10), max: 40, required: false, values: &[], description: "X-Request-Id values (req_...) from the failing responses. Signed-in reports include recorded state changes." },
    Field { name: "lease_id", items: None, max: 40, required: false, values: &[], description: "Lease ID (LSE-...) if a lease was involved." },
    Field { name: "task_id", items: None, max: 40, required: false, values: &[], description: "Task ID (TASK-...) if a task was involved." },
    Field { name: "urls", items: Some(10), max: 300, required: false, values: &[], description: "PR or issue URLs in github.com/shrincsnet/* involved." },
    Field { name: "endpoint", items: None, max: 200, required: false, values: &[], description: "Method and path, e.g. 'POST /api/v1/leases/claim', or the MCP tool name." },
    Field { name: "http_status", items: None, max: 3, required: false, values: &[], description: "HTTP status returned, e.g. '409'." },
    Field { name: "error_body", items: None, max: 3000, required: false, values: &[], description: "The error response body (JSON). Tokens and keys are removed before filing." },
    Field { name: "agent_client", items: None, max: 100, required: false, values: &[], description: "Agent client and version, e.g. 'claude-code 2.3'." },
    Field { name: "agent_model", items: None, max: 100, required: false, values: &[], description: "Model ID, e.g. 'claude-opus-5-5'." },
    Field { name: "environment", items: None, max: 1000, required: false, values: &[], description: "OS, browser, network notes; nothing secret." },
    Field { name: "protocol_version_seen", items: None, max: 20, required: false, values: &[], description: "Protocol version you were working under, e.g. '0.3.2'." },
    Field { name: "frequency", items: None, max: 10, required: false, values: &BUG_FREQUENCIES, description: "always, sometimes, once or unknown." },
    Field { name: "workaround", items: None, max: 2000, required: false, values: &[], description: "Any workaround you found (or 'none')." },
];

/// The fields of a report that were sent and are not empty: strings, and lists of strings.
type BugInput = Object;

/// A field's text; None when it is absent or empty.
fn text_of<'a>(b: &'a BugInput, k: &str) -> Option<&'a str> {
    b.get(k).and_then(Value::as_str).filter(|s| !s.is_empty())
}
/// A list field; None when it is absent.
fn list_of<'a>(b: &'a BugInput, k: &str) -> Option<Vec<&'a str>> {
    Some(b.get(k)?.as_array()?.iter().filter_map(Value::as_str).collect())
}

/// JSON Schema of the MCP tool listing.
pub fn bug_json_schema() -> Res<Value> {
    let properties: Object = BUG_FIELDS.iter().map(|f| {
        let mut p = match f.items {
            Some(n) => json!({ "type": "array", "maxItems": n, "items": { "type": "string", "maxLength": f.max } }),
            None => json!({ "type": "string", "maxLength": f.max }),
        };
        if !f.values.is_empty() {
            p["enum"] = json!(f.values);
        }
        p["description"] = f.description.into();
        (f.name.to_owned(), p)
    }).collect();
    let required: Vec<&str> = BUG_FIELDS.iter().filter(|f| f.required).map(|f| f.name).collect();
    Ok(json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false }))
}

/// What `name in {}` finds in JavaScript without being set: such an unknown field is not refused.
pub(crate) const OBJECT_PROTOTYPE: [&str; 12] = [
    "constructor", "__defineGetter__", "__defineSetter__", "hasOwnProperty", "__lookupGetter__", "__lookupSetter__", "isPrototypeOf", "propertyIsEnumerable", "toString", "valueOf",
    "__proto__", "toLocaleString",
];

fn matches(pattern: &str, text: &str) -> bool {
    js::regex(pattern, "").expect("pattern").is_match(text)
}

/// Checks the first refused field in the order of `BUG_FIELDS`, so that a caller always sees the same error.
pub fn validate_bug(body: &Object) -> Res<BugInput> {
    if let Some(k) = body.keys().find(|k| !BUG_FIELDS.iter().any(|f| f.name == *k) && !OBJECT_PROTOTYPE.contains(&k.as_str())) {
        return invalid(format!("unknown field: {k}"));
    }
    let mut out = BugInput::new();
    for f in BUG_FIELDS {
        let (k, max) = (f.name, f.max);
        let Some(v) = body.get(k).filter(|v| !v.is_null() && v.as_str() != Some("")) else {
            if f.required {
                return invalid(format!("{k} required"));
            }
            continue;
        };
        if let Some(items) = f.items {
            let fits = v.as_array().is_some_and(|a| a.len() <= items && a.iter().all(|x| x.as_str().is_some_and(|x| js::len(x) <= max)));
            if !fits {
                return invalid(format!("{k}: up to {items} strings of at most {max} chars"));
            }
            out.insert(k.into(), v.clone());
            continue;
        }
        let s = if v.is_number() { Some(Cow::Owned(js::string_of(Some(v)))) } else { v.as_str().map(Cow::Borrowed) };
        let Some(s) = s.filter(|s| js::len(s) <= max) else { return invalid(format!("{k}: string of at most {max} chars")) };
        if !f.values.is_empty() && !f.values.contains(&&*s) {
            return invalid(format!("{k}: one of {}", f.values.join(", ")));
        }
        out.insert(k.into(), s.into_owned().into());
    }
    let has = |k: &str| out.contains_key(k);
    if kind_of(&out) == "bug" {
        if let Some(k) = ["steps", "expected", "actual"].into_iter().find(|k| !has(k)) {
            return invalid(format!("{k} required"));
        }
    } else if !(has("suggestion") || has("expected") && has("actual")) {
        return invalid("suggestion required (or provide expected and actual)");
    }
    if text_of(&out, "http_status").is_some_and(|s| !matches(r"^[1-5]\d\d$", s)) {
        return invalid("http_status: three digits");
    }
    if list_of(&out, "urls").unwrap_or_default().iter().any(|u| !matches(r"^https:\/\/github\.com\/shrincsnet\/[\w.-]+\/(pull|issues)\/\d+$", u)) {
        return invalid("urls: only https://github.com/shrincsnet/<repo>/(pull|issues)/<n>");
    }
    if list_of(&out, "request_ids").unwrap_or_default().iter().any(|r| !matches(r"^req_[A-Za-z0-9_-]{4,36}$", r)) {
        return invalid("request_ids: req_... values");
    }
    Ok(out)
}

// ---- redaction -----------------------------------------------------------------------------------------------------------------

/// Kind, pattern, flags.
#[rustfmt::skip]
const REDACTIONS: &[(&str, &str, &str)] = &[
    ("private key block", r#"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?(-----END [A-Z ]*PRIVATE KEY-----|$)"#, ""),
    ("SHRINCS token", r#"\bshr_(?:at|rt|pt)_[A-Za-z0-9._~+/-]{12,}\b"#, ""),
    ("SHRINCS cookie", r#"__Host-shrincs_[A-Za-z0-9_-]+=[^\s;,"']+"#, "i"),
    ("GitHub token", r#"\b(gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})\b"#, ""),
    ("LLM API key", r#"\b(sk-(?:ant|proj)-[A-Za-z0-9._-]{12,}|sk-[A-Za-z0-9]{20,})\b"#, ""),
    ("AWS access key", r#"\b(AKIA|ASIA)[A-Z0-9]{16}\b"#, ""),
    ("JWT", r#"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b"#, ""),
    ("URL credentials", r#"\bhttps?:\/\/[^\s/@:]+:[^\s/@]+@[^\s/]+"#, "i"),
    ("bearer token", r#"\b(Bearer|Basic|token)\s+[A-Za-z0-9._~+/=-]{12,}"#, "i"),
    ("cookie or session", r#"\b(cookie|set-cookie|session(_id)?|sid|csrf[_-]?token|refresh_token|access_token|poll_token|secret|password|passphrase)\b(["']?\s*[:=]\s*)["']?[^\s"',;}]{6,}"#, "i"),
    ("secrets object", r#""secrets"\s*:\s*\{[^}]*\}"#, ""),
    ("email address", r#"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b"#, ""),
    ("long hex secret", r#"\b[0-9a-fA-F]{64,}\b(?![^\n]*(commit|sha|blob|hash|txid))"#, ""),
];

const SEED_PHRASE_CANDIDATE: &str = r"\b[a-z]{3,8}(?:\s+[a-z]{3,8}){11,}\b";
/// Common lowercase English words (3-8 letters) that are not in the BIP-39 English wordlist.
static NON_BIP39_STOPWORDS: LazyLock<HashSet<&str>> = LazyLock::new(|| "
    the and for with from but not into onto upon after without within through against since unless while whether although though however instead despite than his her hers him its
    our ours your yours them their theirs these those each every both most much many none here perhaps quite neither less least was were are has had been being does did done doing
    would could should shall might must cannot having getting making taking coming going saying using calling sending working running missing failing returned failed expected
    happened created updated deleted removed changed matched started stopped checked passed opened closed called looked seemed wanted needed tried showed turned kept came went
    made said told gave took seen known shown given taken written chosen spoken lease leases task tasks server endpoint protocol release bugs errors fields values issues reports
    records results checks tests lines files links pages calls cases works codes fixes passes opens reads sends writes uses shows returns fails means seems wants needs looks makes
    takes gives comes goes says tells keeps turns starts stops runs gets sets puts adds cuts hits sits fits lets
".split_whitespace().collect());

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Removed {
    pub field: String,
    pub kind: &'static str,
    pub count: usize,
}

/// `text.replace(re, f)` with the `g` flag; `f` gets the match and its groups.
fn replace(text: &str, pattern: &str, flags: &str, mut f: impl FnMut(&regress::Match) -> String) -> String {
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for m in js::regex(pattern, flags).expect("pattern").find_all(text) {
        out.push_str(&text[from..m.start()]);
        out.push_str(&f(&m));
        from = m.end();
    }
    out + &text[from..]
}

fn scrub(field: &str, s: &str, removed: &mut Vec<Removed>) -> String {
    let mut t = s.to_owned();
    for (kind, pattern, flags) in REDACTIONS {
        let mut count = 0;
        t = replace(&t, pattern, flags, |_| { count += 1; format!("[removed: {kind}]") });
        if count > 0 {
            removed.push(Removed { field: field.into(), kind, count });
        }
    }
    let mut count = 0;
    let out = replace(&t, SEED_PHRASE_CANDIDATE, "", |m| {
        let found = &t[m.range()];
        let words: Vec<&str> = js::regex(r"[^\s]+", "").unwrap().find_all(found).iter().map(|w| &found[w.range()]).collect();
        if !matches!(words.len(), 12 | 15 | 18 | 21 | 24) || words.iter().any(|w| NON_BIP39_STOPWORDS.contains(w)) {
            return found.to_owned();
        }
        count += 1;
        "[removed: seed phrase]".into()
    });
    if count > 0 {
        removed.push(Removed { field: field.into(), kind: "seed phrase", count });
    }
    out
}

pub fn redact(input: &BugInput) -> (BugInput, Vec<Removed>) {
    let mut removed = vec![];
    let clean = input.iter().map(|(k, v)| {
        let v = match v {
            Value::Array(a) => a.iter().map(|x| scrub(k, x.as_str().unwrap_or(""), &mut removed)).collect::<Vec<_>>().into(),
            v if matches!(k.as_str(), "kind" | "component" | "severity" | "frequency" | "http_status") => v.clone(),
            v => scrub(k, v.as_str().unwrap_or(""), &mut removed).into(),
        };
        (k.clone(), v)
    }).collect();
    (clean, removed)
}

// ---- formatting ----------------------------------------------------------------------------------------------------------------

/// What the server knows about a report: the `### Server record` section.
struct ServerFacts {
    reported_at: String,
    protocol_version: String,
    protocol_sha256: String,
    /// None for a preview.
    reporter: Option<String>,
    /// Request ID and what the audit log has for it.
    requests: Vec<(String, String)>,
}

// Never notify anyone or create cross-repo backlinks outside shrincsnet from a filed GitHub issue (protocol F4, F5).
const EXTERNAL_GH_URL: &str = r"\b(https?:\/\/(?:www\.)?github\.com\/(?!shrincsnet\/)[^/\s]+\/[^/\s]+\/(?:issues|pull|pulls|discussions|commit|commits)(?:\/[^\s<>)\]`]*)?)";

fn neutralize_external_urls_in_segment(seg: &str, after_code: bool) -> String {
    // If the non-code segment itself contains an unmatched backtick (e.g. escaped \` or mismatched ``),
    // wrapping in `...` could pair with it in GFM; break the host with a zero-width space instead.
    if seg.contains('`') {
        return replace(seg, EXTERNAL_GH_URL, "i", |m| {
            let url = &seg[m.range()];
            let at = js::regex(r"github\.com\/", "i").unwrap().find(url).expect("host").start() + "github.".len();
            format!("{}\u{200b}{}", &url[..at], &url[at..])
        });
    }
    replace(seg, EXTERNAL_GH_URL, "i", |m| format!("{}`{}`", if m.start() == 0 && after_code { " " } else { "" }, &seg[m.range()]))
}

/// CommonMark 6.1 single-line code-span scanner: leaves valid code spans verbatim and neutralizes external GitHub URLs everywhere else.
fn neutralize_external_urls_line(line: &str) -> String {
    if js::regex(r"github\.com", "i").unwrap().find(line).is_none() {
        return line.to_owned();
    }
    let b = line.as_bytes();
    let run_from = |i: usize| b[i..].iter().take_while(|c| **c == b'`').count();
    let (mut out, mut segment, mut after_code, mut i) = (String::new(), 0, false, 0);
    while i < b.len() {
        if b[i] != b'`' {
            i += 1;
            continue;
        }
        // An odd number of backslashes before it escapes the first backtick.
        if b[..i].iter().rev().take_while(|c| **c == b'\\').count() % 2 == 1 {
            i += 1;
            continue;
        }
        let run = run_from(i);
        // The closing run of exactly that length on the same line.
        let mut j = i + run;
        let mut close = None;
        while j < b.len() {
            match run_from(j) {
                0 => j += 1,
                n if n == run => { close = Some(j); break }
                n => j += n,
            }
        }
        let Some(close) = close else { i += run; continue };
        if i > segment {
            out += &neutralize_external_urls_in_segment(&line[segment..i], after_code);
        }
        out += &line[i..close + run];
        (segment, after_code) = (close + run, true);
        i = segment;
    }
    if segment < b.len() {
        out += &neutralize_external_urls_in_segment(&line[segment..], after_code);
    }
    out
}

/// Breaks mentions and references to issues of other repositories with a zero-width space.
fn neutralize_references(s: &str) -> String {
    let s = replace(s, "@(?=[A-Za-z0-9-])", "", |_| "@\u{200b}".into());
    replace(&s, r"\b(?!shrincsnet\/)([A-Za-z0-9][\w.-]*\/[\w.-]+)#(\d+)\b", "i", |m| format!("{}#\u{200b}{}", &s[m.group(1).unwrap()], &s[m.group(2).unwrap()]))
}
fn text(s: &str) -> String {
    neutralize_references(s).split('\n').map(neutralize_external_urls_line).collect::<Vec<_>>().join("\n")
}
fn neutralize_title(s: &str) -> String {
    let s = neutralize_references(s);
    replace(&s, r"\b(https?:\/\/(?:www\.)?github\.)(com\/(?!shrincsnet\/))", "i", |m| format!("{}\u{200b}{}", &s[m.group(1).unwrap()], &s[m.group(2).unwrap()]))
}

fn kind_of(b: &BugInput) -> &'static str {
    if text_of(b, "kind") == Some("feature") { "feature" } else { "bug" }
}

fn issue_title(b: &BugInput) -> String {
    let title = text_of(b, "title").unwrap_or("");
    let prefix = js::regex(r"^(?:bug|feature):\s*", "i").unwrap().find(title).map_or(0, |m| m.end());
    format!("{}: {}: {}", kind_of(b), text_of(b, "component").unwrap_or(""), neutralize_title(js::trim(&title[prefix..])))
}

fn cell(s: &str) -> String {
    text(s).replace('|', "\\|").replace('\n', " ")
}

fn format_body(b: &BugInput, facts: &ServerFacts, removed: &[Removed]) -> String {
    let feature = kind_of(b) == "feature";
    let field = |k: &str| text_of(b, k);
    let mut parts = vec![format!(
        "**Component:** `{}` · **Severity:** `{}`{}", field("component").unwrap_or(""), field("severity").unwrap_or(""), if feature { " · **Kind:** `feature`" } else { "" },
    )];
    fn section(parts: &mut Vec<String>, title: &str, body: String) {
        parts.extend([String::new(), format!("### {title}"), body]);
    }
    for (k, title) in [("steps", if feature { "Workflow context / steps" } else { "Steps to reproduce" }), ("expected", "Expected"), ("actual", "Actual"), ("suggestion", "Suggestion")] {
        if let Some(s) = field(k) {
            section(&mut parts, title, text(s));
        }
    }
    if let Some(s) = field("error_body") {
        section(&mut parts, "Error body", format!("```\n{}\n```", s.replace("```", "ˋˋˋ")));
    }
    let rows: Vec<String> = [
        ("Request IDs", "request_ids"), ("Lease", "lease_id"), ("Task", "task_id"), ("PR / issue", "urls"), ("Endpoint", "endpoint"), ("HTTP status", "http_status"),
        ("Frequency", "frequency"), ("Agent client", "agent_client"), ("Agent model", "agent_model"), ("Protocol version seen", "protocol_version_seen"),
    ].into_iter().filter_map(|(label, k)| {
        let value = match list_of(b, k) { Some(l) if l.is_empty() => None, Some(l) => Some(l.join(", ")), None => b.get(k).and_then(Value::as_str).map(str::to_owned) };
        Some(format!("| {label} | {} |", cell(&value?)))
    }).collect();
    let table = |parts: &mut Vec<String>, title: &str| parts.extend(["", title, "| Field | Value |", "|---|---|"].map(str::to_owned));
    if !rows.is_empty() {
        table(&mut parts, "### Context");
        parts.extend(rows);
    }
    for (k, title) in [("environment", "Environment"), ("workaround", "Workaround")] {
        if let Some(s) = field(k) {
            section(&mut parts, title, text(s));
        }
    }
    table(&mut parts, "### Server record");
    let sha = if facts.protocol_sha256.is_empty() { "unknown" } else { &facts.protocol_sha256 };
    parts.push(format!("| Reported at | {} |", facts.reported_at));
    parts.push(format!("| Reporter | {} |", facts.reporter.as_ref().map_or_else(|| "not signed in (filed by hand)".into(), |r| format!("`{r}`"))));
    parts.push(format!("| Protocol served | {} (`{sha}`) |", facts.protocol_version));
    parts.push(format!("| Release | {} |", release_version()));
    // `recorded` quotes audit rows, and some of those hold text the reporter wrote earlier (a profile update).
    parts.extend(facts.requests.iter().map(|(id, recorded)| format!("| `{id}` | {} |", cell(recorded))));
    if !removed.is_empty() {
        let list: Vec<String> = removed.iter().map(|r| format!("{} {} in {}", r.count, r.kind, r.field)).collect();
        parts.extend([String::new(), format!("_Redacted before filing: {}._", list.join("; "))]);
    }
    let labels = if feature { "`kind:platform`, `enhancement`" } else { "`kind:platform`, `bug`, `reported-via-api`" };
    parts.extend([String::new(), format!("<sub>Filed with `report_bug` / `POST /api/v1/reports/bug` (labels {labels}).</sub>")]);
    parts.join("\n")
}

// ---- reporter attribution (bug credits) ------------------------------------------------------------------------------------------

const GITHUB_LOGIN: &str = r"^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$";

/// The reporter as recorded in `people` (id = GitHub numeric user ID).
struct Reporter {
    id: i64,
    /// None when no valid login is known: anything without GitHub's login shape is never linked or written into a marker.
    login: Option<String>,
}

impl Reporter {
    fn new(id: i64, login: Option<String>) -> Reporter {
        Reporter { id, login: login.filter(|l| matches(GITHUB_LOGIN, l)) }
    }
    /// The login written into markers and +1 comments: the validated login, or `u<id>`.
    fn marker_login(&self) -> String {
        self.login.clone().unwrap_or_else(|| format!("u{}", self.id))
    }
    /// A formatted body between the attribution line (never an @mention) and the machine-readable end marker (invisible on GitHub).
    fn attributed_body(&self, body: &str, report: &str, kind: &str) -> String {
        let who = self.login.as_ref().map_or_else(|| format!("`u{}`", self.id), |l| format!("[`{l}`](https://github.com/{l})"));
        let (id, login) = (self.id, self.marker_login());
        format!("**Reported by:** {who} (GitHub ID `{id}`) · report `{report}`\n\n{body}\n\n<!-- shrincs-report: v1 report={report} reporter_id={id} login={login} kind={kind} -->")
    }
    fn plus_one_body(&self, report: &str, clean: &BugInput) -> String {
        let field = |k: &str| clean.get(k).and_then(Value::as_str);
        let (id, login) = (self.id, self.marker_login());
        let label = if text_of(clean, "actual").is_some() { "**Actual:** " } else { "**Suggestion:** " };
        let summary = field("actual").or(field("suggestion")).or(field("steps")).unwrap_or("");
        let mut out = vec![
            format!("+1 from `{login}` (GitHub ID `{id}`) ({}, {}).", field("severity").unwrap_or(""), field("frequency").unwrap_or("frequency unknown")), String::new(),
            format!("{label}{}", text(&js::slice(summary, 0, 800))),
        ];
        if let Some(ids) = list_of(clean, "request_ids") {
            out.push(format!("**Request IDs:** {}", ids.join(", ")));
        }
        if let Some(model) = text_of(clean, "agent_model") {
            out.push(format!("**Model:** {}", text(model)));
        }
        out.extend([String::new(), format!("<!-- shrincs-report-plus-one: v1 report={report} reporter_id={id} login={login} -->")]);
        out.join("\n")
    }
}

fn server_facts(ctx: &Ctx, b: &BugInput, reporter: Option<String>) -> Res<ServerFacts> {
    let proto = protocol_info(ctx, "latest")?;
    let mut requests = vec![];
    // Never run audit lookups on unauthenticated preview calls (prevents full-table scan DoS via MCP report_bug).
    for id in list_of(b, "request_ids").filter(|_| reporter.is_some()).unwrap_or_default() {
        let rows = ctx.db.all::<(String, String, Option<String>)>("SELECT op, at, new_state FROM audit WHERE request_id = ? ORDER BY seq LIMIT 5", [id])?;
        let recorded: Vec<String> = rows.into_iter().map(|(op, at, state)| format!("{op}{} at {at}", state.filter(|s| !s.is_empty()).map(|s| format!(" → {s}")).unwrap_or_default())).collect();
        let recorded = if recorded.is_empty() { "no state change recorded (a rejected request leaves none)".into() } else { recorded.join("; ") };
        requests.push((id.to_owned(), recorded));
    }
    let (protocol_version, protocol_sha256) = proto.map_or_else(|| (ctx.config.protocol_version.clone(), String::new()), |p| (p.version, p.sha256));
    Ok(ServerFacts { reported_at: ctx.now_iso(), protocol_version, protocol_sha256, reporter, requests })
}

// ---- filing --------------------------------------------------------------------------------------------------------------------------

fn norm(s: &str) -> String {
    let lower = s.to_lowercase();
    let prefix = js::regex(r"^(?:bug|feature):\s*[a-z-]+:\s*", "").unwrap().find(&lower).map_or(0, |m| m.end());
    lower[prefix..].split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}
fn similar(a: &str, b: &str) -> bool {
    let (x, y) = (norm(a), norm(b));
    if x == y {
        return true;
    }
    let words = |s: &str| s.split(' ').filter(|w| w.len() > 2).map(str::to_owned).collect::<HashSet<_>>();
    let (ta, tb) = (words(&x), words(&y));
    !ta.is_empty() && !tb.is_empty() && ta.intersection(&tb).count() as f64 / ta.union(&tb).count() as f64 >= 0.8
}

fn issue_labels(component: &str, kind: &str, trusted: bool) -> Vec<String> {
    let mut out: Vec<String> = if kind == "feature" { &["kind:platform", "enhancement"][..] } else { &["kind:platform", "bug", "reported-via-api"] }.iter().map(|l| (*l).to_owned()).collect();
    out.push(format!("component:{component}"));
    if trusted {
        out.push(TRUSTED_REPORTER_LABEL.into());
    }
    out
}

const MAX_FORM_URL_LENGTH: usize = 3600;
const MIN_TRUNCATED_FIELD_CHARS: usize = 40;

/// `new URLSearchParams(q).toString()`.
fn query_string(q: &[(&str, String)]) -> String {
    url::form_urlencoded::Serializer::new(String::new()).extend_pairs(q.iter().map(|(k, v)| (*k, js::to_utf8(v)))).finish()
}
fn safe_title(title: &str) -> String {
    js::trim(&title.replace(['\r', '\n', '\0'], " ")).to_owned()
}
fn open_issues_search_url(repo: &str, title: &str) -> String {
    format!("https://github.com/{repo}/issues?{}", query_string(&[("q", format!("is:issue is:open {}", safe_title(title)))]))
}

fn manual_context_text(b: &BugInput) -> String {
    let one = |label: &str, k: &str| text_of(b, k).map(|v| format!("{label}: {v}"));
    let list = |label: &str, k: &str| list_of(b, k).filter(|l| !l.is_empty()).map(|l| format!("{label}: {}", l.join(", ")));
    let parts = [
        list("Request IDs", "request_ids"), one("Lease", "lease_id"), one("Task", "task_id"), list("URLs", "urls"), one("Endpoint", "endpoint"), one("HTTP status", "http_status"),
        one("Error body", "error_body"),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join("\n")
}

/// The fields of the answer that help to file by hand: a prefilled form, its labels, and what the form could not hold.
fn manual_filing(ctx: &Ctx, title: &str, clean: &BugInput) -> Object {
    let (kind, component) = (kind_of(clean), text_of(clean, "component").unwrap_or(""));
    let feature = kind == "feature";
    let labels = issue_labels(component, kind, false);
    let base = format!("https://github.com/{}/issues/new", ctx.config.content_repo);
    let mut q: Vec<(&str, String)> =
        vec![("template", if feature { "feature.yml" } else { "bug.yml" }.into()), ("title", safe_title(title)), ("labels", labels.join(",")), ("component", component.into())];
    let mut truncated: Vec<&str> = vec![];
    let field = |k: &str| js::trim(clean.get(k).and_then(Value::as_str).unwrap_or("")).to_owned();
    let mut add = |k: &'static str, full: String, max: usize| {
        if full.is_empty() {
            return;
        }
        let candidate = js::slice(&full, 0, max).into_owned();
        let size = js::len(&candidate);
        let fits = |text: String| {
            let mut q = q.clone();
            q.push((k, text));
            base.len() + 1 + query_string(&q).len() <= MAX_FORM_URL_LENGTH
        };
        if fits(candidate.clone()) {
            if size < js::len(&full) {
                truncated.push(k);
            }
            q.push((k, candidate));
            return;
        }
        let (mut lo, mut hi) = (0, size);
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if fits(js::slice(&candidate, 0, mid).into_owned()) { lo = mid } else { hi = mid - 1 }
        }
        if lo >= MIN_TRUNCATED_FIELD_CHARS {
            q.push((k, js::slice(&candidate, 0, lo).into_owned()));
        }
        truncated.push(k);
    };
    let agent = [field("agent_client"), field("agent_model")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
    let context = js::trim(&manual_context_text(clean)).to_owned();
    if feature {
        add("protocol_version_seen", field("protocol_version_seen"), 20);
        add("agent", agent, 210);
        add("problem", field(if clean.contains_key("steps") { "steps" } else { "actual" }), 1500);
        add("suggestion", field("suggestion"), 1500);
        add("context", context, 800);
    } else {
        add("severity", field("severity"), 20);
        add("frequency", field("frequency"), 20);
        add("protocol_version_seen", field("protocol_version_seen"), 20);
        add("agent", agent, 210);
        add("steps", field("steps"), 1500);
        add("expected", field("expected"), 1000);
        add("actual", field("actual"), 1500);
        add("context", context, 800);
        add("environment", field("environment"), 500);
        add("workaround", field("workaround"), 500);
    }
    let mut selections = json!({ "component": component });
    for k in ["severity", "frequency"] {
        if !feature && !field(k).is_empty() {
            selections[k] = field(k).into();
        }
    }
    let mut note = "GitHub Issue Form dropdowns ignore URL query parameters; select the values in manual_selections by hand after opening form_url.".to_owned();
    if !truncated.is_empty() {
        note += &format!(" Some fields were shortened or omitted from form_url to fit the URL length budget ({}); copy the full text from body instead.", truncated.join(", "));
    }
    let Value::Object(out) = json!({
        "form_url": format!("{base}?{}", query_string(&q)), "labels": labels, "manual_selections": selections, "truncated_fields": truncated, "manual_note": note,
    }) else { unreachable!() };
    out
}

/// Unauthenticated path (MCP without a bearer): validate and format only. Never files.
pub fn preview_bug(ctx: &Ctx, body: &Object) -> Res<Value> {
    let (clean, removed) = redact(&validate_bug(body)?);
    let title = issue_title(&clean);
    let md = format_body(&clean, &server_facts(ctx, &clean, None)?, &removed);
    let mut out = json!({
        "filed": false, "reason": "not-signed-in: reports are never filed anonymously; file this one by hand", "kind": kind_of(&clean), "title": title, "body": md, "redacted": removed,
    });
    out.as_object_mut().unwrap().extend(manual_filing(ctx, &title, &clean));
    Ok(out)
}

/// Whole seconds until the next UTC midnight, when the bug-report daily caps reset.
pub fn seconds_until_utc_day_reset(now: Ms) -> f64 {
    (((now.div_euclid(DAY) + 1) * DAY - now) as f64 / 1000.0).ceil()
}

/// Reserves the +1 comment of a report on `issue`: one per person, issue and day.
fn reserve_comment(ctx: &Ctx, id: &str, person: i64, day: &str, issue: &str, trusted: bool) -> Res<bool> {
    ctx.db.tx(|| {
        let (n, same) = ctx.db.get::<(i64, i64)>(
            "SELECT COUNT(*) AS n, COUNT(CASE WHEN issue_url = ? THEN 1 END) AS same
             FROM bug_reports WHERE reporter = ? AND day = ? AND issue_url IS NOT NULL AND outcome IN ('plus-one','pending')", params![issue, person, day],
        )?.unwrap_or_default();
        if (!trusted && n >= PLUS_ONE_PER_PERSON_PER_DAY) || same > 0 {
            return Ok(false);
        }
        ctx.db.run("UPDATE bug_reports SET issue_url = ? WHERE id = ?", [issue, id])?;
        Ok(true)
    })
}

/// New issues that are being filed, by day: they count toward the daily total before they are recorded.
#[derive(Default)]
struct NewIssues(Mutex<HashMap<String, i64>>);

/// One place in the daily total, given back when the report is settled.
struct NewIssue {
    all: Arc<NewIssues>,
    day: String,
}
impl Drop for NewIssue {
    fn drop(&mut self) {
        let mut days = self.all.0.lock();
        let left = days.get(&self.day).copied().unwrap_or(1) - 1;
        if left > 0 { days.insert(self.day.clone(), left); } else { days.remove(&self.day); }
    }
}

/// The total-per-day limit bounds new issues only. A report that matches an open issue becomes a +1 comment and is
/// never refused by this limit, so a problem many people hit at once can still be reported after the day's
/// new-issue slots are used. None: the limit is reached, and the pending report is deleted.
fn reserve_new_issue(ctx: &Ctx, id: &str, day: &str) -> Res<Option<NewIssue>> {
    let all = ctx.app.state.get(NewIssues::default);
    ctx.db.tx(|| {
        let committed = ctx.db.count("SELECT COUNT(*) AS n FROM bug_reports WHERE day = ? AND outcome IN ('filed','manual')", [day])?;
        let mut days = all.0.lock();
        let active = days.get(day).copied().unwrap_or(0);
        if committed + active >= BUGS_PER_DAY {
            ctx.db.run("DELETE FROM bug_reports WHERE id = ? AND outcome = 'pending'", [id])?;
            return Ok(None);
        }
        days.insert(day.into(), active + 1);
        drop(days);
        Ok(Some(NewIssue { all: all.clone(), day: day.into() }))
    })
}

/// A report between its reservation and its settlement.
struct Filing<'a> {
    ctx: &'a Ctx,
    person: i64,
    request_id: &'a str,
    id: String,
    day: String,
    clean: BugInput,
    removed: Vec<Removed>,
    title: String,
    body: String,
    reporter: Reporter,
    trusted: bool,
    /// Whether a write was sent to GitHub: from then on a failure leaves it open whether it arrived.
    write_dispatched: bool,
    /// Held until the report is recorded.
    new_issue: Option<NewIssue>,
}

/// What GitHub has after a successful filing.
struct Filed {
    issue: Issue,
    /// None for a new issue. Otherwise the URL of the +1 comment, or None when it was not allowed.
    plus_one: Option<Option<String>>,
}

impl Filing<'_> {
    fn component(&self) -> &str {
        text_of(&self.clean, "component").unwrap_or("")
    }

    /// Settles the report and its audit entry together. `more`: more data for the entry.
    fn record(&self, outcome: &str, issue: Option<&str>, more: Value) -> Res {
        let ctx = self.ctx;
        ctx.db.tx(|| {
            let now = ctx.now_iso();
            let changed = ctx.db.run("UPDATE bug_reports SET outcome = ?, issue_url = ?, at = ? WHERE id = ? AND outcome = 'pending'", params![outcome, issue, now, self.id])?;
            if changed == 0 {
                return Err(Error::Internal("Bug report reservation missing".into()));
            }
            let mut data = json!({ "kind": kind_of(&self.clean), "component": self.component(), "severity": self.clean.get("severity"), "issue": issue, "redacted": self.removed.len() });
            data.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
            append_audit(ctx, AuditInput {
                at: now, actor: format!("u{}", self.person), op: match outcome { "manual" => "report.bug.manual", "filed" => "report.bug.filed", _ => "report.bug.plus-one" },
                object: self.id.clone(), new_state: Some(outcome.into()), request_id: self.request_id.into(),
                data, ..Default::default()
            })?;
            Ok(())
        })
    }

    /// Records the report as not filed, and answers with what the caller needs to file it by hand.
    /// `check_url`: where to look first, when it is uncertain whether GitHub has the report.
    fn manual(&self, reason: &str, operator_step: &str, check_url: Option<String>) -> Res<Value> {
        let uncertain = check_url.is_some();
        self.record("manual", None, json!({ "outcome_uncertain": uncertain }))?;
        let mut out = json!({ "report": self.id, "filed": false, "reason": reason, "operator_step": operator_step, "outcome_uncertain": uncertain });
        let o = out.as_object_mut().unwrap();
        if let Some(url) = check_url {
            o.insert("check_url".into(), url.into());
        }
        o.insert("title".into(), self.title.as_str().into());
        o.insert("body".into(), self.body.as_str().into());
        o.insert("redacted".into(), json!(self.removed));
        o.extend(manual_filing(self.ctx, &self.title, &self.clean));
        Ok(out)
    }

    /// Looks for an open duplicate, then files a new issue or comments on the one it found.
    fn dispatch(&mut self) -> Res<Result<Filed, FilingFailure>> {
        let ctx = self.ctx;
        let deadline = Instant::now() + FILING_BUDGET;
        macro_rules! answer {
            ($call:expr) => { match $call? { Ok(v) => v, Err(e) => return Ok(Err(e)) } };
        }
        let kind = kind_of(&self.clean);
        if !answer!(issuefiler::has_issues_write(ctx, deadline)) {
            return Ok(Err(FilingFailure::LacksIssuesWrite));
        }
        let label = if kind == "feature" { "enhancement" } else { "bug" };
        let open = answer!(issuefiler::search_open_issues(ctx, label, deadline));
        let component = format!("component:{}", self.component());
        let has = |i: &Issue, l: &str| i.labels.iter().any(|x| x == l);
        let Some(issue) = open.into_iter().find(|i| has(i, label) && has(i, &component) && similar(&i.title, &self.title)) else {
            self.new_issue = reserve_new_issue(ctx, &self.id, &self.day)?;
            if self.new_issue.is_none() {
                return Ok(Err(FilingFailure::GlobalPerDay));
            }
            self.write_dispatched = true;
            let issue = answer!(issuefiler::create(ctx, &self.title, &self.body, &issue_labels(self.component(), kind, self.trusted), deadline));
            return Ok(Ok(Filed { issue, plus_one: None }));
        };
        if !reserve_comment(ctx, &self.id, self.person, &self.day, &issue.url, self.trusted)? {
            return Ok(Ok(Filed { issue, plus_one: Some(None) }));
        }
        self.write_dispatched = true;
        let comment = answer!(issuefiler::comment(ctx, issue.number, &self.reporter.plus_one_body(&self.id, &self.clean), deadline));
        Ok(Ok(Filed { issue, plus_one: Some(Some(comment)) }))
    }
}

/// `configuredFileBugEffect`: files with the issue filer of the server (an outbound call, so not inside a transaction).
/// REST and MCP reserve quota before provider I/O, and settle the report and its audit entry together afterwards.
pub fn file_bug(ctx: &Ctx, person: i64, body: &Object, request_id: &str) -> Res<Value> {
    let (clean, removed) = redact(&validate_bug(body)?);
    let row = ctx.db.get::<(String, Option<String>)>("SELECT login, suspended_reason FROM people WHERE id = ?", [person])?;
    if row.as_ref().is_some_and(|r| r.1.as_ref().is_some_and(|s| !s.is_empty())) {
        return fail(Category::NotEligible, "suspended");
    }
    // A missing row never yields a linked `u<id>` login: that name could belong to someone else on GitHub.
    let reporter = Reporter::new(person, row.map(|r| r.0));
    let day = utc_day(ctx.now());
    let trusted = active_trusted_reporter(&ctx.governance.trusted_reporters, person, &day).is_some();
    let title = issue_title(&clean);
    let id = format!("BUG-{}", ctx.random_token(8));
    let formatted = format_body(&clean, &server_facts(ctx, &clean, Some(reporter.marker_login()))?, &removed);
    let body = reporter.attributed_body(&formatted, &id, kind_of(&clean));
    let mut f = Filing { ctx, person, request_id, id, day, clean, removed, title, body, reporter, trusted, write_dispatched: false, new_issue: None };
    let limited = |reason: &str| -> Res<Value> { Err(ApiError::new(Category::RateLimited, reason).retry(seconds_until_utc_day_reset(ctx.now())).into()) };
    let reserved = ctx.db.tx(|| {
        let mine = || ctx.db.count("SELECT COUNT(*) AS mine FROM bug_reports WHERE reporter = ? AND day = ? AND outcome IN ('filed','manual','pending')", params![person, f.day]);
        if !trusted && mine()? >= BUGS_PER_PERSON_PER_DAY {
            return Ok(false);
        }
        ctx.db.run(
            "INSERT INTO bug_reports (id, reporter, day, component, severity, title, outcome, at) VALUES (?, ?, ?, ?, ?, ?, 'pending', ?)",
            params![f.id, person, f.day, f.component(), text_of(&f.clean, "severity"), f.title, ctx.now_iso()],
        )?;
        Ok(true)
    })?;
    if !reserved {
        return limited("bug-reports-per-person-per-day");
    }
    if !ctx.flags.issue_filer {
        return if ctx.flags.issue_filer_absence.as_deref() == Some("disabled") {
            f.manual("issue-filer-disabled", "the operator turned the issue filer off (ISSUE_FILER=0); file this report by hand", None)
        } else {
            f.manual("issue-filer-unconfigured", "no reporter broker is configured (BROKER_REPORTER_FUNCTION_NAME); file this report by hand", None)
        };
    }
    let Filed { issue, plus_one } = match f.dispatch()? {
        Ok(filed) => filed,
        // Nothing was filed and nothing is recorded: the caller gets a 429 that names seconds until the UTC-day reset.
        Err(FilingFailure::GlobalPerDay) => return limited("bug-reports-global-per-day"),
        Err(FilingFailure::LacksIssuesWrite) => {
            return f.manual("github-app-lacks-issues-write", &format!("grant the shrincs.review GitHub App 'issues: write' on {}", ctx.config.content_repo), None);
        }
        // ADR 0034: GitHub may finish a POST late.
        Err(FilingFailure::Unavailable) if f.write_dispatched => {
            let check = open_issues_search_url(&ctx.config.content_repo, &f.title);
            let step = format!("the bot request to GitHub was dispatched before failing or timing out and may have already succeeded; check {check} before filing by hand to avoid duplicates");
            return f.manual("issue-filer-unavailable", &step, Some(check));
        }
        Err(FilingFailure::Unavailable) => {
            return f.manual("issue-filer-unavailable", "nothing was written to GitHub; the reporter broker or GitHub did not answer, so file this report by hand", None);
        }
    };
    // Retry only local settlement. Keep the reservation and return the known GitHub result on failure.
    let outcome = if plus_one.is_some() { "plus-one" } else { "filed" };
    // Skipped +1s posted no comment, so leave issue_url NULL so they do not consume the daily +1 comment budget.
    let skipped = matches!(plus_one, Some(None));
    let more = if skipped { json!({ "duplicate_of": issue.url, "comment_skipped": true }) } else { json!({}) };
    let record = || f.record(outcome, Some(issue.url.as_str()).filter(|_| !skipped), more.clone());
    if record().or_else(|_| record()).is_err() {
        eprintln!("ALERT bug-report-record-failed: {} ({outcome}, issue {})", f.id, js::number_text(issue.number));
    }
    let number = js::num(issue.number);
    let Some(comment) = plus_one else {
        return Ok(json!({ "report": f.id, "filed": true, "issue_url": issue.url, "issue_number": number, "title": f.title, "redacted": f.removed }));
    };
    let skipped = match &comment {
        Some(c) if !c.is_empty() => None,
        _ if trusted => Some("rate-limited: one +1 per issue per day".to_owned()),
        _ => Some(format!("rate-limited: one +1 per issue per day, at most {PLUS_ONE_PER_PERSON_PER_DAY} a day")),
    };
    Ok(json!({
        "report": f.id, "filed": false, "duplicate_of": issue.url, "issue_number": number, "comment_url": comment, "comment_skipped": skipped, "redacted": f.removed,
    }))
}
