//! Which part of SHRINCS a record is about: strata, sublayers and mission tiers. Mirrors part 1 of
//! checker/src/knowledge-web.ts ("Architectural Sub-layers & 4-Stratum Locus Classifier", lines 60 to 855), in a file of its
//! own because the points rules (part 4), the issue map (part 6) and the atlas (part 10) all start from it.
//! `strataPolicy(policy)` is not a parameter here: the functions take the policy and read `strata`, or the default
//! (`strataPolicy(undefined)` is `&Policy::default()`). A caller with many records makes one `Strata` and calls its methods.
//!
//! An input that makes the TypeScript throw (a link without a target, a policy without its lists) gives an internal error.
use super::{model::{RecordFile, RepoContent, STRATA, Stratum}, points::PointsPolicy, policy::{DEFAULT_STRATA_POLICY, Policy}};
use crate::{js::{self, Folded}, util::{Error, Res, strings}};
use indexmap::{IndexMap, IndexSet};
use serde::Serialize;
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, sync::LazyLock};

pub struct SublayerDef {
    pub id: &'static str,
    pub stratum: Stratum,
    /// Within its stratum, from 1.
    pub order: i64,
    pub title: &'static str,
    pub short_title: &'static str,
    pub summary: &'static str,
}

/// `SUBLAYERS_BY_STRATUM`, in the order of STRATA.
pub const SUBLAYERS: [SublayerDef; 16] = [
    SublayerDef {
        id: "spec-normative", stratum: "core-protocol", order: 1, title: "Normative BIP Specification & Concepts", short_title: "Normative Spec",
        summary: "SHRINCS.md, BIP PR 2407 text, state management rules, parameter tables, and foundational scheme concepts.",
    },
    SublayerDef {
        id: "reference-vectors", stratum: "core-protocol", order: 2, title: "Reference Python & Official Test Vectors", short_title: "Reference & Vectors",
        summary: "Normative impl/shrincs.py code paths, keygen/sign/verify reference logic, and fingerprint vector generators.",
    },
    SublayerDef {
        id: "formal-proofs", stratum: "core-protocol", order: 3, title: "Formal Proofs & Security Analysis", short_title: "Proofs & Analysis",
        summary: "libshrincs Rocq/C WOTS+C proofs, Lean 4 formalizations, and published cryptographic security analysis.",
    },
    SublayerDef {
        id: "consensus-script", stratum: "core-consensus", order: 1, title: "Script Interpreter, P2MR Witness & Sighash", short_title: "Script & Sighash",
        summary: "bitcoin-dev witness v2 dispatch, EvalChecksigP2MR, key-size/budget rules, and Schnorr/SHRINCS sighash commitments.",
    },
    SublayerDef {
        id: "consensus-crypto", stratum: "core-consensus", order: 2, title: "Consensus Crypto Verifiers (SHRINCS & P-521)", short_title: "SHRINCS & P-521 Crypto",
        summary: "bitcoin-dev C++ shrincs::Verify (stateful FXMSS/WOTS+C & stateless SLH-DSA/FORS) and P-521 field/group/Schnorr math.",
    },
    SublayerDef {
        id: "consensus-validation", stratum: "core-consensus", order: 3, title: "Block Validation, Tripwire & Chain Params", short_title: "Block Validation",
        summary: "ConnectBlock script flags, activation heights, Tripwire consensus enforcement, signet challenges, and PoW parameters.",
    },
    SublayerDef {
        id: "consensus-csm", stratum: "core-consensus", order: 4, title: "CHECKSIGMUX Tapscript Integration Draft", short_title: "CHECKSIGMUX (0xc2)",
        summary: "Tapscript leaf version 0xc2 integration specification and multiplexer verification semantics.",
    },
    SublayerDef {
        id: "node-resource-monitoring", stratum: "core-node", order: 1, title: "Network Resource Monitoring, Sigcache & DoS Bounds", short_title: "Resource & DoS Bounds",
        summary: "CPU/RAM/bandwidth resource usage telemetry, signature/witness caches, relay/propagation footprint, and worst-case invalid-witness exhaustion resilience.",
    },
    SublayerDef {
        id: "node-reference-wallet", stratum: "core-node", order: 2, title: "Bitcoin Core Reference Wallet Resilience", short_title: "Core Reference Wallet",
        summary: "Bitcoin Core src/wallet, descriptor/PSBT signing plumbing, crash/backup/reorg stateful FXMSS counter safety, RBF retries, and address types.",
    },
    SublayerDef {
        id: "node-mempool-policy", stratum: "core-node", order: 3, title: "Mempool Acceptance, Standardness, Eviction & RPC", short_title: "Mempool, Policy & RPC",
        summary: "MemPoolAccept script checks, IsWitnessStandard, output dust/standardness classification, Tripwire mempool cleanup, and node RPC endpoints.",
    },
    SublayerDef {
        id: "node-tests-vectors", stratum: "core-node", order: 4, title: "Node Unit/Functional Harnesses & Vectors", short_title: "Node Tests & Harnesses",
        summary: "bitcoin-dev C++ boost tests, regtest functional Python suites, fuzz harnesses, and node-level script/hybrid vector checks.",
    },
    SublayerDef {
        id: "node-gui-qt", stratum: "core-node", order: 5, title: "Bitcoin Core Desktop Qt / GUI (Deprioritized)", short_title: "Desktop Qt / GUI",
        summary: "Bitcoin Core src/qt, src/gui, and bitcoin-qt desktop dialogs, models, and widgets outside the headless node upgrade critical path.",
    },
    SublayerDef {
        id: "aux-wallets-descriptors", stratum: "auxiliary-apps", order: 1, title: "Core Deployed Wallets & Descriptor Libraries", short_title: "Core Libs: BDK & Miniscript",
        summary: "Deployed SHRINCSNET bdk-dev wallet (crates/shrincs signer & state store), PSBT workflows, and rust-miniscript-dev mr()/mux descriptors.",
    },
    SublayerDef {
        id: "aux-alt-verifiers", stratum: "auxiliary-apps", order: 2, title: "Alternative Script Verifiers (GSR & Simplicity)", short_title: "GSR & Simplicity",
        summary: "Experimental Great Script Restoration (shrincs-gsr) and Simplicity (shrincs-simplicity-verifier) implementations.",
    },
    SublayerDef {
        id: "aux-third-party-libs", stratum: "auxiliary-apps", order: 3, title: "Independent Signers & Cryptographic Crates", short_title: "3rd-Party Crates & MPC",
        summary: "Family A/B/C Rust, C, C++, CLVM, and Rue crates, MPC signing services, and external specification transcriptions.",
    },
    SublayerDef {
        id: "aux-explorers-kits", stratum: "auxiliary-apps", order: 4, title: "Explorers, Benchmarks & Research Kits", short_title: "Explorers & Kits",
        summary: "Mempool explorer fork, verify-only SIMD benchmarks, contest harnesses, and related-work research repositories.",
    },
];

