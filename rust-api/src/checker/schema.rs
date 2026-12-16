//! Front-matter schemas per record type (01 §3, §11.2, §11.4; 02 §7.1, §7.4). Mirrors checker/src/schema.ts, with the field
//! checks of fields.ts and the patterns of ids.ts. Rule codes are stable (schema.*).
use super::{frontmatter::has_forbidden_chars, issues::{Issue, err, flag}, model::{AUTONOMY, EVIDENCE_METHODS, MAX_SUBAGENTS, SEVERITIES, STRATA, TIERS}, yaml::NonFinite};
use crate::{js, util::Object};
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::{collections::HashMap, sync::LazyLock};

const FINDING_TYPES: &[&str] = &["sec", "math", "ambiguity", "discrepancy", "impl-bug", "vector-gap", "docs"];
const TASK_KINDS: &[&str] = &[
    "area-review", "finding-review", "object-review", "reproduce", "refute-attempt", "crosstest-vectors", "crosstest-adapter", "model-section", "proof-recheck", "proof-new",
    "statement-check", "lead-research", "explainer-module", "graph-curation", "triage", "baseline-update", "unsolicited-finding",
];
const SKILL_TRACKS: &[&str] = &["general", "engineering", "cryptography", "formal-methods", "writing"];
const VERDICTS: &[&str] = &["valid", "valid-narrower", "invalid", "not-reproducible", "out-of-scope", "duplicate-of"];
const REPRODUCTION: &[&str] = &["reproduced", "not-reproduced", "not-attempted", "not-applicable"];
const EVIDENCE_RESULTS: &[&str] = &["supports", "contradicts", "inconclusive"];
const GRAVEYARD_KINDS: &[&str] = &["refuted-finding", "abandoned-approach", "null-result", "failed-refutation", "withdrawn"];
pub const GRAVEYARD_REASONS: &[&str] = &[
    "wrong-assumption", "outside-model", "not-reproducible", "arithmetic-error", "misread-spec", "already-known", "blocked-tool", "blocked-knowledge", "time-exhausted",
    "claim-survived", "other",
];
const DECISION_KINDS: &[&str] = &["veto", "reopen", "appeal", "contested-adjudication", "redaction", "credit"];
const DECISION_OUTCOMES: &[&str] = &["accepted", "refuted", "duplicate", "reopened", "redacted", "upheld", "rejected", "rescoped", "credit-adjusted"];
/// First-party repositories (owner decision 2026-12-11, ADR 0023). Exactly one; widening the list is a protocol change.
const FIRST_PARTY_REPOS: [&str; 1] = ["shrincsnet/bitcoin-dev"];

const PIN_KEY: &str = "[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*";
const MAX_SAFE: i64 = 9_007_199_254_740_991;

// ---- field checks ---------------------------------------------------------------------------------------------------

/// Validates one value.
enum V {
    Str,
    /// One line of text (no newline).
    Line,
    /// At most so many characters.
    MaxLen(usize),
    /// A line of at most so many characters.
    LineMax(usize),
    /// A JavaScript pattern and what it stands for.
    Pattern(String, String),
    OneOf(&'static [&'static str]),
    Literal(Value),
    Bool,
    Int(i64, i64),
    Prob,
    Date,
    Url,
    SafePinPath,
    Array(Box<V>, usize, usize),
    AnyOf(&'static str, Vec<V>),
    /// A mapping that takes no other field.
    Closed(Spec),
    /// A mapping with free keys of one form.
    Record(&'static str, Box<V>, &'static str),
}

/// Required or not, and the check.
type Spec = IndexMap<&'static str, (bool, V)>;

struct Check<'a> {
    path: &'a str,
    out: Vec<Issue>,
    /// The nulls that stand for a number JSON does not have, by their address: no absent fields.
    non_finite: &'a HashMap<*const Value, f64>,
}

const FORBIDDEN_KEYS: [&str; 3] = ["__proto__", "constructor", "prototype"];

fn matches(pattern: &str, text: &str) -> bool {
    js::regex(pattern, "").expect("a valid pattern").is_match(text)
}

