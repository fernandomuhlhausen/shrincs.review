//! The MCP corpus and its word index. Mirrors `buildStatic` and `score` of api/src/mcp/corpus.ts.
//!
//! Not ported: states that `deriveAll` computes from reviews and designations. Findings and nodes carry their static
//! state here, and the graveyard entries derived from decided findings are missing.
use crate::{repo::{Record, Repo, strings}, text::{ascii_runs, has_word}};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};
use serde_json::Value;
use std::hash::{Hash, Hasher};

pub const MAX_QUERY_TOKENS: usize = 16;

#[derive(Default)]
pub struct Entry {
    pub id: String,
    pub kind: &'static str,
    pub typ: String,
    pub path: Option<String>,
    pub baseline: Option<String>,
    pub state: Option<String>,
    pub severity: Option<String>,
    pub created: String,
    pub author: Option<i64>,
    pub targets: Vec<String>,
    pub title: String,
    pub summary: String,
    /// Every other text field and the body, as `score` joins them.
    pub rest: String,
    pub trusted: bool,
}

fn non_empty(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_owned())
}

fn entry(kind: &'static str, r: &Record, rest: &[&str], body: bool) -> Entry {
    let mut text = rest.iter().map(|k| r.str(k)).collect::<Vec<_>>().join("\n");
    if body {
        text.push('\n');
        text.push_str(&r.body);
    }
    Entry {
        id: r.id().to_owned(), kind, typ: kind.to_owned(), path: Some(r.path.clone()),
        baseline: r.data.get("baseline").and_then(Value::as_str).map(str::to_owned), created: r.str("created").to_owned(),
        author: r.data.get("authors").and_then(Value::as_array).and_then(|a| a.iter().find_map(Value::as_i64)), targets: r.strs("targets"),
        title: r.str("title").to_owned(), summary: r.str("summary").to_owned(), rest: text, ..Entry::default()
    }
}

fn with_subject(mut e: Entry, r: &Record) -> Entry {
    if !r.str("subject").is_empty() {
        e.targets.insert(0, r.str("subject").to_owned());
    }
    e.targets.retain(|t| !t.is_empty());
    e
}

fn review(r: &Record) -> Entry {
    let mut e = with_subject(entry("review", r, &["narrower_claim"], true), r);
    e.state = non_empty(r.str("verdict"));
    e.severity = r.data.pointer("/severity_assessment/level").and_then(Value::as_str).map(str::to_owned);
    e
}

fn decision(r: &Record) -> Entry {
    let mut e = entry("decision", r, &["reason"], true);
    e.targets = non_empty(r.str("subject")).into_iter().collect();
    e.state = non_empty(r.str("outcome"));
    e.severity = non_empty(r.str("verified_severity"));
    e
}

fn follow_ups(repo: &Repo, out: &mut Vec<Entry>) {
    let mut leads: Vec<&Record> = repo.leads.iter().collect();
    leads.sort_by(|a, b| crate::text::locale_cmp(a.id(), b.id()));
    let mut promoted: FxHashMap<String, &Record> = FxHashMap::default();
    for l in leads {
        for f in l.strs("from_follow_ups") {
            promoted.entry(f).or_insert(l);
        }
    }
    let open = |f: &&crate::repo::Finding| !f.decisions.iter().any(|d| d.str("kind") == "redaction" || d.str("outcome") == "redacted");
    let carriers = repo.findings.iter().filter(open).flat_map(|f| std::iter::once(&f.finding).chain(&f.reviews))
        .chain(&repo.reviews).chain(&repo.coverage).chain(&repo.graveyard)
        .chain(repo.nodes.iter().filter(|r| ["CON-", "SPC-", "COD-", "IMP-", "DIG-", "TOP-"].iter().any(|p| r.id().starts_with(p))));
    for r in carriers {
        for (i, f) in r.data.get("follow_ups").and_then(Value::as_array).into_iter().flatten().enumerate() {
            let get = |k: &str| f.get(k).and_then(Value::as_str);
            let (Some(title), Some(question)) = (get("title"), get("question")) else { continue };
            let id = format!("LEAD-auto-{}-{}", r.id(), i + 1);
            out.push(Entry {
                state: promoted.get(&id).map_or(Some("proposed".to_owned()), |l| non_empty(l.str("state"))), id, kind: "follow-up", typ: "follow-up".into(),
                path: Some(r.path.clone()), severity: get("severity_guess").map(str::to_owned), created: r.str("created").to_owned(),
                author: r.data.get("authors").and_then(Value::as_array).and_then(|a| a.iter().find_map(Value::as_i64)),
                targets: strings(f.get("targets")), title: title.to_owned(), rest: format!("{question}\n{}", get("why").unwrap_or("")), ..Entry::default()
            });
        }
    }
}

