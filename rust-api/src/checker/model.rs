//! Content records. Mirrors the types of checker/src/model.ts that the API reads.
//!
//! Front matter stays JSON (`RecordFile::data`): records carry fields from older schema versions, and the API stores and
//! hashes some of it as it is.
use crate::{context::Memo, util::{numbers, strings}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

pub const TIERS: [&str; 6] = ["T0", "T1", "T2", "T3", "T4", "T5"];
/// One of `STRATA`.
pub type Stratum = &'static str;
pub const STRATA: [Stratum; 4] = ["core-protocol", "core-consensus", "core-node", "auxiliary-apps"];
pub const AUTONOMY: [&str; 3] = ["autopilot", "supervised", "manual"];
pub const MAX_SUBAGENTS: usize = 8;
/// The methods of an evidence receipt.
pub const EVIDENCE_METHODS: [&str; 4] = ["source", "derivation", "runner", "proof"];
pub const SEVERITIES: [&str; 5] = ["informational", "low", "medium", "high", "critical"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecordFile {
    /// Repo-relative.
    pub path: String,
    pub data: Value,
    pub body: String,
}

impl RecordFile {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.data.get(key)
    }
    /// The field when it is a string.
    pub fn str(&self, key: &str) -> Option<&str> {
        self.data.get(key)?.as_str()
    }
    /// The `id` field, or "".
    pub fn id(&self) -> &str {
        self.str("id").unwrap_or("")
    }
    pub fn strings(&self, key: &str) -> Vec<String> {
        strings(self.data.get(key))
    }
    pub fn authors(&self) -> Vec<i64> {
        numbers(self.data.get("authors"))
    }
}

pub type Records = Vec<Arc<RecordFile>>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FindingBundle {
    pub dir: String,
    pub finding: Arc<RecordFile>,
    pub reviews: Records,
    pub decisions: Records,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawal: Option<Arc<RecordFile>>,
    /// Repo-relative paths.
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// One content checkout. Never changed after loading: an import replaces it.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoContent {
    pub root: String,
    pub baseline_current: String,
    pub pins: Records,
    pub tasks: Records,
    pub findings: Vec<FindingBundle>,
    /// Non-finding reviews (reviews/).
    pub reviews: Records,
    /// Non-finding decisions (decisions/).
    pub decisions: Records,
    pub leads: Records,
    pub graveyard: Records,
    /// graph/** curated nodes (CON/SPC/COD/IMP/QST) + explainer + proofs + vectors.
    pub nodes: Records,
    pub coverage: Records,
    pub people: Records,
    pub governance: GovernanceRoster,
    /// Parameterized external-repo campaign manifests (`campaigns/<slug>/campaign.yaml`).
    #[serde(default)]
    pub campaigns: Vec<Value>,
    /// Indexes computed once per checkout: `repo.memo.get(|| build(repo))`. Replaces the `WeakMap<RepoContent, T>` caches.
    #[serde(skip)]
    pub memo: Memo,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Member {
    pub id: i64,
    pub login: String,
    /// `revoked` on a badge, `role` on an organisation admin, and so on.
    #[serde(flatten)]
    pub rest: crate::util::Object,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "Value")]
pub struct TierException {
    pub id: i64,
    pub tier: String,
    pub issue: i64,
    pub granted_by: String,
    pub granted_at: String,
    pub expires: String,
    /// The entry as written: the audit log stores it, in this key order.
    pub raw: Value,
}

impl TryFrom<Value> for TierException {
    type Error = String;
    fn try_from(raw: Value) -> Result<TierException, String> {
        let text = |k: &str| raw.get(k).and_then(Value::as_str).map(str::to_owned).ok_or(format!("exception: {k}"));
        let whole = |k: &str| raw.get(k).and_then(Value::as_i64).ok_or(format!("exception: {k}"));
        Ok(TierException {
            id: whole("id")?, tier: text("tier")?, issue: whole("issue")?, granted_by: text("granted_by")?, granted_at: text("granted_at")?, expires: text("expires")?, raw,
        })
    }
}
impl Serialize for TierException {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.raw.serialize(s)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Conflict {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub relationship: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub date: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThroughputGrant {
    pub id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<String>,
    pub profile: String,
    pub reason: String,
    pub granted_by: String,
    pub granted_at: String,
    pub expires: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Implementer {
    pub id: i64,
    pub login: String,
    pub scope: Vec<String>,
    pub affiliation: String,
    pub granted_by: String,
    pub granted_at: String,
    pub expires: String,
}

/// governance/*.yaml. A list TypeScript treats as optional is empty when the file is absent; `throughput` keeps the difference.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GovernanceRoster {
    pub maintainers: Vec<Member>,
    pub badges: Vec<Member>,
    /// Eligibility exceptions (ADR 0019): the one source of tiers granted outside the computed rule.
    pub exceptions: Vec<TierException>,
    pub conflicts: Vec<Conflict>,
    /// Throughput profile assignments (governance/throughput.yaml, ADR 0020).
    pub throughput: Option<Vec<ThroughputGrant>>,
    /// Implementer roster (governance/implementers.yaml, ADR 0025).
    pub implementers: Vec<Implementer>,
    /// shrincsnet organisation owners and admins (governance/org-admins.yaml): never issued leases (protocol F10).
    pub org_admins: Vec<Member>,
    /// Platform bug and workflow feature report credits (governance/bug-credits.yaml).
    pub bug_credits: Vec<Value>,
    /// Trusted platform bug/feature reporters (governance/trusted-reporters.yaml).
    pub trusted_reporters: Vec<Value>,
    /// Project team accounts omitted from competitive leaderboard rankings (governance/unranked.yaml).
    pub unranked: Vec<Value>,
}

/// Normalize a declared agent model string to its model company / provider label.
pub fn normalize_model_company(model: &str) -> &'static str {
    static O_SERIES: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?-u:\b)o[134](?-u:\b)").unwrap());
    let m = crate::js::trim(model).to_lowercase();
    let has = |names: &[&str]| names.iter().any(|n| m.contains(n));
    if m.is_empty() { "Unknown" }
    else if has(&["claude", "opus", "sonnet", "haiku", "fable", "mythos", "anthropic"]) { "Anthropic" }
    else if has(&["gpt", "openai", "codex"]) || O_SERIES.is_match(&m) { "OpenAI" }
    else if has(&["gemini", "google", "antigravity"]) { "Google" }
    else if has(&["deepseek"]) { "DeepSeek" }
    else if has(&["grok", "xai"]) { "xAI" }
    else if has(&["muse"]) { "Meta" }
    else if has(&["glm", "z-ai", "z.ai"]) { "Zhipu AI" }
    else if has(&["qwen", "qoder"]) { "Alibaba" }
    else if has(&["kimi", "k3.1", "k2.8", "moonshot"]) { "Moonshot AI" }
    else if has(&["ergo", "amazon"]) { "Amazon" }
    else if has(&["minimax"]) { "MiniMax" }
    else if has(&["nemotron", "nvidia"]) { "NVIDIA" }
    else if has(&["tencent", "hy4"]) { "Tencent" }
    else if has(&["mistral"]) { "Mistral" }
    else { "Other" }
}