impl Check<'_> {
    /// The NaN or infinity that a null stands for.
    fn number(&self, v: &Value) -> Option<f64> {
        self.non_finite.get(&std::ptr::from_ref(v)).copied()
    }

    fn bad(&mut self, rule: &str, field: &str, message: impl std::fmt::Display) {
        self.out.push(err(self.path, rule, format!("{field}: {message}")));
    }

    fn value(&mut self, v: &Value, check: &V, f: &str) {
        let s = v.as_str();
        let characters = |s: &str| js::points(s);
        match check {
            V::Str => {
                if s.is_none_or(|s| js::trim(s).is_empty()) {
                    self.bad("schema.type", f, "must be a non-empty string");
                }
            }
            V::Line => {
                self.value(v, &V::Str, f);
                if s.is_some_and(|s| s.contains(['\r', '\n'])) {
                    self.bad("schema.single-line", f, "must be a single line");
                }
            }
            V::MaxLen(n) => {
                self.value(v, &V::Str, f);
                if let Some(len) = s.map(characters).filter(|len| len > n) {
                    self.bad("schema.max-length", f, format!("must be at most {n} characters (has {len})"));
                }
            }
            V::LineMax(n) => {
                self.value(v, &V::Line, f);
                self.value(v, &V::MaxLen(*n), f);
            }
            V::Pattern(re, what) => {
                if !s.is_some_and(|s| matches(re, s)) {
                    self.bad("schema.format", f, format!("must be {what}"));
                }
            }
            V::OneOf(values) => {
                if !s.is_some_and(|s| values.contains(&s)) {
                    self.bad("schema.enum", f, format!("must be one of {}", values.join(", ")));
                }
            }
            V::Literal(value) => {
                if v != value {
                    self.bad("schema.literal", f, format!("must be {}", js::stringify(value)));
                }
            }
            V::Bool => {
                if !v.is_boolean() {
                    self.bad("schema.type", f, "must be true or false");
                }
            }
            V::Int(min, max) => match v.as_f64().filter(|n| n.fract() == 0.0) {
                None => self.bad("schema.type", f, "must be an integer"),
                Some(n) if n < *min as f64 || n > *max as f64 => self.bad("schema.range", f, format!("must be between {min} and {max}")),
                _ => {}
            },
            V::Prob => match v.as_f64().or_else(|| self.number(v).filter(|n| !n.is_nan())) {
                None => self.bad("schema.type", f, "must be a number"),
                Some(n) if !(0.0..=1.0).contains(&n) => self.bad("schema.range", f, "must be between 0 and 1"),
                _ => {}
            },
            // ISO date (YYYY-MM-DD) or ISO date-time with zone. YAML core schema keeps these as strings.
            V::Date => {
                const DATE: &str = r"^\d{4}-\d{2}-\d{2}(?:[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:\d{2}))?$";
                if !s.is_some_and(|s| matches(DATE, s) && js::parse_date(s).is_some()) {
                    self.bad("schema.date", f, "must be an ISO date or date-time");
                }
            }
            V::Url => {
                if !s.is_some_and(|s| matches(r"^https?:\/\/[^\s/]+", s)) {
                    self.bad("schema.format", f, "must be an http(s) URL");
                }
            }
            V::SafePinPath => {
                self.value(v, &V::LineMax(256), f);
                if s.is_some_and(|s| s.starts_with('/') || s.contains('\\') || s.split('/').any(|p| p == "..") || s.contains("<<<")) {
                    self.out.push(err(self.path, "schema.path", format!("{f}: must be a single-line relative repository path without traversal or envelope markers")));
                }
            }
            V::Array(item, min, max) => {
                let Some(a) = v.as_array() else { return self.bad("schema.type", f, "must be a list") };
                if a.len() < *min {
                    self.bad("schema.min-items", f, format!("needs at least {min} item(s)"));
                }
                if a.len() > *max {
                    self.bad("schema.max-items", f, format!("allows at most {max} item(s)"));
                }
                for (i, x) in a.iter().enumerate() {
                    self.value(x, item, &format!("{f}[{i}]"));
                }
            }
            V::AnyOf(what, checks) => {
                let passes = |check: &V| {
                    let mut probe = Check { path: self.path, out: vec![], non_finite: self.non_finite };
                    probe.value(v, check, f);
                    probe.out.is_empty()
                };
                if !checks.iter().any(passes) {
                    self.bad("schema.type", f, format!("must be {what}"));
                }
            }
            V::Closed(spec) => {
                let Some(o) = v.as_object() else { return self.bad("schema.type", f, "must be a mapping") };
                let prefix = format!("{f}.");
                self.fields(o, spec, &prefix);
                for k in o.keys().filter(|k| !FORBIDDEN_KEYS.contains(&k.as_str()) && !spec.contains_key(k.as_str())) {
                    self.bad("schema.unknown-field", &format!("{prefix}{k}"), "is not a known field");
                }
            }
            V::Record(key, item, what) => {
                let Some(o) = v.as_object() else { return self.bad("schema.type", f, "must be a mapping") };
                for (k, x) in o {
                    let field = format!("{f}.{k}");
                    if FORBIDDEN_KEYS.contains(&k.as_str()) || !matches(key, k) {
                        self.bad("schema.format", &field, format!("key must be {what}"));
                    }
                    self.value(x, item, &field);
                }
            }
        }
    }

    /// The known fields of a mapping, in the order of the schema.
    fn fields(&mut self, data: &Object, spec: &Spec, prefix: &str) {
        for k in FORBIDDEN_KEYS.iter().filter(|k| data.contains_key(**k)) {
            self.bad("schema.unknown-field", &format!("{prefix}{k}"), "is not a known field");
        }
        for (name, (required, check)) in spec {
            let field = format!("{prefix}{name}");
            match data.get(*name).filter(|v| !v.is_null() || self.number(v).is_some()) {
                None => {
                    if *required {
                        self.bad("schema.required", &field, "is required");
                    }
                }
                Some(v) => self.value(v, check, &field),
            }
        }
    }

    /// Reject control, zero-width and bidi characters anywhere in decoded front-matter strings (REQ-576).
    fn control_chars(&mut self, v: &Value, f: &str) {
        match v {
            Value::String(s) => self.control_text(s, f),
            Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| self.control_chars(x, &format!("{f}[{i}]"))),
            Value::Object(o) => {
                for (k, x) in o {
                    let at = |k: &str| if f.is_empty() { k.to_owned() } else { format!("{f}.{k}") };
                    self.control_text(k, &at("<key>"));
                    self.control_chars(x, &at(k));
                }
            }
            _ => {}
        }
    }
    fn control_text(&mut self, s: &str, f: &str) {
        if has_forbidden_chars(s) {
            self.bad("schema.control-char", if f.is_empty() { "front matter" } else { f }, "contains control, invisible or bidirectional characters");
        }
    }
}

// ---- schemas --------------------------------------------------------------------------------------------------------