pub fn entries(repo: &Repo) -> Vec<Entry> {
    let mut out = vec![];
    for f in &repo.findings {
        let mut e = entry("finding", &f.finding, &["claim"], true);
        e.state = Some("intake".into());
        e.severity = Some(f.finding.str("claimed_severity").to_owned());
        out.push(e);
        out.extend(f.reviews.iter().map(review));
        out.extend(f.decisions.iter().map(decision));
    }
    out.extend(repo.reviews.iter().map(review));
    out.extend(repo.decisions.iter().map(decision));
    out.extend(repo.leads.iter().map(|r| Entry { state: non_empty(r.str("state")), ..entry("lead", r, &["hypothesis"], true) }));
    follow_ups(repo, &mut out);
    out.extend(repo.graveyard.iter().map(|r| Entry {
        state: non_empty(r.str("kind")), ..with_subject(entry("graveyard", r, &["what_was_tried", "where_it_broke", "reusable_parts"], true), r)
    }));
    out.extend(repo.coverage.iter().map(|r| Entry {
        state: Some(if r.strs("findings").is_empty() { "null-result" } else { "produced-findings" }.into()), ..entry("coverage", r, &[], true)
    }));
    out.extend(repo.tasks.iter().map(|r| {
        let on = |k| r.data.get(k).is_some_and(|v| v.as_bool() == Some(true));
        Entry {
            state: Some(if on("retired") { "retired" } else if on("paused") { "paused" } else { "open" }.into()), trusted: on("scope_author_maintainer"),
            ..entry("task", r, &["scope", "deliverable"], false)
        }
    }));
    out.extend(repo.nodes.iter().map(|r| Entry { typ: non_empty(r.str("type")).unwrap_or("node".into()), ..entry("node", r, &[], true) }));
    out.extend(repo.pins.iter().map(|r| Entry {
        typ: "baseline-pin".into(), created: r.str("date_pinned").to_owned(), trusted: true, targets: vec![], author: None,
        state: Some(non_empty(r.str("lane")).unwrap_or("spec".into())), ..entry("pin", r, &["role"], false)
    }));
    let mut seen = FxHashSet::default();
    out.retain(|e| seen.insert(e.id.clone()));
    out
}

const SHARDS: usize = 32;
type Postings = FxHashMap<u64, (Vec<u32>, Vec<u32>)>;

/// Word -> entries with it in the title, and entries with it anywhere.
pub struct Index {
    shards: Vec<Postings>,
}

fn hash(word: &[u8]) -> u64 {
    let mut h = FxHasher::default();
    word.hash(&mut h);
    h.finish()
}

impl Index {
    pub fn build(entries: &[Entry]) -> Index {
        let words: Vec<(Vec<u64>, Vec<u64>)> = entries.par_iter().map(|e| {
            let collect = |texts: &[&str]| {
                let mut v = vec![];
                for t in texts {
                    ascii_runs(&t.to_lowercase(), |w| v.push(hash(w)));
                }
                v.sort_unstable();
                v.dedup();
                v
            };
            (collect(&[&e.title]), collect(&[&e.id, &e.title, &e.summary, &e.rest]))
        }).collect();
        let shards = (0..SHARDS).into_par_iter().map(|shard| {
            let mut m = Postings::default();
            for (i, (title, any)) in words.iter().enumerate() {
                for w in any.iter().filter(|w| (**w >> 59) as usize == shard) {
                    m.entry(*w).or_default().1.push(i as u32);
                }
                for w in title.iter().filter(|w| (**w >> 59) as usize == shard) {
                    m.entry(*w).or_default().0.push(i as u32);
                }
            }
            m
        }).collect();
        Index { shards }
    }

    /// Entries that score above zero, as `score(entry, tokens, raw)`: 3 for a word in the title, 1 for one elsewhere.
    pub fn scores(&self, entries: &[Entry], tokens: &[String], raw: &str) -> Vec<(u32, u32)> {
        let tokens = &tokens[..tokens.len().min(MAX_QUERY_TOKENS)];
        let mut score = vec![0u32; entries.len()];
        for t in tokens {
            if t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) {
                let h = hash(t.as_bytes());
                if let Some((title, any)) = self.shards[(h >> 59) as usize].get(&h) {
                    any.iter().for_each(|i| score[*i as usize] += 1);
                    title.iter().for_each(|i| score[*i as usize] += 2);
                }
            } else {
                let found: Vec<u32> = entries.par_iter().map(|e| {
                    if has_word(&e.title.to_lowercase(), t) { 3 }
                    else { [&e.id, &e.summary, &e.rest].iter().any(|s| has_word(&s.to_lowercase(), t)) as u32 }
                }).collect();
                score.iter_mut().zip(found).for_each(|(s, f)| *s += f);
            }
        }
        if !raw.is_empty() {
            for (i, e) in entries.iter().enumerate() {
                if e.id.eq_ignore_ascii_case(raw) {
                    score[i] = 1000;
                }
            }
        }
        score.into_iter().enumerate().filter(|(_, s)| *s > 0).map(|(i, s)| (i as u32, s)).collect()
    }
}
