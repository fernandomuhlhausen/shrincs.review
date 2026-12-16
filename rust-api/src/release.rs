//! The release version of the API host, for bug reports and the live status. Mirrors api/src/release.ts.
use crate::js;
use regex::Regex;
use serde_json::Value;
use std::{env, fs, path::{Path, PathBuf}, sync::{LazyLock, OnceLock}};

/// RELEASE_VERSION, then `version` in RELEASE_FILE (the systemd unit sets it), then `release.json` beside CONTENT_ROOT
/// (the release layout), else "dev". The files are read once.
pub fn release_version() -> String {
    static FROM_FILE: OnceLock<String> = OnceLock::new();
    let set = |name: &str| env::var(name).ok().filter(|v| !v.is_empty());
    if let Some(v) = set("RELEASE_VERSION").map(|v| js::trim(&v).to_owned()).filter(|v| !v.is_empty()) {
        return v;
    }
    FROM_FILE.get_or_init(|| {
        let beside_content = set("CONTENT_ROOT").and_then(|root| Some(std::path::absolute(root).ok()?.parent()?.join("release.json")));
        set("RELEASE_FILE").map(PathBuf::from).into_iter().chain(beside_content).find_map(|f| version_in(&f)).unwrap_or_else(|| "dev".into())
    }).clone()
}

/// None when the file cannot be read or names no usable version.
fn version_in(file: &Path) -> Option<String> {
    static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$").unwrap());
    js::parse(&fs::read_to_string(file).ok()?)?.get("version").and_then(Value::as_str).filter(|v| VERSION.is_match(v)).map(str::to_owned)
}