pub struct NodeMeta {
    pub stratum: Stratum,
    pub is_concrete: bool,
    pub is_multi_role_repo: bool,
    pub pin_keys: Vec<String>,
}

#[derive(Default)]
pub struct LocusIndex {
    pub node_meta: IndexMap<String, NodeMeta>,
    pub inherited_stratum: IndexMap<String, Stratum>,
    pub task_targets: IndexMap<String, Vec<String>>,
    pub task_ids: HashSet<String>,
}

/// What `classify_record_mission` looks at. `pins` and `links` are the `PinRef` and `Link` entries of the front matter.
#[derive(Clone, Debug, Default)]
pub struct MissionInput {
    pub id: Option<String>,
    pub targets: Vec<String>,
    pub pins: Vec<Value>,
    pub links: Vec<Value>,
    pub finding_type: Option<String>,
    pub subject: Option<String>,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub claim: Option<String>,
    pub explicit_stratum: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionClassification {
    pub stratum: Stratum,
    pub sublayer: String,
    /// A `MissionTier`.
    pub mission_tier: String,
    pub anchor_target: String,
    pub anchor_targets: Vec<String>,
}

fn broken<T>(what: &str) -> Res<T> {
    Err(Error::Internal(format!("TypeError: {what}")))
}

/// A field that is a string, or "" (`x.field ?? ""`).
fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// `l.target` of each link.
fn link_targets(links: &[Value]) -> Res<Vec<&str>> {
    links.iter().map(|l| l.get("target").and_then(Value::as_str).map_or_else(|| broken("a link has no target"), Ok)).collect()
}

/// `id.replace(/^PIN-(?:R\d+|EXT)-/, "")`.
pub fn strip_pin(id: &str) -> &str {
    let Some(rest) = id.strip_prefix("PIN-") else { return id };
    if let Some(key) = rest.strip_prefix("EXT-") {
        return key;
    }
    let Some(rest) = rest.strip_prefix('R') else { return id };
    let key = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    match key.strip_prefix('-') { Some(k) if key.len() < rest.len() => k, _ => id }
}

/// `PIN-R<n>-net-node` or `IMP-net-node`: the whole Bitcoin Core repository.
fn is_net_node_repo(r: &str) -> bool {
    r == "IMP-net-node" || (r.starts_with("PIN-R") && strip_pin(r) == "net-node")
}

const fn priority(s: Stratum) -> u8 {
    match s.as_bytes() { b"core-consensus" => 1, b"core-node" => 2, b"auxiliary-apps" => 3, _ => 4 }
}

/// `[...list].sort((a, b) => CONCRETE_LOCUS_PRIORITY[a] - CONCRETE_LOCUS_PRIORITY[b])[0]`.
fn most_concrete(list: impl IntoIterator<Item = Stratum>) -> Option<Stratum> {
    list.into_iter().min_by_key(|s| priority(s))
}

fn stratum(s: &str) -> Option<Stratum> {
    STRATA.into_iter().find(|x| *x == s)
}

/// `normalizeExplicitStratum`: also the names of older records.
pub fn normalize_explicit_stratum(raw: Option<&str>) -> Option<Stratum> {
    let raw = raw?;
    stratum(raw).or(match raw {
        "consensus" => Some("core-consensus"),
        "implementations-wallets" => Some("core-node"),
        "accessory-apps" => Some("auxiliary-apps"),
        _ => None,
    })
}

/// Patterns compiled once. Those that TypeScript writes without the `i` flag read lowercase text anyway.
macro_rules! patterns {
    ($($name:ident = $pattern:expr;)*) => { $(static $name: LazyLock<Folded> = LazyLock::new(|| Folded::new($pattern));)* };
}

patterns! {
    FORMAL = r"(sa-lean|libshrincs|-sa\b|prf-|formal|rocq|lean|security-analysis)";
    REFERENCE = r"(bip-impl|bip-vectors|tvs-|cod-bip-)";
    CSM = r"(\bcsm\b|spc-csm|checksigmux)";
    CONSENSUS_CRYPTO = r"(crypto\/shrincs|crypto\/p521|-shrincs-|-p521-)";
    CONSENSUS_SCRIPT = r"(script\/interpreter|script\/p2mr|checksig|sighash|-witness|con-p2mr|-helpers)";
    NODE_GUI = r"(src\/qt|src\/gui|bitcoin-qt|qdialog|qwidget|qmainwindow|qmessagebox|walletmodel|psbtoperationsdialog|bitcoingui|guiutil|sendcoinsdialog|receivecoinsdialog|coincontroldialog|transactiontablemodel|addresstablemodel|recentrequeststablemodel|signverifymessagedialog|openuridialog|freespacechecker|rpcconsole|optionsmodel|clientmodel|bantablemodel|peertablemodel|-qt-|-gui-)";
    NODE_TESTS = r"(\/test\/|src\/test|-tests|-vectors|qa\/|bench\/|fuzz\/)";
    NODE_RESOURCE = r"(sigcache|-sigcache|-resource|resource-usage|bandwidth|-dos-|net_processing|src\/net|src\/p2p|blockencodings|-p2p-|-propagation|-relay|-compact|orphan)";
    NODE_WALLET = r"(src\/wallet|script\/sign|script\/descriptor|addresstype|-wallet|-psbt|-descriptor)";
    AUX_WALLETS = r"(net-wallet|net-miniscript|bdk-dev|bdk-hashcover|hashcover|miniscript)";
    AUX_VERIFIERS = r"(impl-gsr|famb-simplicity|-gsr-|simplicity)";
    AUX_EXPLORERS = r"(net-explorer|impl-bench|cod-bench|rel-golf|rel-camus|rel-ff)";

    STRIP_REPO_AND_SITE = r#"https?:\/\/(?:www\.)?shrincs\.review(?:\/[^\s"'<>)]*)?|\bshrincsnet\/[A-Za-z0-9._-]+|\bshrincs\.review\b|\bshrincsnet\b|\b(?:non|pre)[-_ ](?:pqc|shrincs|p2mr)\b"#;
    // Genuine SHRINCS / BIP-360 / P2MR / P-521 / Tripwire / CHECKSIGMUX upgrade terms, after stripping repo and site URLs.
    // The second alternative is `shrincs(?!net)`.
    SHRINCS_UPGRADE_NEXUS = r"(?:libshrincs|shrincs(?:$|[^n]|n(?:$|[^e]|e(?:$|[^t])))|p2mr|tripwire|checksigmux|secp521r1|p521|signetblocktime)|(?:^|[^a-z0-9])(0xc2|0xc4|p-?521|bip[-_ ]?360|pk_mux|multi_mux|pk_mr|wots(?:\+c|\+tw|-tw|_tw|_c)?|fors|f?xmss|bxmss|uxmss|slh[-_ ]?dsa|sphincs\+?|h_?grind|script_verify_p2mr|witness[-_ ]v2|pqc)(?:$|[^a-z0-9])";
    SHRINCS_UPGRADE_PATH = r"(?:^|\/)(?:src\/crypto\/shrincs|src\/crypto\/p521|src\/script\/p2mr|doc\/p2mr-pqc)";
    CORE_SHRINCS_PIN_PATH = r"^(?:src\/crypto\/shrincs|src\/crypto\/p521|src\/script\/p2mr|src\/script\/interpreter|doc\/p2mr-pqc\.md)";
    CORE_SHRINCS_CONSENSUS_CODE_PIN = r"^(?:src\/crypto\/shrincs|src\/crypto\/p521|src\/script\/p2mr|src\/script\/interpreter)";
    CORE_SHRINCS_COD_TARGET = r"^(?:COD|SPC)-net-node-(?:p2mr|shrincs|tripwire|p521)-";
    // Bitcoin Core desktop Qt / GUI paths, binaries, models, widgets and dialogs.
    QT_GUI = r#"(?:^|[\s"'`(/:-])(?:src\/qt\/|src\/gui\/|qt\/[a-z0-9_/-]+\.(?:cpp|h|mm|ui)\b)|(?:^|[^a-z0-9])bitcoin-qt(?:$|[^a-z0-9])|(?:^|[\s"'`(/_:-])Intro::|\b(?:QDialog|QWidget|QMainWindow|QMessageBox|PSBTOperationsDialog|WalletModel|ClientModel|OptionsModel|BitcoinGUI|GUIUtil|SendCoinsDialog|ReceiveCoinsDialog|CoinControlDialog|TransactionTableModel|AddressTableModel|RecentRequestsTableModel|SignVerifyMessageDialog|OpenURIDialog|RPCConsole|FreespaceChecker|PlatformStyle|Notificator|BanTableModel|PeerTableModel|WalletView|WalletFrame|WalletController|OverviewPage|ReceiveRequestDialog|AskPassphraseDialog|EditAddressDialog|CreateWalletDialog)\b"#;
    // Legacy and generic Bitcoin Core C++ wallet (`src/wallet/`, `CWallet`, coin selection, fee bumping, descriptors) on `net-node`.
    NET_NODE_GENERIC_WALLET = r#"(?:^|[\s"'`(/:-])src\/wallet\/|\b(?:CWallet|CWalletTx|WalletBatch|WalletDatabase|CoinGrinder|BnB|Knapsack(?:Solver)?|SRD|CreateTransaction(?:Internal)?|FundTransaction|SelectCoins[A-Za-z0-9_]*|AvailableCoins[A-Za-z0-9_]*|AbandonTransaction|feebumper|CreateRateBumpTransaction|psbtbumpfee|WalletDescriptor|LegacyScriptPubKeyMan|DescriptorScriptPubKeyMan|LoadWallet|BackupWallet|importdescriptors|ProcessDescriptorImport)\b"#;
    QT_UI_PATH = r"^src\/qt\/";
    QT_PIN_PATH = r"^(?:src\/qt\/|src\/gui\/)";
    QT_COD_TARGET = r"^COD-net-node-(?:qt|gui)(?:-|$)";
    CORE_LIB_REF = r"(?:^|-)(?:net-wallet|net-miniscript)(?:-|$)";
}

static FAST_TASK_REF: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?-u:\b)TASK-[0-9]{6,}(?-u:\b)").unwrap());

