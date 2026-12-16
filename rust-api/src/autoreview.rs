//! Automatic AI review and designation (ADR 0035). The API owns the queue, the hard budget, the designation and its
//! effect; a Lambda makes the model call. Mirrors api/src/autoreview.ts.
//!
//! An import of main enqueues one job per object and content hash; the first import after enabling records the backlog
//! without queueing it (`backfill` queues that). A sweep dispatches: it reserves the per-item worst case against the day and
//! month caps, then invokes the Lambda asynchronously. The Lambda answers with a signed `auto-review.result` event
//! (`apply_result`): validate again, store the designation, settle the spend, audit, then settle the ledger and the tiers.
//!
//! Dispatch has no inline retry. An explicit transient refusal is eligible for the next sweep; a permanent
//! payload rejection fails without charging this attempt. ALERT auto-review-failed with kind "uncertain" means the Event
//! may have been accepted: leave it dispatched, count its reservation, and allow a late result until normal
//! expiry books the worst case. Only an operator can retry after expiry. This protects local accounting,
//! not exactly-once Lambda execution (asynchronous delivery can itself duplicate events).
//!
//! The runtime is `ctx.flags.auto_review`; None means off: nothing is queued, dispatched or invoked, and stored designations
//! keep their effect until a maintainer clears them. The Lambda client is an `Outbound` dependency, `autoReview.invoke`; there
//! is none yet (part 11).
use crate::{
    audit::{AuditEntry, AuditInput, append_audit},
    checker::{
        auto_review::{Designation, designation_effect, designation_requires_confirmation, has_unverified_execution_caveat, is_proof_related, parse_auto_review_output},
        derive::{DeriveContext, classify_reviews, current_round, derive_finding, derive_node_status}, envelope::envelope, model::{FindingBundle, RecordFile, Records, RepoContent},
        text::locale_cmp,
    },
    context::{CallError, Ctx}, db::{bind, number}, graveyard_mission::promoted_misalignment_designations, js, people::refresh_all_tiers, settle::settle_ledger,
    tasks::{derive_ctx_without_designations, memoized_reads}, util::{Error, MIN, Ms, Object, Res, invalid, iso, not_found, sha256},
};
use indexmap::IndexMap;
use parking_lot::Mutex;
use regex::Regex;
use rusqlite::{params, types::Value as Sql};
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, sync::{Arc, LazyLock}};

/// Owner decision 2026-12-13: $2,000 a day (raised from $500; $50 initially) and $30,000 a month so auto-review can
/// triage high PR volume without throttling on budget. `AUTO_REVIEW_LIMITS`: per item, per day, per month, in USD.
pub const PER_ITEM_USD: f64 = 2.0;
pub const PER_DAY_USD: f64 = 2000.0;
pub const PER_MONTH_USD: f64 = 30000.0;
/// Default in-flight cap matching Lambda reserved_concurrency so async invocations never pile up into 20-min timeouts.
pub const DEFAULT_MAX_IN_FLIGHT: i64 = 20;
/// The auto-reviewer's panel, cheapest first (owner decision 2026-12-14). The Lambda's AUTO_REVIEW_MODELS wins.
pub const DEFAULT_AUTO_REVIEW_MODEL: &str = "global.amazon.ergo-1.0,global.xai.grok-4.7,global.moonshotai.kimi-k3.1";
/// Max jobs dispatched per sweep (bounded by the in-flight backpressure).
const DISPATCH_PER_SWEEP: f64 = 15.0;
/// Max serialized async Lambda Event payload size (AWS hard cap is 256 KiB; leave headroom).
const MAX_LAMBDA_EVENT_BYTES: usize = 240_000;
/// A dispatched job with no result after this long is failed (the Lambda timeout is 10 minutes).
const DISPATCH_TIMEOUT: Ms = 20 * MIN;
/// µUSD per USD.
pub const M: f64 = 1_000_000.0;

crate::row! {
    pub struct DesignationRow {
        pub object: String,
        /// "finding" | "object"
        pub kind: String,
        pub job: String,
        pub content_hash: String,
        pub verdict: String,
        pub severity: Option<String>,
        pub confidence: f64,
        pub duplicate_of: Option<String>,
        pub citations: String,
        pub reasoning: String,
        pub model: String,
        pub cost_micros: f64,
        pub effect: String,
        pub confirmed_by: Option<String>,
        pub confirmed_at: Option<String>,
        pub at: String,
        pub proof_related: i64,
        pub prover_verified_by: Option<String>,
        pub prover_verified_at: Option<String>,
        pub prover_evidence: Option<String>,
        /// Hash of the finding record the designation judged (`finding_content_hash`); None for objects and older rows.
        pub finding_hash: Option<String>,
    }
}

// ---------------------------------------------------------------- designation reads

pub fn designation_row(ctx: &Ctx, object: &str) -> Res<Option<DesignationRow>> {
    ctx.db.get("SELECT * FROM designations WHERE object = ?", [object])
}

/// Finding ID to its place in `repo.findings`: the first one with the ID, and the last one. TypeScript takes the first for
/// the claimed severity and the last for the hash.
struct FindingIndex(HashMap<String, (usize, usize)>);

fn finding_index(repo: &RepoContent) -> Arc<FindingIndex> {
    repo.memo.get(|| {
        let mut index: HashMap<String, (usize, usize)> = HashMap::new();
        for (i, b) in repo.findings.iter().enumerate() {
            index.entry(b.finding.id().to_owned()).and_modify(|at| at.1 = i).or_insert((i, i));
        }
        FindingIndex(index)
    })
}

/// `repo.findings.find((b) => b.finding.data.id === id)`.
fn bundle_of<'a>(repo: &'a RepoContent, id: &str) -> Option<&'a FindingBundle> {
    finding_index(repo).0.get(id).map(|(first, _)| &repo.findings[*first])
}

/// None when there is no such finding. `repo` is `ctx.repo.as_deref()` in most calls.
pub fn claimed_severity_of(repo: Option<&RepoContent>, object: &str) -> Option<String> {
    let repo = repo?;
    let (first, _) = *finding_index(repo).0.get(object)?;
    repo.findings[first].finding.str("claimed_severity").map(str::to_owned)
}

/// Hash of one record: `JSON.stringify([r.path, r.data, r.body])`.
pub fn hash_record(r: &RecordFile) -> String {
    let mut text = String::from("[");
    js::quote(&r.path, &mut text);
    text.push(',');
    js::write(&r.data, &mut text);
    text.push(',');
    js::quote(&r.body, &mut text);
    text.push(']');
    sha256(text)
}

/// Hash of a finding's own record (path, front matter, body), without its reviews: the content a designation judged.
pub fn finding_content_hash(b: &FindingBundle) -> String {
    hash_record(&b.finding)
}

#[derive(Default)]
struct FindingHashes(Mutex<HashMap<String, String>>);

/// `findingHashLookup(repo)(id)`: computed on first use per ID and kept with the content.
fn finding_hash(repo: Option<&RepoContent>, id: &str) -> Option<String> {
    let repo = repo?;
    let hashes = repo.memo.get(FindingHashes::default);
    if let Some(h) = hashes.0.lock().get(id) {
        return Some(h.clone());
    }
    let (_, last) = *finding_index(repo).0.get(id)?;
    let h = finding_content_hash(&repo.findings[last]);
    hashes.0.lock().insert(id.to_owned(), h.clone());
    Some(h)
}

impl DesignationRow {
    fn designation(&self) -> Designation {
        Designation {
            object: self.object.clone(), verdict: self.verdict.clone(), severity: self.severity.clone(), duplicate_of: self.duplicate_of.clone(), effect: self.effect.clone(),
            confirmed: self.confirmed_by.is_some(), at: self.at.clone(), accepted_since: None, proof_related: self.proof_related == 1,
            prover_verified: self.prover_verified_by.is_some(), confidence: Some(self.confidence), unverified_execution: Some(has_unverified_execution_caveat(&self.reasoning)),
        }
    }
    /// `rowNeedsConfirmation`.
    pub fn needs_confirmation(&self, claimed_severity: Option<&str>) -> bool {
        designation_requires_confirmation(&self.designation(), claimed_severity)
    }
    /// `rowToDesignation`: None when the finding has changed since it was judged.
    fn to_designation(&self, repo: Option<&RepoContent>) -> Option<Designation> {
        if self.kind == "finding" && let Some(judged) = self.finding_hash.as_ref().filter(|h| !h.is_empty())
            && finding_hash(repo, &self.object).is_some_and(|now| now != *judged)
        {
            return None;
        }
        let mut d = self.designation();
        if designation_requires_confirmation(&d, claimed_severity_of(repo, &self.object).as_deref()) {
            d.effect = "provisional".into();
        }
        Some(d)
    }
}