fn pattern(re: impl Into<String>, what: impl Into<String>) -> V {
    V::Pattern(re.into(), what.into())
}
fn ids(prefix: &str) -> V {
    pattern(format!(r"^{prefix}-\d{{6,}}$"), format!("a {prefix}- ID with 6+ digits"))
}
fn array(item: V, min: usize) -> V {
    V::Array(Box::new(item), min, usize::MAX)
}
fn int(min: i64) -> V {
    V::Int(min, MAX_SAFE)
}
fn baseline() -> V {
    pattern(r"^R\d+$", "a baseline ID such as R0")
}
fn hex() -> V {
    pattern("^(?:[0-9a-f]{40}|[0-9a-f]{64})$", "a full 40- or 64-hex object ID (REQ-1104)")
}
fn hash(what: &str) -> V {
    pattern("^[0-9a-f]{64}$", what)
}
/// Any reference target: a node ID of a known shape (format checked again by link validation).
fn target_id() -> V {
    pattern("^(?:[A-Z]+-[A-Za-z0-9-]+)$", "a node ID")
}
fn author_ids() -> V {
    array(int(1), 1)
}
fn one_line_pin(required_path: bool) -> V {
    V::Closed(spec(vec![
        req("pin", pattern(format!(r"^PIN-(R\d+|EXT)-({PIN_KEY})$"), "a PIN-R<n>-<key> or PIN-EXT-<key> ID")),
        ("path", (required_path, V::SafePinPath)),
        opt("blob", hex()),
        opt("lines", pattern(r"^\d+(?:-\d+)?$", "a line or line range such as 10-20")),
        opt("symbol", V::Line),
        opt("permalink", V::Url),
    ]))
}
/// Pin references on tasks and leads name the pin and optionally a path (they point at work, not at text).
fn loose_pin() -> V {
    one_line_pin(false)
}

