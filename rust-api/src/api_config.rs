//! Startup configuration from the chosen content checkout and the host's environment. Mirrors api/src/api-config.ts.
//!
//! Two things differ from TypeScript, so that a server started for a test or comparison reaches nothing outside:
//!
//! - **A client exists only when its address is set.** `GITHUB_WEB_BASE` and `GITHUB_API_BASE` (with `GITHUB_CLIENT_ID` and
//!   `GITHUB_CLIENT_SECRET`) turn sign-in on, `GITHUB_API_BASE` content sync, and `LAMBDA_BASE` the broker and automatic review.
//!   A feature that is asked for without its address stops the start.
//! - **An address that is not on 127.0.0.1 needs `ALLOW_REAL_CLIENTS=1` too** (http_client.rs).
use crate::{
    autoreview::auto_review_enabled, aws::{KeySource, Keys}, checker::{loader::read_content, minisign::{MinisignKey, parse_keyring}}, contentsync::{Boot, Validate, boot_content_root, release_info},
    context::{ApiConfig, ApiSecrets}, http_client::{Base, check_proxy}, issuefiler::issue_filer_enabled, js::{self, Ms},
};
use serde_json::{Value, json};
use std::{collections::HashMap, io::ErrorKind, path::{Path, PathBuf}, sync::Arc, time::Duration};

/// The environment. An empty value differs from an absent one (MINISIGN_PUBKEY).
pub type Env = HashMap<String, String>;

fn number(env: &Env, name: &str, valid: impl Fn(f64) -> bool) -> Result<Option<f64>, String> {
    let Some(raw) = env.get(name) else { return Ok(None) };
    let n = js::to_number(raw);
    if js::trim(raw).is_empty() || !n.is_finite() || !valid(n) { Err(format!("invalid environment variable {name}")) } else { Ok(Some(n)) }
}
fn port(env: &Env, name: &str) -> Result<Option<u16>, String> {
    Ok(number(env, name, |n| n.fract() == 0.0 && (0.0..=65_535.0).contains(&n))?.map(|n| n as u16))
}
fn seconds(env: &Env, name: &str) -> Result<Option<f64>, String> {
    number(env, name, |n| (n.max(0.0) * 1000.0).is_finite())
}
fn required(env: &Env, name: &str) -> Result<String, String> {
    env.get(name).filter(|v| !v.is_empty()).cloned().ok_or(format!("missing required environment variable {name}"))
}

/// The signing keys of protocol/signing-keys.json; none when the file does not exist. `parse_keyring` drops malformed entries, so a
/// shorter list is an invalid file.
fn read_keyring(root: &Path) -> Result<Vec<MinisignKey>, String> {
    let text = match read_content(root, "protocol/signing-keys.json") {
        Ok(b) => js::from_utf8(&b).into_owned(),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(_) => return Err("cannot read protocol/signing-keys.json".into()),
    };
    let keys = parse_keyring(&text);
    let listed = js::parse(&text).and_then(|f| f.get("keys")?.as_array().map(Vec::len));
    if listed == Some(keys.len()) { Ok(keys) } else { Err("invalid protocol/signing-keys.json".into()) }
}

/// Reads config/project.json of a checkout under the host's overrides. Keeps only the overrides: a candidate checkout must supply
/// its own values for the rest.
#[derive(Clone)]
struct ProjectReader([Option<String>; 5]);

const PROJECT: [(&str, &str); 5] = [("SITE_ORIGIN", "siteOrigin"), ("API_BASE", "apiBase"), ("PROTOCOL_VERSION", "protocolVersion"), ("CONTENT_REPO", "contentRepo"), ("MINISIGN_PUBKEY", "minisignPubkey")];

impl ProjectReader {
    fn new(env: &Env) -> ProjectReader {
        ProjectReader(PROJECT.map(|(name, _)| env.get(name).cloned()))
    }
    fn read(&self, root: &Path) -> Result<ApiConfig, String> {
        let text = read_content(root, "config/project.json").map_err(|_| "cannot read config/project.json")?;
        let Some(Value::Object(file)) = js::parse(&js::from_utf8(&text)) else { return Err("invalid config/project.json".into()) };
        let invalid = |key: &str| format!("invalid config/project.json: {key}");
        // `overrides[key] ?? file[key]`
        let value = |i: usize| self.0[i].clone().map_or_else(|| file.get(PROJECT[i].1).cloned().unwrap_or_default(), Value::from);
        let text = |i: usize| value(i).as_str().filter(|s| !js::trim(s).is_empty()).map(str::to_owned).ok_or_else(|| invalid(PROJECT[i].1));
        let nullable = |v: Value, key: &str| match v { Value::Null => Ok(None), Value::String(s) => Ok(Some(s)), _ => Err(invalid(key)) };
        let d = ApiConfig::default();
        Ok(ApiConfig {
            site_origin: text(0)?, api_base: text(1)?, protocol_version: text(2)?, content_repo: text(3)?, minisign_pubkey: nullable(value(4), PROJECT[4].1)?,
            exception_template: nullable(file.get("exceptionTemplate").cloned().unwrap_or_default(), "exceptionTemplate")?.filter(|t| !t.is_empty()).unwrap_or(d.exception_template.clone()),
            ..d
        })
    }
}

