//! Advisory related-record ranking for `duplicate_check`. Mirrors api/src/mcp/related-records.ts. This is a retrieval aid only:
//! it never decides a duplicate, rejects a question, or retires/withholds a task. It reads record titles, summaries, identifiers
//! and structured metadata (targets, links, pins), never the bodies.
//!
//! TypeScript builds one index per state of the designations. Here the index of the static entries is kept with the content; the
//! derived entries have a small one of their own, and what retired tasks count for is taken off.
use super::corpus::{Corpus, DupIndex, Entry, Live, duplicate_texts, is_compared, target_of, word_hash};
use crate::{checker::{follow_ups::normalise_text, text::{locale_cmp, tokens}}, util::Res};
use indexmap::{IndexMap, IndexSet};
use rayon::prelude::*;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use serde_json::Value;
use std::collections::HashSet;

/// The words of the targets, link targets and pinned paths of an entry.
fn meta_words(e: &Entry) -> Vec<u64> {
    let path = |p| pin_path(p).unwrap_or("");
    let text = e.targets.iter().map(String::as_str).chain(e.links().map(target_of)).chain(e.pins().map(path)).collect::<Vec<_>>().join(" ");
    tokens(&text).iter().map(|w| word_hash(w)).collect()
}

/// The distinct words of the texts and the metadata.
fn all_words(e: &Entry, meta: &[u64]) -> FxHashSet<u64> {
    duplicate_texts(e).into_iter().flat_map(|t| t.words).chain(meta.iter().copied()).collect()
}

fn pin_path(pin: &Value) -> Option<&str> {
    pin.get("path").and_then(Value::as_str).filter(|p| !p.is_empty())
}

/// Task IDs this record explicitly answers (front-matter task/subject only).
fn task_ids(e: &Entry) -> impl Iterator<Item = &str> {
    let task = if matches!(e.kind, "finding" | "graveyard") { e.raw("task").and_then(Value::as_str) } else { None };
    task.into_iter().chain(e.subject()).filter(|t| t.strip_prefix("TASK-").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())))
}

fn lease_id(e: &Entry) -> Option<&str> {
    if matches!(e.kind, "finding" | "graveyard") { e.raw("lease").and_then(Value::as_str).filter(|l| !l.is_empty()) } else { None }
}

/// COD/IMP/SPC/... node IDs from targets and links; used for shared-target context.
fn node_ids(e: &Entry) -> IndexSet<&str> {
    const NODES: [&str; 9] = ["COD-", "IMP-", "SPC-", "CON-", "QST-", "EXP-", "PRF-", "TVS-", "ADP-"];
    e.targets.iter().map(String::as_str).chain(e.links().map(target_of)).filter(|id| NODES.iter().any(|n| id.starts_with(n))).collect()
}

/// Pinned source paths; used for shared-file context.
fn pin_paths(e: &Entry) -> IndexSet<&str> {
    e.pins().filter_map(pin_path).collect()
}

/// What the index of `duplicate_check` does not hold, for some entries. Numbers are places in their list.
#[derive(Default)]
pub struct RelatedIndex {
    /// How many entries are compared at all.
    total: usize,
    /// Word of the metadata -> entries.
    meta: FxHashMap<u64, Vec<u32>>,
    /// Word -> how many entries have it in a text or the metadata.
    frequency: FxHashMap<u64, u32>,
    /// Task ID and lease ID -> the entries that answer them.
    by_task: FxHashMap<String, Vec<u32>>,
    by_lease: FxHashMap<String, Vec<u32>>,
}

impl RelatedIndex {
    pub(super) fn build(entries: &[Entry]) -> RelatedIndex {
        let words: Vec<Option<(Vec<u64>, FxHashSet<u64>)>> = entries.par_iter().map(|e| is_compared(e).then(|| { let meta = meta_words(e); let all = all_words(e, &meta); (meta, all) })).collect();
        let mut out = RelatedIndex::default();
        for (i, (e, words)) in entries.iter().zip(words).enumerate() {
            let (i, Some((meta, all))) = (i as u32, words) else { continue };
            out.total += 1;
            meta.into_iter().for_each(|w| out.meta.entry(w).or_default().push(i));
            all.into_iter().for_each(|w| *out.frequency.entry(w).or_default() += 1);
            for t in task_ids(e).collect::<IndexSet<_>>() {
                out.by_task.entry(t.to_owned()).or_default().push(i);
            }
            if let Some(l) = lease_id(e) {
                out.by_lease.entry(l.to_owned()).or_default().push(i);
            }
        }
        out
    }
}