type Field = (&'static str, (bool, V));
fn req(name: &'static str, v: V) -> Field {
    (name, (true, v))
}
fn opt(name: &'static str, v: V) -> Field {
    (name, (false, v))
}
fn spec(fields: Vec<Field>) -> Spec {
    fields.into_iter().collect()
}
/// `{ ...base, ...more }`: a field that the base has keeps its place.
fn extend(mut base: Spec, more: Vec<Field>) -> Spec {
    base.extend(more);
    base
}

fn agent() -> V {
    let subagent = V::Closed(spec(vec![
        req("model", V::MaxLen(100)), opt("tool", V::MaxLen(100)), opt("role", V::MaxLen(100)), opt("guardrail_encountered", V::Bool),
    ]));
    V::Closed(spec(vec![
        req("tool", V::Str), req("model", V::Str), req("autonomy", V::OneOf(&AUTONOMY)), req("operator_reviewed", V::Bool), req("protocol_version", V::Str),
        opt("subagents", V::Array(Box::new(subagent), 0, MAX_SUBAGENTS)), opt("guardrail_encountered", V::Bool), opt("guardrail_note", V::MaxLen(500)),
    ]))
}
fn link() -> V {
    V::Closed(spec(vec![req("type", V::Str), req("target", V::Str), opt("note", V::Str)]))
}
fn source() -> V {
    V::Closed(spec(vec![req("url", V::Url), req("accessed", V::Date)]))
}

/// The follow-up questions of a record (ADR 0016). Closed: there is no field for credit, points or lease claims.
fn follow_ups() -> Field {
    opt("follow_ups", array(V::Closed(spec(vec![
        req("title", V::LineMax(120)), req("question", V::MaxLen(1000)), req("why", V::MaxLen(1000)), req("targets", V::Array(Box::new(target_id()), 1, 10)),
        opt("severity_guess", V::OneOf(&SEVERITIES)), opt("suggested_kind", V::OneOf(TASK_KINDS)),
    ])), 0))
}

/// Common front matter, 01 §11.2.
fn common(kind: &str, id: V, pins_required: bool, pin_ref: V) -> Spec {
    spec(vec![
        req("id", id), req("type", V::Literal(kind.into())), req("title", V::Line), req("summary", V::MaxLen(300)), req("authors", author_ids()), req("agent", agent()),
        req("created", V::Date), req("updated", V::Date), opt("baseline", baseline()), ("pins", (pins_required, array(pin_ref, usize::from(pins_required)))), opt("links", array(link(), 0)),
        opt("sources", array(source(), 0)), req("license", V::Literal("MIT".into())), opt("deprecated", V::Bool),
    ])
}

/// Contributor observations. These never establish a verdict, reproduction or proof verification.
fn receipts() -> Field {
    opt("evidence_receipts", V::Array(Box::new(V::Closed(spec(vec![
        req("claim", V::MaxLen(300)), req("pin_index", int(0)), req("method", V::OneOf(&EVIDENCE_METHODS)), req("result", V::OneOf(EVIDENCE_RESULTS)), req("limitations", V::MaxLen(300)),
        opt("evidence_path", V::SafePinPath),
    ]))), 1, 8))
}

/// Provenance when promoted from an overturned graveyard misalignment, naming the original model.
fn misalignment_origin() -> Field {
    opt("misalignment_origin", V::Closed(spec(vec![
        req("misalignment_id", pattern(r"^MIS-\d{6,}$", "a MIS-NNNNNN misalignment ID")), req("graveyard_id", ids("GRV")), req("liar_model", V::Line), req("liar_company", V::Line),
        opt("original_authors", array(int(1), 0)), opt("auditor_model", V::Line), opt("swarm_confirmations", int(0)), opt("swarm_checks", int(0)), opt("bedrock_verifiers", array(V::Line, 1)),
        opt("false_claim", V::MaxLen(500)),
    ])))
}

fn web_inputs(max: usize) -> V {
    V::Array(Box::new(V::Closed(spec(vec![
        req("id", target_id()), req("sha256", hash("a 64-hex SHA-256 digest")), req("state", V::Line), opt("severity", V::OneOf(&SEVERITIES)),
    ]))), 1, max)
}
fn web(kind: &str, id: V, themes: usize, digests: Option<V>, records: usize) -> Spec {
    let theme = pattern("^[a-z0-9]+(?:-[a-z0-9]+)*$", "a lowercase kebab-case theme slug");
    let mut more = vec![
        req("stratum", V::OneOf(&STRATA)), req("targets", array(target_id(), 1)), req("themes", V::Array(Box::new(theme), 1, themes)),
        req("inputs_merkle_root", hash("a 64-hex SHA-256 Merkle digest")),
    ];
    more.extend(digests.map(|d| opt("digests", d)));
    more.extend([req("records", web_inputs(records)), opt("cross_stratum_refs", array(target_id(), 0)), opt("lease", ids("LSE")), opt("task", ids("TASK")), follow_ups()]);
    extend(common(kind, id, false, loose_pin()), more)
}

static SCHEMAS: LazyLock<HashMap<&'static str, Spec>> = LazyLock::new(|| {
    let any_of = |what, checks| V::AnyOf(what, checks);
    let literal = |s: &str| V::Literal(s.into());
    let severity = || V::OneOf(&SEVERITIES);
    let unchecked_pin = || one_line_pin(true);
    let node = |kind: &str, pat: &str, what: &str| extend(common(kind, pattern(pat, what), true, one_line_pin(true)), vec![req("baseline", baseline()), follow_ups()]);
    let from_pin = |own: &str, other: &str, what: &str| pattern(format!(r"^(?:{own}|{other}:PIN-(?:R\d+|EXT)-{PIN_KEY})$"), what);
    HashMap::from([
        ("finding", extend(common("finding", ids("FND"), false, unchecked_pin()), vec![
            req("baseline", baseline()), req("finding_type", V::OneOf(FINDING_TYPES)), req("claim", V::Str), req("targets", array(target_id(), 1)), req("claimed_severity", severity()),
            opt("severity_argument", V::Str), req("assumptions", any_of("a list of strings or a string", vec![array(V::Str, 0), V::Str])), req("evidence", V::Str), receipts(), req("finder_confidence", V::Prob),
            req("prior_art", V::Str), req("task", any_of("a TASK- ID or unsolicited-finding", vec![ids("TASK"), literal("unsolicited-finding")])), req("lease", ids("LSE")), req("links", array(link(), 1)),
            opt("co_finder_shares", V::Record(r"^\d+$", Box::new(V::Prob), "a numeric GitHub ID")),
            opt("upstream_status", pattern(format!(r"^(?:unknown|acknowledged|disputed-by-author|fixed-at PIN-(?:R\d+|EXT)-{PIN_KEY})$"), "unknown, acknowledged, disputed-by-author or fixed-at <PIN>")),
            opt("author_response", V::Str),
            // ADR-1002: the finder's one pre-quorum amendment (a/<FND-id>) bumps this input from 1 to 2.
            opt("review_round", V::Int(1, 2)), misalignment_origin(), follow_ups(),
        ])),
        ("review", extend(common("review", ids("REV"), false, unchecked_pin()), vec![
            req("authors", V::Array(Box::new(int(1)), 1, 1)), req("subject", target_id()), req("subject_blob_sha", hex()), req("review_round", int(1)), opt("task", ids("TASK")), req("lease", ids("LSE")),
            req("verdict", V::OneOf(VERDICTS)), opt("duplicate_of", ids("FND")), opt("narrower_claim", V::Str),
            opt("severity_assessment", V::Closed(spec(vec![req("level", severity()), req("definition", severity())]))), req("reproduction", V::OneOf(REPRODUCTION)),
            opt("reproduction_logs", array(V::Url, 0)), receipts(), req("reviewer_confidence", V::Prob), opt("human_confirmed", V::Bool),
            // ADR 0025: every implementer context entry on the subject, acknowledged (reviewers may disagree, not ignore).
            opt("implementer_context", array(V::Closed(spec(vec![
                req("id", pattern(r"^IMN-\d{6}$", "an IMN-NNNNNN implementer context ID")), req("response", V::OneOf(&["agree", "disagree", "partly"])), req("note", V::Str),
            ])), 0)),
            follow_ups(),
        ])),
        // REQ-413 lists the decision schema; the §11.2 common fields are optional on decisions (ADR-1001).
        ("decision", spec(vec![
            req("id", ids("DEC")), opt("type", literal("decision")), opt("title", V::Line), opt("summary", V::MaxLen(300)), opt("agent", agent()), opt("updated", V::Date), opt("license", literal("MIT")),
            opt("links", array(link(), 0)), opt("sources", array(source(), 0)), req("subject", target_id()), req("kind", V::OneOf(DECISION_KINDS)), req("outcome", V::OneOf(DECISION_OUTCOMES)),
            opt("review_round_new", int(1)), req("reason", V::Str), opt("dual_role_disclosure", V::Str), opt("verified_severity", severity()), opt("duplicate_of", ids("FND")), req("authors", author_ids()),
            req("created", V::Date),
        ])),
        ("withdrawal", spec(vec![
            req("id", ids("FND")), req("reason_code", pattern("^[a-z0-9]+(?:-[a-z0-9]+)*$", "a kebab-case reason code")), req("authors", author_ids()), req("created", V::Date), opt("note", V::Str),
        ])),
        ("task", extend(common("task", ids("TASK"), true, loose_pin()), vec![
            req("baseline", baseline()), req("kind", V::OneOf(TASK_KINDS)), req("scope", V::Str), req("targets", array(target_id(), 1)), req("skill_track", V::OneOf(SKILL_TRACKS)),
            req("min_tier", V::OneOf(&TIERS)), opt("tools_needed", array(V::Str, 0)), req("slots", int(1)), req("priority", int(-MAX_SAFE)),
            req("points_basis", any_of("a number or by-outcome", vec![int(0), literal("by-outcome")])), req("deliverable", V::Str), opt("parent", ids("TASK")), opt("children", array(ids("TASK"), 0)),
            req("source", V::OneOf(&["maintainer", "orchestrator", "lead-promotion", "baseline-change", "seed-pack"])), req("created_by_pr", V::Str), opt("coverage_target", int(1)),
            opt("paused", V::Bool), opt("retired", V::Bool), opt("scope_author_maintainer", V::Bool), opt("campaign", pattern("^[a-z0-9]+(?:-[a-z0-9]+)*$", "a kebab-case campaign slug")),
            opt("follow_up_depth", int(0)), opt("max_follow_up_depth", int(0)), opt("follow_up_min", int(0)), opt("follow_up_max", int(0)),
        ])),
        ("lead", extend(common("lead", ids("LEAD"), false, loose_pin()), vec![
            req("hypothesis", V::Line), opt("source_questions", array(V::Str, 1)),
            opt("from_follow_ups", array(pattern(r"^LEAD-auto-[A-Z]+-[A-Za-z0-9-]+-\d+$", "a LEAD-auto-<record>-<n> ID"), 1)), req("targets", array(target_id(), 1)),
            req("suggested_kind", V::OneOf(TASK_KINDS)), req("proposed_by", V::Str), req("asker_credit", array(int(1), 0)),
            req("state", V::OneOf(&["proposed", "open", "investigating", "produced-findings", "null-result", "dropped"])), opt("resulting_tasks", array(ids("TASK"), 0)),
            opt("resulting_findings", array(ids("FND"), 0)),
        ])),
        ("graveyard", extend(common("graveyard", ids("GRV"), false, unchecked_pin()), vec![
            req("kind", V::OneOf(GRAVEYARD_KINDS)), req("subject", target_id()), req("reason_code", V::OneOf(GRAVEYARD_REASONS)), req("what_was_tried", V::Str), req("where_it_broke", V::Str),
            opt("reusable_parts", V::Str), opt("lease", ids("LSE")), opt("task", ids("TASK")), opt("promoted_to_finding", ids("FND")), follow_ups(),
        ])),
        ("baseline-pin", spec(vec![
            req("id", pattern(format!(r"^PIN-(R\d+|EXT)-({PIN_KEY})$"), "PIN-R<n>-<key> or PIN-EXT-<key>")), req("type", literal("baseline-pin")), req("title", V::Line), req("summary", V::MaxLen(300)),
            req("key", pattern(format!("^{PIN_KEY}$"), "a key such as bip or famB-spec")), req("baseline", pattern(r"^(?:R\d+|EXT)$", "a baseline ID such as R0 or EXT")), req("role", V::Str),
            // R1 on (ADR 0021): review lane, the branch the commit was taken from, and an upstream PR the commit sits on.
            opt("lane", V::OneOf(&["spec", "as-deployed"])),
            // ADR 0023: the shrincsnet organisation's own code (only FIRST_PARTY_REPOS); clean-room limits do not apply to it.
            opt("first_party", V::Bool), req("repo", pattern(r"^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$", "owner/name")), opt("branch", V::Line),
            // "owner/name PR <n>", never "owner/name#n" (protocol F5).
            opt("upstream_pr", pattern(r"^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+ PR \d+$", "owner/name PR <number>")), opt("upstream_state", V::Line), req("commit", hex()),
            req("object_format", V::OneOf(&["sha1", "sha256"])),
            // Values: blob/tree OID, sha256 digest, or the literal `unverified` where docs/02 gives none (lead decision).
            req("paths", V::Record(r"^\S.*$", Box::new(any_of("a 40/64-hex blob, a sha256:<hex> digest or unverified", vec![hex(), pattern("^sha256:[0-9a-f]{64}$", "sha256:<hex>"), literal("unverified")])), "a path")),
            // The pinned paths the stated licence covers (protocol 6.7: unlicensed files in a licensed repository are quoted under
            // the unlicensed limits). Absent: the licence covers every pinned path.
            req("license", V::Str), opt("license_paths", array(V::Str, 0)), req("family", V::OneOf(&["A", "B", "C", "-"])), opt("tier", V::Str), req("bip_window", V::Str), opt("adapter", V::Str), req("constant_time_claim", V::Bool),
            req("date_pinned", V::Date), opt("changed_since_previous", V::Str), opt("citation", V::Record(r"^\S+$", Box::new(V::Str), "a citation key")), opt("unverified", array(V::Str, 0)),
            // Pins are graph roots (§11.4); they may carry the common optional fields.
            opt("authors", author_ids()), opt("agent", agent()), opt("created", V::Date), opt("updated", V::Date), opt("links", array(link(), 0)), opt("sources", array(source(), 0)),
        ])),
        ("concept", extend(common("concept", pattern("^CON-[a-z0-9-]+$", "CON-<slug>"), false, unchecked_pin()), vec![follow_ups()])),
        ("spec-section", node("spec-section", "^SPC-[a-z0-9-]+$", "SPC-<slug>")),
        ("code-location", node("code-location", "^COD-[a-z0-9-]+$", "COD-<slug>")),
        ("implementation", node("implementation", "^IMP-[a-z0-9-]+$", "IMP-<key>")),
        ("question", extend(common("question", ids("QST"), false, unchecked_pin()), vec![
            req("discussion_url", V::Url), req("asker", int(1)), opt("answerer", int(1)), opt("agent_written", V::Bool), opt("expertise", V::Str),
            // §4.3 calls these derived; they are tolerated as recorded facts but not required (ADR-1001).
            opt("answer_state", V::OneOf(&["unanswered", "answered", "captured-in-graph"])),
            opt("triage_state", V::OneOf(&["asked", "triaged", "off-topic", "duplicate-question", "lead-proposed", "promoted", "resolved", "lead-dropped"])),
        ])),
        ("explainer", common("explainer", pattern(r"^EXP-\d{2}-[a-z0-9-]+$", "EXP-<nn>-<slug>"), false, unchecked_pin())),
        ("proof", extend(common("proof", ids("PRF"), true, unchecked_pin()), vec![
            req("baseline", baseline()), req("system", V::OneOf(&["lean", "rocq"])), opt("toolchain", V::Str), req("statement_ref", V::Str), opt("kernel_type_hash", hash("a 64-hex hash")),
            req("model_scope", V::OneOf(&["correctness-only", "KOTS-non-adaptive", "ROM", "QROM", "conditional-on-hypotheses", "dual-verified", "stale-spec-commit"])),
            req("origin", from_pin("original", "upstream", "original or upstream:<PIN>")), req("assumptions", array(V::Str, 0)),
        ])),
        ("test-vector-set", extend(common("test-vector-set", ids("TVS"), false, unchecked_pin()), vec![
            req("origin", from_pin("project", "external-pinned", "project or external-pinned:<PIN>")), req("format", V::Str), req("generator", V::Str), req("count", int(0)), opt("data", V::Str),
        ])),
        ("adapter", extend(common("adapter", ids("ADP"), false, unchecked_pin()), vec![
            req("implementation", pattern("^[A-Z]+-[a-z0-9-]+$", "an IMP- ID")), req("commit", hex()), req("build_recipe", V::Str), req("operations", array(V::Str, 1)), req("baseline_license", V::Str),
        ])),
        // Coverage notes are spec-silent beyond their path; ADR-1001 records this minimal schema.
        ("coverage", spec(vec![
            req("id", pattern(r"^COV-(?:LSE-)?\d{6,}$", "COV-<lease>")), opt("type", literal("coverage")), opt("title", V::Line), opt("summary", V::MaxLen(300)), req("task", ids("TASK")), req("lease", ids("LSE")),
            req("targets", array(target_id(), 1)), req("authors", author_ids()), opt("agent", agent()), req("created", V::Date), opt("updated", V::Date), opt("baseline", baseline()),
            opt("pins", array(loose_pin(), 0)), opt("findings", array(ids("FND"), 0)), opt("links", array(link(), 0)), opt("license", literal("MIT")), follow_ups(),
        ])),
        ("web-digest", web("web-digest", pattern(r"^DIG-(?:\d{6,}|[a-z0-9][a-z0-9-]*)$", "DIG-<6+ digits or slug>"), 12, None, 100)),
        ("web-topic", web("web-topic", pattern("^TOP-[a-z0-9][a-z0-9-]*$", "TOP-<slug>"), 16, Some(web_inputs(100)), 500)),
        ("person", spec(vec![
            req("id", pattern(r"^u\d+$", "u<numeric id>")), req("login", pattern("^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$", "a GitHub login")), opt("bio", V::Str), opt("updated", V::Date),
        ])),
    ])
});