pub struct SyncSettings {
    pub state_dir: PathBuf,
    /// The content this process starts with.
    pub boot: Boot,
    /// A synced checkout becomes the next boot root: checks its project file and keyring before it is published.
    pub validate: Validate,
    pub min_gap: Duration,
    pub interval_seconds: Option<f64>,
}

pub struct AutoReview {
    pub function: String,
    pub model: String,
    pub max_in_flight: f64,
}

/// Sign-in App 0.
pub struct SignIn {
    pub web: Base,
    pub client_id: String,
    pub client_secret: String,
}

pub struct LambdaSettings {
    pub base: Base,
    pub region: String,
    pub keys: KeySource,
}

/// What the clients need. All None: the server reaches nothing.
pub struct Outside {
    /// https://api.github.com
    pub github_api: Option<Base>,
    /// https://codeload.github.com, where GitHub sends a request for a tarball.
    pub github_downloads: Option<Base>,
    pub sign_in: Option<SignIn>,
    /// GITHUB_APP_READ_TOKEN: a fixed token for public reads, before the broker's.
    pub read_token: Option<String>,
    pub lambda: Option<LambdaSettings>,
    pub broker: Option<String>,
    /// HTTPS_PROXY, NO_PROXY and their lower-case forms.
    pub proxy: HashMap<String, String>,
}

pub struct Settings {
    pub config: ApiConfig,
    pub secrets: ApiSecrets,
    pub db_path: PathBuf,
    pub port: u16,
    pub hostname: String,
    pub repo_root: PathBuf,
    pub export_dir: Option<PathBuf>,
    pub boot: Boot,
    pub content_sync: Option<SyncSettings>,
    pub auto_review: Option<AutoReview>,
    /// "disabled" | "unconfigured"; None when issues are filed.
    pub issue_filer_absence: Option<&'static str>,
    pub outside: Outside,
    /// FIXED_NOW: a fixed clock, for comparisons.
    pub fixed_now: Option<Ms>,
    /// READ_WORKERS other than 0: snapshots are built beside the requests.
    pub snapshots_aside: bool,
    /// MAX_CONNECTIONS: more wait in the listen queue.
    pub max_connections: usize,
}

fn outside(env: &Env) -> Result<Outside, String> {
    let real = env.get("ALLOW_REAL_CLIENTS").is_some_and(|v| v == "1");
    let base = |name: &str, plain: bool| env.get(name).filter(|v| !v.is_empty()).map(|v| Base::parse(name, v, real, plain)).transpose();
    let (github_api, web, lambda) = (base("GITHUB_API_BASE", false)?, base("GITHUB_WEB_BASE", false)?, base("LAMBDA_BASE", false)?);
    if web.is_some() && github_api.is_none() {
        return Err("GITHUB_WEB_BASE needs GITHUB_API_BASE".into());
    }
    let sign_in = web.map(|web| Ok::<_, String>(SignIn { web, client_id: required(env, "GITHUB_CLIENT_ID")?, client_secret: required(env, "GITHUB_CLIENT_SECRET")? })).transpose()?;
    let metadata = base("AWS_METADATA_BASE", true)?;
    let lambda = lambda.map(|base| {
        let keys = match metadata {
            Some(metadata) => KeySource::Instance { metadata, cached: Default::default() },
            None => KeySource::Fixed(Arc::new(Keys { id: required(env, "AWS_ACCESS_KEY_ID")?, secret: required(env, "AWS_SECRET_ACCESS_KEY")?, session: env.get("AWS_SESSION_TOKEN").filter(|s| !s.is_empty()).cloned() })),
        };
        Ok::<_, String>(LambdaSettings { base, region: required(env, "AWS_REGION")?, keys })
    }).transpose()?;
    let proxy: HashMap<String, String> = ["HTTPS_PROXY", "https_proxy", "NO_PROXY", "no_proxy"].iter().filter_map(|n| Some(((*n).to_owned(), env.get(*n)?.clone()))).collect();
    for name in ["HTTPS_PROXY", "https_proxy"] {
        check_proxy(name, proxy.get(name).map_or("", String::as_str))?;
    }
    let broker = env.get("BROKER_REPORTER_FUNCTION_NAME").filter(|b| !b.is_empty()).cloned();
    if broker.is_some() && (lambda.is_none() || github_api.is_none()) {
        return Err("BROKER_REPORTER_FUNCTION_NAME needs LAMBDA_BASE and GITHUB_API_BASE".into());
    }
    Ok(Outside {
        github_api, github_downloads: base("GITHUB_DOWNLOAD_BASE", false)?, sign_in, lambda, broker, read_token: env.get("GITHUB_APP_READ_TOKEN").filter(|t| !t.is_empty()).cloned(), proxy,
    })
}

