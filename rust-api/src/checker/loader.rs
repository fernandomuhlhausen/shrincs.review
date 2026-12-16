//! Reads a content checkout, in parallel. Mirrors `loadRepo` of checker/src/loader.ts, `loadPolicy` and `loadGovernance`:
//! same files, same order.
//! A symbolic link is followed only when its target exists within the checkout: content is written by contributors.
//! Not ported: collecting issues instead of stopping, which only the command-line tools do. The record cache is `load_repo_after`.
use super::{frontmatter::{parse_front_matter, parse_yaml}, model::{FindingBundle, GovernanceRoster, RecordFile, Records, RepoContent}, policy::{DEFAULT_STRATA_POLICY, Policy}, text::locale_cmp, yaml};
use crate::js;
use rayon::prelude::*;
use regex::Regex;
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::Arc};

struct Checkout<'a> {
    root: &'a Path,
    /// `root` without links. None when it does not exist: then nothing is within it.
    real: Option<PathBuf>,
    /// Records of other content, by path, to share those that are the same.
    known: HashMap<&'a str, &'a Arc<RecordFile>>,
}

/// Equal with the same order of keys: some records are hashed as they are written.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().zip(b).all(|((k, v), (l, w))| k == l && same(v, w)),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(v, w)| same(v, w)),
        _ => a == b,
    }
}

/// The identity of a directory, to visit each once when links lead back.
fn identity(p: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(p).ok().map(|m| (m.dev(), m.ino()))
}

/// Reads `p` unless a symbolic link leads it out of `root`, the real path of the checkout. Then it does not exist, as for
/// `diskCheckoutFor` of checker/src/loader.ts.
fn read_within(root: &Path, p: &Path) -> std::io::Result<Vec<u8>> {
    let real = p.canonicalize()?;
    if real.starts_with(root) { std::fs::read(real) } else { Err(std::io::Error::from_raw_os_error(ENOENT)) }
}
const ENOENT: i32 = 2;

/// A file of a checkout. Everything that reads content goes through here or through `Checkout`: contributors write it, and a link to
/// a file of the host must not be followed.
pub fn read_content(root: &Path, file: &str) -> std::io::Result<Vec<u8>> {
    read_within(&root.canonicalize()?, &root.join(file))
}

impl<'a> Checkout<'a> {
    fn new(root: &'a Path) -> Checkout<'a> {
        Checkout { root, real: root.canonicalize().ok(), known: HashMap::new() }
    }
    fn path(&self, p: &Path) -> String {
        p.strip_prefix(self.root).unwrap_or(p).to_string_lossy().into_owned()
    }
    /// Whether `p` exists and its real path stays within the checkout.
    fn exists(&self, p: &Path) -> bool {
        self.contained(p).is_some()
    }
    fn contained(&self, p: &Path) -> Option<PathBuf> {
        p.canonicalize().ok().filter(|real| self.real.as_ref().is_some_and(|root| real.starts_with(root)))
    }
    fn text(&self, p: &Path) -> Result<String, String> {
        let read = match &self.real { Some(root) => read_within(root, p), None => Err(std::io::ErrorKind::NotFound.into()) };
        read.map(|b| js::from_utf8(&b).into_owned()).map_err(|e| format!("{}: {e}", self.path(p)))
    }
    fn record(&self, p: &Path) -> Result<Arc<RecordFile>, String> {
        let path = self.path(p);
        let (data, body) = parse_front_matter(&self.text(p)?, &path)?;
        if let Some(old) = self.known.get(path.as_str()).filter(|old| old.body == body && same(&old.data, &data)) {
            return Ok(Arc::clone(old));
        }
        Ok(Arc::new(RecordFile { path, data, body }))
    }

    /// The files below `dir` that `keep` takes, depth first, each directory in the order of its names.
    fn files(&self, dir: &str, keep: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
        let (mut out, dir) = (vec![], self.root.join(dir));
        if self.exists(&dir) {
            self.walk(&dir, keep, &mut None, &mut out);
        }
        out
    }
    /// `visited`: the directories seen so far, kept from the first link to a directory on.
    fn walk(&self, dir: &Path, keep: &dyn Fn(&Path) -> bool, visited: &mut Option<HashSet<(u64, u64)>>, out: &mut Vec<PathBuf>) {
        let Ok(read) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = read.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let (p, Ok(t)) = (e.path(), e.file_type()) else { continue };
            if t.is_dir() {
                if visited.as_mut().is_none_or(|seen| identity(&p).is_some_and(|id| seen.insert(id))) {
                    self.walk(&p, keep, visited, out);
                }
            } else if t.is_file() {
                if keep(&p) { out.push(p) }
            } else if t.is_symlink() && let Some(real) = self.contained(&p) {
                if real.is_dir() {
                    let seen = visited.get_or_insert_with(|| self.real.iter().map(PathBuf::as_path).chain([dir]).filter_map(identity).collect());
                    if identity(&real).is_some_and(|id| seen.insert(id)) {
                        self.walk(&p, keep, visited, out);
                    }
                } else if keep(&p) {
                    out.push(p);
                }
            }
        }
    }
    /// Records below `dir` whose file name matches.
    fn records(&self, dir: &str, name: &str) -> Result<Records, String> {
        let name = Regex::new(name).unwrap();
        in_order(self.files(dir, &|p| p.file_name().is_some_and(|n| name.is_match(&n.to_string_lossy()))).par_iter().map(|p| self.record(p)))
    }

