//! The content checkout, parsed in parallel. Mirrors `checker/src/repo-load.ts`: same files, same order.
use rayon::prelude::*;
use regex::Regex;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub struct Record {
    pub path: String,
    pub data: Value,
    pub body: String,
}

impl Record {
    pub fn str(&self, key: &str) -> &str {
        self.data.get(key).and_then(Value::as_str).unwrap_or("")
    }
    pub fn strs(&self, key: &str) -> Vec<String> {
        strings(self.data.get(key))
    }
    pub fn id(&self) -> &str {
        self.str("id")
    }
}

pub fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

pub struct Finding {
    pub finding: Record,
    pub reviews: Vec<Record>,
    pub decisions: Vec<Record>,
    pub withdrawn: bool,
}

pub struct Repo {
    pub findings: Vec<Finding>,
    pub tasks: Vec<Record>,
    pub reviews: Vec<Record>,
    pub decisions: Vec<Record>,
    pub leads: Vec<Record>,
    pub graveyard: Vec<Record>,
    pub nodes: Vec<Record>,
    pub coverage: Vec<Record>,
    pub pins: Vec<Record>,
}

fn walk(dir: &Path, name: &Regex, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = read.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(&e.path(), name, out),
            Ok(t) if t.is_file() && e.file_name().to_str().is_some_and(|n| name.is_match(n)) => out.push(e.path()),
            _ => {}
        }
    }
}

pub fn parse(text: &str, path: String) -> Result<Record, String> {
    let (data, body) = shrincs_api::checker::frontmatter::parse_front_matter(text, &path)?;
    Ok(Record { path, data, body })
}

fn read(root: &Path, file: &Path) -> Result<Record, String> {
    let path = file.strip_prefix(root).unwrap_or(file).to_string_lossy().into_owned();
    parse(&std::fs::read_to_string(file).map_err(|e| format!("{path}: {e}"))?, path)
}

fn records(root: &Path, dir: &str, name: &str) -> Result<Vec<Record>, String> {
    let mut files = vec![];
    walk(&root.join(dir), &Regex::new(name).unwrap(), &mut files);
    files.par_iter().map(|f| read(root, f)).collect()
}

fn findings(root: &Path) -> Result<Vec<Finding>, String> {
    let name = Regex::new(r"^FND-\d{6,}$").unwrap();
    let mut dirs: Vec<String> = std::fs::read_dir(root.join("findings")).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().into_string().ok()).filter(|n| name.is_match(n)).collect();
    dirs.sort();
    dirs.par_iter().filter(|n| root.join("findings").join(n).join("finding.md").exists()).map(|n| {
        let dir = format!("findings/{n}");
        Ok(Finding {
            finding: read(root, &root.join(&dir).join("finding.md"))?,
            reviews: records(root, &format!("{dir}/reviews"), r"^REV-\d+\.md$")?,
            decisions: records(root, &format!("{dir}/decisions"), r"^DEC-\d+\.md$")?,
            withdrawn: root.join(&dir).join("withdrawal.md").exists(),
        })
    }).collect()
}

pub fn load(root: &Path) -> Result<Repo, String> {
    let mut nodes = vec![];
    for (dir, name) in [
        ("graph", r"^(CON|SPC|COD|IMP|QST)-.+\.md$"), ("web/digests", r"^DIG-.+\.md$"), ("web/topics", r"^TOP-.+\.md$"),
        ("explainer/modules", r"^EXP-.+\.md$"), ("proofs/registry", r"^PRF-.+\.md$"), ("crosstest/vectors", r"^TVS-.+\.md$"),
        ("crosstest/adapters", r"^ADP-.+\.md$"),
    ] {
        nodes.extend(records(root, dir, name)?.into_iter().filter(|r| {
            // Adapter records are crosstest/adapters/ADP-<x>/ADP-<x>.md.
            dir != "crosstest/adapters" || Path::new(&r.path).parent().and_then(Path::file_name).is_some_and(|p| p.to_string_lossy().starts_with("ADP-"))
        }));
    }
    Ok(Repo {
        findings: findings(root)?,
        tasks: records(root, "tasks", r"^TASK-\d+\.md$")?,
        reviews: records(root, "reviews", r"^REV-\d+\.md$")?,
        decisions: records(root, "decisions", r"^DEC-\d+\.md$")?,
        leads: records(root, "leads", r"^LEAD-\d+\.md$")?,
        graveyard: records(root, "graveyard", r"^GRV-\d+\.md$")?,
        nodes,
        coverage: records(root, "findings/coverage", r"^COV-.+\.md$")?,
        pins: records(root, "baseline", r"^PIN-R\d+-.+\.md$")?,
    })
}