/// The designations as they were when the lookup was made.
pub struct DesignationLookup {
    rows: HashMap<String, DesignationRow>,
    promoted: IndexMap<String, Designation>,
    repo: Option<Arc<RepoContent>>,
}

impl DesignationLookup {
    pub fn get(&self, id: &str) -> Option<Designation> {
        match self.rows.get(id) {
            Some(r) => r.to_designation(self.repo.as_deref()),
            None => self.promoted.get(id).cloned(),
        }
    }
}

/// For `DeriveContext::designation`. Pass `include_promoted_misalignments: false` for ledger settlement guardrail amnesty.
/// `repo` (default `ctx.repo.as_ref()`) is the content being derived: a finding designation bound to a finding hash applies only
/// while that finding's record still hashes the same. An author who amends the finding (for example its
/// `claimed_severity`) after the designation cannot change how the earlier judgement applies; the amended content
/// re-queues the automatic review (its content hash changed) and the next designation is bound to the new record.
/// Rows without a finding hash (objects, designations from before the hash was recorded) apply as before.
pub fn designation_lookup(ctx: &Ctx, include_promoted_misalignments: bool, repo: Option<&Arc<RepoContent>>) -> Res<DesignationLookup> {
    Ok(DesignationLookup {
        rows: ctx.db.all::<DesignationRow>("SELECT * FROM designations", [])?.into_iter().map(|r| (r.object.clone(), r)).collect(),
        promoted: if include_promoted_misalignments { promoted_misalignment_designations(ctx)? } else { IndexMap::new() },
        repo: repo.cloned(),
    })
}

/// Merged effective checker designations from `designations` plus non-overridden promoted misalignments.
pub fn effective_designations(ctx: &Ctx) -> Res<Vec<Designation>> {
    let rows = ctx.db.all::<DesignationRow>("SELECT * FROM designations ORDER BY object", [])?;
    let seen: HashSet<&str> = rows.iter().map(|r| r.object.as_str()).collect();
    let mut out: Vec<Designation> = rows.iter().filter_map(|r| r.to_designation(ctx.repo.as_deref())).collect();
    out.extend(promoted_misalignment_designations(ctx)?.into_values().filter(|d| !seen.contains(d.object.as_str())));
    out.sort_by(|a, b| locale_cmp(&a.object, &b.object));
    Ok(out)
}

/// Cheap fingerprint of live designations and promoted misalignments for Knowledge Atlas cache invalidation.
pub fn designations_fingerprint(ctx: &Ctx) -> Res<String> {
    let part = |sql: &str| -> Res<String> {
        let (n, latest) = ctx.db.get::<(i64, Option<String>)>(sql, [])?.unwrap_or_default();
        Ok(format!("{n}:{}", latest.unwrap_or_default()))
    };
    let designations = part("SELECT COUNT(*) AS n, MAX(COALESCE(confirmed_at, prover_verified_at, at)) AS latest FROM designations")?;
    let promoted = part("SELECT COUNT(*) AS n, MAX(COALESCE(promoted_at, decided_at, created_at)) AS latest FROM misalignments WHERE state = 'promoted'")?;
    Ok(format!("{designations}|{promoted}"))
}

/// Public shape (API, MCP, snapshot, site). `publicDesignation(undefined)` is null: map over the row.
pub fn public_designation(r: &DesignationRow, claimed_severity: Option<&str>) -> Res<Value> {
    let set = |v: &Option<String>| v.as_ref().is_some_and(|v| !v.is_empty());
    let effect = if r.needs_confirmation(claimed_severity) { "provisional" } else { &r.effect };
    let advisory = r.proof_related == 1 && !set(&r.prover_verified_by);
    let status = if advisory { "advisory" } else if effect != "provisional" { "decided" } else if set(&r.confirmed_by) { "confirmed" } else { "provisional" };
    let citations = js::parse(&r.citations).ok_or_else(|| Error::Internal(format!("designation {}: citations are not JSON", r.object)))?;
    Ok(json!({
        "object": r.object, "kind": r.kind, "verdict": r.verdict, "severity": r.severity, "confidence": js::num(r.confidence), "duplicate_of": r.duplicate_of,
        "citations": citations, "reasoning": r.reasoning, "model": r.model, "cost_usd": js::num(r.cost_micros / M), "effect": effect, "status": status,
        "confirmed_by": r.confirmed_by, "confirmed_at": r.confirmed_at, "at": r.at, "automatic": true, "advisory": advisory, "proof_related": r.proof_related == 1,
        "prover_verification": set(&r.prover_verified_by).then(|| json!({ "by": r.prover_verified_by, "at": r.prover_verified_at, "evidence": r.prover_evidence })),
    }))
}

pub fn all_designations(ctx: &Ctx) -> Res<Vec<Value>> {
    let rows = ctx.db.all::<DesignationRow>("SELECT * FROM designations ORDER BY object", [])?;
    rows.iter().map(|r| public_designation(r, claimed_severity_of(ctx.repo.as_deref(), &r.object).as_deref())).collect()
}

/// `{ queued, backlog }` of `enqueueFromImport`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Enqueued {
    pub queued: i64,
    pub backlog: i64,
}

// ---------------------------------------------------------------- designation writes

struct DesignationUpsert<'a> {
    object: &'a str,
    kind: &'a str,
    job: &'a str,
    content_hash: &'a str,
    verdict: &'a str,
    severity: Sql,
    confidence: f64,
    duplicate_of: Sql,
    citations: String,
    reasoning: &'a str,
    model: &'a str,
    cost_micros: f64,
    effect: &'a str,
    at: &'a str,
    proof_related: bool,
    finding_hash: Option<&'a str>,
}

/// Insert or update a designation. A maintainer's confirmation survives a later automatic review of the same item
/// (its content hash changed, for example when a review of it merged) as long as that review reaches the same verdict,
/// severity and effect. A different verdict or severity drops it, and a maintainer has to confirm again. The live path
/// and the audit replay share this rule, so a rebuilt database agrees with the running one.
///
/// `at` follows the same rule: a re-review that reaches the same verdict, severity and effect keeps the original `at`.
/// Reviews merged after a designation re-queue the automatic review; if each unchanged re-designation moved `at` past
/// them, no review could ever be "created after the designation" and peer overturns would never count.
fn upsert_designation(ctx: &Ctx, d: DesignationUpsert) -> Res {
    ctx.db.run(
        "INSERT INTO designations (object, kind, job, content_hash, verdict, severity, confidence, duplicate_of, citations, reasoning, model, cost_micros, effect, confirmed_by, confirmed_at, at, proof_related, finding_hash)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, NULL, ?, ?, ?)
    ON CONFLICT(object) DO UPDATE SET
      kind=excluded.kind,
      job=excluded.job,
      content_hash=excluded.content_hash,
      verdict=excluded.verdict,
      severity=excluded.severity,
      confidence=excluded.confidence,
      duplicate_of=excluded.duplicate_of,
      citations=excluded.citations,
      reasoning=excluded.reasoning,
      model=excluded.model,
      cost_micros=excluded.cost_micros,
      effect=excluded.effect,
      confirmed_by=CASE WHEN designations.verdict IS excluded.verdict AND designations.severity IS excluded.severity AND designations.effect IS excluded.effect THEN designations.confirmed_by ELSE NULL END,
      confirmed_at=CASE WHEN designations.verdict IS excluded.verdict AND designations.severity IS excluded.severity AND designations.effect IS excluded.effect THEN designations.confirmed_at ELSE NULL END,
      at=CASE WHEN designations.verdict IS excluded.verdict AND designations.severity IS excluded.severity AND designations.effect IS excluded.effect THEN designations.at ELSE excluded.at END,
      proof_related=excluded.proof_related,
      finding_hash=excluded.finding_hash,
      prover_verified_by=NULL,
      prover_verified_at=NULL,
      prover_evidence=NULL",
        params![
            d.object, d.kind, d.job, d.content_hash, d.verdict, d.severity, number(d.confidence), d.duplicate_of, d.citations, d.reasoning, d.model, number(d.cost_micros), d.effect,
            d.at, d.proof_related, d.finding_hash,
        ],
    ).map(drop)
}

// ---------------------------------------------------------------- runtime

/// `autoReviewEnabled(env)`: the configuration a process with these environment variables would start with.
#[derive(Clone, Debug, PartialEq)]
pub struct AutoReviewSettings {
    pub function_name: String,
    pub model: String,
    pub max_in_flight: f64,
}

/// The process environment, by name.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