    fn findings(&self) -> Result<Vec<FindingBundle>, String> {
        let name = Regex::new(r"^FND-[0-9]{6,}$").unwrap();
        let base = self.root.join("findings");
        if !self.exists(&base) {
            return Ok(vec![]);
        }
        let mut dirs: Vec<String> = std::fs::read_dir(&base).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().into_string().ok()).filter(|n| name.is_match(n)).collect();
        dirs.sort();
        in_order(dirs.par_iter().filter(|n| self.exists(&base.join(n).join("finding.md"))).map(|n| {
            let dir = format!("findings/{n}");
            let withdrawal = base.join(n).join("withdrawal.md");
            Ok(FindingBundle {
                finding: self.record(&base.join(n).join("finding.md"))?,
                reviews: self.records(&format!("{dir}/reviews"), r"^REV-[0-9]+\.md$")?,
                decisions: self.records(&format!("{dir}/decisions"), r"^DEC-[0-9]+\.md$")?,
                withdrawal: if self.exists(&withdrawal) { Some(self.record(&withdrawal)?) } else { None },
                evidence: self.files(&format!("{dir}/evidence"), &|_| true).iter().map(|p| self.path(p)).collect(),
                dir,
            })
        }))
    }
}

/// The results in their order, or the first error in that order, whichever thread is faster.
fn in_order<T: Send>(results: impl ParallelIterator<Item = Result<T, String>>) -> Result<Vec<T>, String> {
    results.collect::<Vec<_>>().into_iter().collect()
}

pub fn load_repo(root: &Path) -> Result<RepoContent, String> {
    load_repo_after(root, None)
}

/// `load_repo` next to other content: what did not change is in memory once. Two commits of main share nearly everything, and both
/// are there from the load until the last request with the old one ends.
pub fn load_repo_after(root: &Path, before: Option<&RepoContent>) -> Result<RepoContent, String> {
    let mut c = Checkout::new(root);
    if let Some(r) = before {
        let lists = [&r.pins, &r.tasks, &r.reviews, &r.decisions, &r.leads, &r.graveyard, &r.nodes, &r.coverage, &r.people];
        let findings = r.findings.iter().flat_map(|b| [&b.finding].into_iter().chain(&b.reviews).chain(&b.decisions).chain(&b.withdrawal));
        c.known = lists.into_iter().flatten().chain(findings).map(|f| (f.path.as_str(), f)).collect();
    }
    let mut nodes = vec![];
    for (dir, name) in [
        ("graph", r"^(CON|SPC|COD|IMP|QST)-.+\.md$"), ("web/digests", r"^DIG-.+\.md$"), ("web/topics", r"^TOP-.+\.md$"), ("explainer/modules", r"^EXP-.+\.md$"),
        ("proofs/registry", r"^PRF-.+\.md$"), ("crosstest/vectors", r"^TVS-.+\.md$"),
    ] {
        nodes.extend(c.records(dir, name)?);
    }
    let adapter = Regex::new(r"/ADP-[^/]+/ADP-[^/]+\.md$").unwrap();
    for p in c.files("crosstest/adapters", &|p| adapter.is_match(&p.to_string_lossy())) {
        nodes.push(c.record(&p)?);
    }
    let mut campaigns = vec![];
    for p in c.files("campaigns", &|p| p.ends_with("campaign.yaml")) {
        let (path, data) = (c.path(&p), parse_yaml(&c.text(&p)?)?);
        if !data.is_object() {
            return Err(format!("{path}: campaign.yaml must be a YAML mapping"));
        }
        campaigns.push((path, data));
    }
    campaigns.sort_by(|a, b| locale_cmp(&a.0, &b.0));
    let current = root.join("baseline/CURRENT");
    Ok(RepoContent {
        root: root.to_string_lossy().into_owned(),
        baseline_current: if c.exists(&current) { js::trim(&c.text(&current)?).to_owned() } else { "R0".into() },
        pins: c.records("baseline", r"^PIN-(?:R[0-9]+|EXT)-.+\.md$")?,
        tasks: c.records("tasks", r"^TASK-[0-9]+\.md$")?,
        findings: c.findings()?,
        reviews: c.records("reviews", r"^REV-[0-9]+\.md$")?,
        decisions: c.records("decisions", r"^DEC-[0-9]+\.md$")?,
        leads: c.records("leads", r"^LEAD-[0-9]+\.md$")?,
        graveyard: c.records("graveyard", r"^GRV-[0-9]+\.md$")?,
        nodes,
        coverage: c.records("findings/coverage", r"^COV-.+\.md$")?,
        people: c.records("people", r"^u[0-9]+\.md$")?,
        governance: load_governance(root)?,
        campaigns: campaigns.into_iter().map(|(path, data)| json!({ "path": path, "data": data })).collect(),
        memo: Default::default(),
    })
}

