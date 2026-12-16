//! Linked accounts (REQ-593 rings/clusters, REQ-596 independence violations, REQ-204 conflicts register). One source for
//! settlement (a linked reviewer's own review payout is withheld) and derivation (a linked reviewer's review does not
//! count toward quorum, `DeriveContext.notCounted`). Mirrors api/src/linked-accounts.ts.
use crate::{checker::{derive::ById, model::{Records, RepoContent}}, context::Ctx, controls::clusters, util::Res};
use regex::Regex;
use serde_json::Value;
use std::{cell::RefCell, collections::{HashMap, HashSet}, rc::Rc, sync::{Arc, LazyLock}};

static SECOND_ACCOUNT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i-u:\bsecond account of)\s+@?([A-Za-z0-9-]+)(?-u:\b)").unwrap());

/// Directed (a, b) links. Cluster and second-account links hold both ways; a violation row holds reviewer to author.
pub struct LinkedAccounts(HashSet<(i64, i64)>);

impl LinkedAccounts {
    /// Whether `a` is linked to `b`.
    pub fn linked(&self, a: i64, b: i64) -> bool {
        self.0.contains(&(a, b))
    }
    /// True when no review is ever excluded for a link.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Directed account links from the live database and the given repo content:
/// - every pair of members of a flagged cluster (`controls` scope `cluster:*`), both ways;
/// - every (reviewer, author) pair of a `review_history` row with `violation = 1`, reviewer to author only;
/// - every `governance/conflicts.yaml` entry whose relationship reads "second account of @login", both ways.
///
/// Built fresh on each call: the inputs change between imports (a maintainer flags a cluster, an outcome event records
/// a violation), so a caller that wants a cache scopes it to one derivation or settlement pass.
pub fn linked_accounts(ctx: &Ctx, repo: Option<&RepoContent>) -> Res<LinkedAccounts> {
    let mut pairs = HashSet::new();
    let link_both = |pairs: &mut HashSet<(i64, i64)>, a: i64, b: i64| {
        if a != b {
            pairs.extend([(a, b), (b, a)]);
        }
    };
    for members in clusters(ctx)? {
        for (i, a) in members.iter().enumerate() {
            members[i + 1..].iter().for_each(|b| link_both(&mut pairs, *a, *b));
        }
    }
    let violations = ctx.db.all::<(i64, i64)>("SELECT DISTINCT reviewer, author FROM review_history WHERE violation = 1", [])?;
    pairs.extend(violations.into_iter().filter(|(a, b)| a != b));
    let conflicts = ctx.governance.conflicts.iter().chain(repo.iter().flat_map(|r| &r.governance.conflicts));
    let second: Vec<_> = conflicts.filter_map(|c| Some((c, SECOND_ACCOUNT_RE.captures(&c.relationship)?[1].to_lowercase()))).collect();
    if !second.is_empty() {
        let mut by_login: HashMap<String, i64> = HashMap::new();
        for p in repo.iter().flat_map(|r| &r.people) {
            if let (Some(id), Some(login)) = (p.get("id").and_then(Value::as_i64), p.str("login")) {
                by_login.insert(login.to_lowercase(), id);
            }
        }
        by_login.extend(ctx.governance.org_admins.iter().chain(&ctx.governance.maintainers).map(|m| (m.login.to_lowercase(), m.id)));
        by_login.extend(ctx.db.all::<(String, i64)>("SELECT login, id FROM people", [])?.into_iter().map(|(login, id)| (login.to_lowercase(), id)));
        for (c, other) in second {
            let a = c.id.or_else(|| by_login.get(&c.login.as_ref()?.to_lowercase()).copied());
            if let (Some(a), Some(b)) = (a, by_login.get(&other)) {
                link_both(&mut pairs, a, *b);
            }
        }
    }
    Ok(LinkedAccounts(pairs))
}

/// Review ID -> (reviewer, authors of the record it reviews), over the finding bundles and the non-finding reviews of
/// graph nodes, graveyard records and leads.
struct ReviewSubjects(HashMap<String, (i64, Vec<i64>)>);

impl ReviewSubjects {
    fn build(repo: &RepoContent) -> ReviewSubjects {
        let reviewer = |authors: Vec<i64>| authors.first().copied().unwrap_or(0);
        let mut index = HashMap::new();
        for b in &repo.findings {
            for r in &b.reviews {
                index.insert(r.id().to_owned(), (reviewer(r.authors()), b.finding.authors()));
            }
        }
        let lists: [&Records; 3] = [&repo.nodes, &repo.graveyard, &repo.leads];
        let authors_by_id: HashMap<&str, Vec<i64>> = lists.into_iter().flatten().filter_map(|r| Some((r.str("id")?, r.authors()))).collect();
        for r in &repo.reviews {
            index.entry(r.id().to_owned()).or_insert_with(|| {
                (reviewer(r.authors()), r.str("subject").and_then(|s| authors_by_id.get(s)).cloned().unwrap_or_default())
            });
        }
        ReviewSubjects(index)
    }
}

/// `DeriveContext::not_counted` for linked accounts: a review is not counted ("linked-account") when its reviewer is
/// linked to any author of the record it reviews. The link set is read once, on first use; with no links the review
/// index is never built and every review keeps its classification. `repo` defaults to `ctx.repo`.
pub fn linked_account_not_counted(ctx: &Ctx, repo: Option<&Arc<RepoContent>>) -> ById<Option<String>> {
    let (ctx, repo) = (ctx.clone(), repo.cloned());
    let links: RefCell<Option<LinkedAccounts>> = RefCell::default();
    Rc::new(move |review| {
        if links.borrow().is_none() {
            let read = linked_accounts(&ctx, repo.as_deref())?;
            *links.borrow_mut() = Some(read);
        }
        let links = links.borrow();
        let (Some(links), Some(repo)) = (links.as_ref().filter(|l| !l.is_empty()), &repo) else { return Ok(None) };
        let subjects = repo.memo.get(|| ReviewSubjects::build(repo));
        let Some((reviewer, authors)) = subjects.0.get(review) else { return Ok(None) };
        Ok(authors.iter().any(|a| links.linked(*reviewer, *a)).then(|| "linked-account".to_owned()))
    })
}