/// The retired tasks, which are not compared, and how often each word occurs in them.
#[derive(Default)]
pub struct Retired {
    entries: FxHashSet<u32>,
    frequency: FxHashMap<u64, u32>,
}

impl Retired {
    pub(super) fn of<'a>(tasks: impl Iterator<Item = (u32, &'a Entry)>) -> Retired {
        let mut out = Retired::default();
        for (i, e) in tasks.filter(|(_, e)| is_compared(e)) {
            out.entries.insert(i);
            all_words(e, &meta_words(e)).into_iter().for_each(|w| *out.frequency.entry(w).or_default() += 1);
        }
        out
    }
}

/// The indexes of the static and of the derived entries, with the place of their first entry in the corpus.
pub struct RelatedView<'a> {
    pub(super) segments: [(&'a DupIndex, &'a RelatedIndex, u32); 2],
    pub(super) retired: &'a Retired,
}

impl RelatedView<'_> {
    fn entries_of(&self, pick: impl Fn(&RelatedIndex) -> Option<&Vec<u32>>) -> Vec<u32> {
        self.segments.iter().flat_map(|(_, r, first)| pick(r).into_iter().flatten().map(move |i| i + first)).filter(|i| !self.retired.entries.contains(i)).collect()
    }
}

pub struct RelatedMatch<'a> {
    pub entry: Live<'a>,
    pub score: f64,
    pub reasons: Vec<&'static str>,
}

#[derive(Clone, Copy, Default)]
struct Scored {
    lexical: f64,
    meta: f64,
}

impl Scored {
    fn base(self) -> f64 {
        self.lexical.max(0.72 * self.meta)
    }
}

