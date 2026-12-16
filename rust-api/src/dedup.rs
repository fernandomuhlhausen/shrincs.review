//! Fast O(tokens) semantic duplicate lookup over task and deliverable titles using an inverted token index with
//! Jaccard prefix filtering. Only titles with at least `follow_ups.min_tokens` distinct tokens (default 3) are indexed
//! or matched, so short or generic titles (such as synthetic test stubs like "t" or "Question") never trigger false
//! positives. Mirrors api/src/dedup.ts.
use crate::checker::{follow_ups::{FollowUpPolicy, follow_up_policy}, policy::Policy, text::tokens};
use std::collections::{HashMap, HashSet};

pub struct TitleIndex {
    pol: FollowUpPolicy,
    /// ID and distinct token IDs of each title.
    entries: Vec<(String, Vec<u32>)>,
    token_ids: HashMap<String, u32>,
    /// Token ID -> the entries holding it, ascending.
    postings: Vec<Vec<u32>>,
}

impl TitleIndex {
    pub fn new(policy: &Policy) -> TitleIndex {
        TitleIndex { pol: follow_up_policy(policy), entries: vec![], token_ids: HashMap::new(), postings: vec![] }
    }

    /// Add a title to the index if it has at least `min_tokens` distinct tokens. Returns true when indexed.
    pub fn add(&mut self, id: &str, title: &str) -> bool {
        let words = tokens(title);
        if words.is_empty() || (words.len() as f64) < self.pol.min_tokens {
            return false;
        }
        let entry = self.entries.len() as u32;
        let toks = words.into_iter().map(|w| {
            let next = self.token_ids.len() as u32;
            let tok = *self.token_ids.entry(w).or_insert(next);
            if tok == next {
                self.postings.push(vec![]);
            }
            self.postings[tok as usize].push(entry);
            tok
        }).collect();
        self.entries.push((id.to_owned(), toks));
        true
    }

    /// The ID of the first indexed entry whose title is `similar()` to `title` (excluding `exclude`).
    /// Titles with fewer than `min_tokens` distinct tokens never match anything.
    ///
    /// Prefix-filtering bound (Pigeonhole Principle): for sets A, B with |A|, |B| >= min_tokens, Jaccard(A, B) >= s
    /// requires |A ∩ B| >= minShared = ceil(s * |B|). Therefore B can miss at most `|B| - minShared` tokens in A, so
    /// every true match MUST appear in at least one of the `prefixLen = |B| - minShared + 1` rarest posting lists of B.
    /// Scanning only those rarest lists avoids high-frequency domain tokens while preserving zero false negatives.
    pub fn find(&self, title: &str, exclude: Option<&str>) -> Option<&str> {
        let words = tokens(title);
        let size = words.len();
        if self.entries.is_empty() || size == 0 || (size as f64) < self.pol.min_tokens {
            return None;
        }
        let s = self.pol.similarity;
        let min_shared = ((s * size as f64 - 1e-12).ceil() as usize).max(1);
        let max_a = (size as f64 / s + 1e-12).floor() as usize;
        let query: Vec<Option<u32>> = words.iter().map(|w| self.token_ids.get(w).copied()).collect();
        let in_query: HashSet<u32> = query.iter().flatten().copied().collect();
        let mut lists: Vec<&[u32]> = query.iter().map(|t| t.map_or(&[][..], |t| &self.postings[t as usize])).collect();
        lists.sort_by_key(|l| l.len());
        let mut best = self.entries.len();
        for list in &lists[..size.min((size + 1).saturating_sub(min_shared))] {
            for &i in *list {
                let i = i as usize;
                if i >= best {
                    break;
                }
                let (id, toks) = &self.entries[i];
                if toks.len() < min_shared || toks.len() > max_a || exclude == Some(id) {
                    continue;
                }
                let shared = toks.iter().filter(|t| in_query.contains(t)).count();
                if shared >= min_shared && shared as f64 / (toks.len() + size - shared) as f64 >= s {
                    best = i;
                    break;
                }
            }
        }
        self.entries.get(best).map(|e| e.0.as_str())
    }

    /// The first match across a candidate's non-empty duplicate-comparison texts.
    pub fn find_any(&self, titles: &[String], exclude: Option<&str>) -> Option<&str> {
        titles.iter().find_map(|t| self.find(t, exclude))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates() {
        let mut i = TitleIndex::new(&Policy::default());
        assert!(!i.add("short", "a question"));
        i.add("A", "does the signer reuse the counter after restart");
        i.add("B", "Does the signer reuse its counter after a restart?");
        assert_eq!(i.find("does the signer reuse counter after restart", None), Some("A"));
        assert_eq!(i.find("does the signer reuse its counter after restart", Some("A")), Some("B"));
        assert_eq!(i.find("does the verifier accept a zero signature", None), None);
    }
}