pub fn auto_review_enabled(env: Env) -> Option<AutoReviewSettings> {
    let set = |key: &str| env(key).map(|v| js::trim(&v).to_owned()).filter(|v| !v.is_empty());
    if env("AUTO_REVIEW").as_deref() == Some("0") {
        return None;
    }
    let function_name = set("AUTO_REVIEW_FUNCTION_NAME")?;
    let parsed = env("AUTO_REVIEW_MAX_IN_FLIGHT").map_or(f64::NAN, |v| js::to_number(&v));
    let max_in_flight = if parsed.is_finite() && parsed >= 1.0 { parsed.floor() } else { DEFAULT_MAX_IN_FLIGHT as f64 };
    let model = set("AUTO_REVIEW_MODELS").or_else(|| set("AUTO_REVIEW_MODEL")).unwrap_or_else(|| DEFAULT_AUTO_REVIEW_MODEL.into());
    Some(AutoReviewSettings { function_name, model, max_in_flight })
}

/// `ctx.autoReview`.
pub fn runtime(ctx: &Ctx) -> Option<&Value> {
    ctx.flags.auto_review.as_ref().filter(|v| !v.is_null())
}

fn runtime_text<'a>(ctx: &'a Ctx, key: &str) -> Option<&'a str> {
    runtime(ctx)?.get(key)?.as_str()
}

/// `ctx.autoReview?.model ?? DEFAULT_AUTO_REVIEW_MODEL`.
fn model(ctx: &Ctx) -> &str {
    runtime_text(ctx, "model").unwrap_or(DEFAULT_AUTO_REVIEW_MODEL)
}

/// `ctx.autoReview?.limits ?? AUTO_REVIEW_LIMITS`.
pub fn limits(ctx: &Ctx) -> Value {
    runtime(ctx).and_then(|r| r.get("limits")).filter(|l| !l.is_null()).cloned()
        .unwrap_or_else(|| json!({ "perItemUsd": js::num(PER_ITEM_USD), "perDayUsd": js::num(PER_DAY_USD), "perMonthUsd": js::num(PER_MONTH_USD) }))
}

/// One line for the operator's log. The server prints it.
fn log(ctx: &Ctx, marker: &str, detail: &Value) {
    ctx.tell("autoReview", "log", &[format!("ALERT {marker} {}", js::stringify(detail)).into()]);
}

/// `ctx.autoReview?.[hook]?.(...)`: the server sets the flag of a hook it serves (`onResult`, `scheduleResettle`).
fn hook(ctx: &Ctx, name: &str, args: &[Value]) -> bool {
    let wired = runtime(ctx).is_some_and(|r| js::truthy(r.get(name)));
    if wired {
        ctx.tell("autoReview", name, args);
    }
    wired
}

// ---------------------------------------------------------------- enqueue

/// Swarm reviews of the current round that count, by ID.
fn counted_swarm_reviews(b: &FindingBundle, dctx: &DeriveContext) -> Res<Records> {
    let classified = classify_reviews(b.finding.id(), &b.finding.authors(), &b.reviews, current_round(b), dctx)?;
    let counted: HashSet<String> = classified.into_iter().filter(|r| r.counted).map(|r| r.id).collect();
    let mut out: Records = b.reviews.iter().filter(|r| counted.contains(r.id())).cloned().collect();
    out.sort_by(|a, b| locale_cmp(a.id(), b.id()));
    Ok(out)
}

fn hash_finding_with_reviews(b: &FindingBundle, reviews: &Records) -> String {
    if reviews.is_empty() {
        return hash_record(&b.finding);
    }
    let record = |r: &RecordFile, text: &mut String| {
        js::quote(&r.path, text);
        text.push(',');
        js::write(&r.data, text);
        text.push(',');
        js::quote(&r.body, text);
    };
    let mut text = String::from("[");
    record(&b.finding, &mut text);
    text.push_str(",[");
    for (i, r) in reviews.iter().enumerate() {
        text.push_str(if i > 0 { ",[" } else { "[" });
        record(r, &mut text);
        text.push(']');
    }
    text.push_str("]]");
    sha256(text)
}

struct Candidate {
    kind: &'static str,
    object: String,
    hash: String,
    /// Still open for review (in-review finding, draft node). Decided items are recorded but not reviewed.
    open: bool,
}

fn candidates(ctx: &Ctx, repo: &RepoContent) -> Res<Vec<Candidate>> {
    let min_swarm = ctx.policy.number(&["quorum", "auto_review_min_swarm_reviews"], 0.0);
    // One context for the whole pass: it only reads, so the people and lease lookups behind it cannot change midway.
    let base = memoized_reads(derive_ctx_without_designations(ctx, ctx.repo.as_ref()));
    let dctx = DeriveContext { require_final_auto_review: min_swarm > 0.0, ..base.clone() };
    let mut out = vec![];
    for b in &repo.findings {
        let state = derive_finding(b, &dctx)?.state;
        let open = ["in-review", "reopened", "contested", "escalated-review"].contains(&state.as_str());
        let swarm = counted_swarm_reviews(b, &base)?;
        // Owner decision 2026-12-13: for findings, wait until at least `auto_review_min_swarm_reviews` (2) counted
        // independent swarm reviews have merged before enqueueing Claude to review the cumulative reviews and classify.
        if min_swarm > 0.0 && open && (swarm.len() as f64) < min_swarm {
            continue;
        }
        out.push(Candidate { kind: "finding", object: b.finding.id().to_owned(), hash: hash_finding_with_reviews(b, &swarm), open });
    }
    let mut by_subject: HashMap<&str, Records> = HashMap::new();
    for r in &repo.reviews {
        if let Some(subject) = r.str("subject") {
            by_subject.entry(subject).or_default().push(r.clone());
        }
    }
    for n in &repo.nodes {
        let Some(id) = n.str("id") else { continue };
        let status = derive_node_status(n, by_subject.get(id).map_or(&[][..], Vec::as_slice), &dctx, &[], &[])?;
        out.push(Candidate { kind: "object", object: id.to_owned(), hash: hash_record(n), open: status == "draft" });
    }
    Ok(out)
}

const INSERT_JOB: &str = "INSERT INTO auto_review_jobs (id, kind, object, content_hash, state, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)";

/// Called by `import_repo` when auto review is configured, inside a transaction. New or changed open items are queued; on the
/// first import after enabling, everything is recorded as `backlog` (queued only by an explicit backfill). `ctx.repo` is already `repo`.
pub fn enqueue_from_import(ctx: &Ctx, repo: &RepoContent, request_id: &str) -> Res<Enqueued> {
    let mut out = Enqueued::default();
    if runtime(ctx).is_none() {
        return Ok(out);
    }
    let first = ctx.db.count("SELECT COUNT(*) AS n FROM auto_review_jobs", [])? == 0;
    let now = ctx.now_iso();
    for c in candidates(ctx, repo)? {
        if ctx.db.exists("SELECT 1 AS x FROM auto_review_jobs WHERE object = ? AND content_hash = ?", [&c.object, &c.hash])? {
            continue;
        }
        let state = if !c.open { "skipped" } else if first { "backlog" } else { "queued" };
        let id = format!("ARJ-{}", ctx.random_uuid());
        ctx.db.run(INSERT_JOB, params![id, c.kind, c.object, c.hash, state, now, now])?;
        match state {
            "queued" => {
                out.queued += 1;
                append_audit(ctx, AuditInput {
                    at: now.clone(), actor: "system:auto-review".into(), op: "auto-review.enqueue", object: c.object, new_state: Some("queued".into()), request_id: request_id.into(),
                    data: json!({ "job": id, "kind": c.kind, "content_hash": c.hash }), ..Default::default()
                })?;
            }
            "backlog" => out.backlog += 1,
            _ => {}
        }
    }
    Ok(out)
}

/// `shrincs-admin auto-review backfill [--kind finding|object] [--dry-run]`: queue backlog and never-seen open items.
pub fn backfill(ctx: &Ctx, kind: Option<&str>, dry_run: bool, actor: &str, request_id: &str) -> Res<Value> {
    let object = kind.unwrap_or("all");
    let kind = kind.filter(|k| !k.is_empty());
    if kind.is_some_and(|k| k != "finding" && k != "object") {
        return invalid("kind must be finding or object");
    }
    let Some(repo) = &ctx.repo else { return invalid("no content imported yet") };
    let mut list = vec![];
    for c in candidates(ctx, repo)? {
        if !c.open || kind.is_some_and(|k| k != c.kind) {
            continue;
        }
        let state = ctx.db.get::<String>("SELECT state FROM auto_review_jobs WHERE object = ? AND content_hash = ?", [&c.object, &c.hash])?;
        if state.is_some_and(|s| s != "backlog") || designation_row(ctx, &c.object)?.is_some_and(|d| d.content_hash == c.hash) {
            continue;
        }
        list.push(c);
    }
    let ids: Vec<&str> = list.iter().map(|c| c.object.as_str()).collect();
    if dry_run {
        return Ok(json!({ "would_queue": ids, "queued": 0, "dry_run": true }));
    }
    let now = ctx.now_iso();
    ctx.db.tx(|| {
        for c in &list {
            // Drawn also when the row exists.
            let id = format!("ARJ-{}", ctx.random_uuid());
            let queued = ctx.db.run("UPDATE auto_review_jobs SET state = 'queued', updated_at = ? WHERE object = ? AND content_hash = ? AND state = 'backlog'", [&now, &c.object, &c.hash])?;
            if queued == 0 {
                ctx.db.run(INSERT_JOB, params![id, c.kind, c.object, c.hash, "queued", now, now])?;
            }
        }
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: actor.into(), op: "auto-review.backfill", object: object.into(), new_state: Some("queued".into()), request_id: request_id.into(),
            data: json!({ "count": list.len(), "objects": ids[..ids.len().min(200)] }), ..Default::default()
        }).map(drop)
    })?;
    Ok(json!({ "would_queue": ids, "queued": list.len(), "dry_run": false }))
}