/// Reads everything once. `log` gets the line that names the content the server starts with.
pub fn load_api_config(env: &Env, log: &dyn Fn(&str)) -> Result<Settings, String> {
    let outside = outside(env)?;
    let release_root = std::path::absolute(required(env, "CONTENT_ROOT")?).map_err(|_| "invalid environment variable CONTENT_ROOT")?;
    let state_dir = PathBuf::from(env.get("CONTENT_STATE_DIR").map_or("/var/lib/shrincs/content", String::as_str));
    let wanted = env.get("CONTENT_SYNC");
    if wanted.is_some_and(|s| s == "1") && outside.github_api.is_none() {
        return Err("CONTENT_SYNC=1 needs GITHUB_API_BASE".into());
    }
    let sync = wanted.is_none_or(|s| s != "0") && outside.github_api.is_some();
    // ADR 0031: only a newer synced checkout can supersede the packaged content.
    let boot = if sync { boot_content_root(&release_root, &state_dir) } else { Boot { root: release_root.clone(), source: "release", sha: release_info(&release_root).0, date: None } };
    log(&js::stringify(&json!({ "msg": "content.boot", "source": boot.source, "sha": boot.sha, "root": boot.root.to_string_lossy() })));
    let project = ProjectReader::new(env);
    let mut config = project.read(&boot.root)?;
    if let Some(n) = number(env, "JOB_QUOTA_PER_DAY", |n| n.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&n))? {
        config.job_quota_per_day = n as i64;
    }
    config.admin_http_controls = env.get("ADMIN_HTTP_CONTROLS").is_some_and(|v| v == "1");
    config.minisign_keys = read_keyring(&boot.root)?;
    let db_path = env.get("DB_PATH").or(env.get("DATABASE_PATH")).map_or_else(|| boot.root.join("api/data/api.sqlite"), PathBuf::from);
    // Port 0 requests an ephemeral bind. Only validate the effective alias.
    let port = match port(env, "API_PORT")? { Some(p) => p, None => port(env, "PORT")?.unwrap_or(8080) };
    let content_sync = if sync {
        Some(SyncSettings {
            state_dir, boot: boot.clone(),
            validate: Arc::new(move |root| { project.read(root)?; read_keyring(root).map(drop) }),
            min_gap: Duration::try_from_secs_f64(seconds(env, "CONTENT_SYNC_MIN_GAP_SECONDS")?.unwrap_or(300.0).max(0.0)).map_err(|_| "invalid environment variable CONTENT_SYNC_MIN_GAP_SECONDS")?,
            interval_seconds: seconds(env, "CONTENT_SYNC_INTERVAL_SECONDS")?,
        })
    } else { None };
    let auto_review = match auto_review_enabled(&|k| env.get(k).cloned()) {
        None => None,
        Some(r) => {
            if outside.lambda.is_none() {
                return Err("AUTO_REVIEW_FUNCTION_NAME needs LAMBDA_BASE".into());
            }
            let max = number(env, "AUTO_REVIEW_MAX_IN_FLIGHT", |n| (1.0..=9_007_199_254_740_991.0).contains(&n))?;
            Some(AutoReview { function: r.function_name, model: r.model, max_in_flight: max.map_or(r.max_in_flight, f64::floor) })
        }
    };
    let issue_filer = env.get("ISSUE_FILER").map(String::as_str);
    let issue_filer_absence = if issue_filer_enabled(issue_filer, outside.broker.as_deref()).is_some() { None } else if issue_filer == Some("0") { Some("disabled") } else { Some("unconfigured") };
    Ok(Settings {
        secrets: ApiSecrets { internal_hmac_key: required(env, "INTERNAL_HMAC_KEY")?, address_hash_key: required(env, "ADDRESS_HASH_KEY")?, bot_request_key: required(env, "BOT_REQUEST_KEY")? },
        config, db_path, port, repo_root: boot.root.clone(), boot, content_sync, auto_review, issue_filer_absence, outside,
        // TypeScript listens on 0.0.0.0. This is an experiment: another address has to be asked for.
        hostname: env.get("HOST").cloned().unwrap_or_else(|| "127.0.0.1".into()),
        export_dir: env.get("EXPORT_DIR").filter(|d| !d.is_empty()).map(PathBuf::from),
        fixed_now: env.get("FIXED_NOW").map(|s| js::parse_date(s).ok_or("invalid environment variable FIXED_NOW")).transpose()?,
        snapshots_aside: env.get("READ_WORKERS").is_none_or(|v| v != "0"),
        max_connections: number(env, "MAX_CONNECTIONS", |n| n.fract() == 0.0 && (1.0..=100_000.0).contains(&n))?.map_or(800, |n| n as usize),
    })
}