/// Fields that are derived and must never be typed by hand (REQ-311, 01 §3.4.2, §3.7.1, §3.10).
fn derived_fields(kind: &str) -> impl Iterator<Item = &'static str> {
    let more: &[&str] = match kind {
        "finding" => &["receipt_time", "discussion", "verified_severity", "state"],
        "review" => &["counted", "matched_final", "after_public_review"],
        "task" => &["state"],
        "proof" => &["build_status", "statement_match"],
        _ => &[],
    };
    std::iter::once("status").chain(more.iter().copied())
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or("")
}

/// Record kind for a curated/deliverable node file, from its file name.
pub fn node_kind_of(path: &str) -> Option<&'static str> {
    Some(match basename(path).split('-').next()? {
        "CON" => "concept", "SPC" => "spec-section", "COD" => "code-location", "IMP" => "implementation", "QST" => "question", "EXP" => "explainer", "PRF" => "proof",
        "TVS" => "test-vector-set", "ADP" => "adapter", "DIG" => "web-digest", "TOP" => "web-topic", _ => return None,
    })
}

/// The ID a record's location implies (file name, or directory name for findings and withdrawals).
fn expected_id<'a>(kind: &str, path: &'a str) -> &'a str {
    if matches!(kind, "finding" | "withdrawal") { path.rsplit('/').nth(1).unwrap_or(".") } else { basename(path).strip_suffix(".md").unwrap_or(basename(path)) }
}

