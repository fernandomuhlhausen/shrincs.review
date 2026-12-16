//! Policy files (policy/*.yaml), loosely typed as in checker/src/policy.ts.
use crate::{js, util::strings};
use serde_json::{Value, json};
use std::sync::LazyLock;

/// The parsed policy files as one object: `quorum`, `severity`, `points`, `tiers`, `leases`, `rates`, `dispatch`, `paths`,
/// `labels`, `linkTypes`, `contentLint`, `quotes`, `throughput`, `strata`.
#[derive(Clone, Debug, Default)]
pub struct Policy(pub Value);

impl Policy {
    /// The value at a path of keys: `policy.at(&["leases", "stuck"])`. None where TypeScript reads `undefined`.
    pub fn at(&self, path: &[&str]) -> Option<&Value> {
        path.iter().try_fold(&self.0, |v, k| v.get(*k))
    }
    /// The value when it is a number.
    pub fn num(&self, path: &[&str]) -> Option<f64> {
        self.at(path)?.as_f64()
    }
    /// `Number(value ?? fallback)`.
    pub fn number(&self, path: &[&str], fallback: f64) -> f64 {
        match self.at(path) { None | Some(Value::Null) => fallback, v => js::number_of(v) }
    }
    pub fn str(&self, path: &[&str]) -> Option<&str> {
        self.at(path)?.as_str()
    }
    /// The strings of a list; empty when there is none.
    pub fn strings(&self, path: &[&str]) -> Vec<String> {
        strings(self.at(path))
    }
    /// Whether a list of strings holds `s`.
    pub fn lists(&self, path: &[&str], s: &str) -> bool {
        self.at(path).and_then(Value::as_array).is_some_and(|a| a.iter().any(|x| x.as_str() == Some(s)))
    }
    /// `value === true`.
    pub fn on(&self, path: &[&str]) -> bool {
        self.at(path) == Some(&Value::Bool(true))
    }
    /// `policy.rates[key] ?? fallback`.
    pub fn rate(&self, key: &str, fallback: f64) -> f64 {
        self.number(&["rates", key], fallback)
    }
}

/// The strata policy of a checkout without policy/strata.yaml (`DEFAULT_STRATA_POLICY`).
pub static DEFAULT_STRATA_POLICY: LazyLock<Value> = LazyLock::new(|| json!({
    "version": "strata-3",
    "strata": {
        "core-protocol": {
            "order": 1,
            "perimeter": "core",
            "title": "SHRINCS Specification, Reference & Formal Proofs",
            "short_title": "Spec & Formal Proofs",
            "summary": "The normative SHRINCS BIP specification (bip-XXXX.md, BIP PR 2407; SHRINCS.md), Python reference implementation (impl/shrincs.py), official vector generator, Security Analysis papers, and Rocq/Lean formalizations.",
            "pin_keys": [
                "bip", "bip-src", "bip-pr", "bip-impl", "bip-vectors", "bip-snapshot", "libshrincs", "libshrincs-full", "libshrincs-hgrind",
                "libshrincs-tutorial", "sa", "sa-lean-1", "sa-lean-2",
            ],
        },
        "core-consensus": {
            "order": 2,
            "perimeter": "core",
            "title": "Core Consensus-Touching Code",
            "short_title": "Core Consensus",
            "summary": "Bitcoin Core (bitcoin-dev) consensus-critical validation and tapscript integration where any discrepancy risks a chain split or invalid spend: script interpreter, P2MR witness and sighash, C++ SHRINCS and P-521 verifiers, block validation, and CHECKSIGMUX (leaf 0xc2).",
            "pin_keys": ["csm", "net-node"],
        },
        "core-node": {
            "order": 3,
            "perimeter": "core",
            "title": "Core Node: P2P, Block Propagation, Resource Monitoring & Wallet",
            "short_title": "Core Node & Wallet",
            "summary": "Bitcoin Core (bitcoin-dev) non-consensus upgrade critical path: P2P witness/transaction relay, compact-block reconstruction and block propagation, CPU/memory/bandwidth/sigcache resource monitoring and DoS bounds, resilient Bitcoin Core reference wallet implementation, mempool policy, and RPC/test harnesses.",
            "pin_keys": [],
        },
        "auxiliary-apps": {
            "order": 4,
            "perimeter": "auxiliary",
            "title": "Core Libraries & External Ecosystem",
            "short_title": "Libraries & Ecosystem",
            "summary": "Core deployed wallet/descriptor libraries (bdk-dev, rust-miniscript-dev) alongside alternative script verifiers, independent cryptographic crates, explorers, benchmarks, and research kits outside the Bitcoin Core node perimeter.",
            "pin_keys": [
                "net-wallet", "net-miniscript", "net-explorer", "impl-gsr", "famB-simplicity", "impl-appliedpqc", "impl-yuvadm", "impl-flockroot",
                "impl-mpc", "impl-chialisp", "impl-rue", "famB-spec", "famB-c", "famB-cpp", "famB-rs", "famB-ledger", "famB-lock", "famC-hashsig",
                "famC-quip", "impl-bench", "rel-golf", "rel-camus", "rel-ff",
            ],
        },
    },
    "core_library_pin_keys": ["net-wallet", "net-miniscript"],
    "inventory_only_pin_keys": ["net-explorer"],
    "overrides": {
        "concept_strata": { "CON-p2mr": "core-consensus" },
        "net_node_non_consensus_cod_patterns": [
            "-p2p-", "-propagation", "-relay", "-compact", "-resource", "-sigcache", "-wallet", "-psbt", "-descriptor", "-rpc-", "-mempool-",
            "-policy", "-eviction", "-tests", "-vectors", "-qt-", "-gui-",
        ],
        "net_node_non_consensus_path_prefixes": [
            "src/qt/", "src/gui/", "src/interfaces/", "src/ipc/", "src/util/", "src/logging", "src/common/", "src/net_processing", "src/net",
            "src/p2p", "src/blockencodings", "src/script/sigcache", "src/wallet/", "src/script/sign", "src/script/descriptor", "src/addresstype",
            "src/rpc/", "src/policy/", "src/txmempool", "src/node/", "src/init", "src/index/", "src/rest", "src/torcontrol", "src/zmq/", "contrib/",
            "src/test/", "test/", "qa/", "bench/",
        ],
        "net_node_consensus_path_prefixes": [
            "src/script/interpreter", "src/script/p2mr", "src/crypto/shrincs", "src/crypto/p521", "src/consensus/", "src/kernel/chainparams",
            "src/chainparams",
        ],
    },
    "synthesis": {
        "target_records_per_digest": 40,
        "min_records_per_digest": 10,
        "max_records_per_digest": 60,
        "refresh_min_dirty_records": 3,
        "refresh_immediate_on_graveyard_upgrade": true,
        "refresh_immediate_on_severity_at_least": "medium",
        "dispatch_graveyard_reevaluation_to_swarm": false,
        "graveyard_upgrade_guardrail_amnesty": true,
    },
}));