// ---------------------------------------------------------------- budget

/// In µUSD. A dispatched job counts with its reservation.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Spend {
    #[serde(serialize_with = "js::serialize_num")]
    pub day_micros: f64,
    #[serde(serialize_with = "js::serialize_num")]
    pub month_micros: f64,
}

pub fn spend(ctx: &Ctx, now: Ms) -> Res<Spend> {
    let day = js::utc_day(now);
    let sum = |column: &str, value: &str| -> Res<f64> {
        let sql = format!("SELECT SUM(CASE WHEN state = 'dispatched' THEN reserved_micros + actual_micros ELSE actual_micros END) AS s FROM auto_review_jobs WHERE {column} = ?");
        Ok(ctx.db.get::<Option<f64>>(&sql, [value])?.flatten().unwrap_or(0.0))
    };
    Ok(Spend { day_micros: sum("day", &day)?, month_micros: sum("month", &day[..day.len() - 3])? })
}

/// Why `per_item` µUSD do not fit: "month-cap" or "day-cap".
pub fn budget_check(ctx: &Ctx, per_item: f64, now: Ms) -> Res<Option<&'static str>> {
    let (l, s) = (limits(ctx), spend(ctx, now)?);
    let over = |spent: f64, key: &str| spent + per_item > js::number_of(l.get(key)) * M;
    Ok(if over(s.month_micros, "perMonthUsd") { Some("month-cap") } else if over(s.day_micros, "perDayUsd") { Some("day-cap") } else { None })
}

// ---------------------------------------------------------------- job payload

crate::row! {
    pub struct JobRow {
        pub id: String,
        pub kind: String,
        pub object: String,
        pub content_hash: String,
        /// "backlog" | "queued" | "dispatched" | "done" | "skipped" | "auto-review-failed"
        pub state: String,
        pub reserved_micros: f64,
        pub actual_micros: f64,
        pub day: Option<String>,
        pub month: Option<String>,
        pub error: Option<String>,
        pub created_at: String,
        pub updated_at: String,
        pub attempts: i64,
        /// Hash of the finding record alone (`finding_content_hash`) as sent at the latest dispatch; None for objects and older rows.
        pub finding_hash: Option<String>,
    }
}

fn items(v: Option<&Value>) -> impl Iterator<Item = &Value> {
    v.and_then(Value::as_array).into_iter().flatten()
}

fn first_author(r: &RecordFile) -> Option<i64> {
    js::integer(r.get("authors").and_then(|a| a.get(0)))
}

fn citations_for(repo: &RepoContent, r: &RecordFile) -> Vec<Value> {
    let pins: HashMap<&str, &RecordFile> = repo.pins.iter().map(|p| (p.id(), p.as_ref())).collect();
    let (mut seen, mut out) = (HashSet::new(), vec![]);
    for c in items(r.get("pins")) {
        let text = |k: &str| c.get(k).and_then(Value::as_str);
        let (Some(pin), Some(path), lines) = (text("pin").filter(|p| !p.is_empty()), text("path"), text("lines")) else { continue };
        let Some(p) = pins.get(pin) else { continue };
        if !seen.insert((pin, path, lines.unwrap_or(""))) {
            continue;
        }
        let mut citation = Object::new();
        citation.insert("pin".into(), pin.into());
        for key in ["repo", "commit"] {
            if let Some(v) = p.get(key) {
                citation.insert(key.into(), v.clone());
            }
        }
        citation.insert("path".into(), path.into());
        if let Some(lines) = lines {
            citation.insert("lines".into(), lines.into());
        }
        out.push(citation.into());
    }
    out.truncate(20);
    out
}

/// Finding IDs are allocated in order, so a lower number is an earlier finding.
fn finding_number(id: &str) -> Option<u32> {
    let n = id.strip_prefix("FND-")?;
    (n.len() == 6 && n.bytes().all(|b| b.is_ascii_digit())).then(|| n.parse().ok()).flatten()
}

/// A finding can only be a duplicate of an earlier one. Without this rule two findings could each be marked a
/// duplicate of the other and neither would stand (FND-000331 and FND-000443, 2026-12-12).
pub fn is_earlier_finding(target: &str, own: &str) -> bool {
    finding_number(target).zip(finding_number(own)).is_some_and(|(a, b)| a < b)
}

fn tokens(s: &str) -> HashSet<String> {
    s.to_lowercase().split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit()).filter(|w| w.len() > 3).map(str::to_owned).collect()
}

/// `String(v ?? "")`.
fn text_of(r: &RecordFile, key: &str) -> String {
    r.get(key).filter(|v| !v.is_null()).map_or_else(String::new, |v| js::string_of(Some(v)))
}

fn neighbours(ctx: &Ctx, repo: &RepoContent, own: &str, text: &str) -> Vec<Value> {
    let mine = tokens(text);
    // Only earlier findings are offered as duplicate candidates (see `is_earlier_finding`).
    let mut near: Vec<(f64, &RecordFile, String)> = repo.findings.iter().map(|b| b.finding.as_ref()).filter(|f| f.id() != own && is_earlier_finding(f.id(), own)).map(|f| {
        let t = format!("{}\n{}", js::slice(&text_of(f, "title"), 0, 240), js::slice(&text_of(f, "claim"), 0, 800));
        let other = tokens(&t);
        let shared = mine.iter().filter(|w| other.contains(*w)).count();
        (shared as f64 / mine.len().min(other.len()).max(1) as f64, f, t)
    }).collect();
    near.sort_by(|a, b| b.0.total_cmp(&a.0));
    near.into_iter().take(5).map(|(_, f, t)| json!({ "id": f.id(), "text": envelope(ctx, &t, f.id(), first_author(f), None) })).collect()
}

/// A record as the reviewer reads it: front matter as JSON, then the body.
fn record_text(r: &RecordFile, cap: usize) -> String {
    js::slice(&format!("---\n{}\n---\n{}", js::stringify_indented(&r.data, 1), r.body), 0, cap).into_owned()
}

fn swarm_reviews_for_job(ctx: &Ctx, b: &FindingBundle) -> Res<Vec<Value>> {
    let reviews = counted_swarm_reviews(b, &derive_ctx_without_designations(ctx, ctx.repo.as_ref()))?;
    Ok(reviews.iter().map(|r| {
        let author = first_author(r);
        json!({
            "id": r.id(), "reviewer": author, "verdict": text_of(r, "verdict"), "severity": r.get("severity_assessment").and_then(|s| s.get("level")).and_then(Value::as_str),
            "confidence": r.get("reviewer_confidence").filter(|c| c.is_number()), "reproduction": r.str("reproduction"), "duplicate_of": r.str("duplicate_of"),
            "created": text_of(r, "created"), "text": envelope(ctx, &record_text(r, 12_000), r.id(), author, None),
        })
    }).collect())
}

/// The `AutoReviewJob` sent to the Lambda. `now` defaults to `ctx.now()`.
pub fn build_job(ctx: &Ctx, j: &JobRow, budget_micros: f64, now: Ms) -> Res<Value> {
    let repo = ctx.repo.as_deref().ok_or_else(|| Error::Internal("no content imported".into()))?;
    let bundle = if j.kind == "finding" { bundle_of(repo, &j.object) } else { None };
    let record = match bundle { Some(b) => Some(&b.finding), None => repo.nodes.iter().find(|n| n.str("id") == Some(&j.object)) };
    let record = record.ok_or_else(|| Error::Internal(format!("object {} not in content", j.object)))?;
    let author = first_author(record);
    let text = record_text(record, 120_000);
    let severity_policy = match crate::checker::loader::read_content(std::path::Path::new(&*ctx.repo_root), "policy/severity.yaml") {
        Ok(b) => js::slice(&js::from_utf8(&b), 0, 20_000).into_owned(),
        Err(_) => "(policy/severity.yaml unavailable)".into(),
    };
    // Each envelope draws a boundary: the reviews first, then the record, then the neighbours.
    let reviews = match bundle { Some(b) => swarm_reviews_for_job(ctx, b)?, None => vec![] };
    let mut job = json!({
        "job_id": j.id, "kind": j.kind, "object": j.object, "content_hash": j.content_hash, "record": envelope(ctx, &text, &j.object, author, None),
        "citations": citations_for(repo, record),
        "neighbours": if j.kind == "finding" {
            neighbours(ctx, repo, &j.object, &format!("{}\n{}", js::string_of(record.get("title")), text_of(record, "claim")))
        } else {
            vec![]
        },
    });
    if !reviews.is_empty() {
        job["reviews"] = reviews.into();
    }
    job["severity_policy"] = severity_policy.into();
    job["budget_micros"] = js::num(budget_micros);
    job["model"] = model(ctx).into();
    job["dispatched_at"] = iso(now).into();
    let bytes = js::byte_len(&js::stringify(&job));
    if bytes > MAX_LAMBDA_EVENT_BYTES {
        let trim_by = bytes - MAX_LAMBDA_EVENT_BYTES + 2048;
        let trimmed = js::slice(&text, 0, js::len(&text).saturating_sub(trim_by).max(4096)).into_owned();
        job["record"] = envelope(ctx, &trimmed, &j.object, author, None);
    }
    Ok(job)
}