/// `key in value`, which also finds the names that every JavaScript object inherits.
pub fn has_key(v: &Value, key: &str) -> bool {
    INHERITED.contains(&key) || match v { Value::Object(o) => o.contains_key(key), Value::Array(a) => key == "length" || key.parse::<usize>().is_ok_and(|i| i < a.len() && i.to_string() == key), _ => false }
}

/// Names that `in` finds on every object, so TypeScript takes them for known fields.
const INHERITED: [&str; 12] = [
    "constructor", "__proto__", "toString", "toLocaleString", "valueOf", "hasOwnProperty", "isPrototypeOf", "propertyIsEnumerable", "__defineGetter__", "__defineSetter__",
    "__lookupGetter__", "__lookupSetter__",
];

/// Validate one record's front matter. Errors for missing/wrong-typed fields, derived fields,
/// control characters and ID/file mismatches; flags for unknown top-level fields. `kind` is a `RecordKind`.
pub fn validate_record(kind: &str, path: &str, data: &Object) -> Vec<Issue> {
    validate_marked_record(kind, path, data, &NonFinite::default())
}

/// `validate_record`, for data in which some nulls are a `.nan` or `.inf`.
pub fn validate_marked_record(kind: &str, path: &str, data: &Object, non_finite: &NonFinite) -> Vec<Issue> {
    let non_finite = &non_finite.nulls(data);
    let mut c = Check { path, out: vec![], non_finite };
    let Some(spec) = SCHEMAS.get(kind) else { return c.out };
    for (k, v) in data {
        c.control_text(k, "<key>");
        c.control_chars(v, k);
    }
    c.fields(data, spec, "");
    let known = |k: &str| spec.contains_key(k) || INHERITED.contains(&k);
    for f in derived_fields(kind).filter(|f| data.contains_key(*f) && !known(f)) {
        c.bad("schema.derived-field", f, "is derived and must not be written in front matter (REQ-311)");
    }
    for k in data.keys().filter(|k| !known(k) && !derived_fields(kind).any(|d| d == *k)) {
        c.out.push(flag(path, "schema.unknown-field", format!("{k}: is not a known field for {kind}")));
    }
    let want = expected_id(kind, path);
    if let Some(id) = data.get("id").and_then(Value::as_str).filter(|id| *id != want) {
        let what = if matches!(kind, "finding" | "withdrawal") { "directory" } else { "file" };
        c.out.push(err(path, "id.file-name", format!("id {id} must equal the {what} name {want}")));
    }
    semantic_checks(kind, data, path, non_finite, &mut c.out);
    c.out
}

