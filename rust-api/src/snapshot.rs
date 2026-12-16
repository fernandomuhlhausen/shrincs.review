//! The public snapshot (REQ-604, REQ-612, REQ-1303), the content-addressed export, the rebuild from the audit log (REQ-614), the
//! intake page (REQ-1211), the protocol and the status. Mirrors api/src/snapshot.ts.
use crate::{
    audit::{AuditRow, all_audit, audit_tail, verify_chain}, autoreview::{all_designations, replay_auto_review},
    checker::{follow_ups::{DerivedLead, derive_follow_ups, follow_up_views}, minisign::{MinisignKey, effective_keyring, minisign_verify_keyring, protocol_date}, model::RepoContent},
    context::Ctx, controls::{mode, pauses}, db::{Args, FromRow, bind, number}, graveyard_mission::{MISALIGNMENT_SUFFIX, replay_graveyard_mission_audit, restore_misalignment_task},
    guardrail::guardrail_stats, implementers::{FOCUS_SUFFIX, QUESTION_OP, QUESTION_SUFFIX, SECOND_LOOK_SUFFIX, restore_ask_task, restore_second_look, snapshot_section}, js::{self, Utf8}, leases::{LeaseRow, lease_fields},
    ledger_reads::read_ledger_entries, people::{PersonRow, public_person}, questions::{QUEUE_OP, REVIEW_OP, question_views},
    replenish::{DIGEST_SUFFIX, SOURCING_CLOSE_REASONS, SOURCING_SUFFIX, restore_digest_task, restore_sourcing_task}, research::read_research_board, task_catalog::read_task_summaries,
    tasks::{ANSWER_REVERTED, ANSWERED_RETIRED, ESCALATION_SUFFIX, FOLLOW_UP_RESTORED, ROUND_SUPERSEDED, bump_counter, closed_escalations, import_repo, repair_task_counters, require_final_auto_review},
    throughput::preload_earned_activity, util::{DAY, Error, Object, Res, iso, parse_id_number, parse_json, sha256}, window::{replay_placement, replay_window, window_status},
};
use parking_lot::Mutex;
use regex::Regex;
use rusqlite::{params, types::Value as Sql};
use serde_json::{Value, json};
use std::{collections::HashMap, fs, path::Path, sync::{Arc, LazyLock, Weak}};

/// The key ID of a signature that verifies.
fn verifies(ctx: &Ctx, bytes: &[u8], signature: &str) -> Option<String> {
    let keys = effective_keyring(ctx.config.minisign_keys.clone(), ctx.config.minisign_pubkey.as_deref());
    minisign_verify_keyring(bytes, signature, &keys, protocol_date(&String::from_utf8_lossy(bytes)).as_deref()).ok()
}

/// The `Version: X.Y.Z` header of a protocol text, or None.
pub fn protocol_text_version(text: &str) -> Option<String> {
    static VERSION: LazyLock<Arc<js::Regex>> = LazyLock::new(|| js::regex(r"^Version:\s*(\d+\.\d+\.\d+)\s*$", "m").unwrap());
    let head = text.split('\n').take(12).collect::<Vec<_>>().join("\n");
    VERSION.find(&head).map(|m| head[m.group(1).unwrap()].to_owned())
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ProtocolInfo {
    pub version: String,
    pub text: String,
    pub sha256: String,
    pub minisign_signature: Option<String>,
    pub minisign_key_id: Option<String>,
    pub url: String,
}

/// A protocol version's text, hash and minisign signature. The signature is returned only when it verifies against
/// these exact bytes with the configured key (so a signature left over from an earlier text is never served as this
/// version's). A signature may sit beside the file or in the per-release copy `versions/protocol-v<v>.txt.minisig`.
///
/// The version is the one the served text names in its header, never only the configured one: content sync (ADR 0031)
/// moves `protocol/protocol.txt` to a new release while `config.protocol_version` keeps its boot value until the API
/// restarts (issues 855, 908). A named version is served from its own copy in `protocol/versions/`, and from
/// `protocol/protocol.txt` only when that file's header names it. A text without a parsable header falls back to the
/// configured version.
pub fn protocol_info(ctx: &Ctx, version: &str) -> Res<Option<ProtocolInfo>> {
    if version.is_empty() || !version.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') {
        return Ok(None);
    }
    const CURRENT: &str = "protocol/protocol.txt";
    let latest = version == "latest";
    let own = [format!("protocol/versions/protocol-v{version}.txt"), format!("protocol/versions/{version}/protocol.txt")];
    let root = Path::new(&*ctx.repo_root);
    for rel in own.iter().filter(|_| !latest).map(String::as_str).chain([CURRENT]) {
        let path = root.join(rel);
        if !path.exists() {
            continue;
        }
        let bytes = read(&path)?;
        let text = js::from_utf8(&bytes).into_owned();
        let named = protocol_text_version(&text);
        let v = if latest { named.clone().unwrap_or_else(|| ctx.config.protocol_version.clone()) } else { version.to_owned() };
        // Never serve another release's text under this version's name.
        if named.as_ref().is_some_and(|n| *n != v) || (named.is_none() && rel == CURRENT && v != ctx.config.protocol_version) {
            continue;
        }
        let mut signed = None;
        for file in [root.join(format!("{rel}.minisig")), root.join(format!("protocol/versions/protocol-v{v}.txt.minisig"))] {
            if signed.is_none() && file.exists() {
                let signature = String::from_utf8_lossy(&read(&file)?).into_owned();
                signed = verifies(ctx, &bytes, &signature).map(|key| (signature, key));
            }
        }
        let (minisign_signature, minisign_key_id) = signed.unzip();
        let url = format!("https://github.com/{}/blob/protocol-v{v}/protocol/protocol.txt", ctx.config.content_repo);
        return Ok(Some(ProtocolInfo { version: v, sha256: sha256(&text), text, minisign_signature, minisign_key_id, url }));
    }
    Ok(None)
}