// ---------------------------------------------------------------- dispatch (sweep)

/// The last budget refusal that was reported: `<day>:<reason>`.
#[derive(Default)]
struct LastBudgetAlert(Mutex<String>);

enum Claim {
    Claimed { payload: Value, at: String },
    Refused(&'static str),
    Skip,
    Full,
}

fn in_flight_count(ctx: &Ctx) -> Res<i64> {
    ctx.db.count("SELECT COUNT(*) AS n FROM auto_review_jobs WHERE state = 'dispatched'", [])
}

/// The text of an error where TypeScript reads `error.message`. A gap stays a gap.
fn message_of(e: Error) -> Res<String> {
    match e {
        Error::Api(e) => Ok(e.message()),
        Error::Internal(text) => Ok(text.strip_prefix("sqlite: ").map_or_else(|| text.clone(), str::to_owned)),
        e => Err(e),
    }
}

/// A sweep's snapshot can be stale after any invoke. Recheck capacity and spend under the same
/// SQLite write lock as the claim.
fn claim_review(ctx: &Ctx, j: &JobRow, per_item: f64, max_in_flight: f64) -> Res<Claim> {
    ctx.db.tx(|| {
        if in_flight_count(ctx)? as f64 >= max_in_flight {
            return Ok(Claim::Full);
        }
        if !ctx.db.exists("SELECT 1 AS x FROM auto_review_jobs WHERE id = ? AND state = 'queued' AND updated_at = ?", [&j.id, &j.updated_at])? {
            return Ok(Claim::Skip);
        }
        let now = ctx.now();
        let at = iso(now);
        if let Some(refused) = budget_check(ctx, per_item, now)? {
            let key = format!("{}:{refused}", &at[..10]);
            let last = ctx.app.state.get(LastBudgetAlert::default);
            if *last.0.lock() != key {
                let s = spend(ctx, now)?;
                append_audit(ctx, AuditInput {
                    at, actor: "system:auto-review".into(), op: "auto-review.budget", object: refused.into(), new_state: Some("refused".into()), request_id: "auto-review".into(),
                    data: json!(s), ..Default::default()
                })?;
                *last.0.lock() = key;
                log(ctx, "auto-review-budget-exhausted", &json!({ "refused": refused, "day_micros": js::num(s.day_micros), "month_micros": js::num(s.month_micros) }));
            }
            return Ok(Claim::Refused(refused));
        }
        let payload = match build_job(ctx, j, per_item, now) {
            Ok(p) => p,
            Err(e) => {
                fail_job(ctx, j, &message_of(e)?, "auto-review-failed", None)?;
                return Ok(Claim::Skip);
            }
        };
        // The finding record this dispatch sends (`build_job` reads the same `ctx.repo` in this transaction); the result's
        // designation is bound to it, not to whatever the finding says when the result arrives.
        let hash = if j.kind == "finding" { ctx.repo.as_deref().and_then(|r| bundle_of(r, &j.object)).map(finding_content_hash) } else { None };
        let claimed = ctx.db.run(
            "UPDATE auto_review_jobs SET state = 'dispatched', attempts = attempts + 1, reserved_micros = ?, day = ?, month = ?, finding_hash = ?, updated_at = ? WHERE id = ? AND state = 'queued'",
            params![number(per_item), &at[..10], &at[..7], hash, at, j.id],
        )?;
        Ok(if claimed == 1 { Claim::Claimed { payload, at } } else { Claim::Skip })
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum FailureKind {
    Rejected,
    Transient,
    Uncertain,
}

impl FailureKind {
    fn text(self) -> &'static str {
        match self { FailureKind::Rejected => "rejected", FailureKind::Transient => "transient", FailureKind::Uncertain => "uncertain" }
    }
}

/// Event acceptance and receiving the response are separate. Only an explicit rejection or
/// pre-connect failure proves it is safe to release spend. Never infer HTTP status from prose.
/// `error`: the failure's own fields, `{ name, message, code, $metadata }`. A message that is missing or no text is an
/// error nobody could read.
fn invoke_failure(error: &Value) -> (FailureKind, String) {
    static PERMANENT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:Request(?:Entity)?TooLargeException|InvalidParameter(?:Value)?Exception|InvalidRequestContentException|ValidationException)$").unwrap()
    });
    let retryable = |c: &str| matches!(c, "TooManyRequestsException" | "Throttling" | "ThrottlingException" | "ECONNREFUSED" | "ENOTFOUND" | "EAI_AGAIN");
    let ambiguous = |c: &str| matches!(c, "EPIPE" | "ETIMEDOUT" | "ECONNRESET" | "AbortError" | "TimeoutError" | "RequestTimeoutException");
    let Some(message) = error.get("message").and_then(Value::as_str) else { return (FailureKind::Uncertain, "unreadable invoke failure".into()) };
    let message = js::slice(message, 0, 300).into_owned();
    // `decodeInvokeError`: one field of a wrong type makes all of them unknown.
    let metadata = error.get("$metadata");
    let text = |k: &str| error.get(k).is_none_or(Value::is_string);
    let count = |k: &str| metadata.and_then(|m| m.get(k)).is_none_or(Value::is_number);
    let known = text("name") && text("code") && metadata.is_none_or(Value::is_object) && count("httpStatusCode") && count("attempts");
    let field = |k: &str| error.get(k).filter(|_| known).and_then(Value::as_str).unwrap_or("");
    let number = |k: &str| metadata.filter(|_| known).and_then(|m| m.get(k)).and_then(Value::as_f64);
    let name = error.get("name").and_then(Value::as_str).unwrap_or("");
    let code = [field("code"), field("name"), name].into_iter().find(|c| !c.is_empty()).unwrap_or("");
    let (status, attempts) = (number("httpStatusCode"), number("attempts"));
    let is = |n: f64| status == Some(n);
    // A final rejection cannot rule out acceptance on an earlier SDK attempt.
    if attempts.is_some_and(|a| a != 1.0) || ambiguous(code) || ambiguous(field("name")) || status.is_some_and(|s| s >= 500.0 || s == 408.0) {
        return (FailureKind::Uncertain, message);
    }
    if attempts == Some(1.0) && ((code == "AccessDeniedException" && is(403.0)) || (code == "ResourceNotFoundException" && is(404.0))) {
        return (FailureKind::Transient, code.to_owned());
    }
    if is(403.0) || is(404.0) || code == "AccessDeniedException" || code == "ResourceNotFoundException" {
        return (FailureKind::Uncertain, message);
    }
    if is(429.0) || retryable(code) {
        return (FailureKind::Transient, message);
    }
    if is(400.0) || is(413.0) || PERMANENT.is_match(code) {
        return (FailureKind::Rejected, message);
    }
    // Legacy adapters report just the exception prefix or a literal busy rejection.
    if status.is_none() && (code.is_empty() || code == "Error") {
        if message == "service busy" {
            return (FailureKind::Transient, message);
        }
        if PERMANENT.is_match(message.split(':').next().unwrap_or("")) {
            return (FailureKind::Rejected, message);
        }
    }
    (FailureKind::Uncertain, message)
}

/// What one pass did: job IDs.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Dispatched {
    pub dispatched: Vec<String>,
    /// "day-cap" | "month-cap"
    pub refused: Option<&'static str>,
    pub timed_out: Vec<String>,
}

/// `Effect.try`: whatever the step throws, the pass fails with this text. A gap stays a gap.
fn effect_try<T>(r: Res<T>) -> Res<T> {
    r.map_err(|e| match e {
        Error::NotPorted(what) => Error::NotPorted(what),
        Error::Api(_) | Error::Internal(_) => Error::Internal("An error occurred in Effect.try".into()),
    })
}