/// governance/*.yaml; a missing file is an empty list.
pub fn load_governance(root: &Path) -> Result<GovernanceRoster, String> {
    let (mut out, c) = (crate::util::Object::new(), Checkout::new(root));
    for key in ["maintainers", "badges", "exceptions", "conflicts", "throughput", "implementers", "org_admins", "bug_credits", "trusted_reporters", "unranked"] {
        let file = root.join("governance").join(format!("{}.yaml", key.replace('_', "-")));
        let list = if c.exists(&file) { parse_yaml(&c.text(&file)?)?.get(key).filter(|v| !v.is_null()).cloned() } else { None };
        out.insert(key.into(), list.unwrap_or_else(|| json!([])));
    }
    serde_json::from_value(out.into()).map_err(|e| format!("governance: {e}"))
}

/// policy/*.yaml.
pub fn load_policy(root: &Path) -> Result<Policy, String> {
    let (mut out, c) = (crate::util::Object::new(), Checkout::new(root));
    // A limit of `.inf` would be null here and mean "not set". TypeScript takes it as a number; no policy has one.
    let rules = |p: &Path| match yaml::parse_marked(&c.text(p)?)? {
        (v, non_finite) if non_finite.is_empty() => Ok::<Value, String>(v),
        _ => Err(format!("{}: .nan and .inf are not supported", c.path(p))),
    };
    for (key, file) in [
        ("quorum", "quorum"), ("severity", "severity"), ("points", "points"), ("tiers", "tiers"), ("leases", "leases"), ("rates", "rates"), ("dispatch", "dispatch"),
        ("paths", "paths"), ("labels", "labels"), ("linkTypes", "link-types"), ("contentLint", "content-lint"), ("quotes", "quotes"), ("throughput", "throughput"),
    ] {
        out.insert(key.into(), rules(&root.join("policy").join(format!("{file}.yaml")))?);
    }
    let strata = root.join("policy/strata.yaml");
    out.insert("strata".into(), if c.exists(&strata) { rules(&strata)? } else { DEFAULT_STRATA_POLICY.clone() });
    let policy = Policy(out.into());
    // TypeScript compiles these when it uses them. Here some could take all memory (PORTING.md, differences kept).
    let one = |path: &[&str]| policy.str(path).map(str::to_owned).into_iter();
    let patterns = one(&["leases", "guardrail", "held_from_model_pattern"]).chain(one(&["leases", "stuck", "blocked_note_pattern"]))
        .chain(policy.strings(&["contentLint", "imperative_patterns"])).chain(policy.strings(&["contentLint", "guardrail_patterns"]));
    match patterns.into_iter().find(|p| js::is_unsafe_pattern(p)) {
        Some(p) => Err(format!("policy: the pattern {p} repeats too much, or repeats what can match nothing")),
        None => Ok(policy),
    }
}