/// Rank advisory related records for draft text. Uses IDF-weighted text overlap, identifier/metadata overlap, shared target/pin
/// context from the top lexical seeds, and explicit answer relations (task/subject or lease). Returns at most `limit` matches
/// sorted by score; exact normalised duplicates stay in duplicate_check's nearest list.
///
/// `leases_for_tasks`: lease IDs belonging to the seed tasks; records naming one answer a related task.
pub fn rank_related_records<'a>(c: &'a Corpus, drafts: &[&str], limit: usize, leases_for_tasks: impl Fn(&[&str]) -> Res<HashSet<String>>) -> Res<Vec<RelatedMatch<'a>>> {
    let index = c.related_index();
    let norms: Vec<String> = drafts.iter().map(|d| normalise_text(d)).filter(|n| !n.is_empty()).collect();
    let words: IndexSet<u64> = norms.iter().flat_map(|n| tokens(n)).map(|w| word_hash(&w)).collect();
    let total = index.segments.iter().map(|s| s.1.total).sum::<usize>() - index.retired.entries.len();
    if words.is_empty() || total == 0 {
        return Ok(vec![]);
    }
    let of = |m: &FxHashMap<u64, u32>, w: u64| m.get(&w).copied().unwrap_or(0);
    // A word that no record has gets `ln(total + 1)`, as the formula says.
    let weight = |w: u64| {
        let n = index.segments.iter().map(|s| of(&s.1.frequency, w)).sum::<u32>() - of(&index.retired.frequency, w);
        ((total as f64 + 1.0) / (f64::from(n) + 1.0)).ln()
    };
    let weighted: Vec<(u64, f64)> = words.into_iter().map(|w| (w, weight(w))).collect();
    // On a full corpus drop near-universal words (e.g. "the"): their tiny IDF would make every record a candidate. Small corpora
    // (tests, fixtures) keep every token because a word shared by half the fixture still matters there.
    let selective: Vec<(u64, f64)> = weighted.iter().copied().filter(|x| total < 100 || x.1 >= 0.75).collect();
    let mut terms = if selective.is_empty() { weighted } else { selective };
    terms.sort_by(|a, b| b.1.total_cmp(&a.1));
    terms.truncate(24);
    let sum = terms.iter().fold(0.0, |sum, x| sum + x.1);
    if sum <= 0.0 {
        return Ok(vec![]);
    }

    let mut exact: FxHashSet<u32> = FxHashSet::default();
    let hashes: Vec<u64> = norms.iter().map(|n| word_hash(n)).collect();
    let mut found: IndexMap<u32, Scored, FxBuildHasher> = IndexMap::default();
    for (texts, related, first) in index.segments {
        exact.extend(hashes.iter().filter_map(|h| texts.norms.get(h)).flatten().map(|t| texts.texts[*t as usize].0 + first));
        let mut shared = vec![0.0; texts.texts.len()];
        for (w, weight) in &terms {
            for t in texts.words.get(w).into_iter().flatten() {
                shared[*t as usize] += weight;
            }
            for i in related.meta.get(w).into_iter().flatten() {
                found.entry(i + first).or_default().meta += weight;
            }
        }
        for ((entry, _), shared) in texts.texts.iter().zip(shared).filter(|(_, n)| *n > 0.0) {
            let s = found.entry(entry + first).or_default();
            s.lexical = s.lexical.max(shared / sum);
        }
    }
    found.values_mut().for_each(|s| s.meta /= sum);
    found.retain(|i, s| s.base() > 0.0 && !index.retired.entries.contains(i));
    if found.is_empty() {
        return Ok(vec![]);
    }
    let mut scored: Vec<(Live, Scored, u32)> = found.iter().map(|(i, s)| (c.entry_at(*i), *s, *i)).collect();
    scored.sort_by(|a, b| b.1.base().total_cmp(&a.1.base()).then_with(|| locale_cmp(&a.0.id, &b.0.id)));

    let mut seeds: Vec<Live> = scored.iter().filter(|s| s.1.base() >= 0.15).take(8).map(|s| s.0).collect();
    if seeds.is_empty() {
        seeds = scored.iter().take(3).map(|s| s.0).collect();
    }
    let context_nodes: FxHashSet<&str> = seeds.iter().flat_map(|s| node_ids(s.entry)).collect();
    let context_paths: FxHashSet<&str> = seeds.iter().flat_map(|s| pin_paths(s.entry)).collect();
    let seed_tasks: IndexSet<&str> = seeds.iter().filter(|s| s.kind == "task").map(|s| s.entry.id.as_str()).collect();
    let leases = if seed_tasks.is_empty() { HashSet::new() } else { leases_for_tasks(&seed_tasks.iter().copied().collect::<Vec<_>>())? };

    // Direct answers to seed tasks are related even when their wording has no token overlap with the draft.
    let answers = seed_tasks.iter().flat_map(|t| index.entries_of(|r| r.by_task.get(*t))).chain(leases.iter().flat_map(|l| index.entries_of(|r| r.by_lease.get(l))));
    let extra: IndexSet<u32> = answers.filter(|i| !found.contains_key(i)).collect();
    scored.extend(extra.into_iter().map(|i| (c.entry_at(i), Scored::default(), i)));

    let mut matches: Vec<RelatedMatch> = vec![];
    for (entry, s, i) in scored {
        if exact.contains(&i) {
            continue;
        }
        let e = entry.entry;
        let (nodes, paths) = (node_ids(e), pin_paths(e));
        let (targets, files) = (nodes.iter().filter(|id| context_nodes.contains(*id)).count(), paths.iter().filter(|p| context_paths.contains(*p)).count());
        let ratio = |n: usize, of: usize| if of > 0 { n as f64 / of as f64 } else { 0.0 };
        let answers = task_ids(e).any(|t| seed_tasks.contains(t)) || lease_id(e).is_some_and(|l| leases.contains(l));
        let references = e.links().any(|l| seed_tasks.contains(target_of(l)));
        let score = s.base() + 0.18 * ratio(targets, nodes.len()) + 0.12 * ratio(files, paths.len()) + if answers { 0.55 } else { 0.0 } + if references { 0.2 } else { 0.0 };
        if score <= 0.0 {
            continue;
        }
        let reasons = [
            (answers, "answers related task"), (references, "references related task"), (targets > 0, "shared target"), (files > 0, "shared pin path"), (s.lexical > 0.0, "text overlap"),
            (s.meta > 0.0, "metadata overlap"),
        ];
        matches.push(RelatedMatch { entry, score, reasons: reasons.into_iter().filter(|r| r.0).map(|r| r.1).collect() });
    }
    matches.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| locale_cmp(&a.entry.id, &b.entry.id)));
    matches.truncate(limit.clamp(1, 20));
    Ok(matches)
}