fn read(path: &Path) -> Res<Vec<u8>> {
    fs::read(path).map_err(|e| crate::util::Error::Internal(format!("{}: {e}", path.display())))
}

/// What the last scan read, and what it found.
struct SignedVersion {
    repo_root: Arc<str>,
    repo: Option<Weak<RepoContent>>,
    keys: Vec<MinisignKey>,
    pubkey: Option<String>,
    version: Option<String>,
}

#[derive(Default)]
struct SignedVersionMemo(Mutex<Option<SignedVersion>>);

/// Highest released version whose `versions/protocol-v<v>.txt.minisig` verifies against its own file, or None.
/// /status and MCP call this on every request; the directory scan and minisign checks only rerun when the content
/// checkout (repo_root or the imported repo) or the configured keyring changes.
pub fn last_signed_protocol_version(ctx: &Ctx) -> Res<Option<String>> {
    let memo = ctx.app.state.get(SignedVersionMemo::default);
    let repo = ctx.repo.as_ref().map(Arc::downgrade);
    let same_repo = |known: &Option<Weak<RepoContent>>| match (known, &repo) { (Some(a), Some(b)) => a.ptr_eq(b), (None, None) => true, _ => false };
    if let Some(m) = memo.0.lock().as_ref()
        && m.repo_root == ctx.repo_root && same_repo(&m.repo) && m.keys == ctx.config.minisign_keys && m.pubkey == ctx.config.minisign_pubkey
    {
        return Ok(m.version.clone());
    }
    let version = scan_signed_protocol_version(ctx)?;
    *memo.0.lock() = Some(SignedVersion {
        repo_root: ctx.repo_root.clone(), repo, keys: ctx.config.minisign_keys.clone(), pubkey: ctx.config.minisign_pubkey.clone(), version: version.clone(),
    });
    Ok(version)
}

fn scan_signed_protocol_version(ctx: &Ctx) -> Res<Option<String>> {
    static SIGNATURE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(protocol-v([0-9]+)\.([0-9]+)\.([0-9]+)\.txt)\.minisig$").unwrap());
    let dir = Path::new(&*ctx.repo_root).join("protocol/versions");
    let mut signed: Vec<[f64; 3]> = vec![];
    for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(m) = SIGNATURE.captures(&name) else { continue };
        let file = dir.join(&m[1]);
        if file.exists() && verifies(ctx, &read(&file)?, &String::from_utf8_lossy(&read(&entry.path())?)).is_some() {
            signed.push([2, 3, 4].map(|i| js::to_number(&m[i])));
        }
    }
    signed.sort_by(|a, b| b.partial_cmp(a).unwrap());
    Ok(signed.first().map(|v| v.map(js::number_text).join(".")))
}

pub fn status_object(ctx: &Ctx) -> Res<Value> {
    let now = ctx.now_iso();
    let m = mode(ctx)?;
    let proto = protocol_info(ctx, "latest")?;
    let mut out = Object::new();
    // Active task window (ADR 0041): how many windowed tasks are on offer, active and waiting. No key while it is off.
    if let Some(window) = window_status(ctx)? {
        out.insert("task_window".into(), window);
    }
    // A key that the policy does not have is left out.
    let policy = |keys: &[(&str, &[&str])]| -> Value { keys.iter().filter_map(|(k, path)| Some(((*k).to_owned(), ctx.policy.at(path)?.clone()))).collect::<Object>().into() };
    let mut limits = policy(&[("tiers", &["tiers", "tiers"]), ("rates", &["rates"])]);
    limits["leases"] = policy(&[
        ("ttl_hours", &["leases", "ttl_hours"]), ("max_extensions", &["leases", "max_extensions"]), ("grace_minutes", &["leases", "grace_minutes"]), ("hoarding", &["leases", "hoarding"]),
    ]);
    let (version, url) = proto.as_ref().map_or((ctx.config.protocol_version.as_str(), ""), |p| (p.version.as_str(), p.url.as_str()));
    let rest = json!({
        "generated_at": now,
        "components": [
            { "name": "task-api", "state": match m.as_str() { "normal" => "ok", "paused" => "paused", _ => "degraded" } },
            { "name": "leasing", "state": match m.as_str() { "paused" => "paused", "degraded-no-leases" => "degraded", _ => "ok" } },
        ],
        "mode": m,
        "pauses": pauses(ctx)?,
        "protocol": {
            "version": version, "sha256": proto.as_ref().map_or("", |p| &p.sha256), "minisign_pubkey": ctx.config.minisign_pubkey, "url": url,
            "minisign_signed": proto.as_ref().is_some_and(|p| p.minisign_signature.as_ref().is_some_and(|s| !s.is_empty())),
            "minisign_key_id": proto.as_ref().and_then(|p| p.minisign_key_id.as_ref()), "last_signed_version": last_signed_protocol_version(ctx)?,
        },
        "limits": limits,
        "budget": { "github_api": {}, "llm_month_usd": 0, "llm_cap_usd": 1000, "job_hours_today": 0, "job_hours_cap": 40 },
        "repo": { "size_mb": null, "commits_per_day": null, "open_prs": ctx.db.count("SELECT COUNT(*) AS n FROM prs WHERE state = 'open'", [])? },
        "incidents": [],
    });
    if let Value::Object(rest) = rest {
        out.extend(rest);
    }
    Ok(out.into())
}

/// The follow-ups of one content. Only its records decide them, so they are derived once and not for each snapshot.
struct FollowUps(Vec<DerivedLead>);

fn follow_ups(repo: &RepoContent) -> Arc<FollowUps> {
    repo.memo.get(|| FollowUps(derive_follow_ups(repo)))
}

/// The follow-ups enveloped, or only those that `target` carries or that aim at it. `boundary`: None draws one, when there is content.
pub fn follow_up_items(ctx: &Ctx, boundary: Option<&str>, target: Option<&str>) -> Vec<Value> {
    project_follow_ups(ctx, boundary, 0, usize::MAX, target)
}