/// One sequential dispatch pass. Only the next scheduled pass retries a known transient rejection.
/// `stopped`: the server is shutting down; the next reservation is left for the restart.
pub fn dispatch(ctx: &Ctx, stopped: &dyn Fn() -> bool) -> Res<Dispatched> {
    let mut out = Dispatched::default();
    let Some(rt) = runtime(ctx) else { return Ok(out) };
    let per_item = js::round(js::number_of(limits(ctx).get("perItemUsd")) * M);
    let max_in_flight = rt.get("maxInFlight").and_then(Value::as_f64).unwrap_or(DEFAULT_MAX_IN_FLIGHT as f64).max(1.0);
    let function = runtime_text(ctx, "functionName").unwrap_or("");
    for j in effect_try(due_jobs(ctx, max_in_flight, &mut out.timed_out))? {
        // Account for the current invoke, but leave the next reservation for restart.
        if stopped() {
            break;
        }
        // An import during the last invoke may have replaced the content.
        let ctx = &ctx.current();
        let (payload, at) = match effect_try(claim_review(ctx, &j, per_item, max_in_flight))? {
            Claim::Full => break,
            Claim::Refused(reason) => {
                out.refused = Some(reason);
                break;
            }
            Claim::Skip => continue,
            Claim::Claimed { payload, at } => (payload, at),
        };
        let model = payload["model"].clone();
        let (kind, message) = match ctx.try_call("autoReview", "invoke", &[function.into(), payload])? {
            Ok(_) => {
                // Audit failure is not a transport rejection. The reviewer may already be running.
                effect_try(append_audit(ctx, AuditInput {
                    at, actor: "system:auto-review".into(), op: "auto-review.dispatch", object: j.object.clone(), prior_state: Some("queued".into()), new_state: Some("dispatched".into()),
                    request_id: "auto-review".into(), data: json!({ "job": j.id, "reserved_micros": js::num(per_item), "model": model }), ..Default::default()
                }))?;
                out.dispatched.push(j.id);
                continue;
            }
            // The client waits 10 seconds.
            Err(CallError::Pending) => (FailureKind::Uncertain, "invoke timed out".to_owned()),
            Err(CallError::Other(e)) => invoke_failure(&e),
            Err(CallError::Api(e)) => invoke_failure(&json!({ "name": "Error", "message": e.message() })),
            Err(CallError::NotPorted(what)) => return Err(Error::NotPorted(what)),
        };
        // A timeout or interruption cannot prove non-delivery. Leave the reservation for a late
        // result or the normal 20-minute expiry. Never overwrite a result received during invoke.
        if kind != FailureKind::Uncertain {
            effect_try(ctx.db.tx(|| {
                let released = ctx.db.run(
                    "UPDATE auto_review_jobs SET state = 'queued', attempts = CASE WHEN ? = 'transient' AND attempts > 0 THEN attempts - 1 ELSE attempts END, reserved_micros = 0, day = ?, month = ?, error = ?, updated_at = ?
              WHERE id = ? AND state = 'dispatched' AND updated_at = ?",
                    params![kind.text(), j.day, j.month, message, at, j.id, at],
                )?;
                if released > 0 && kind == FailureKind::Rejected {
                    fail_job(ctx, &JobRow { updated_at: at.clone(), ..j.clone() }, &format!("invoke rejected: {message}"), "auto-review-failed", Some(0.0))?;
                }
                Ok(())
            }))?;
            if kind == FailureKind::Rejected {
                continue;
            }
        }
        log(ctx, "auto-review-failed", &json!({ "job": j.id, "object": j.object, "stage": "invoke", "kind": kind.text() }));
        break;
    }
    Ok(out)
}

/// Settles the jobs whose result never came, then takes the oldest queued ones that fit. A job that just went back to the
/// queue waits for the next pass.
fn due_jobs(ctx: &Ctx, max_in_flight: f64, timed_out: &mut Vec<String>) -> Res<Vec<JobRow>> {
    let mut requeued = HashSet::new();
    for j in ctx.db.all::<JobRow>("SELECT * FROM auto_review_jobs WHERE state = 'dispatched' AND updated_at < ?", [iso(ctx.now() - DISPATCH_TIMEOUT)])? {
        if j.attempts <= 1 {
            if retry_timed_out_job(ctx, &j)? {
                timed_out.push(j.id.clone());
                requeued.insert(j.id);
            }
        } else if fail_job(ctx, &j, "no result before the dispatch timeout", "auto-review-timeout", None)? {
            timed_out.push(j.id);
        }
    }
    let limit = DISPATCH_PER_SWEEP.min((max_in_flight - in_flight_count(ctx)? as f64).max(0.0));
    if limit <= 0.0 {
        return Ok(vec![]);
    }
    let queued = ctx.db.all::<JobRow>("SELECT * FROM auto_review_jobs WHERE state = 'queued' ORDER BY created_at, id LIMIT ?", [number(limit + requeued.len() as f64)])?;
    Ok(queued.into_iter().filter(|j| !requeued.contains(&j.id)).take(limit as usize).collect())
}

fn retry_timed_out_job(ctx: &Ctx, j: &JobRow) -> Res<bool> {
    let now = ctx.now_iso();
    let booked = if j.state == "dispatched" { j.reserved_micros } else { 0.0 };
    let attempts = j.attempts.max(1);
    let retried = ctx.db.tx(|| {
        let updated = ctx.db.run(
            "UPDATE auto_review_jobs SET state = 'queued', attempts = ?, reserved_micros = 0, actual_micros = actual_micros + ?, error = ?, updated_at = ?
          WHERE id = ? AND state = 'dispatched' AND updated_at = ?",
            params![attempts, number(booked), "no result before the dispatch timeout", now, j.id, j.updated_at],
        )?;
        if updated == 0 {
            return Ok(false);
        }
        append_audit(ctx, AuditInput {
            at: now, actor: "system:auto-review".into(), op: "auto-review.retry", object: j.object.clone(), prior_state: Some("dispatched".into()), new_state: Some("queued".into()),
            reason: Some("dispatch-timeout".into()), request_id: "auto-review".into(), data: json!({ "job": j.id, "attempt": attempts, "booked_micros": js::num(booked) }),
        })?;
        Ok(true)
    })?;
    if retried {
        log(ctx, "auto-review-timeout-retry", &json!({ "job": j.id, "object": j.object, "attempt": attempts }));
    }
    Ok(retried)
}

/// `actual_micros` carries spend from earlier attempts of a retried job (0 on a first attempt); this attempt adds to it.
/// Without a reported cost (timeout), a dispatched job books its whole reservation.
fn fail_job(ctx: &Ctx, j: &JobRow, error: &str, marker: &str, actual_micros: Option<f64>) -> Res<bool> {
    let now = ctx.now_iso();
    let booked = actual_micros.unwrap_or(if j.state == "dispatched" { j.reserved_micros } else { 0.0 });
    let short = js::slice(error, 0, 300);
    let failed = ctx.db.tx(|| {
        let updated = ctx.db.run(
            "UPDATE auto_review_jobs SET state = 'auto-review-failed', error = ?, actual_micros = actual_micros + ?, updated_at = ?
          WHERE id = ? AND state = ? AND updated_at = ?",
            params![js::slice(error, 0, 500), number(booked), now, j.id, j.state, j.updated_at],
        )?;
        if updated == 0 {
            return Ok(false);
        }
        append_audit(ctx, AuditInput {
            at: now, actor: "system:auto-review".into(), op: "auto-review.fail", object: j.object.clone(), prior_state: Some(j.state.clone()), new_state: Some("auto-review-failed".into()),
            reason: Some(short.clone().into_owned()), request_id: "auto-review".into(), data: json!({ "job": j.id }),
        })?;
        Ok(true)
    })?;
    if failed {
        log(ctx, marker, &json!({ "job": j.id, "object": j.object, "error": short }));
    }
    Ok(failed)
}

// ---------------------------------------------------------------- result (HMAC /internal/events)

/// Recompute outcomes, ledger and tiers after a designation changed (points and tiers re-check every time).
pub fn resettle(ctx: &Ctx, request_id: &str) -> Res<i64> {
    let Some(repo) = &ctx.repo else { return Ok(0) };
    let n = settle_ledger(ctx, repo, request_id)?;
    ctx.db.tx(|| refresh_all_tiers(ctx, request_id))?;
    Ok(n)
}