/// `policy/strata.yaml` as the classifier reads it.
pub struct Strata<'a> {
    pin_keys: [Vec<String>; 4],
    concept_strata: HashMap<&'a str, Stratum>,
    non_consensus_cod_patterns: Vec<String>,
    /// Lowercase, as are the next.
    non_consensus_path_prefixes: Vec<String>,
    consensus_path_prefixes: Vec<String>,
    core_library_pin_keys: Vec<String>,
    inventory_only_pin_keys: Vec<String>,
}

/// `StratumAttribution`.
#[derive(Clone, Debug, PartialEq)]
pub struct StratumAttribution {
    pub primary: Stratum,
    /// Distinct, in the order they were found.
    pub referenced: IndexSet<Stratum>,
    /// "concrete-target" | "subject-pin" | "core-target" | "inherited-task" | "explicit" | "default"
    pub locus_reason: &'static str,
}

/// What `resolve_locus_stratum` looks at.
#[derive(Clone, Copy, Default)]
pub struct LocusInput<'a> {
    pub targets: &'a [String],
    pub pins: &'a [Value],
    pub links: &'a [Value],
    pub finding_type: Option<&'a str>,
    pub subject: Option<&'a str>,
    pub explicit_stratum: Option<&'a str>,
}

/// Resolve the fine-grained architectural sub-layer within a record's assigned stratum.
pub fn classify_sublayer(stratum: Stratum, id: Option<&str>, targets: &[String], pins: &[Value]) -> &'static str {
    let mut tokens = id.unwrap_or("").to_owned();
    for t in targets {
        tokens.push(' ');
        tokens.push_str(t);
    }
    for p in pins {
        tokens.push_str(&format!(" {} {} {}", text(p, "pin"), text(p, "path"), text(p, "symbol")));
    }
    let tokens = tokens.to_lowercase();
    let has = |re: &Folded| re.is_match_lower(&tokens);
    match stratum {
        "core-protocol" if has(&FORMAL) => "formal-proofs",
        "core-protocol" if has(&REFERENCE) => "reference-vectors",
        "core-protocol" => "spec-normative",
        "core-consensus" if has(&CSM) && !tokens.contains("net-node") => "consensus-csm",
        "core-consensus" if has(&CONSENSUS_CRYPTO) => "consensus-crypto",
        "core-consensus" if has(&CONSENSUS_SCRIPT) => "consensus-script",
        "core-consensus" => "consensus-validation",
        "core-node" if has(&NODE_GUI) => "node-gui-qt",
        "core-node" if has(&NODE_TESTS) => "node-tests-vectors",
        "core-node" if has(&NODE_RESOURCE) => "node-resource-monitoring",
        "core-node" if has(&NODE_WALLET) => "node-reference-wallet",
        "core-node" => "node-mempool-policy",
        // auxiliary-apps
        _ if has(&AUX_WALLETS) => "aux-wallets-descriptors",
        _ if has(&AUX_VERIFIERS) => "aux-alt-verifiers",
        _ if has(&AUX_EXPLORERS) => "aux-explorers-kits",
        _ => "aux-third-party-libs",
    }
}