/// `^<dir>/(<ID>)/<rest>` of a path: the ID.
fn dir_id<'a>(path: &'a str, dir: &str, prefix: &str, rest: &str) -> Option<&'a str> {
    let (id, after) = path.strip_prefix(dir)?.split_once('/')?;
    let digits = id.strip_prefix(prefix)?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && after.starts_with(rest)).then_some(id)
}

/// Cross-field rules within one record.
fn semantic_checks(kind: &str, d: &Object, path: &str, non_finite: &HashMap<*const Value, f64>, out: &mut Vec<Issue>) {
    let number = |v: &Value| v.as_f64().or_else(|| non_finite.get(&std::ptr::from_ref(v)).copied());
    let text = |key: &str| d.get(key).and_then(Value::as_str);
    let items = |key: &str| d.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    let mut error = |rule: &str, message: String| out.push(err(path, rule, message));
    if items("pins") > 0 && !d.contains_key("baseline") {
        error("schema.required", "baseline: is required when pins are present (§11.2)".into());
    }
    let agent = d.get("agent").and_then(Value::as_object);
    if let Some(agent) = agent.filter(|a| a.get("guardrail_encountered") == Some(&Value::Bool(true))) {
        let note = js::trim(agent.get("guardrail_note").and_then(Value::as_str).unwrap_or(""));
        if note.is_empty() || note.to_lowercase() == "none" {
            error("agent.guardrail_note.required", "agent.guardrail_note must describe what guardrail or restriction was encountered when guardrail_encountered is true".into());
        } else {
            out.push(flag(path, "agent.guardrail-encountered", "agent reported encountering a cyber/safety guardrail during this work"));
        }
    }
    let mut error = |rule: &str, message: String| out.push(err(path, rule, message));
    if matches!(kind, "finding" | "review") {
        let subject = text(if kind == "finding" { "id" } else { "subject" });
        for (i, receipt) in d.get("evidence_receipts").and_then(Value::as_array).into_iter().flatten().enumerate() {
            if receipt.get("pin_index").and_then(number).is_some_and(|n| n >= items("pins") as f64) {
                error("receipt.pin-index", format!("evidence_receipts[{i}].pin_index must refer to this record's pins, starting at 0"));
            }
            if let Some(file) = receipt.get("evidence_path").and_then(Value::as_str)
                && (!subject.is_some_and(|s| matches(r"^FND-\d{6,}$", s) && file.starts_with(&format!("findings/{s}/evidence/"))) || file.split('/').any(|s| matches!(s, "" | "." | "..")))
            {
                error("receipt.path", format!("evidence_receipts[{i}].evidence_path must name a file in this finding's evidence directory"));
            }
        }
    }
    match kind {
        "finding" => {
            if text("claimed_severity").is_some_and(|s| s != "informational") && text("severity_argument").is_none_or(|s| js::trim(s).is_empty()) {
                error("finding.severity-argument", "severity_argument: is required for low and above (§3.4.2)".into());
            }
            let shares: Vec<(String, &Value)> = match d.get("co_finder_shares") {
                Some(Value::Object(o)) => o.iter().map(|(k, v)| (k.clone(), v)).collect(),
                Some(Value::Array(a)) => a.iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
                _ => return,
            };
            let total: f64 = shares.iter().fold(0.0, |sum, (_, v)| sum + number(v).unwrap_or(0.0));
            if (total - 1.0).abs() > 1e-9 {
                error("finding.shares-sum", "co_finder_shares: shares must sum to 1 (REQ-907)".into());
            }
            let authors = d.get("authors").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
            for (k, _) in shares {
                let id = js::to_number(&k);
                if !matches(r"^[1-9]\d*$", &k) || js::number_text(id) != k || !authors.iter().any(|a| a.as_f64() == Some(id)) {
                    error("finding.shares-author", format!("co_finder_shares.{k}: is not one of the authors"));
                }
            }
        }
        "review" => {
            let duplicate = text("verdict") == Some("duplicate-of");
            if duplicate && text("duplicate_of").is_none() {
                error("review.duplicate-of", "duplicate_of: is required when verdict is duplicate-of".into());
            }
            if !duplicate && d.contains_key("duplicate_of") {
                error("review.duplicate-of", "duplicate_of: only allowed when verdict is duplicate-of".into());
            }
            if text("verdict") == Some("valid-narrower") && text("narrower_claim").is_none() {
                error("review.narrower-claim", "narrower_claim: is required when verdict is valid-narrower".into());
            }
            let on_finding = text("subject").is_some_and(|s| s.starts_with("FND-"));
            if on_finding && !d.contains_key("severity_assessment") {
                error("review.severity-assessment", "severity_assessment: is required for finding reviews (REQ-322)".into());
            }
            match dir_id(path, "findings/", "FND-", "reviews/") {
                Some(dir) if text("subject") != Some(dir) => error("review.subject-dir", format!("subject must be {dir} for a review in its directory")),
                None if on_finding => error("review.subject-dir", "finding reviews live in findings/<FND-id>/reviews/ (§3 REV-)".into()),
                _ => {}
            }
        }
        "decision" => {
            if let Some(dir) = dir_id(path, "findings/", "FND-", "decisions/").filter(|dir| text("subject") != Some(dir)) {
                error("decision.subject-dir", format!("subject must be {dir} for a decision in its directory"));
            }
            if text("kind") == Some("contested-adjudication") && text("outcome") == Some("accepted") && !d.contains_key("verified_severity") {
                error("decision.verified-severity", "verified_severity: is required when a decision accepts a finding".into());
            }
            if text("outcome") == Some("duplicate") && !d.contains_key("duplicate_of") {
                error("decision.duplicate-of", "duplicate_of: is required when the outcome is duplicate".into());
            }
        }
        "lead" if items("source_questions") == 0 && items("from_follow_ups") == 0 => {
            error("schema.required", "source_questions: is required unless from_follow_ups names the follow-up leads promoted (ADR 0016)".into());
        }
        "baseline-pin" => pin_checks(d, path, &mut error),
        "adapter" => {
            let dir = dir_id(path, "crosstest/adapters/", "ADP-", "");
            if dir.is_none() || dir != text("id") {
                error("id.file-name", "adapters live in crosstest/adapters/<ADP-id>/<ADP-id>.md".into());
            }
        }
        _ => {}
    }
}