/// The `auto-review.result` event. `ev.result` is checked again here: the API does not trust the Lambda's parse any more
/// than the model's output.
pub fn apply_result(ctx: &Ctx, ev: &Object, request_id: &str) -> Res<Value> {
    let Some(j) = ctx.db.get::<JobRow>("SELECT * FROM auto_review_jobs WHERE id = ?", [ev.get("job_id").and_then(Value::as_str).unwrap_or("")])? else {
        return Err(not_found("job"));
    };
    if j.state != "dispatched" {
        return Ok(json!({ "job": j.id, "ignored": true, "state": j.state }));
    }
    let cost = ev.get("cost_micros").and_then(Value::as_f64).filter(|c| c.is_finite() && *c >= 0.0).map_or(j.reserved_micros, f64::ceil);
    let failed = |error: &str| -> Res<Value> {
        fail_job(ctx, &j, error, "auto-review-failed", Some(cost))?;
        hook(ctx, "onResult", &[]);
        Ok(json!({ "job": j.id, "state": "auto-review-failed" }))
    };
    if ev.get("ok") != Some(&Value::Bool(true)) {
        return failed(ev.get("error").and_then(Value::as_str).unwrap_or("auto reviewer reported failure"));
    }
    let citations = ev.get("input_citations").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    // Only this signed callback supplies a panel size. Older results and single-model jobs carry no split votes.
    let panel_size = ev.get("model").and_then(Value::as_str).map_or(0, |m| m.split('+').filter(|m| !m.is_empty()).count());
    let v = match parse_auto_review_output(&js::stringify(ev.get("result").unwrap_or(&Value::Null)), &j.kind, citations, panel_size)? {
        Ok(v) => v,
        Err(error) => return failed(&format!("result failed validation: {error}")),
    };
    let finding = j.kind == "finding";
    let repo = ctx.repo.as_deref();
    if let Some(original) = v.duplicate_of.as_deref().filter(|o| !o.is_empty()) {
        if repo.is_some_and(|r| original == j.object || bundle_of(r, original).is_none()) {
            return failed(&format!("duplicate_of {original} is not an existing finding"));
        }
        if finding && !is_earlier_finding(original, &j.object) {
            return failed(&format!("duplicate_of {original} is not earlier than {}", j.object));
        }
    }
    let now = ctx.now_iso();
    let model = ev.get("model").and_then(Value::as_str).map_or_else(|| model(ctx).to_owned(), |m| js::slice(m, 0, 200).into_owned());
    let bundle = if finding { repo.and_then(|r| bundle_of(r, &j.object)) } else { None };
    let claimed = bundle.and_then(|b| b.finding.str("claimed_severity"));
    let effect = designation_effect(&j.kind, v.severity.as_deref(), &v.verdict, Some(&j.object), claimed, Some(v.confidence), Some(&v.reasoning));
    // Prover rule detection from the current content (targets, links, pins), or the model's own flag.
    let proof_related = bundle.is_some_and(|b| is_proof_related(&b.finding)) || v.proof_related;
    // Bind the designation to the finding record the reviewer was sent (recorded at dispatch). A job dispatched before
    // that column existed falls back to the current record.
    let hash = if finding { j.finding_hash.clone().or_else(|| bundle.map(finding_content_hash)) } else { None };
    let prior = designation_row(ctx, &j.object)?;
    let applied = ctx.db.tx(|| {
        let updated = ctx.db.run(
            "UPDATE auto_review_jobs SET state = 'done', actual_micros = actual_micros + ?, updated_at = ?
          WHERE id = ? AND state = 'dispatched' AND updated_at = ?",
            params![number(cost), now, j.id, j.updated_at],
        )?;
        if updated == 0 {
            return Ok(false);
        }
        upsert_designation(ctx, DesignationUpsert {
            object: &j.object, kind: &j.kind, job: &j.id, content_hash: &j.content_hash, verdict: &v.verdict, severity: v.severity.clone().into(), confidence: v.confidence,
            duplicate_of: v.duplicate_of.clone().into(), citations: js::stringify(&json!(v.citations)), reasoning: &v.reasoning, model: &model, cost_micros: cost, effect, at: &now,
            proof_related, finding_hash: hash.as_deref(),
        })?;
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: "system:auto-review".into(), op: "auto-review.designate", object: j.object.clone(), prior_state: prior.map(|p| p.verdict),
            new_state: Some(v.verdict.clone()), request_id: request_id.into(), reason: None,
            data: json!({
                "job": j.id, "kind": j.kind, "content_hash": j.content_hash, "verdict": v.verdict, "severity": v.severity, "confidence": js::num(v.confidence),
                "duplicate_of": v.duplicate_of, "citations": v.citations, "reasoning": v.reasoning, "model": model, "cost_micros": js::num(cost), "effect": effect, "at": now,
                "proof_related": proof_related, "finding_hash": hash,
            }),
        })?;
        Ok(true)
    })?;
    if !applied {
        let state = ctx.db.get::<String>("SELECT state FROM auto_review_jobs WHERE id = ?", [&j.id])?;
        return Ok(json!({ "job": j.id, "ignored": true, "state": state }));
    }
    let posted = if hook(ctx, "scheduleResettle", &[request_id.into()]) { 0 } else { resettle(ctx, request_id)? };
    hook(ctx, "onResult", &[]);
    Ok(json!({ "job": j.id, "state": "done", "object": j.object, "verdict": v.verdict, "effect": effect, "advisory": proof_related, "ledger_posted": posted }))
}

// ---------------------------------------------------------------- maintainer actions

fn existing_designation(ctx: &Ctx, object: &str) -> Res<DesignationRow> {
    designation_row(ctx, object)?.ok_or_else(|| not_found(&format!("designation {object}")))
}

/// `shrincs-admin auto-review confirm <object>`: a maintainer confirms a provisional (high/critical) designation.
pub fn confirm_designation(ctx: &Ctx, object: &str, actor: &str, reason: &str, request_id: &str) -> Res<Value> {
    let d = existing_designation(ctx, object)?;
    if !d.needs_confirmation(claimed_severity_of(ctx.repo.as_deref(), object).as_deref()) {
        return invalid(format!("{object}: designation is not provisional"));
    }
    if d.confirmed_by.is_some_and(|by| !by.is_empty()) {
        return Ok(json!({ "object": object, "confirmed": true, "already": true }));
    }
    if js::trim(reason).is_empty() {
        return invalid("reason is required");
    }
    let now = ctx.now_iso();
    ctx.db.tx(|| {
        ctx.db.run("UPDATE designations SET confirmed_by = ?, confirmed_at = ? WHERE object = ?", [actor, &now, object])?;
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: actor.into(), op: "auto-review.confirm", object: object.into(), prior_state: Some("provisional".into()), new_state: Some("confirmed".into()),
            reason: Some(js::slice(reason, 0, 500).into_owned()), request_id: request_id.into(), data: json!({ "confirmed_by": actor, "confirmed_at": now }),
        })
    })?;
    Ok(json!({ "object": object, "confirmed": true, "ledger_posted": resettle(ctx, request_id)? }))
}

/// `shrincs-admin auto-review prover-verified <FND> --evidence "…"`: record that a completed proof development compiles
/// and the verifier agrees it is valid. Only then does a proof-related (advisory) designation take effect; high and
/// critical still need `confirm`. The evidence (CI run, commit, verifier) is public in the audit log.
pub fn prover_verified(ctx: &Ctx, object: &str, actor: &str, evidence: &str, request_id: &str) -> Res<Value> {
    let d = existing_designation(ctx, object)?;
    if d.proof_related != 1 {
        return invalid(format!("{object}: designation is not proof-related"));
    }
    if js::trim(evidence).is_empty() {
        return invalid("evidence is required (the proof development, its compiling CI run and the verifier's verdict)");
    }
    if d.prover_verified_by.is_some_and(|by| !by.is_empty()) {
        return Ok(json!({ "object": object, "prover_verified": true, "already": true }));
    }
    let now = ctx.now_iso();
    let evidence = js::slice(js::trim(evidence), 0, 2000);
    ctx.db.tx(|| {
        ctx.db.run("UPDATE designations SET prover_verified_by = ?, prover_verified_at = ?, prover_evidence = ? WHERE object = ?", [actor, &now, &evidence, object])?;
        append_audit(ctx, AuditInput {
            at: now.clone(), actor: actor.into(), op: "auto-review.prover-verified", object: object.into(), prior_state: Some("advisory".into()), new_state: Some("prover-verified".into()),
            reason: Some(js::slice(&evidence, 0, 500).into_owned()), request_id: request_id.into(), data: json!({ "by": actor, "at": now, "evidence": evidence }),
        })
    })?;
    Ok(json!({ "object": object, "prover_verified": true, "ledger_posted": resettle(ctx, request_id)? }))
}