/// `record.data[key] ?? []` for a list of objects.
pub fn list<'a>(r: &'a RecordFile, key: &str) -> &'a [Value] {
    r.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

impl<'a> Strata<'a> {
    pub fn of(policy: &'a Policy) -> Res<Strata<'a>> {
        let sp = match policy.at(&["strata"]) { None | Some(Value::Null) => &*DEFAULT_STRATA_POLICY, Some(v) => v };
        let words = |path: &str| match sp.pointer(path) { Some(v @ Value::Array(_)) => Ok(strings(Some(v))), _ => broken(&format!("strata policy: no list at {path}")) };
        let optional = |key: &str, default: &[&str]| match sp.get(key) { None | Some(Value::Null) => default.iter().map(|s| (*s).to_owned()).collect(), v => strings(v) };
        let lower = |list: Vec<String>| list.iter().map(|s| s.to_lowercase()).collect::<Vec<_>>();
        let keys = |s: Stratum| words(&format!("/strata/{s}/pin_keys"));
        let concepts = sp.pointer("/overrides/concept_strata").and_then(Value::as_object);
        Ok(Strata {
            pin_keys: [keys(STRATA[0])?, keys(STRATA[1])?, keys(STRATA[2])?, keys(STRATA[3])?],
            concept_strata: concepts.map_or_else(|| broken("strata policy: no concept_strata"), |o| {
                o.iter().map(|(k, v)| v.as_str().and_then(stratum).map_or_else(|| broken(&format!("strata policy: {k} names no stratum")), |s| Ok((k.as_str(), s)))).collect()
            })?,
            non_consensus_cod_patterns: words("/overrides/net_node_non_consensus_cod_patterns")?,
            non_consensus_path_prefixes: lower(words("/overrides/net_node_non_consensus_path_prefixes")?),
            consensus_path_prefixes: lower(words("/overrides/net_node_consensus_path_prefixes")?),
            core_library_pin_keys: optional("core_library_pin_keys", &["net-wallet", "net-miniscript"]),
            inventory_only_pin_keys: optional("inventory_only_pin_keys", &["net-explorer"]),
        })
    }

    pub fn classify_pin_key(&self, key: &str, path: &str, symbol: &str) -> Stratum {
        if key == "net-node" {
            let (p, sym) = (path.to_lowercase(), symbol.to_lowercase());
            if ["mempoolaccept", "policyscriptchecks", "checkinputsfrommempool"].iter().any(|s| sym.contains(s)) && !sym.contains("connectblock") && !sym.contains("checkinputscripts") {
                return "core-node";
            }
            let within = |list: &[String]| list.iter().any(|pre| p.contains(pre.as_str()));
            let node = within(&self.non_consensus_path_prefixes) && !within(&self.consensus_path_prefixes);
            return if node { "core-node" } else { "core-consensus" };
        }
        if let Some(i) = self.pin_keys.iter().position(|keys| keys.iter().any(|k| k == key)) {
            return STRATA[i];
        }
        let starts = |list: &[&str]| list.iter().any(|p| key.starts_with(p));
        if starts(&["sa-", "bip", "libshrincs"]) {
            "core-protocol"
        } else if key == "csm" {
            "core-consensus"
        } else if starts(&["rel-", "impl-", "famB-", "famC-", "net-", "ext-"]) {
            "auxiliary-apps"
        } else {
            "core-protocol"
        }
    }

    fn classify_pin(&self, p: &Value) -> Stratum {
        self.classify_pin_key(strip_pin(text(p, "pin")), text(p, "path"), text(p, "symbol"))
    }

    fn net_node_cod(&self, id: &str) -> Stratum {
        if self.non_consensus_cod_patterns.iter().any(|pat| id.contains(pat.as_str())) { "core-node" } else { "core-consensus" }
    }

    /// The stratum of a graph node, from its ID, pins and targets.
    pub fn classify_curated_node(&self, n: &RecordFile) -> Res<Stratum> {
        let (id, pins) = (n.id(), list(n, "pins"));
        if let Some(s) = self.concept_strata.get(id) {
            return Ok(s);
        }
        let first_pin = || {
            let p = pins.first()?;
            Some(if p.get("pin").is_some_and(Value::is_string) { Ok(self.classify_pin(p)) } else { broken(&format!("{id}: a pin has no pin ID")) })
        };
        if (id.starts_with("DIG-") || id.starts_with("TOP-")) && let Some(s) = normalize_explicit_stratum(n.str("stratum")) {
            return Ok(s);
        }
        if id.starts_with("COD-") {
            if id.starts_with("COD-bip-") || id.starts_with("COD-libshrincs") {
                return Ok("core-protocol");
            }
            if id.starts_with("COD-net-node-") {
                return Ok(self.net_node_cod(id));
            }
            return first_pin().unwrap_or(Ok("auxiliary-apps"));
        }
        if let Some(key) = id.strip_prefix("IMP-") {
            return Ok(self.classify_pin_key(key, "", ""));
        }
        if id.starts_with("SPC-") || id.starts_with("PRF-") {
            return Ok(pins.first().filter(|p| !text(p, "pin").is_empty()).map_or("core-protocol", |p| self.classify_pin(p)));
        }
        if let Some(s) = first_pin() {
            return s;
        }
        if ["TVS-", "ADP-", "EXP-", "DIG-", "TOP-"].iter().any(|p| id.starts_with(p)) {
            let mut refs = n.strings("targets");
            refs.extend(list(n, "links").iter().map(|l| text(l, "target").to_owned()));
            refs.extend(id.strip_prefix("ADP-").map(|key| format!("IMP-{key}")));
            if let Some(s) = most_concrete(refs.iter().map(|r| self.classify_target_id_stratum(r)).filter(|s| *s != "core-protocol")) {
                return Ok(s);
            }
        }
        Ok("core-protocol")
    }

    /// Classify a bare target ID (`SPC-*`, `COD-*`, `CON-*`, `IMP-*`, `PIN-*`) without a loaded repo.
    pub fn classify_target_id_stratum(&self, id: &str) -> Stratum {
        if id.is_empty() {
            return "core-protocol";
        }
        if let Some(s) = self.concept_strata.get(id) {
            return s;
        }
        if id.starts_with("PIN-") {
            return self.classify_pin_key(strip_pin(id), "", "");
        }
        if let Some(key) = id.strip_prefix("IMP-") {
            return self.classify_pin_key(key, "", "");
        }
        if id.starts_with("COD-") {
            return if id.starts_with("COD-bip-") || id.starts_with("COD-libshrincs") {
                "core-protocol"
            } else if id.starts_with("COD-net-node-") {
                self.net_node_cod(id)
            } else {
                "auxiliary-apps"
            };
        }
        if id.starts_with("SPC-net-node-") {
            return if id.contains("-standardness") || id.contains("-signet") { "core-node" } else { "core-consensus" };
        }
        if id.starts_with("SPC-checksigmux") || id == "CON-checksigmux" || id == "CON-p2mr-tripwire" {
            return "core-consensus";
        }
        if id.starts_with("SPC-net-explorer") || id.starts_with("SPC-famb-") {
            return "auxiliary-apps";
        }
        "core-protocol"
    }

    /// Resolve a record's primary stratum by Locus of Defect:
    /// - Specific concrete targets (`COD-*`, single-role `IMP-*` / `PIN-*`) and subject repository pins override normative
    ///   `SPC-*` / `CON-*` background citations so downstream auxiliary or non-consensus bugs never pollute Core Consensus or Spec.
    /// - Multi-role repository targets (`PIN-*-net-node`, `IMP-net-node`) defer to the record's pinned file paths/symbols
    ///   when no specific `COD-net-node-*` target is named, cleanly splitting Core Consensus from Core Node Implementation.
    pub fn resolve_locus_stratum(&self, o: LocusInput, nodes: &IndexMap<String, NodeMeta>, inherited: &IndexMap<String, Stratum>) -> StratumAttribution {
        if let Some(s) = normalize_explicit_stratum(o.explicit_stratum) {
            return StratumAttribution { primary: s, referenced: [s].into(), locus_reason: "explicit" };
        }
        let subject = o.subject.filter(|s| !s.is_empty());
        let mut referenced: IndexSet<Stratum> = IndexSet::new();
        let (mut specific, mut multi_role): (Vec<Stratum>, Vec<Stratum>) = Default::default();
        for r in o.targets.iter().map(String::as_str).chain(o.links.iter().map(|l| text(l, "target"))).chain(subject) {
            let Some(hit) = nodes.get(r) else { continue };
            referenced.insert(hit.stratum);
            if hit.is_concrete {
                if hit.is_multi_role_repo { multi_role.push(hit.stratum) } else { specific.push(hit.stratum) }
            }
        }
        let mut non_core_pins: Vec<Stratum> = vec![];
        for p in o.pins.iter().filter(|p| !strip_pin(text(p, "pin")).is_empty()) {
            let s = self.classify_pin(p);
            referenced.insert(s);
            if s != "core-protocol" {
                non_core_pins.push(s);
            }
        }
        // TypeScript first drops auxiliary-apps when a core stratum is in the list. It has the lowest priority of the three, so
        // the most concrete one is the same.
        if let Some(primary) = most_concrete(specific.into_iter().filter(|s| *s != "core-protocol")) {
            return StratumAttribution { primary, referenced, locus_reason: "concrete-target" };
        }
        if o.finding_type != Some("ambiguity") && let Some(primary) = most_concrete(non_core_pins) {
            return StratumAttribution { primary, referenced, locus_reason: "subject-pin" };
        }
        if let Some(primary) = most_concrete(multi_role) {
            return StratumAttribution { primary, referenced, locus_reason: "concrete-target" };
        }
        if !referenced.is_empty() {
            let primary = if referenced.contains("core-consensus") {
                "core-consensus"
            } else if referenced.contains("core-node") {
                "core-node"
            } else if referenced.contains("auxiliary-apps") && !referenced.contains("core-protocol") {
                "auxiliary-apps"
            } else {
                "core-protocol"
            };
            return StratumAttribution { primary, referenced, locus_reason: "core-target" };
        }
        if let Some(s) = subject.and_then(|s| inherited.get(s)) {
            return StratumAttribution { primary: s, referenced: [*s].into(), locus_reason: "inherited-task" };
        }
        StratumAttribution { primary: "core-protocol", referenced: ["core-protocol"].into(), locus_reason: "default" }
    }

    /// Fast, zero-SHA locus index for points settlement, replenishment, and leaderboard attribution.
    pub fn build_locus_index(&self, repo: &RepoContent) -> Res<LocusIndex> {
        let mut ix = LocusIndex::default();
        for p in &repo.pins {
            let key = p.str("key").unwrap_or("");
            let s = self.classify_pin_key(key, "", "");
            ix.node_meta.insert(p.id().into(), NodeMeta { stratum: s, is_concrete: s != "core-protocol", is_multi_role_repo: key == "net-node", pin_keys: vec![key.into()] });
            ix.inherited_stratum.insert(p.id().into(), s);
        }
        for n in &repo.nodes {
            let id = n.id();
            if id.is_empty() || ["DIG-", "TOP-", "QST-"].iter().any(|p| id.starts_with(p)) {
                continue;
            }
            let s = self.classify_curated_node(n)?;
            let mut pin_keys: Vec<String> = list(n, "pins").iter().map(|p| strip_pin(text(p, "pin")).to_owned()).filter(|k| !k.is_empty()).collect();
            if pin_keys.is_empty() && let Some(key) = id.strip_prefix("IMP-") {
                pin_keys.push(key.into());
            }
            let is_concrete = ["COD-", "IMP-", "ADP-"].iter().any(|p| id.starts_with(p));
            ix.node_meta.insert(id.into(), NodeMeta { stratum: s, is_concrete, is_multi_role_repo: id == "IMP-net-node", pin_keys });
            ix.inherited_stratum.insert(id.into(), s);
        }
        for (records, is_task) in [(&repo.leads, false), (&repo.tasks, true)] {
            for r in records {
                let targets = r.strings("targets");
                let subject = if is_task { r.str("parent") } else { None };
                let input = LocusInput { targets: &targets, pins: list(r, "pins"), links: list(r, "links"), subject, ..LocusInput::default() };
                let primary = self.resolve_locus_stratum(input, &ix.node_meta, &ix.inherited_stratum).primary;
                ix.inherited_stratum.insert(r.id().into(), primary);
                if is_task {
                    ix.task_ids.insert(r.id().into());
                }
                if !targets.is_empty() {
                    ix.task_targets.insert(r.id().into(), targets);
                }
            }
        }
        Ok(ix)
    }

    /// Resolve `(stratum, sublayer, mission_tier, anchor_target)` for any finding, curated node, deliverable, or graveyard record.
    /// Works both with a loaded `LocusIndex` and standalone (falling back to target/pin prefix rules).
    pub fn classify_record_mission(&self, o: &MissionInput, index: Option<&LocusIndex>, pp: Option<&PointsPolicy>) -> Res<MissionClassification> {
        let links = link_targets(&o.links)?;
        let id = o.id.as_deref().filter(|id| !id.is_empty());
        let explicit = o.explicit_stratum.as_deref().filter(|s| !s.is_empty());
        let keys = |key: &str, default: &[String]| match pp.and_then(|pp| pp.get(key)) { None | Some(Value::Null) => default.to_vec(), v => strings(v) };
        let core_lib_keys = keys("core_library_pins", &self.core_library_pin_keys);
        let inv_only_keys = keys("inventory_only_pins", &self.inventory_only_pin_keys);

        let mut subject: Option<&str> = o.subject.as_deref();
        let given = subject.filter(|s| !s.is_empty());
        if given.is_none_or(|s| !s.starts_with("TASK-") && index.is_some()) {
            let about = o.links.iter().zip(&links).find(|(l, t)| t.starts_with("TASK-") && matches!(text(l, "type"), "about" | "derived-from" | "answers"));
            if let Some((_, target)) = about {
                subject = Some(target);
            }
            if let Some(index) = index && subject.is_none_or(|s| s.is_empty() || !index.inherited_stratum.contains_key(s))
                && let Some(task) = named_task(&o.summary).or_else(|| named_task(&o.title)).filter(|t| index.task_ids.contains(*t))
            {
                subject = Some(task);
            }
        }
        let has_subject = subject.filter(|s| !s.is_empty());

        let mut targets: &[String] = &o.targets;
        if targets.is_empty() && let Some(t) = has_subject.and_then(|s| index?.task_targets.get(s)) {
            targets = t;
        }

        let mut stratum = if let Some(meta) = id.and_then(|id| index?.node_meta.get(id)) {
            meta.stratum
        } else if let Some(index) = index.filter(|ix| !ix.node_meta.is_empty()) {
            let input = LocusInput { targets, pins: &o.pins, links: &o.links, finding_type: o.finding_type.as_deref(), subject, explicit_stratum: explicit };
            self.resolve_locus_stratum(input, &index.node_meta, &index.inherited_stratum).primary
        } else if let Some(s) = explicit.and_then(stratum) {
            s
        } else if !o.pins.is_empty() && o.finding_type.as_deref() != Some("ambiguity") {
            most_concrete(o.pins.iter().map(|p| self.classify_pin(p))).unwrap()
        } else {
            let refs = targets.iter().map(String::as_str).chain(links.iter().copied()).chain(id);
            most_concrete(refs.map(|r| self.classify_target_id_stratum(r))).unwrap_or("core-protocol")
        };
        let mut sublayer = classify_sublayer(stratum, id, targets, &o.pins);

        // Collect concrete pin keys referenced by targets, links, pins, or record ID to distinguish core-libraries vs inventory-only inside auxiliary-apps.
        let mut pin_keys: HashSet<&str> = o.pins.iter().map(|p| strip_pin(text(p, "pin"))).filter(|k| !k.is_empty()).collect();
        let all_refs: Vec<&str> = targets.iter().map(String::as_str).chain(links.iter().copied()).chain(id).collect();
        for r in &all_refs {
            if let Some(meta) = index.and_then(|ix| ix.node_meta.get(*r)) {
                pin_keys.extend(meta.pin_keys.iter().map(String::as_str));
            }
            if r.starts_with("COD-net-explorer-") || r.starts_with("SPC-net-explorer") {
                pin_keys.insert("net-explorer");
            } else {
                pin_keys.extend(ref_pin_key(r));
            }
        }

        let mut mission_tier: &str = stratum;
        if stratum == "auxiliary-apps" {
            let is = |list: &[String], k: &str| list.iter().any(|x| x == k);
            let other_aux = |k: &str| !is(&core_lib_keys, k) && !is(&inv_only_keys, k) && self.classify_pin_key(k, "", "") == "auxiliary-apps";
            if pin_keys.iter().any(|k| is(&core_lib_keys, k)) {
                mission_tier = "core-libraries";
            } else if pin_keys.iter().any(|k| is(&inv_only_keys, k)) && !pin_keys.iter().any(|k| other_aux(k)) {
                mission_tier = "inventory-only";
            }
        }
        let check = Deprioritization { id, targets, pins: &o.pins, links: &links, texts: [o.title.as_deref(), o.summary.as_deref(), o.claim.as_deref()] };
        if mission_tier != "core-libraries" && check.is_deprioritized_wallet_qt_or_generic_core(&pin_keys) {
            mission_tier = "deprioritized";
            if explicit.is_none() && stratum == "core-consensus" && pin_keys.contains("net-node") {
                stratum = "core-node";
            }
            if check.matches_qt_gui() {
                sublayer = "node-gui-qt";
            } else if stratum == "core-node" {
                sublayer = if check.matches_generic_core_wallet() { "node-reference-wallet" } else { classify_sublayer(stratum, id, targets, &o.pins) };
            }
        }

        let anchor = |t: &&str| ["SPC-", "COD-", "CON-", "IMP-", "PIN-"].iter().any(|p| t.starts_with(p));
        let candidates = targets.iter().map(String::as_str).chain(links.iter().copied()).filter(anchor).map(str::to_owned);
        let pin_anchors = o.pins.iter().filter(|p| !text(p, "pin").is_empty()).map(|p| match text(p, "path") { "" => text(p, "pin").to_owned(), path => format!("{}:{path}", text(p, "pin")) });
        let mut anchor_targets: IndexSet<String> = candidates.chain(pin_anchors).collect();
        // An empty subject or ID is still one here: `??` passes over `undefined` only.
        let anchor_target = anchor_targets.first().cloned().unwrap_or_else(|| subject.or(o.id.as_deref()).unwrap_or("unanchored").to_owned());
        anchor_targets.insert(anchor_target.clone());
        Ok(MissionClassification { stratum, sublayer: sublayer.into(), mission_tier: mission_tier.into(), anchor_target, anchor_targets: anchor_targets.into_iter().collect() })
    }
}

/// The first task ID in a text.
fn named_task(text: &Option<String>) -> Option<&str> {
    let text = text.as_deref()?;
    Some(&text[FAST_TASK_REF.find(text)?.range()])
}

/// The pin key a target, link or record ID stands for.
fn ref_pin_key(r: &str) -> Option<&str> {
    if r.starts_with("PIN-") {
        Some(strip_pin(r))
    } else if let Some(key) = r.strip_prefix("IMP-") {
        Some(key)
    } else if r.starts_with("COD-net-wallet-") {
        Some("net-wallet")
    } else if r.starts_with("COD-net-miniscript-") {
        Some("net-miniscript")
    } else if r.starts_with("COD-net-node-") || r.starts_with("SPC-net-node-") {
        Some("net-node")
    } else {
        None
    }
}

/// `DeprioritizationCheckOpts`: the parts of a record that say whether it is about desktop Qt or the generic Core wallet.
#[derive(Clone, Copy, Default)]
pub struct Deprioritization<'a> {
    pub id: Option<&'a str>,
    pub targets: &'a [String],
    pub pins: &'a [Value],
    /// The targets of the links.
    pub links: &'a [&'a str],
    /// Title, summary and claim.
    pub texts: [Option<&'a str>; 3],
}