/// One opt-in page of derived follow-ups: envelopes are built for its rows only.
pub fn follow_up_items_page(ctx: &Ctx, offset: usize, limit: usize, target: Option<&str>) -> Vec<Value> {
    project_follow_ups(ctx, None, offset, limit, target)
}

fn project_follow_ups(ctx: &Ctx, boundary: Option<&str>, offset: usize, limit: usize, target: Option<&str>) -> Vec<Value> {
    let Some(repo) = &ctx.repo else { return vec![] };
    let all = follow_ups(repo);
    let leads = all.0.iter().filter(|l| target.is_none_or(|t| l.source == t || l.targets.iter().any(|x| x == t)));
    follow_up_views(ctx, leads.skip(offset).take(limit), boundary)
}

// ---- leases ----------------------------------------------------------------------------------------------------------------

/// Which leases `read_leases` gives.
#[derive(Clone, Copy)]
pub enum LeaseSelection<'a> {
    Active,
    /// Active ones, and those that expired or were released since.
    GraceSince(&'a str),
    /// Active ones, and those that ended since.
    RecentSince(&'a str),
    Id(&'a str),
    All,
}

struct PublicLease {
    lease: LeaseRow,
    login: Option<String>,
}
impl FromRow for PublicLease {
    fn from_row(r: &crate::db::Row) -> rusqlite::Result<PublicLease> {
        Ok(PublicLease {
            lease: LeaseRow {
                id: r.get(0)?, task: r.get(1)?, slot: r.get(2)?, holder: r.get(3)?, kind: r.get(4)?, agent: r.get(5)?, issued_at: r.get(6)?, last_heartbeat_at: r.get(7)?,
                expires_at: r.get(8)?, hard_deadline: r.get(9)?, extensions_used: r.get(10)?, points_locked: r.get(11)?, state: r.get(12)?, release_reason: r.get(13)?,
                public_reason: r.get(14)?, ..Default::default()
            },
            login: r.get(15)?,
        })
    }
}

/// The public projection of leases, in order of their ID, with their reserved IDs, submissions and notes. The detail (`Id`) has
/// an empty list of notes: it does not read them.
pub fn read_leases(ctx: &Ctx, selection: LeaseSelection) -> Res<Vec<Value>> {
    let (filter, bound) = match selection {
        LeaseSelection::Active => ("l.state = 'active' AND ?1 IS NULL", None),
        LeaseSelection::GraceSince(at) => ("l.state = 'active' OR (l.state IN ('expired','released') AND l.ended_at >= ?1)", Some(at)),
        LeaseSelection::RecentSince(at) => ("l.state = 'active' OR l.ended_at >= ?1", Some(at)),
        LeaseSelection::Id(id) => ("l.id = ?1", Some(id)),
        LeaseSelection::All => ("?1 IS NULL", None),
    };
    let rows = ctx.db.all::<PublicLease>(&format!(
        "SELECT l.id, l.task, l.slot, l.holder, l.kind, l.agent, l.issued_at, l.last_heartbeat_at, l.expires_at, l.hard_deadline, l.extensions_used, l.points_locked, l.state, l.release_reason,
    l.public_reason, p.login FROM leases l LEFT JOIN people p ON p.id = l.holder
    WHERE {filter} ORDER BY l.id"), [bound])?;
    if rows.is_empty() {
        return Ok(vec![]);
    }
    // Submissions can tie on (lease, at). The three forms of the condition are the ones TypeScript uses, so that SQLite chooses
    // the same plan and gives them in the same order.
    let mut a = Args::default();
    let selected = match selection {
        LeaseSelection::Id(id) => format!("lease = {}", a.put(id.to_owned())),
        LeaseSelection::All => "lease IS NOT NULL".to_owned(),
        _ => format!("lease IN (SELECT value FROM json_each({}))", a.put(js::stringify(&json!(rows.iter().map(|r| &r.lease.id).collect::<Vec<_>>())))),
    };
    let p = crate::db::params_from_iter(a.into_inner());
    let mut ids: HashMap<String, Vec<String>> = HashMap::new();
    for (lease, id) in ctx.db.all::<(String, String)>(&format!("SELECT lease, id FROM lease_ids WHERE {selected} ORDER BY lease, id"), p.clone())? {
        ids.entry(lease).or_default().push(id);
    }
    let mut submissions: HashMap<String, Vec<String>> = HashMap::new();
    for (lease, url) in ctx.db.all::<(String, String)>(&format!("SELECT lease, pr_url FROM submissions WHERE {selected} ORDER BY lease, at"), p.clone())? {
        submissions.entry(lease).or_default().push(url);
    }
    let mut notes: HashMap<String, Vec<Value>> = HashMap::new();
    if !matches!(selection, LeaseSelection::Id(_)) {
        for (lease, kind, at, content) in ctx.db.all::<(String, String, String, String)>(&format!("SELECT lease, type, at, content FROM notes WHERE {selected} ORDER BY lease, seq"), p)? {
            notes.entry(lease).or_default().push(json!({ "type": kind, "at": at, "content": content }));
        }
    }
    Ok(rows.into_iter().map(|PublicLease { lease: l, login }| {
        let of = |m: &HashMap<String, Vec<String>>| m.get(&l.id).cloned().unwrap_or_default();
        let mut out = lease_fields(&l, &login.unwrap_or_default(), &of(&ids), &of(&submissions));
        out.insert("notes".into(), notes.remove(&l.id).unwrap_or_default().into());
        if let Some(reason) = l.public_reason.filter(|r| !r.is_empty()) {
            out.insert("public_reason".into(), reason.into());
        }
        out.into()
    }).collect())
}

// ---- the snapshot ----------------------------------------------------------------------------------------------------------

/// Positive projection: body, redaction and future private columns must not reach the export.
pub fn intake_items(ctx: &Ctx) -> Res<Vec<Value>> {
    ctx.db.all(
        "SELECT id, pr, pr_url, title, claim, finding_type, claimed_severity,
    author, author_login, received_at, state FROM intake
    WHERE state IN ('intake','intake-rejected','withdrawn','redacted') ORDER BY id", [])
}

/// `{ status, tasks, leases, audit, ledger, people, intake }`. `history`: how many audit entries; None for the export, which has
/// the full history and reads the audit log itself, while HTTP bounds both leases and audit.
fn segments(ctx: &Ctx, history: Option<i64>, all_tasks: bool) -> Res<Object> {
    preload_earned_activity(ctx)?;
    // Projecting a profile can audit a throughput grant or expiry. Include it in this same audit head.
    let people = ctx.db.all::<PersonRow>("SELECT * FROM people ORDER BY id", [])?.iter().map(|p| public_person(ctx, p)).collect::<Res<Vec<_>>>()?;
    let week_ago = iso(ctx.now() - 7 * DAY);
    let mut out = Object::new();
    out.insert("status".into(), status_object(ctx)?);
    out.insert("tasks".into(), read_task_summaries(ctx, all_tasks)?.into());
    out.insert("leases".into(), read_leases(ctx, if history.is_none() { LeaseSelection::All } else { LeaseSelection::RecentSince(&week_ago) })?.into());
    let audit = match history { None | Some(0) => vec![], Some(n) => audit_tail(&ctx.db, n)? };
    out.insert("audit".into(), audit.iter().map(AuditRow::to_json).collect());
    out.insert("ledger".into(), read_ledger_entries(ctx, None)?.into());
    out.insert("people".into(), people.into());
    out.insert("intake".into(), intake_items(ctx)?.into());
    Ok(out)
}

/// How many ledger entries the segments hold, and the number of the last one.
fn ledger_watermark(segments: &Object) -> (Value, Value) {
    let ledger = segments.get("ledger").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    (ledger.len().into(), ledger.last().map_or(Value::Null, |e| e["seq"].clone()))
}

/// `buildSnapshot(ctx, auditTailSize, { allTasks })`. One instant for status, lease cutoffs and time-dependent public profiles.
/// `audit_tail_size` is 500 by default.
pub fn build_snapshot(source: &Ctx, audit_tail_size: i64, all_tasks: bool) -> Res<Value> {
    let ctx = &source.at_one_instant();
    let mut out = Object::new();
    out.insert("schema".into(), "shrincs-api-snapshot/1".into());
    out.insert("generated_at".into(), ctx.now_iso().into());
    let segments = segments(ctx, Some(audit_tail_size), all_tasks)?;
    let (count, max_seq) = ledger_watermark(&segments);
    out.insert("ledger_entry_count".into(), count);
    out.insert("ledger_max_seq".into(), max_seq);
    out.extend(segments);
    let runs = ctx.db.all::<String>("SELECT data FROM orchestrator_runs ORDER BY at", [])?;
    let runs = runs.iter().map(|r| js::parse(r).ok_or_else(|| Error::Internal("orchestrator_runs: data is not JSON".into()))).collect::<Res<Vec<_>>>()?;
    let mut put = |k: &str, v: Value| drop(out.insert(k.to_owned(), v));
    put("orchestrator_runs", runs.into());
    put("follow_ups", follow_up_items(ctx, None, None).into());
    put("escalations_closed", closed_escalations(ctx)?.into_iter().map(|(finding, round)| json!({ "finding": finding, "round": round })).collect());
    put("require_final_auto_review", require_final_auto_review(ctx).into());
    put("implementer", snapshot_section(ctx)?);
    put("designations", all_designations(ctx)?.into());
    put("questions", question_views(ctx, None, None)?.into());
    put("research", read_research_board(ctx, None)?);
    put("guardrails", guardrail_stats(ctx)?);
    Ok(out.into())
}

// ---- the export --------------------------------------------------------------------------------------------------------------

/// Write data/api-manifest.json and content-addressed segments (REQ-612, REQ-1303). `segment_size` is 1000 by default.
/// Returns `{ manifest, files }`.
pub fn export_data(ctx: &Ctx, dir: &Path, segment_size: usize) -> Res<Value> {
    let io = |e: std::io::Error| Error::Internal(format!("export: {e}"));
    fs::create_dir_all(dir.join("api")).map_err(io)?;
    // Keep the audit head and every segment on one database revision. The files are written after the transaction.
    let (mut snap, audit, follow_ups, questions) = ctx.db.tx(|| {
        let view = &ctx.at_one_instant();
        let snap = segments(view, None, true)?;
        Ok((snap, all_audit(&ctx.db)?, follow_up_items(view, None, None), question_views(view, None, None)?))
    })?;
    // On a reader, `tx` is no transaction of its own: the request is one. Open during the files, it would keep the log from being emptied.
    ctx.db.end_snapshot();
    let (ledger_count, ledger_max_seq) = ledger_watermark(&snap);
    let mut files: Vec<Value> = vec![];
    let mut put = |kind: &str, value: &Value, seqs: Option<(i64, i64)>| -> Res {
        let text = js::stringify(value) + "\n";
        let h = sha256(&text);
        let path = format!("api/{kind}-{h}.json");
        if !dir.join(&path).exists() {
            fs::write(dir.join(&path), text.utf8()).map_err(io)?;
        }
        let mut file = json!({ "kind": kind, "path": path, "sha256": h, "bytes": js::byte_len(&text) });
        if let Some((first, last)) = seqs {
            file["first_seq"] = first.into();
            file["last_seq"] = last.into();
        }
        files.push(file);
        Ok(())
    };
    for seg in audit.chunks(segment_size.max(1)) {
        put("audit", &seg.iter().map(AuditRow::to_json).collect(), Some((seg[0].seq, seg[seg.len() - 1].seq)))?;
    }
    let mut part = |k: &str| snap.shift_remove(k).unwrap_or_default();
    let status = part("status");
    for kind in ["ledger", "leases", "tasks", "people", "intake"] {
        put(kind, &part(kind), None)?;
    }
    put("follow-ups", &follow_ups.into(), None)?;
    put("questions", &questions.into(), None)?;
    put("status", &status, None)?;
    let chain = verify_chain(&audit);
    let manifest = json!({
        "schema": "shrincs-api-manifest/1", "generated_at": status["generated_at"], "ledger_entry_count": ledger_count, "ledger_max_seq": ledger_max_seq, "audit_head": chain.head, "audit_entries": audit.len(), "chain_ok": chain.ok, "files": files,
    });
    let path = dir.join("api-manifest.json");
    fs::write(&path, (js::stringify_indented(&manifest, 2) + "\n").utf8()).map_err(io)?;
    Ok(json!({ "manifest": path.to_string_lossy(), "files": files }))
}

// ---- rebuild (REQ-614) -------------------------------------------------------------------------------------------------------

/// The data of an audit entry, as the statements of the rebuild bind it.
struct Data<'a>(&'a Object);

impl Data<'_> {
    fn get(&self, k: &str) -> Option<&Value> {
        self.0.get(k).filter(|v| !v.is_null())
    }
    /// `s(k)`: `String(d[k])`, or null.
    fn text(&self, k: &str) -> Option<String> {
        self.get(k).map(|v| js::string_of(Some(v)))
    }
    fn truthy(&self, k: &str) -> bool {
        js::truthy(self.0.get(k))
    }
    /// `Number(d[k])`.
    fn number(&self, k: &str) -> Res<Sql> {
        finite(js::number_of(self.0.get(k)))
    }
    /// `Number(d[k] ?? fallback)`.
    fn number_or(&self, k: &str, fallback: f64) -> Res<Sql> {
        finite(self.get(k).map_or(fallback, |v| js::number_of(Some(v))))
    }
    /// `Number(d[k])`, or null.
    fn number_or_null(&self, k: &str) -> Res<Sql> {
        self.get(k).map_or(Ok(Sql::Null), |v| finite(js::number_of(Some(v))))
    }
    /// `JSON.stringify(d[k] ?? fallback)`.
    fn json_or(&self, k: &str, fallback: Value) -> String {
        js::stringify(self.get(k).unwrap_or(&fallback))
    }
    fn list(&self, k: &str) -> &[Value] {
        self.get(k).and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }
}

/// A NaN cannot be bound.
fn finite(n: f64) -> Res<Sql> {
    if n.is_finite() { Ok(number(n)) } else { Err(Error::Internal("SQLite bind parameter must be a finite number".into())) }
}

/// The number after the first letter of `u123`.
fn after_letter(s: &str) -> f64 {
    js::to_number(s.get(1..).unwrap_or(""))
}

/// Rebuild a fresh database from the repository (task definitions) and the audit export: leases with their checkpointed
/// expiry, reserved IDs, submissions, notes, ledger, people's tiers and profiles. Returns the number of entries replayed.
pub fn rebuild_from_audit(ctx: &Ctx, entries: &[AuditRow]) -> Res<usize> {
    if let Some(bad) = verify_chain(entries).bad_seq {
        return Err(Error::Internal(format!("audit chain broken at seq {bad}")));
    }
    // No settlement here: the replay below restores every ledger entry with its original seq, and settling first
    // would post entries of its own under those seqs. The next import settles and finds nothing to add.
    quietly(ctx, || import_repo(ctx, "rebuild", "system:rebuild", None, false))?;
    let ctx = &ctx.current();
    let mut replayed = 0;
    ctx.db.tx(|| {
        for row in entries {
            replayed += usize::from(replay_entry(ctx, row)?);
        }
        // Counters: never re-issue an ID that appears anywhere in the replayed state.
        for table in ["leases", "lease_ids", "tasks"] {
            for id in ctx.db.all::<String>(&format!("SELECT id FROM {table}"), [])? {
                // A generated task's ID moves the generated counter, not TASK.
                if let Some(n) = parse_id_number(&id) {
                    bump_counter(ctx, id.split('-').next().unwrap_or(""), n)?;
                }
            }
        }
        // The replayed IDs can leave the `TASK` counter past the generated-range floor: put it back in range (issue 3363).
        repair_task_counters(ctx)
    })?;
    Ok(replayed)
}

/// Runs `f` without new audit entries: the entry itself is being replayed.
fn quietly<T>(ctx: &Ctx, f: impl FnOnce() -> Res<T>) -> Res<T> {
    ctx.db.suppressed.set(true);
    let out = f();
    ctx.db.suppressed.set(false);
    out
}

/// Stores one entry and repeats its effect. False when it has none.
fn replay_entry(ctx: &Ctx, row: &AuditRow) -> Res<bool> {
    let db = &ctx.db;
    db.run(
        "INSERT INTO audit (seq, at, actor, op, object, prior_state, new_state, reason, request_id, data, prev_hash, hash)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        params![row.seq, row.at, row.actor, row.op, row.object, row.prior_state, row.new_state, row.reason, row.request_id, row.data, row.prev_hash, row.hash],
    )?;
    let e = &row.entry();
    let none = Object::new();
    let data = e.data.as_object().unwrap_or(&none);
    let d = Data(data);
    let reason = e.reason.as_deref();
    match e.op.as_str() {
        "task.synthesize" => {
            let subject = d.text("subject").unwrap_or_default();
            let is = |suffix: &str| subject.ends_with(suffix);
            if is(SECOND_LOOK_SUFFIX) {
                quietly(ctx, || restore_second_look(ctx, &e.object, data))?;
            }
            if is(FOCUS_SUFFIX) || is(QUESTION_SUFFIX) {
                quietly(ctx, || restore_ask_task(ctx, &e.object, data))?;
            }
            // Question sourcing (ADR 0040): the task and its text come from this entry.
            if is(SOURCING_SUFFIX) {
                quietly(ctx, || restore_sourcing_task(ctx, &e.object, data))?;
            }
            if is(DIGEST_SUFFIX) {
                quietly(ctx, || restore_digest_task(ctx, &e.object, data))?;
            }
            if is(MISALIGNMENT_SUFFIX) {
                quietly(ctx, || restore_misalignment_task(ctx, &e.object, data))?;
            }
            if d.truthy("available_at") {
                db.run("UPDATE tasks SET available_at = ? WHERE id = ?", params![d.text("available_at"), e.object])?;
            }
            // Active task window (ADR 0041): backlog or active, as recorded.
            replay_placement(ctx, e)?;
        }
        // A created task is in the backlog when its entry says so, active otherwise. Entries with a reason are not creations
        // (the 2026-12-13 ID-collision repair).
        "task.import" => return Ok(reason.is_none_or(str::is_empty) && replay_placement(ctx, e)?),
        // A task ID collision moved a generated task (task.reid) or some of its leases (lease.retask) to another ID.
        "task.reid" | "lease.retask" => {
            let leases: Vec<String> = d.list("leases").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect();
            if let Some(target) = d.text("to").filter(|t| !t.is_empty() && !leases.is_empty()) {
                for (table, key) in [("leases", "id"), ("notes", "lease")] {
                    let mut a = Args::default();
                    let sql = format!("UPDATE {table} SET task = {} WHERE {key} IN {}", a.put(target.clone()), a.list(leases.iter().cloned()));
                    db.run(&sql, a.params())?;
                }
            }
        }
        "lease.issue" => {
            let flag = |k: &str| data.get(k) == Some(&Value::Bool(true));
            let (issued, holder) = (d.text("issued_at"), d.number("holder")?);
            db.run(
                "INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, points_locked, state, last_checkpoint_at, exclusive, picked)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7, ?8, ?9, ?10, 'active', ?7, ?11, ?12)",
                params![
                    e.object, d.text("task"), d.number("slot")?, holder, d.text("kind"), d.json_or("agent", json!({})), issued, d.text("expires_at"), d.text("hard_deadline"),
                    d.number_or_null("points_locked")?, flag("exclusive"), flag("picked"),
                ],
            )?;
            for id in d.list("reserved_ids").iter().filter_map(Value::as_str) {
                db.run("INSERT INTO lease_ids (id, lease, prefix, person, at, preallocated) VALUES (?, ?, ?, ?, ?, 1)", params![id, e.object, id.split('-').next(), holder, e.at])?;
            }
        }
        "lease.checkpoint" => {
            db.run("UPDATE leases SET expires_at = ?, last_heartbeat_at = ?, hb_seq = ?, last_checkpoint_at = ? WHERE id = ?", params![d.text("expires_at"), d.text("last_heartbeat_at"), d.number_or("hb_seq", 0.0)?, e.at, e.object])?;
        }
        "lease.extend" => {
            db.run("UPDATE leases SET hard_deadline = ?, extensions_used = ?, ext_seq = ? WHERE id = ?", params![d.text("hard_deadline"), d.number("extensions_used")?, d.number_or("ext_seq", 0.0)?, e.object])?;
        }
        "lease.release" => drop(db.run("UPDATE leases SET state = 'released', release_reason = ?, ended_at = ? WHERE id = ?", params![d.text("release_reason"), d.text("ended_at"), e.object])?),
        "lease.expire" => drop(db.run("UPDATE leases SET state = 'expired', ended_at = ? WHERE id = ?", params![d.text("ended_at"), e.object])?),
        "lease.fulfill" => drop(db.run("UPDATE leases SET state = 'fulfilled', ended_at = COALESCE(ended_at, ?) WHERE id = ?", [&e.at, &e.object])?),
        "lease.revoke" => drop(db.run("UPDATE leases SET state = 'revoked', ended_at = ?, public_reason = ? WHERE id = ?", params![d.text("ended_at"), e.reason, e.object])?),
        "lease.reassign" => drop(db.run("UPDATE leases SET reassigned_at = ? WHERE id = ?", [&e.at, &e.object])?),
        "lease.submission" => {
            db.run(
                "INSERT INTO submissions (lease, pr, pr_url, claim_hash, receipt_time, closing, finding_id, at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?)
                ON CONFLICT(lease, pr) DO UPDATE SET claim_hash = excluded.claim_hash, receipt_time = excluded.receipt_time, closing = excluded.closing",
                params![e.object, d.number("pr")?, d.text("pr_url"), d.text("claim_hash"), d.text("receipt_time"), d.truthy("closing"), d.text("finding_id"), e.at],
            )?;
        }
        "lease.note" => {
            db.run(
                "INSERT INTO notes (seq, lease, task, author, type, content, flags, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                params![d.number("seq")?, e.object, d.text("task"), finite(after_letter(&e.actor))?, d.text("type"), d.text("content"), d.json_or("flags", json!([])), e.at],
            )?;
        }
        "id.reserve" => {
            for id in d.list("ids") {
                db.run("INSERT INTO lease_ids (id, lease, prefix, person, at) VALUES (?, ?, ?, ?, ?)", params![bind(Some(id))?, d.text("lease"), d.text("prefix"), d.number("person")?, e.at])?;
            }
        }
        "ledger.post" => {
            db.run(
                "INSERT INTO ledger (seq, person, centipoints, event, subject, policy_version, at, agent, reverses) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    d.number("seq")?, d.number("person")?, d.number("centipoints")?, d.text("event"), d.text("subject"), d.text("policy_version"), d.text("at"),
                    Some("agent").filter(|k| d.truthy(k)).map(|k| js::stringify(&data[k])), d.number_or_null("reverses")?,
                ],
            )?;
        }
        "person.tier" => {
            let id = finite(after_letter(&e.object))?;
            db.run(
                "INSERT INTO people (id, login, created_at, tier, tier_inputs, updated_at)
                VALUES (?, ?, '', ?, ?, ?)
                ON CONFLICT(id) DO UPDATE SET tier = excluded.tier, tier_inputs = excluded.tier_inputs",
                params![id, d.text("login").unwrap_or_default(), e.new_state.as_deref().unwrap_or("T0"), d.json_or("inputs", json!({})), e.at],
            )?;
            if d.truthy("login") {
                db.run("UPDATE people SET login = ? WHERE id = ?", params![d.text("login"), id])?;
            }
        }
        "implementer.accept" => {
            db.run("INSERT OR REPLACE INTO implementer_accepted (person, scope, at) VALUES (?, ?, ?)", params![finite(after_letter(&e.object))?, d.json_or("scope", json!([])), e.at])?;
        }
        // Questions to the swarm (ADR 0039) share the table; their IDs are ASK-.
        "implementer.context" | "implementer.addressed" | "implementer.second-look" | "implementer.focus" | "implementer.answer" | "implementer.verified-fixed" | QUESTION_OP => {
            db.run(
                "INSERT OR IGNORE INTO implementer_entries (id, kind, subject, author, version, supersedes, category, body, link, round_task, why, at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    e.object, d.text("kind"), d.text("subject"), d.number("author")?, d.number_or("version", 1.0)?, d.text("supersedes"), d.text("category"), d.text("body").unwrap_or_default(),
                    d.text("link"), d.text("round_task"), d.text("why"), e.at,
                ],
            )?;
            bump_counter(ctx, e.object.split('-').next().unwrap_or(""), parse_id_number(&e.object).unwrap_or(0))?;
        }
        // ADR 0041: the question waits in the review queue,
        QUEUE_OP => drop(db.run("INSERT OR IGNORE INTO question_reviews (question, decision, queued_at) VALUES (?, 'pending', ?)", [&e.object, &e.at])?),
        // until a maintainer approved or rejected it (the approved task comes from task.synthesize).
        REVIEW_OP => {
            db.run(
                "UPDATE question_reviews SET decision = ?, reason = ?, note = ?, by = ?, decided_at = ? WHERE question = ?",
                params![e.new_state.as_deref().unwrap_or("rejected"), d.text("reason"), d.text("note"), d.number_or_null("by")?, e.at, e.object],
            )?;
        }
        // Older entries also carried employers/funders/author ties; those are ignored (ADR 0019).
        "person.profile" => drop(db.run("UPDATE people SET capability = ? WHERE id = ?", params![d.json_or("capability", json!({})), finite(after_letter(&e.object))?])?),
        "person.cooldown" => drop(db.run("UPDATE people SET cooldown_until = ? WHERE id = ?", params![d.text("cooldown_until"), finite(after_letter(&e.object))?])?),
        "control.clear-lease-penalty" => {
            let id = after_letter(&e.object);
            if id.fract() == 0.0 && id > 0.0 {
                let since = d.text("since").unwrap_or_else(|| e.at.clone());
                db.run(
                    "INSERT INTO controls (scope, value, reason, by, at) VALUES (?, ?, ?, ?, ?)
                  ON CONFLICT(scope) DO UPDATE SET value = excluded.value, reason = excluded.reason, by = excluded.by, at = excluded.at",
                    params![format!("penalty-reset:{}", js::number_text(id)), js::stringify(&json!({ "since": since })), reason.unwrap_or(""), e.actor, e.at],
                )?;
                db.run("UPDATE people SET cooldown_until = NULL WHERE id = ?", [number(id)])?;
            }
        }
        "task.flag" => drop(db.run("UPDATE tasks SET flagged = 1 WHERE id = ?", [&e.object])?),
        // Only the moves that depend on lease history the rebuild's import cannot see (ADR 0037 amendment, dispatch-3): an
        // answered question retired, or reopened when its answer left main. The same holds for a question-sourcing task the
        // API closed (ADR 0040).
        "task.state" => match reason {
            // A review round retired when its finding moved to a later round (issue 1563). The rebuild's import gives generated
            // tasks new IDs, so the entry's ID alone may name another task here: the subject and round must match too. When the
            // import made no task for the old round, nothing is updated.
            Some(ROUND_SUPERSEDED) => {
                let subject = d.text("subject");
                let escalation = format!("{}{ESCALATION_SUFFIX}", subject.as_deref().unwrap_or("null"));
                db.run(
                    "UPDATE tasks SET base_state = ? WHERE id = ? AND synthetic = 1 AND kind = 'finding-review' AND subject IN (?, ?) AND subject_round = ?",
                    params![e.new_state, e.object, subject, escalation, d.number("prior_round")?],
                )?;
            }
            Some(FOLLOW_UP_RESTORED) => {
                if let Some(subject) = d.text("subject").filter(|s| !s.is_empty()) {
                    let backlog = data.get("backlog") == Some(&Value::Bool(true));
                    db.run("UPDATE tasks SET base_state = 'open', backlog = ? WHERE synthetic = 1 AND kind = 'lead-research' AND subject = ?", params![backlog, subject])?;
                }
            }
            Some(r) if r == ANSWERED_RETIRED || r == ANSWER_REVERTED || r == "misalignment-decided" || SOURCING_CLOSE_REASONS.contains(&r) => {
                db.run("UPDATE tasks SET base_state = ? WHERE id = ?", params![e.new_state, e.object])?;
            }
            _ => return Ok(false),
        },
        // Designations, confirmations and clears (ADR 0035); promotions, the first trim and flags cleared (ADR 0041).
        _ => return Ok(replay_auto_review(ctx, e)? || replay_window(ctx, e)? || replay_graveyard_mission_audit(ctx, e)?),
    }
    Ok(true)
}

// ---- intake HTML fallback (REQ-1211, REQ-579) --------------------------------------------------------------------------------

pub const INTAKE_CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'";

fn esc(s: &str) -> String {
    s.chars().fold(String::with_capacity(s.len()), |mut out, c| {
        match c { '&' => out.push_str("&amp;"), '<' => out.push_str("&lt;"), '>' => out.push_str("&gt;"), '"' => out.push_str("&quot;"), '\'' => out.push_str("&#39;"), c => out.push(c) }
        out
    })
}

/// Unreviewed text as it was written, escaped and in paragraphs.
fn plain_text(s: &str) -> String {
    static BLANK_LINES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:\r?\n[ \t]*){2,}").unwrap());
    static NEW_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\r?\n").unwrap());
    BLANK_LINES.split(s).map(js::trim).filter(|p| !p.is_empty()).map(|p| format!("<p>{}</p>", NEW_LINE.replace_all(&esc(p), "<br>\n"))).collect::<Vec<_>>().join("\n")
}