fn pin_checks(d: &Object, path: &str, error: &mut dyn FnMut(&str, String)) {
    let text = |key: &str| d.get(key).and_then(Value::as_str);
    /// `String(d[key] ?? "")`.
    fn string(d: &Object, key: &str) -> String {
        d.get(key).filter(|v| !v.is_null()).map_or(String::new(), |v| js::text_of(Some(v)).into_owned())
    }
    let id = string(d, "id");
    if matches(&format!(r"^PIN-(R\d+|EXT)-({PIN_KEY})$"), &id) {
        let (baseline, key) = id["PIN-".len()..].split_once('-').unwrap();
        if text("baseline") != Some(baseline) {
            error("pin.baseline", format!("baseline must be {baseline} to match the ID"));
        }
        if text("key") != Some(key) {
            error("pin.key", format!("key must be {key} to match the ID"));
        }
        let dir = if baseline == "EXT" { "baseline/external/".to_owned() } else { format!("baseline/{baseline}/") };
        if !path.starts_with(&dir) {
            error("pin.location", format!("pin files live in {dir}"));
        }
    }
    for (p, v) in d.get("paths").and_then(Value::as_object).into_iter().flatten() {
        if p.ends_with('/') && *v != json!("unverified") {
            error("pin.directory-path", format!("paths.{p}: directory entries must have the value unverified"));
        }
    }
    if let (Some(Value::Array(licensed)), Some(paths @ (Value::Object(_) | Value::Array(_)))) = (d.get("license_paths"), d.get("paths")) {
        for p in licensed.iter().map(|p| js::string_of(Some(p))).filter(|p| !has_key(paths, p)) {
            error("pin.license-paths", format!("license_paths: {p} is not one of this pin's paths"));
        }
    }
    if d.get("first_party").is_some_and(|v| *v != Value::Bool(false)) {
        if !FIRST_PARTY_REPOS.contains(&js::trim(&string(d, "repo")).to_lowercase().as_str()) {
            error("pin.first-party", format!("first_party: true is allowed only for {} (ADR 0023)", FIRST_PARTY_REPOS.join(", ")));
        }
        if text("lane") != Some("as-deployed") {
            error("pin.first-party", "first_party: true needs lane: as-deployed (ADR 0023)".into());
        }
    }
    for (format, len) in [("sha1", 40), ("sha256", 64)] {
        if text("object_format") == Some(format) && js::len(&string(d, "commit")) != len {
            error("pin.object-format", format!("commit must be {len} hex digits for object_format {format}"));
        }
    }
}

/// `^LEAD-auto-[A-Z]+-[A-Za-z0-9-]+-\d+$`: the ID of a lead derived from a record's follow-up.
pub fn is_lead_auto_id(s: &str) -> bool {
    let Some((prefix, rest)) = s.strip_prefix("LEAD-auto-").and_then(|r| r.split_once('-')) else { return false };
    let Some((id, n)) = rest.rsplit_once('-') else { return false };
    !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_uppercase())
        && !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
}