fn without_slashes(path: &str) -> &str {
    path.trim_start_matches('/')
}

impl Deprioritization<'_> {
    fn texts(&self) -> impl Iterator<Item = &str> {
        self.texts.iter().flatten().copied().filter(|t| !t.is_empty())
    }

    /// Whether a record's targets, pins, title, summary, or claim demonstrate an explicit SHRINCS / BIP-360 upgrade nexus.
    pub fn has_shrincs_upgrade_nexus(&self) -> bool {
        let nexus = |t: &str| SHRINCS_UPGRADE_NEXUS.is_match(&STRIP_REPO_AND_SITE.blank(t));
        self.pins.iter().any(|p| SHRINCS_UPGRADE_PATH.is_match(text(p, "path")) || nexus(text(p, "path")) || nexus(text(p, "symbol")))
            || self.targets.iter().any(|t| nexus(t)) || self.texts().any(nexus)
    }

    fn matches_qt_gui(&self) -> bool {
        self.pins.iter().any(|p| {
            let path = without_slashes(text(p, "path"));
            QT_GUI.is_match(path) || (QT_UI_PATH.is_match(path) && path.to_lowercase().ends_with(".ui")) || QT_GUI.is_match(text(p, "symbol"))
        }) || self.targets.iter().any(|t| QT_GUI.is_match(t) || QT_COD_TARGET.is_match(t)) || self.texts().any(|t| QT_GUI.is_match(t))
    }

    fn matches_generic_core_wallet(&self) -> bool {
        let wallet = |t: &str| NET_NODE_GENERIC_WALLET.is_match(t);
        self.pins.iter().any(|p| wallet(without_slashes(text(p, "path"))) || wallet(text(p, "symbol"))) || self.targets.iter().any(|t| wallet(t)) || self.texts().any(wallet)
    }

    /// Pure, fast detector for Bitcoin Core desktop Qt/GUI bugs, legacy/generic C++ `src/wallet/` bugs without SHRINCS nexus,
    /// and unpinned generic upstream `IMP-net-node` bugs (`pins: []` loophole) without SHRINCS/P2MR nexus.
    /// Never deprioritizes `bdk-dev` (`net-wallet`) or `rust-miniscript-dev` (`net-miniscript`).
    pub fn is_deprioritized_wallet_qt_or_generic_core(&self, pin_keys: &HashSet<&str>) -> bool {
        let all_refs: Vec<&str> = self.targets.iter().map(String::as_str).chain(self.links.iter().copied()).chain(self.id).collect();
        let mut keys: HashSet<&str> = pin_keys.clone();
        keys.extend(self.pins.iter().map(|p| strip_pin(text(p, "pin"))).filter(|k| !k.is_empty()));
        keys.extend(all_refs.iter().filter_map(|r| ref_pin_key(r)));

        // Safeguard: Core Ecosystem Libraries (bdk-dev net-wallet, rust-miniscript-dev net-miniscript) are NEVER deprioritized.
        let direct: Vec<&str> = self.targets.iter().map(String::as_str).chain(self.pins.iter().map(|p| text(p, "pin"))).chain(self.id).collect();
        let net_node = |r: &&str| is_net_node_repo(r) || r.starts_with("COD-net-node-") || r.starts_with("SPC-net-node-");
        let directly_net_node = direct.iter().any(net_node);
        if direct.iter().any(|r| CORE_LIB_REF.is_match(r)) || (!directly_net_node && (keys.contains("net-wallet") || keys.contains("net-miniscript"))) {
            return false;
        }

        let pinned = |re: &Folded| self.pins.iter().any(|p| re.is_match(without_slashes(text(p, "path"))));
        let has_core_shrincs_target = all_refs.iter().any(|r| CORE_SHRINCS_COD_TARGET.is_match(r));
        // Rule 1: ANY Qt / desktop GUI finding or record (src/qt/, bitcoin-qt, QDialog, WalletModel, PSBTOperationsDialog, etc.)
        if self.matches_qt_gui() {
            return pinned(&QT_PIN_PATH) || !(has_core_shrincs_target || pinned(&CORE_SHRINCS_CONSENSUS_CODE_PIN)) || !self.has_shrincs_upgrade_nexus();
        }
        if self.has_shrincs_upgrade_nexus() {
            return false;
        }
        // Rule 2: Legacy/generic Bitcoin Core C++ wallet on net-node without SHRINCS/P2MR nexus
        if (keys.contains("net-node") || all_refs.iter().any(net_node)) && self.matches_generic_core_wallet() {
            return true;
        }
        // Rule 3: Unpinned/generic upstream IMP-net-node / PIN-*-net-node findings without SHRINCS/P2MR core paths, COD targets, or nexus
        let is_finding = self.id.is_some_and(|id| id.starts_with("FND-")) || self.texts[2].is_some_and(|c| !js::trim(c).is_empty());
        let targets_repo = if self.targets.is_empty() { all_refs.iter().any(|r| is_net_node_repo(r)) } else { self.targets.iter().any(|r| is_net_node_repo(r)) };
        is_finding && targets_repo && !has_core_shrincs_target && !pinned(&CORE_SHRINCS_PIN_PATH)
    }
}

/// `repo`: None for an empty index (`buildLocusIndex(null, sp)`).
pub fn build_locus_index(repo: Option<&RepoContent>, policy: &Policy) -> Res<LocusIndex> {
    match repo { Some(repo) => Strata::of(policy)?.build_locus_index(repo), None => Ok(LocusIndex::default()) }
}

pub fn classify_record_mission(record: &MissionInput, index: Option<&LocusIndex>, policy: &Policy, pp: Option<&PointsPolicy>) -> Res<MissionClassification> {
    Strata::of(policy)?.classify_record_mission(record, index, pp)
}

/// The stratum of a graph node, from its ID, pins and targets.
pub fn classify_curated_node(node: &RecordFile, policy: &Policy) -> Res<Stratum> {
    Strata::of(policy)?.classify_curated_node(node)
}

/// A question's stratum from one target ID.
pub fn classify_target_id_stratum(target: &str, policy: &Policy) -> Res<Stratum> {
    Ok(Strata::of(policy)?.classify_target_id_stratum(target))
}