/// Link-preview tags matching the static site's layout (site/src/layouts/Base.astro): canonical, Open Graph, Twitter, icons.
fn share_meta(site_origin: &str, title: &str, description: &str, path: &str) -> String {
    let origin = site_origin.trim_end_matches('/');
    let (url, image, t, d) = (esc(&format!("{origin}{path}")), esc(&format!("{origin}/og.png")), esc(title), esc(description));
    let alt = "shrincs.review: Open security review of SHRINCS";
    [
        format!(r#"<link rel="canonical" href="{url}">"#),
        r#"<meta property="og:type" content="website">"#.into(),
        r#"<meta property="og:site_name" content="shrincs.review">"#.into(),
        format!(r#"<meta property="og:title" content="{t}">"#),
        format!(r#"<meta property="og:description" content="{d}">"#),
        format!(r#"<meta property="og:url" content="{url}">"#),
        format!(r#"<meta property="og:image" content="{image}">"#),
        r#"<meta property="og:image:type" content="image/png">"#.into(),
        r#"<meta property="og:image:width" content="1200">"#.into(),
        r#"<meta property="og:image:height" content="630">"#.into(),
        format!(r#"<meta property="og:image:alt" content="{alt}">"#),
        r#"<meta name="twitter:card" content="summary_large_image">"#.into(),
        format!(r#"<meta name="twitter:title" content="{t}">"#),
        format!(r#"<meta name="twitter:description" content="{d}">"#),
        format!(r#"<meta name="twitter:image" content="{image}">"#),
        format!(r#"<meta name="twitter:image:alt" content="{alt}">"#),
        r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#.into(),
        r#"<link rel="icon" href="/favicon-32.png" type="image/png" sizes="32x32">"#.into(),
        r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180">"#.into(),
    ].join("\n")
}

crate::row! {
    struct IntakeRow {
        id: String, pr_url: String, title: String, claim: String, body: String, finding_type: String, claimed_severity: String, author: i64, author_login: String,
        received_at: String, state: String, redaction: Option<String>,
    }
}

/// The status and the page of an intake item. Everything in it is contributor text, escaped.
pub fn render_intake(ctx: &Ctx, id: &str) -> Res<(u16, String)> {
    static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^FND-[0-9]{6,}$").unwrap());
    static PR_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^https://github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+/pull/[0-9]+$").unwrap());
    let row = if ID.is_match(id) { ctx.db.get::<IntakeRow>("SELECT * FROM intake WHERE id = ?", [id])? } else { None };
    let page = |title: &str, main: &str| format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark"><meta name="robots" content="noindex, nofollow"><title>{} · shrincs.review</title>
{}</head>
<body><header><a href="/">shrincs.review</a> · <a href="/findings">Findings</a></header><main>{main}</main>
<footer><p>Contributor content is untrusted data. Licensed MIT.</p></footer></body></html>"#,
        esc(title),
        share_meta(&ctx.config.site_origin, &format!("{title} · shrincs.review"), "Unmerged finding intake on shrincs.review, an open security review of SHRINCS. Not reviewed.", &format!("/findings/{}/", js::encode_uri_component(id))),
    );
    let Some(row) = row.filter(|r| r.state != "merged") else {
        return Ok((404, page("Not found", &format!("<h1>Not found</h1><p>No intake item {}. Merged findings are on the static site.</p>", esc(id)))));
    };
    if row.state == "redacted" {
        let r = Some(parse_json(row.redaction.as_deref())).filter(|r| !r.is_null() || row.redaction.as_deref() == Some("null")).unwrap_or_else(|| json!({ "category": "", "content_sha256": "", "reason": "" }));
        let field = |k: &str| r.get(k).and_then(Value::as_str).map(esc).ok_or_else(|| Error::Internal(format!("{}: redaction without {k}", row.id)));
        return Ok((200, page(&format!("{} (redacted)", row.id), &format!(
            "<h1>{}: redacted</h1><p>Category: {}</p><p>Content SHA-256: <code>{}</code></p><p>Reason: {}</p>", esc(&row.id), field("category")?, field("content_sha256")?, field("reason")?,
        ))));
    }
    let url = esc(&row.pr_url);
    let pr = if PR_URL.is_match(&row.pr_url) { format!(r#"<a href="{url}" rel="ugc nofollow noopener">{url}</a>"#) } else { format!("<code>{url}</code>") };
    let login = if row.author_login.is_empty() { format!("u{}", row.author) } else { row.author_login.clone() };
    let main = format!(
        r#"<article>
<p><strong>State:</strong> {} (unmerged pull request; not reviewed)</p>
<h1>[UNVERIFIED CLAIM] {}: {}</h1>
<dl><dt>Type</dt><dd>{}</dd><dt>Claimed severity</dt><dd>[UNVERIFIED CLAIM] claimed {}</dd>
<dt>Author</dt><dd><a href="/people/u{}">{}</a></dd><dt>Received</dt><dd>{}</dd>
<dt>Pull request</dt><dd>{pr}</dd></dl>
<section><h2>Claim</h2>{}</section>
<section><h2>Body</h2>{}</section></article>"#,
        esc(&row.state), esc(&row.id), esc(&row.title), esc(&row.finding_type), esc(&row.claimed_severity), row.author, esc(&login), esc(&row.received_at), plain_text(&row.claim),
        plain_text(&row.body),
    );
    Ok((200, page(&format!("[UNVERIFIED CLAIM] {}", row.id), &main)))
}