/// `shrincs-admin auto-review clear <object>`: withdraw a designation (its effect and ledger entries reverse).
pub fn clear_designation(ctx: &Ctx, object: &str, actor: &str, reason: &str, request_id: &str) -> Res<Value> {
    let d = existing_designation(ctx, object)?;
    if js::trim(reason).is_empty() {
        return invalid("reason is required");
    }
    let now = ctx.now_iso();
    ctx.db.tx(|| {
        ctx.db.run("DELETE FROM designations WHERE object = ?", [object])?;
        append_audit(ctx, AuditInput {
            at: now, actor: actor.into(), op: "auto-review.clear", object: object.into(), prior_state: Some(d.verdict), new_state: Some("cleared".into()),
            reason: Some(js::slice(reason, 0, 500).into_owned()), request_id: request_id.into(), ..Default::default()
        })
    })?;
    Ok(json!({ "object": object, "cleared": true, "ledger_posted": resettle(ctx, request_id)? }))
}

/// A failure recorded before the Lambda told rejections apart (session 23): Bedrock refused the request before any
/// inference (a ValidationException, e.g. "`temperature` is deprecated for this model"), yet the worst case was booked.
/// Newer rows say MODEL_CALL_REJECTED in the Lambda and already book only real usage, so they are never reset.
pub fn failed_without_usage(error: Option<&str>) -> bool {
    static LEGACY_REJECTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!(
        r"^model call failed: (?:ValidationException: |AccessDeniedException: |ResourceNotFoundException: )?The model returned the following errors",
        r"|^model call failed: (?:ValidationException|AccessDeniedException|ResourceNotFoundException)(?-u:\b)",
    )).unwrap());
    error.is_some_and(|e| LEGACY_REJECTED.is_match(e))
}

/// `shrincs-admin auto-review retry [--object <ID>] [--dry-run]`: requeue `auto-review-failed` jobs. Spend wrongly
/// booked for a call the provider rejected before inference is reset to zero; any other recorded spend stays on the
/// row and the retry's cost is added to it. One audit row per requeued job.
pub fn retry_failed(ctx: &Ctx, object: Option<&str>, dry_run: bool, actor: &str, request_id: &str) -> Res<Value> {
    let rows = match object.filter(|o| !o.is_empty()) {
        Some(object) => {
            let rows = ctx.db.all::<JobRow>("SELECT * FROM auto_review_jobs WHERE state = 'auto-review-failed' AND object = ? ORDER BY created_at, id", [object])?;
            if rows.is_empty() {
                return Err(not_found(&format!("no auto-review-failed job for {object}")));
            }
            rows
        }
        None => ctx.db.all::<JobRow>("SELECT * FROM auto_review_jobs WHERE state = 'auto-review-failed' ORDER BY created_at, id", [])?,
    };
    let reset = |j: &JobRow| if failed_without_usage(j.error.as_deref()) { j.actual_micros } else { 0.0 };
    let retried: Vec<Value> = rows.iter().map(|j| {
        json!({ "job": j.id, "object": j.object, "reset_micros": js::num(reset(j)), "kept_micros": js::num(j.actual_micros - reset(j)) })
    }).collect();
    if !dry_run {
        let now = ctx.now_iso();
        ctx.db.tx(|| rows.iter().try_for_each(|j| {
            let (reset, kept) = (reset(j), j.actual_micros - reset(j));
            ctx.db.run(
                "UPDATE auto_review_jobs SET state = 'queued', reserved_micros = 0, actual_micros = ?, error = NULL, updated_at = ? WHERE id = ? AND state = 'auto-review-failed'",
                params![number(kept), now, j.id],
            )?;
            append_audit(ctx, AuditInput {
                at: now.clone(), actor: actor.into(), op: "auto-review.retry", object: j.object.clone(), prior_state: Some("auto-review-failed".into()), new_state: Some("queued".into()),
                reason: Some(js::slice(j.error.as_deref().unwrap_or(""), 0, 300).into_owned()), request_id: request_id.into(),
                data: json!({ "job": j.id, "prior_actual_micros": js::num(j.actual_micros), "reset_micros": js::num(reset), "kept_micros": js::num(kept) }),
            }).map(drop)
        }))?;
    }
    Ok(json!({ "retried": retried, "dry_run": dry_run }))
}

/// `env` is the process environment of the caller: the shrincs-admin CLI builds a context without the
/// dispatcher runtime, so it reports the configuration the API service would start with (same api.env).
pub fn auto_review_status(ctx: &Ctx, env: Option<Env>) -> Res<Value> {
    let cfg = match runtime(ctx) {
        Some(_) => Some((model(ctx).to_owned(), runtime_text(ctx, "functionName").map(str::to_owned))),
        None => env.and_then(auto_review_enabled).map(|s| (s.model, Some(s.function_name))),
    };
    let states = ctx.db.all::<(String, i64)>("SELECT state, COUNT(*) AS n FROM auto_review_jobs GROUP BY state ORDER BY state", [])?;
    let unconfirmed = ctx.db.all::<DesignationRow>("SELECT * FROM designations WHERE confirmed_by IS NULL ORDER BY object", [])?;
    let advisory = ctx.db.all::<String>("SELECT object FROM designations WHERE proof_related = 1 AND prover_verified_by IS NULL ORDER BY object", [])?;
    let provisional: Vec<&str> = unconfirmed.iter().filter(|r| r.needs_confirmation(claimed_severity_of(ctx.repo.as_deref(), &r.object).as_deref())).map(|r| r.object.as_str()).collect();
    let s = spend(ctx, ctx.now())?;
    Ok(json!({
        "enabled": cfg.is_some(), "model": cfg.as_ref().map(|c| &c.0), "function_name": cfg.as_ref().map(|c| &c.1), "jobs": states.into_iter().map(|(s, n)| (s, n.into())).collect::<Object>(),
        "spend_usd": { "day": js::num(s.day_micros / M), "month": js::num(s.month_micros / M) }, "limits_usd": limits(ctx), "provisional": provisional, "advisory": advisory,
    }))
}

// ---------------------------------------------------------------- rebuild replay (snapshot.ts)

/// Rebuild: one audit entry into the designations and jobs tables. True when it was an auto-review entry.
pub fn replay_auto_review(ctx: &Ctx, e: &AuditEntry) -> Res<bool> {
    // `String(d[key] ?? fallback)`.
    let or = |key: &str, fallback: &str| e.data.get(key).filter(|v| !v.is_null()).map_or_else(|| fallback.to_owned(), |v| js::string_of(Some(v)));
    let text = |key: &str| js::string_of(e.data.get(key));
    match e.op.as_str() {
        "auto-review.designate" => {
            let (job, kind, content_hash) = (text("job"), text("kind"), text("content_hash"));
            let cost = js::number_of(e.data.get("cost_micros").filter(|v| !v.is_null()).or(Some(&json!(0))));
            let confidence = js::number_of(e.data.get("confidence"));
            if !cost.is_finite() || !confidence.is_finite() {
                return Err(Error::Internal("SQLite bind parameter must be a finite number".into()));
            }
            upsert_designation(ctx, DesignationUpsert {
                object: &e.object, kind: &kind, job: &job, content_hash: &content_hash, verdict: &text("verdict"), severity: bind(e.data.get("severity"))?,
                confidence, duplicate_of: bind(e.data.get("duplicate_of"))?,
                citations: js::stringify(e.data.get("citations").filter(|v| !v.is_null()).unwrap_or(&json!([]))), reasoning: &or("reasoning", ""), model: &or("model", ""),
                cost_micros: cost, effect: &text("effect"), at: &or("at", &e.at), proof_related: e.data.get("proof_related") == Some(&Value::Bool(true)),
                finding_hash: e.data.get("finding_hash").and_then(Value::as_str),
            })?;
            ctx.db.run(
                "INSERT INTO auto_review_jobs (id, kind, object, content_hash, state, actual_micros, day, month, created_at, updated_at)
            VALUES (?, ?, ?, ?, 'done', ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET state = 'done', actual_micros = excluded.actual_micros",
                params![job, kind, e.object, content_hash, number(cost), js::slice(&e.at, 0, 10), js::slice(&e.at, 0, 7), e.at, e.at],
            )?;
        }
        "auto-review.confirm" => {
            ctx.db.run("UPDATE designations SET confirmed_by = ?, confirmed_at = ? WHERE object = ?", [&or("confirmed_by", &e.actor), &or("confirmed_at", &e.at), &e.object])?;
        }
        "auto-review.prover-verified" => {
            ctx.db.run(
                "UPDATE designations SET prover_verified_by = ?, prover_verified_at = ?, prover_evidence = ? WHERE object = ?",
                [&or("by", &e.actor), &or("at", &e.at), &or("evidence", ""), &e.object],
            )?;
        }
        "auto-review.clear" => {
            ctx.db.run("DELETE FROM designations WHERE object = ?", [&e.object])?;
        }
        // Queue state is operational; a rebuilt API re-queues from the next import.
        "auto-review.enqueue" | "auto-review.dispatch" | "auto-review.fail" | "auto-review.backfill" | "auto-review.budget" | "auto-review.retry" => {}
        _ => return Ok(false),
    }
    Ok(true)
}
