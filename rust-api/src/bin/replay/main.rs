//! Runs the recorded traces against the Rust code and compares every byte. See "The replay tool" in PORTING.md.
//! A step is an HTTP request, or a direct call of an API function by a test: calls/ maps those to Rust functions.
//!
//! One app and one in-memory database per trace file, files in parallel. A step that fails is counted once: the recorded
//! database is loaded after it, so the next step starts from the right state.
mod calls;
mod parts;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, value::RawValue};
use shrincs_api::{
    app::{Lane, lane}, checker::{model::{GovernanceRoster, RepoContent}, policy::Policy}, context::{ApiConfig, ApiSecrets, App, CallError, Content, Flags, Host, Loader, Memory, Outbound},
    db::{Db, Shared, open_db, open_image}, http_boundary::{RawRequest, Reply}, js, links, snapshot_service::SnapshotService, util::{ApiError, Category, Error, Object, Res},
};
use parking_lot::Mutex;
use rusqlite::types::ValueRef;
use sha2::{Digest, Sha256};
use std::{
    borrow::Cow, collections::{BTreeMap, BTreeSet, HashMap}, io::Read, panic::{AssertUnwindSafe, catch_unwind}, path::{Path, PathBuf}, process::ExitCode,
    sync::{Arc, LazyLock, atomic::{AtomicUsize, Ordering}}, time::Instant,
};

const USAGE: &str = "usage: replay [options]
  -r, --route TEXT   only steps whose route contains TEXT, such as 'leases/claim', 'GET /api/v1/me', 'call:settle.' or
                     'call:settle.settleLedger' (repeat for several)
  -p, --part N       only steps that count for part N of the plan
  -t, --test TEXT    only traces whose test name contains TEXT
      --trace ID     only this trace file, or one step of it: ID or ID/3
  -n, --show N       failing steps to print (default 10)
      --501          print steps that failed because something is not ported, too
  -f, --full         do not shorten values; with --trace, also print what each step sent and expects
  -s, --summary      only the totals
      --failing      in the table, only routes with a failing step
      --dir DIR      traces (default: $ORACLE_TRACES or ~/.cache/shrincs-rust-oracle/traces)
exit code: 0 when every selected step passes";

#[derive(Default)]
struct Options {
    routes: Vec<String>,
    part: Option<u8>,
    test: Option<String>,
    trace: Option<String>,
    step: Option<usize>,
    show: usize,
    not_ported: bool,
    full: bool,
    summary: bool,
    failing: bool,
    dir: PathBuf,
}

impl Options {
    /// Whether steps of this route or function are wanted.
    fn wants(&self, name: &str) -> bool {
        (self.routes.is_empty() || self.routes.iter().any(|r| name.contains(r.as_str()))) && self.part.is_none_or(|p| parts::part_of(name) == p)
    }
}

// ---- the trace format ------------------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Step<'a> {
    #[serde(borrow)]
    test: Cow<'a, str>,
    #[serde(borrow)]
    step: Cow<'a, str>,
    at: i64,
    #[serde(borrow)]
    pre: Pre<'a>,
    calls: Vec<Value>,
    randoms: Vec<f64>,
    drawn: usize,
    req: Option<Request>,
    res: Option<Response>,
    call: Option<DirectCall>,
    out: Option<Object>,
    /// Content the step itself replaced.
    #[serde(default)]
    loaded: Loaded,
    #[serde(borrow)]
    post: HashMap<String, &'a RawValue>,
}

/// A field that is there, also as `null`.
fn given<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

/// State to set before the step. Absent = unchanged.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pre<'a> {
    #[serde(borrow, default)]
    db: HashMap<String, &'a RawValue>,
    policy: Option<Value>,
    governance: Option<Value>,
    /// `null`: the test took the content away.
    #[serde(default, deserialize_with = "given")]
    repo: Option<Value>,
    config: Option<ApiConfig>,
    secrets: Option<ApiSecrets>,
    repo_root: Option<String>,
    flags: Option<Flags>,
    /// Every table, index and trigger, when a test changed one.
    schema: Option<Vec<SchemaObject>>,
}

/// `fn(ctx, ...args)`: `function` is "file.name".
#[derive(Deserialize)]
struct DirectCall {
    #[serde(rename = "fn")]
    function: String,
    args: Vec<Value>,
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Loaded {
    policy: Option<Value>,
    governance: Option<Value>,
    repo: Option<Value>,
}

#[derive(Deserialize)]
struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Option<Body>,
}
#[derive(Deserialize)]
struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Body,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Body {
    Text(String),
    Base64(String),
}
impl Body {
    fn bytes(&self) -> Vec<u8> {
        match self {
            Body::Text(s) => js::Utf8::into_utf8(s.clone()),
            Body::Base64(s) => base64::Engine::decode(&base64::engine::general_purpose::STANDARD, s).expect("base64 body"),
        }
    }
}

/// Steps that cannot give the recorded answer, and why. They still count as failing.
const UNPLAYABLE: &[(&str, &str)] = &[
    ("xBuwgPkIaLXDjPtt/0", "the test aborts the request; the trace does not record that (499 without headers)"),
    ("p0Nv7-CKnIrCd8lr/1", "the test shuts the app down before the request; that is not recorded"),
    ("jVRbuN5eZkb8mtSG/2", "three requests overlap during one GitHub call; the trace holds one request and not the call"),
    ("CeSe3u0mn2hinaB5/2", "as jVRbuN5eZkb8mtSG/2, with a shutdown during the call"),
    ("o-kbcN8bGGoIIOyl/0", "the test starts a poll outside the recorder and repeats it meanwhile"),
    ("9b79GGehD8A0Sxk7/0", "the test starts a poll outside the recorder and repeats it meanwhile"),
    ("GNoRGL3FoqUV4tmv/0", "reads signed releases from a temporary directory that is gone"),
    ("IBtpTOhmZYQ3xYxN/0", "as GNoRGL3FoqUV4tmv/0"),
    ("WmOZhFhmqnsI39YW/0", "as GNoRGL3FoqUV4tmv/0"),
    ("WmOZhFhmqnsI39YW/1", "as GNoRGL3FoqUV4tmv/0"),
    ("WmOZhFhmqnsI39YW/2", "as GNoRGL3FoqUV4tmv/0"),
    ("WmOZhFhmqnsI39YW/3", "as GNoRGL3FoqUV4tmv/0"),
    ("WOiRePxR5pEw7bAe/36", "reads protocol/protocol.txt from a temporary copy of the fixture that is gone"),
    ("WOiRePxR5pEw7bAe/37", "as WOiRePxR5pEw7bAe/36"),
    ("WOiRePxR5pEw7bAe/38", "as WOiRePxR5pEw7bAe/36"),
    ("WOiRePxR5pEw7bAe/44", "the work packet hashes a finding file in the same directory"),
    ("6pR8EvjbTp8z0fx6/2", "reads evidence files from a temporary directory that is gone"),
    ("6pR8EvjbTp8z0fx6/3", "as 6pR8EvjbTp8z0fx6/2"),
    ("fSR-WSeZ9ywcU9uM/0", "a search without a seed takes the real time, which the trace does not hold (2026-12-16T04:12:33.161Z gives its seed)"),
    ("fSR-WSeZ9ywcU9uM/1", "as fSR-WSeZ9ywcU9uM/0, at 04:12:33.167Z"),
    ("AerQkYXRmTxJ4BDw/10", "the test replaces db.prepare to make one query return nothing, so that the insert meets a taken slot"),
    ("G0YOs9bEXs0p9M68/0", "the test runs on the real clock, which moved by 1 ms between the recorder's reading and the function's"),
    ("1Aa_S-YUGL42aY7e/0", "three sign-ins overlap; the trace holds the draws of all and the answer of one"),
    ("shLNCLG5AxtMFYeA/1", "three requests overlap; the trace counts the draws of all"),
    ("tserF1gwDkpNYzNH/1", "as shLNCLG5AxtMFYeA/1"),
    ("AvfJYKbGZbLsheJU/4", "reads a template from a temporary directory that is gone"),
    ("VaS2pPjBRc4ZPyss/7", "as AvfJYKbGZbLsheJU/4"),
    // Auto-review dispatch. tests/dispatch.rs checks the rule behind each of the next six against the port.
    ("1c9MjhofXw9wh7GR/2", "two dispatch passes overlap; the trace holds the result of one and the outbound calls of both"),
    ("EJDuK3TzmJZN588T/0", "the test starts the shutdown during the first invoke; that is not recorded"),
    ("eBk3Goh6b6F0t6LB/2", "the test applies the job's result while the invoke runs; only its log line is recorded"),
    ("hh53rQYrGRI0tQV2/2", "as eBk3Goh6b6F0t6LB/2"),
    ("PK1Ywtism7u4zypF/2", "reading $metadata of the test's error throws; JSON cannot hold that, and the recorded error has no such field"),
    ("zY9ORQL2tDK8Q_PV/2", "reading $metadata.httpStatusCode of the test's error throws; the recorded error has an empty $metadata"),
    ("3jpF9F-ReKYkajYW/2", "two more requests overlap this one: the trace counts the draws of their request IDs, and holds neither of them"),
    ("BxnbZ6_c_YKt8AtU/2", "as 3jpF9F-ReKYkajYW/2"),
    ("M3Aol8F1acKyfRPl/3", "two requests overlap this one; the trace holds one answer and the outbound calls of all"),
    ("PlxDlnzyeCPFRHe1/0", "the test puts a stand-in for the read worker, which answers {} after 1,200 ms and says how much of that was work; neither is recorded"),
    ("PlxDlnzyeCPFRHe1/1", "as PlxDlnzyeCPFRHe1/0"),
    ("PlxDlnzyeCPFRHe1/2", "as PlxDlnzyeCPFRHe1/0"),
    ("PlxDlnzyeCPFRHe1/3", "as PlxDlnzyeCPFRHe1/0"),
    ("WX6fbDQMeYOca_VM/0", "a read worker answers and draws its boundary itself, unseen by the recorder; the same call on the main thread, next in the trace, passes"),
    ("WX6fbDQMeYOca_VM/2", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/4", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/6", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/8", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/10", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/12", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/14", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/16", "as WX6fbDQMeYOca_VM/0"),
    ("WX6fbDQMeYOca_VM/19", "as WX6fbDQMeYOca_VM/0"),
];

// ---- the host of one step --------------------------------------------------------------------------------------------

/// What the current step may ask for, and what it did ask for.
#[derive(Default)]
struct Script {
    at: i64,
    step: String,
    draws: usize,
    randoms: Vec<f64>,
    random_used: usize,
    calls: Vec<Value>,
    call_used: usize,
    /// The first call that does not match the trace.
    mismatch: Option<String>,
    memory: Memory,
    /// An answer was recorded as an Effect that had not run: its value is nowhere.
    unrecorded: bool,
}
#[derive(Clone, Default)]
struct Player(Arc<Mutex<Script>>);

impl Script {
    fn start_over(&mut self) {
        (self.draws, self.random_used) = (1, 0);
    }
    /// Draw `i` of a step, block `b`, is SHA-256("<step>:<i>:<b>"), cut to length.
    fn draw(&mut self, n: usize) -> Vec<u8> {
        let i = self.draws;
        self.draws += 1;
        (0..n.div_ceil(32).max(1)).flat_map(|b| Sha256::digest(format!("{}:{i}:{b}", self.step))).take(n).collect()
    }
}

impl Host for Player {
    fn now(&self) -> i64 {
        self.0.lock().at
    }
    fn random(&self) -> f64 {
        let mut s = self.0.lock();
        s.random_used += 1;
        s.randoms.get(s.random_used - 1).copied().unwrap_or(0.0)
    }
    fn random_bytes(&self, n: usize) -> Vec<u8> {
        // A snapshot built beside the requests draws in its own thread, as the TypeScript worker does: the trace has none of it.
        if std::thread::current().name() == Some("snapshot") { vec![7; n] } else { self.0.lock().draw(n) }
    }
    fn memory(&self) -> Memory {
        self.0.lock().memory
    }
}

/// What `process.memoryUsage()` gave: only the recorded live status shows it, rounded to 0.1 MB.
fn recorded_memory(step: &Step) -> Option<Memory> {
    let (Some(Body::Text(text)), true) = (step.res.as_ref().map(|r| &r.body), step.req.as_ref()?.path.starts_with("/api/v1/status/live")) else { return None };
    let m = js::parse(text)?.pointer("/service/memory")?.clone();
    let bytes = |k: &str| js::number_of(m.get(k)) * 1024.0 * 1024.0;
    Some(Memory { rss: bytes("rss_mb"), heap_used: bytes("heap_used_mb"), heap_total: bytes("heap_total_mb") })
}

impl Outbound for Player {
    fn call(&self, dep: &str, function: &str, args: &[Value]) -> Result<Value, CallError> {
        let mut s = self.0.lock();
        let made = format!("{dep}.{function}({})", args.iter().map(js::stringify).collect::<Vec<_>>().join(", "));
        let Some(want) = s.calls.get(s.call_used).cloned() else {
            let text = format!("call {}: not in the trace: {made}", s.call_used);
            s.mismatch.get_or_insert(text);
            return Err(CallError::Other(serde_json::json!({ "message": "not in the trace" })));
        };
        s.call_used += 1;
        // An issue filer may offer an operation as a Promise (`create`) and as an Effect (`createEffect`).
        let named = want["fn"].as_str().is_some_and(|f| f == function || dep == "issueFiler" && f.strip_suffix("Effect") == Some(function));
        let same = want["dep"] == dep && named && want["args"].as_array().is_some_and(|a| a.iter().map(js::stringify).eq(args.iter().map(js::stringify)));
        if !same {
            let text = format!("call {}: {made}\n      trace: {}.{}({})", s.call_used - 1, want["dep"].as_str().unwrap_or(""), want["fn"].as_str().unwrap_or(""), js::stringify(&want["args"]));
            s.mismatch.get_or_insert(text);
            return Err(CallError::Other(serde_json::json!({ "message": "differs from the trace" })));
        }
        if let Some(e) = want.get("err") {
            return Err(recorded_error(e));
        }
        // The call was made, and the step ended without an answer.
        if want.get("ok").is_none() {
            return Err(CallError::Pending);
        }
        // The tests' stand-in for GitHub (api/test/helpers.ts) makes a device code from 6 random bytes of the step's stream, so the
        // replay must make that draw too. Another client gives a code of its own.
        if function == "startDeviceFlow" {
            let i = s.draws;
            let code = format!("dc_{}", shrincs_api::util::hex(&s.draw(6)));
            if want["ok"]["device_code"] != code.as_str() {
                s.draws = i;
            }
        }
        // A dependency that returns an Effect is recorded as its Exit.
        let ok = &want["ok"];
        match (ok["_id"].as_str(), ok["_tag"].as_str()) {
            (Some("Exit"), Some("Success")) => Ok(ok["value"].clone()),
            (Some("Effect"), _) => {
                s.unrecorded = true;
                Err(CallError::Other(serde_json::json!({ "message": "recorded before it ran" })))
            }
            (Some("Exit"), _) => Err(CallError::Other(ok["cause"]["reasons"][0]["error"].clone())),
            _ if dep == "issueFiler" && function == "searchOpenBugs" => Ok(without_created(ok, &s.calls[s.call_used..])),
            _ => Ok(ok.clone()),
        }
    }
}

/// The open issues as they were at the search. The tests' issue filer (api/test/bugreport.test.ts) answers with its own list,
/// and the recorder wrote that list down at the end of the step, after `create` had added to it. So the issue that a later
/// `create` of the same step made is in the trace, and was not in the answer.
fn without_created(open: &Value, later: &[Value]) -> Value {
    let made = |i: &Value| later.iter().any(|c| {
        c["fn"] == "create" && c["ok"].is_object() && i["number"] == c["ok"]["number"] && i["url"] == c["ok"]["url"] && i["title"] == c["args"][0]
    });
    open.as_array().map_or_else(|| open.clone(), |list| list.iter().filter(|i| !made(i)).cloned().collect())
}

/// Serves what the recorded step loaded. Content that came out the same as before is not in the trace: that is `current`.
#[derive(Clone, Default)]
struct Served(Arc<Mutex<Option<Content>>>);
impl Served {
    fn content(&self) -> Content {
        self.0.lock().clone().expect("content of the step")
    }
}
impl Loader for Served {
    fn repo(&self, _: &str) -> Res<Arc<RepoContent>> {
        self.content().repo.ok_or(Error::Internal("the trace has no content".into()))
    }
    fn governance(&self, _: &str) -> Res<Arc<GovernanceRoster>> {
        Ok(self.content().governance)
    }
    fn policy(&self, _: &str) -> Res<Arc<Policy>> {
        Ok(self.content().policy)
    }
}

pub fn read_repo(v: Value) -> Option<Arc<RepoContent>> {
    Option::<RepoContent>::deserialize(v).expect("repo").map(|r| Arc::new(RepoContent { root: local_root(&r.root), ..r }))
}

/// Parts of the content that are not what the step should have left in force.
fn content_difference(ours: &Content, want: &Content) -> Option<String> {
    let text = |v: serde_json::Result<Value>| js::stringify(&v.unwrap());
    let part = |name: &str, same: bool, a: &dyn Fn() -> String, b: &dyn Fn() -> String| {
        if same { return None }
        let (a, b) = (a(), b());
        (a != b).then(|| text_difference(&format!("content: {name} "), &a, &b, false))
    };
    let same_repo = match (&ours.repo, &want.repo) { (Some(a), Some(b)) => Arc::ptr_eq(a, b), (a, b) => a.is_none() && b.is_none() };
    part("policy", Arc::ptr_eq(&ours.policy, &want.policy), &|| js::stringify(&ours.policy.0), &|| js::stringify(&want.policy.0))
        .or_else(|| part("governance", Arc::ptr_eq(&ours.governance, &want.governance), &|| text(serde_json::to_value(&ours.governance)), &|| text(serde_json::to_value(&want.governance))))
        .or_else(|| part("repo", same_repo, &|| text(serde_json::to_value(&ours.repo)), &|| text(serde_json::to_value(&want.repo))))
}

fn recorded_error(e: &Value) -> CallError {
    let text = |k: &str| e.get(k).and_then(Value::as_str).map(str::to_owned);
    match text("category").and_then(|c| Category::parse(&c)) {
        Some(category) => CallError::Api(ApiError {
            reason: text("reason"), retry_after: e["retryAfter"].as_f64(), status: e["httpStatus"].as_u64().map_or(category.status(), |s| s as u16), ..ApiError::bare(category)
        }),
        None => CallError::Other(e.clone()),
    }
}

// ---- the database ----------------------------------------------------------------------------------------------------

/// The migrated schema, made once and copied into each trace's database.
static TEMPLATE: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let db = open_db(None).expect("migrations");
    let mut c = db.lock();
    c.serialize("main").expect("serialize").to_vec()
});

struct Tables {
    db: Shared,
    /// Rows of every table as the trace has them now, as JSON text.
    expected: HashMap<String, String>,
    /// AUTOINCREMENT counters before the step.
    sequences: Vec<(String, i64)>,
    touched: Arc<Mutex<BTreeSet<String>>>,
}

impl Tables {
    fn new() -> Tables {
        let db = open_image(&TEMPLATE).expect("database");
        let touched = Arc::new(Mutex::new(BTreeSet::new()));
        let mut expected = HashMap::new();
        {
            let c = db.lock();
            let names: Vec<String> = query(&c, "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'", |r| r.get(0));
            for n in names {
                let rows = dump(&c, &n);
                expected.insert(n, rows);
            }
        }
        Tables { db, expected, sequences: vec![], touched }
    }

    /// Begins to note the tables that change, and lets the app note the rows, as on the server.
    fn watch(&self, app: &App) {
        let t = self.touched.clone();
        links::watch(app, &self.db, move |table| {
            let mut t = t.lock();
            if !t.contains(table) {
                t.insert(table.to_owned());
            }
        });
    }

    /// Gives the database the tables, indexes and triggers of the trace.
    fn set_schema(&mut self, want: &[SchemaObject]) {
        let c = self.db.lock();
        for o in schema(&c).iter().filter(|o| !want.contains(o)) {
            // Dropping a table takes its indexes and triggers with it.
            c.execute_batch(&o.drop_sql()).unwrap();
            if o.kind == "table" {
                self.expected.remove(&o.name);
            }
        }
        let have = schema(&c);
        for o in want.iter().filter(|o| !have.contains(o)) {
            c.execute_batch(&o.create_sql()).unwrap();
            if o.kind == "table" {
                self.expected.insert(o.name.clone(), "[]".into());
            }
        }
    }

    /// Replaces the rows of a table.
    fn load(&mut self, table: &str, rows: &str) {
        self.write(table, rows);
        self.expected.insert(table.to_owned(), rows.to_owned());
    }

    fn write(&self, table: &str, rows: &str) {
        let c = self.db.lock();
        // `audit` and `ledger` have triggers against changes, and a test may have added one.
        let triggers: Vec<SchemaObject> = schema(&c).into_iter().filter(|o| o.kind == "trigger" && o.table == table).collect();
        c.execute_batch("BEGIN").unwrap();
        triggers.iter().for_each(|t| c.execute_batch(&t.drop_sql()).unwrap());
        c.execute(&format!("DELETE FROM \"{table}\""), []).unwrap();
        let rows: Vec<Vec<Value>> = serde_json::from_str(rows).expect("rows");
        // SQLite can hold an infinity, JSON cannot: the recorder wrote null. A null where none is allowed was one.
        let required = query(&c, &format!("SELECT \"notnull\" FROM pragma_table_info('{table}')"), |r| r.get::<_, bool>(0));
        let value = |(v, required): (&Value, &bool)| if v.is_null() && *required { rusqlite::types::Value::Real(f64::INFINITY) } else { sql_value(v) };
        if let Some(first) = rows.first() {
            let mut insert = c.prepare(&format!("INSERT INTO \"{table}\" VALUES ({})", vec!["?"; first.len()].join(","))).unwrap_or_else(|e| panic!("{table}: {e}"));
            for row in &rows {
                insert.execute(rusqlite::params_from_iter(row.iter().zip(&required).map(value))).unwrap_or_else(|e| panic!("{table}: {e}"));
            }
        }
        triggers.iter().for_each(|t| c.execute_batch(&t.create_sql()).unwrap());
        c.execute_batch("COMMIT").unwrap();
    }

    /// Tables whose rows differ from the trace after a step: (table, ours, theirs). `post` becomes the expected state.
    fn check(&mut self, post: &HashMap<String, &RawValue>, all: bool) -> Vec<(String, String, String)> {
        for (t, rows) in post {
            self.expected.insert(t.clone(), rows.get().to_owned());
        }
        let touched = std::mem::take(&mut *self.touched.lock());
        let c = self.db.lock();
        // The hook does not see a DELETE without WHERE: look for tables that are empty and should not be.
        let emptied = |t: &String, rows: &String| rows != "[]" && !c.prepare_cached(&format!("SELECT 1 FROM \"{t}\" LIMIT 1")).unwrap().exists([]).unwrap();
        let names: BTreeSet<String> = self.expected.iter().filter(|(t, rows)| all || touched.contains(*t) || post.contains_key(*t) || emptied(t, rows)).map(|e| e.0.clone()).collect();
        names.into_iter().filter_map(|t| {
            let (ours, theirs) = (dump(&c, &t), &self.expected[&t]);
            (ours != *theirs).then(|| (t, ours, theirs.clone()))
        }).collect()
    }

    fn before_step(&mut self) {
        self.touched.lock().clear();
        self.sequences = query(&self.db.lock(), "SELECT name, seq FROM sqlite_sequence", |r| Ok((r.get(0)?, r.get(1)?)));
    }

    /// Loads the recorded rows over ours. The counters go back first: a row that should not exist must not use up a number.
    /// Loading the rows then raises them to the highest number in use.
    fn restore(&mut self, tables: &[(String, String, String)]) {
        if !tables.is_empty() {
            let c = self.db.lock();
            c.execute("DELETE FROM sqlite_sequence", []).unwrap();
            for (name, seq) in &self.sequences {
                c.execute("INSERT INTO sqlite_sequence (name, seq) VALUES (?, ?)", rusqlite::params![name, seq]).unwrap();
            }
        }
        tables.iter().for_each(|(t, _, rows)| self.write(t, rows));
        self.touched.lock().clear();
    }
}

#[derive(Clone, PartialEq, Deserialize)]
struct SchemaObject {
    #[serde(rename = "type")]
    kind: String,
    name: String,
    table: String,
    sql: String,
    /// 1 for an object of the connection only.
    temp: i64,
}
impl SchemaObject {
    fn drop_sql(&self) -> String {
        format!("DROP {} IF EXISTS \"{}\"", self.kind, self.name)
    }
    fn create_sql(&self) -> String {
        if self.temp == 1 { self.sql.replacen("CREATE ", "CREATE TEMP ", 1) } else { self.sql.clone() }
    }
}
fn schema(c: &rusqlite::Connection) -> Vec<SchemaObject> {
    ["sqlite_master", "sqlite_temp_master"].iter().enumerate().flat_map(|(temp, m)| {
        query(c, &format!("SELECT type, name, tbl_name, sql FROM {m} WHERE sql IS NOT NULL ORDER BY name"), |r| {
            Ok(SchemaObject { kind: r.get(0)?, name: r.get(1)?, table: r.get(2)?, sql: r.get(3)?, temp: temp as i64 })
        })
    }).collect()
}

fn sql_value(v: &Value) -> rusqlite::types::Value {
    use rusqlite::types::Value as Sql;
    match v {
        Value::Null => Sql::Null,
        Value::Number(n) => n.as_i64().map_or_else(|| Sql::Real(n.as_f64().unwrap()), Sql::Integer),
        Value::String(s) => Sql::Text(js::to_utf8(s).into_owned()),
        Value::Object(o) => Sql::Blob(base64::Engine::decode(&base64::engine::general_purpose::STANDARD, o["base64"].as_str().unwrap()).unwrap()),
        _ => panic!("row value {v}"),
    }
}

fn query<T>(c: &rusqlite::Connection, sql: &str, f: impl FnMut(&rusqlite::Row) -> rusqlite::Result<T>) -> Vec<T> {
    c.prepare(sql).unwrap().query_map([], f).unwrap().collect::<Result<_, _>>().unwrap()
}

/// Every row as the recorder writes it: JSON arrays of values in column order, in the order of a plain SELECT.
fn dump(c: &rusqlite::Connection, table: &str) -> String {
    let mut s = c.prepare_cached(&format!("SELECT * FROM \"{table}\"")).unwrap();
    let n = s.column_count();
    let mut rows = s.query([]).unwrap();
    let mut out = String::from("[");
    while let Some(r) = rows.next().unwrap() {
        out.push_str(if out.len() > 1 { ",[" } else { "[" });
        for i in 0..n {
            if i > 0 {
                out.push(',');
            }
            match r.get_ref_unwrap(i) {
                ValueRef::Null => out.push_str("null"),
                ValueRef::Integer(n) => out.push_str(&n.to_string()),
                ValueRef::Real(f) if !f.is_finite() => out.push_str("null"),
                ValueRef::Real(f) => out.push_str(&js::number_text(f)),
                ValueRef::Text(t) => js::quote(&js::from_utf8(t), &mut out),
                ValueRef::Blob(b) => out.push_str(&format!("{{\"base64\":\"{}\"}}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b))),
            }
        }
        out.push(']');
    }
    out.push(']');
    out
}

// ---- differences -----------------------------------------------------------------------------------------------------

fn short(s: &str, full: bool) -> String {
    if full || s.chars().count() <= 160 { s.to_owned() } else { format!("{}... ({} chars)", s.chars().take(160).collect::<String>(), s.chars().count()) }
}

/// The text around the first character that differs.
fn around(a: &str, b: &str, full: bool) -> (String, String) {
    let same = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    if full || same < 80 {
        return (short(a, full), short(b, full));
    }
    let cut = |s: &str| format!("...{}", short(&s.chars().skip(same - 40).collect::<String>(), false));
    (cut(a), cut(b))
}

/// The first place where two JSON values differ: (path, ours, theirs). Key order counts.
fn json_difference(a: &Value, b: &Value, path: String) -> Option<(String, String, String)> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in y {
                match x.get(k) {
                    Some(w) => if let Some(d) = json_difference(w, v, format!("{path}.{k}")) { return Some(d) },
                    None => return Some((format!("{path}.{k}"), "(missing)".into(), js::stringify(v))),
                }
            }
            if let Some((k, v)) = x.iter().find(|(k, _)| !y.contains_key(*k)) {
                return Some((format!("{path}.{k}"), js::stringify(v), "(missing)".into()));
            }
            let keys = |o: &serde_json::Map<String, Value>| o.keys().cloned().collect::<Vec<_>>().join(", ");
            (!x.keys().eq(y.keys())).then(|| (format!("{path} key order"), keys(x), keys(y)))
        }
        (Value::Array(x), Value::Array(y)) => {
            let d = x.iter().zip(y).enumerate().find_map(|(i, (v, w))| json_difference(v, w, format!("{path}[{i}]")));
            d.or_else(|| (x.len() != y.len()).then(|| (format!("{path} length"), x.len().to_string(), y.len().to_string())))
        }
        _ => (a != b).then(|| (path, js::stringify(a), js::stringify(b))),
    }
}

fn text_difference(what: &str, ours: &str, theirs: &str, full: bool) -> String {
    let parsed = (js::parse(ours), js::parse(theirs));
    let (path, a, b) = match parsed {
        (Some(a), Some(b)) if a.is_object() || a.is_array() => json_difference(&a, &b, String::new()).unwrap_or(("".into(), ours.into(), theirs.into())),
        _ => (String::new(), ours.to_owned(), theirs.to_owned()),
    };
    let (a, b) = around(&a, &b, full);
    format!("{what}{path}\n      rust:  {a}\n      trace: {b}")
}

static COLUMNS: LazyLock<HashMap<String, Vec<String>>> = LazyLock::new(|| {
    let db = open_db(None).expect("migrations");
    let c = db.lock();
    let tables: Vec<String> = query(&c, "SELECT name FROM sqlite_master WHERE type = 'table'", |r| r.get(0));
    tables.into_iter().map(|t| { let cols = query(&c, &format!("SELECT name FROM pragma_table_info('{t}')"), |r| r.get(0)); (t, cols) }).collect()
});

fn table_difference(table: &str, ours: &str, theirs: &str, full: bool) -> String {
    let rows = |s: &str| serde_json::from_str::<Vec<Vec<Value>>>(&js::unescape_halves(s)).unwrap();
    let (a, b) = (rows(ours), rows(theirs));
    let first = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
    let what = format!("table {table}, row {first} (rust {} rows, trace {})", a.len(), b.len());
    match (a.get(first), b.get(first)) {
        (Some(x), Some(y)) => {
            let i = x.iter().zip(y).position(|(v, w)| v != w).unwrap_or(0);
            let text = |v: &Value| v.as_str().map_or_else(|| js::stringify(v), str::to_owned);
            text_difference(&format!("{what}, column {} ", COLUMNS[table][i]), &text(&x[i]), &text(&y[i]), full)
        }
        (x, y) => {
            let text = |r: Option<&Vec<Value>>| r.map_or("(no row)".into(), |r| short(&js::stringify(&r.clone().into()), full));
            format!("{what}\n      rust:  {}\n      trace: {}", text(x), text(y))
        }
    }
}

fn show(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// What a step gave back.
enum Given {
    Reply(Reply),
    Out(Res<Value>),
}

/// The first difference between two replies, the body before the headers.
fn status_difference(ours: &Reply, want: &Response, full: bool) -> Option<String> {
    (ours.status != want.status).then(|| {
        format!("status: rust {}, trace {}\n      rust:  {}\n      trace: {}", ours.status, want.status, short(&show(&ours.body), full), short(&show(&want.body.bytes()), full))
    })
}
fn body_difference(ours: &Reply, want: &Response, full: bool) -> Option<String> {
    let theirs = want.body.bytes();
    // Two compressors make different bytes of one text.
    let zipped = want.headers.iter().any(|h| h.0 == "content-encoding" && h.1 == "gzip");
    let unzipped = |b: &[u8]| { let mut out = vec![]; flate2::read::GzDecoder::new(b).read_to_end(&mut out).map_or_else(|_| b.to_vec(), |_| out) };
    let (ours, theirs) = if zipped { (unzipped(&ours.body), unzipped(&theirs)) } else { (ours.body.to_vec(), theirs) };
    (ours != theirs).then(|| text_difference("body ", &show(&ours), &show(&theirs), full))
}
fn header_difference(ours: &Reply, want: &Response, full: bool) -> Option<String> {
    // Web `Headers` list names in order, with every Set-Cookie on its own at the end of its name's group.
    let sorted = |h: &[(String, String)]| { let mut h = h.to_vec(); h.sort_by(|a, b| a.0.cmp(&b.0)); h };
    let (ours, want) = (sorted(&ours.headers), sorted(&want.headers));
    (ours != want).then(|| {
        let only = |a: &[(String, String)], b: &[(String, String)]| a.iter().filter(|h| !b.contains(h)).map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(" | ");
        format!("headers\n      rust:  {}\n      trace: {}", short(&only(&ours, &want), full), short(&only(&want, &ours), full))
    })
}

/// The first difference between the result of a direct call and its recorded `ok` or `err`.
fn result_difference(ours: &Res<Value>, want: &Object, full: bool) -> Option<String> {
    match (ours, want.get("ok"), want.get("err")) {
        (_, None, None) => Some("the trace has neither `ok` nor `err`".into()),
        (Ok(a), Some(b), _) => {
            let (a, b) = (js::stringify(a), js::stringify(&json_numbers(b)));
            (a != b).then(|| text_difference("result ", &a, &b, full))
        }
        (Err(e), _, Some(b)) => {
            let a = error_value(e);
            // SQLite and others add fields of their own; only an ApiError has to match in every field.
            if b.get("category").is_none() {
                return (a["message"] != b["message"]).then(|| format!("error\n      rust:  {}\n      trace: {}", a["message"], b["message"]));
            }
            json_difference(&a, b, String::new()).filter(|d| !d.0.ends_with(" key order")).map(|(path, a, b)| format!("error {path}\n      rust:  {a}\n      trace: {b}"))
        }
        (Ok(a), _, Some(b)) => Some(format!("result: rust returned, trace threw\n      rust:  {}\n      trace: {}", short(&js::stringify(a), full), short(&js::stringify(b), full))),
        (Err(e), b, _) => {
            Some(format!("result: rust failed, trace returned\n      rust:  {}\n      trace: {}", js::stringify(&error_value(e)), short(&b.map_or_else(String::new, js::stringify), full)))
        }
    }
}

/// The result with every `{"$": "number"}` (an infinity or NaN) as null, which is what both versions send. A Rust `Value` has no infinity.
fn json_numbers(v: &Value) -> Value {
    match v {
        Value::Object(o) if o.get("$").is_some_and(|m| m == "number") => Value::Null,
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), json_numbers(v))).collect::<Object>().into(),
        Value::Array(a) => a.iter().map(json_numbers).collect(),
        _ => v.clone(),
    }
}

/// An error as the recorder writes it: the fields of `ApiError`, or the message of anything else.
fn error_value(e: &Error) -> Value {
    let mut out = Object::new();
    out.insert("name".into(), "Error".into());
    match e {
        Error::Api(e) => {
            out.insert("message".into(), e.message().into());
            out.insert("category".into(), e.category.text().into());
            if let Some(r) = &e.reason { out.insert("reason".into(), r.as_str().into()); }
            if let Some(s) = e.retry_after { out.insert("retryAfter".into(), js::num(s)); }
            out.insert("httpStatus".into(), e.status.into());
            if !e.alternatives.is_empty() { out.insert("alternatives".into(), e.alternatives.clone().into()); }
        }
        Error::Internal(text) => drop(out.insert("message".into(), text.strip_prefix("sqlite: ").unwrap_or(text).into())),
        Error::NotPorted(what) => drop(out.insert("message".into(), format!("not ported: {what}").into())),
    }
    out.into()
}

/// The first difference between what a step did and what it should have done.
fn difference(given: &Given, step: &Step, script: &Script, content: Option<String>, tables: &[(String, String, String)], full: bool) -> Option<String> {
    let first = match given { Given::Reply(r) => status_difference(r, step.res.as_ref()?, full), Given::Out(_) => None };
    if first.is_some() || script.mismatch.is_some() {
        return first.or(script.mismatch.clone());
    }
    let d = match given { Given::Reply(r) => body_difference(r, step.res.as_ref()?, full), Given::Out(r) => result_difference(r, step.out.as_ref()?, full) };
    if d.is_some() {
        return d;
    }
    if script.call_used != script.calls.len() {
        return Some(format!("calls: rust made {}, trace {}: next is {}", script.call_used, script.calls.len(), short(&js::stringify(&script.calls[script.call_used]), full)));
    }
    if let Given::Reply(r) = given && let Some(d) = header_difference(r, step.res.as_ref()?, full) {
        return Some(d);
    }
    if script.draws != step.drawn {
        return Some(format!("random draws: rust {}, trace {}", script.draws, step.drawn));
    }
    if script.random_used != step.randoms.len() {
        return Some(format!("ctx.random() calls: rust {}, trace {}", script.random_used, step.randoms.len()));
    }
    if content.is_some() {
        return content;
    }
    let (t, ours, theirs) = tables.first()?;
    let others: Vec<&str> = tables[1..].iter().map(|t| t.0.as_str()).collect();
    Some(table_difference(t, ours, theirs, full) + &if others.is_empty() { String::new() } else { format!("\n      also different: {}", others.join(", ")) })
}

// ---- one trace file --------------------------------------------------------------------------------------------------

enum Outcome {
    Pass,
    Fail(String),
    NotPorted(String),
    Unplayable(&'static str),
}

struct Done {
    route: String,
    step: String,
    test: String,
    request: String,
    outcome: Outcome,
}

/// Traces name the worktree they were recorded in. Other directories, the tests' temporary ones, stay as they are.
const RECORDED_ROOT: &str = "/tmp/claude-1000/s/724532092841/scratchpad/rustpr";
fn local_root(recorded: &str) -> String {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_string_lossy().into_owned();
    recorded.strip_prefix(RECORDED_ROOT).map_or_else(|| recorded.to_owned(), |rest| here + rest)
}

/// The route a step belongs to, as named in the table.
fn route_name(app: &App, method: &str, path: &str) -> String {
    app.route(method, path.split('?').next().unwrap()).map_or_else(|| "(no route: 404)".into(), |m| format!("{} {}", m.route.method, m.route.path))
}

/// The name a step is counted under: its route, or `call:file.name`.
fn step_name(app: &App, req: Option<&Request>, call: Option<&DirectCall>) -> String {
    match (req, call) { (Some(r), _) => route_name(app, &r.method, &r.path), (_, Some(c)) => format!("call:{}", c.function), _ => panic!("a step without request or call") }
}

/// Answers a request on the lane of its route. A reader cannot write, as on the server.
fn request(app: &Arc<App>, tables: &Tables, player: &Player, req: &Request) -> Reply {
    let (path, query) = req.path.split_once('?').unwrap_or((&req.path, ""));
    let raw = RawRequest {
        method: req.method.clone(), path: path.to_owned(), query: query.to_owned(), headers: req.headers.clone(), body: req.body.as_ref().map(Body::bytes).unwrap_or_default(),
    };
    let matched = app.route(&raw.method, path);
    let query_only = |on: bool| tables.db.lock().execute_batch(if on { "PRAGMA query_only = ON" } else { "PRAGMA query_only = OFF" }).unwrap();
    // What comes before a turn at the writer must not write, whatever the lane.
    query_only(true);
    let call = match app.enter(matched, raw, Db::hold(&tables.db)) { Ok((call, _)) => call, Err(reply) => return reply };
    match lane(app, &call) {
        Lane::Read => app.answer(call, Db::hold(&tables.db)),
        Lane::Try => app.try_read(call, Db::hold_reader(&tables.db)).unwrap_or_else(|call| {
            // On the server nobody counts the draws of the first attempt. The request ID comes before it.
            player.0.lock().start_over();
            query_only(false);
            app.answer(call, Db::hold(&tables.db))
        }),
        _ => { query_only(false); app.answer(call, Db::hold(&tables.db)) }
    }
}

fn run_trace(text: &str, o: &Options) -> Vec<Done> {
    let player = Player::default();
    let served = Served::default();
    let mut tables = Tables::new();
    let mut app: Option<Arc<App>> = None;
    // The recorder loses `pre` when it drops the call it belongs to.
    let mut stateless = false;
    let mut reloaded = false;
    let mut out = vec![];
    let lines: Vec<&str> = text.split('\n').filter(|l| !l.is_empty()).collect();
    for (i, line) in lines.iter().enumerate() {
        if o.step.is_some_and(|s| i > s) {
            break;
        }
        let step: Step = serde_json::from_str(line).unwrap_or_else(|e| panic!("step {i}: {e}"));
        let pre = step.pre;
        stateless |= i == 0 && pre.config.is_none();
        if let Some(objects) = &pre.schema {
            tables.set_schema(objects);
        }
        for (t, rows) in &pre.db {
            tables.load(t, rows.get());
        }
        tables.before_step();
        // Rows loaded by the tool: a table is emptied without a word to the hook.
        if let Some(app) = &app && (reloaded || pre.schema.is_some() || !pre.db.is_empty()) {
            links::forget(app);
        }
        let app = match &app {
            Some(a) => a,
            None => {
                let content = Content { policy: Arc::default(), governance: Arc::default(), repo: None, repo_root: "".into() };
                let a = app.insert(Arc::new(App::new(
                    Box::new(player.clone()), Box::new(player.clone()), Box::new(served.clone()), ApiConfig::default(), ApiSecrets::default(), Flags::default(), content,
                )));
                tables.watch(a);
                a
            }
        };
        // The trace does not say that an app has read workers, but their snapshots have a header of their own.
        if app.snapshots.get().is_none() && text.contains(r#"["vary","Accept-Encoding"]"#) {
            let open = |query_only: &'static str| { let db = tables.db.clone(); Box::new(move || { let db = Db::hold(&db); db.batch(&format!("PRAGMA query_only = {query_only}")).unwrap(); db }) };
            let _ = app.snapshots.set(SnapshotService::new(open("ON"), open("OFF")));
        }
        {
            let mut c = app.content.write();
            if let Some(v) = pre.policy { c.policy = Arc::new(Policy(v)) }
            if let Some(v) = pre.governance { c.governance = Arc::new(GovernanceRoster::deserialize(v).expect("governance")) }
            if let Some(v) = pre.repo { c.repo = read_repo(v) }
            if let Some(v) = pre.repo_root { c.repo_root = local_root(&v).into() }
        }
        if let Some(v) = pre.config { *app.config.write() = v.into() }
        if let Some(v) = pre.secrets { *app.secrets.write() = v.into() }
        if let Some(v) = pre.flags { *app.flags.write() = v.into() }
        let mut step = Step { pre: Pre { db: HashMap::new(), policy: None, governance: None, repo: None, config: None, secrets: None, repo_root: None, flags: None, schema: None }, ..step };
        *player.0.lock() = Script { at: step.at, step: step.step.to_string(), randoms: step.randoms.clone(), calls: step.calls.clone(), memory: recorded_memory(&step).unwrap_or_default(), ..Default::default() };

        // The content that must be in force after the step, and that a load during the step gives.
        let mut want = app.content.read().clone();
        let loaded = std::mem::take(&mut step.loaded);
        if let Some(v) = loaded.policy { want.policy = Arc::new(Policy(v)) }
        if let Some(v) = loaded.governance { want.governance = Arc::new(GovernanceRoster::deserialize(v).expect("governance")) }
        if let Some(v) = loaded.repo { want.repo = read_repo(v) }
        *served.0.lock() = Some(want.clone());

        let given = catch_unwind(AssertUnwindSafe(|| match (&step.req, &step.call) {
            (Some(r), _) => Given::Reply(request(app, &tables, &player, r)),
            (_, Some(c)) => Given::Out(calls::run(&app.ctx(Db::hold(&tables.db)), &c.function, &c.args)),
            _ => panic!("a step without request or call"),
        }));
        tables.db.lock().execute_batch("PRAGMA query_only = OFF").unwrap();
        let content = content_difference(&app.content.read(), &want);
        *app.content.write() = want;
        let changed = tables.check(&step.post, i + 1 == lines.len());
        let route = step_name(app, step.req.as_ref(), step.call.as_ref());
        let selected = o.step.is_none_or(|s| s == i) && o.wants(&route);
        if selected {
            let unrecorded = player.0.lock().unrecorded.then_some("an outbound answer was recorded as an Effect that had not run, without its value");
            let unrecorded = unrecorded.or(stateless.then_some("the trace lacks the state the test began with (recorder)"));
            let unplayable = UNPLAYABLE.iter().find(|u| u.0 == step.step).map(|u| u.1).or(unrecorded);
            let not_ported = |g: &Given| match g {
                Given::Reply(r) if r.status == 501 => Some(r.headers.iter().find(|h| h.0 == "x-not-ported").map(|h| h.1.clone()).unwrap_or_default()),
                Given::Out(Err(Error::NotPorted(what))) => Some((*what).to_owned()),
                _ => None,
            };
            let outcome = match &given {
                Err(p) => Outcome::Fail(format!("panic: {}", p.downcast_ref::<String>().map(String::as_str).or(p.downcast_ref::<&str>().copied()).unwrap_or("?"))),
                Ok(g) => match (not_ported(g), difference(g, &step, &player.0.lock(), content, &changed, o.full)) {
                    (_, None) => Outcome::Pass,
                    (Some(what), _) => Outcome::NotPorted(what),
                    (None, Some(d)) => unplayable.map_or(Outcome::Fail(d), Outcome::Unplayable),
                },
            };
            let what = match (&step.req, &step.call) {
                (Some(r), _) => format!("{} {}", r.method, r.path),
                (_, Some(c)) => format!("{}({})", c.function, c.args.iter().map(js::stringify).collect::<Vec<_>>().join(", ")),
                _ => String::new(),
            };
            if o.full && o.trace.is_some() {
                let calls: Vec<String> = step.calls.iter().map(js::stringify).collect();
                println!("{} at {}\n  {what}", step.step, js::iso(step.at));
                if let (Some(q), Some(r)) = (&step.req, &step.res) {
                    let body = q.body.as_ref().map(|b| show(&b.bytes())).unwrap_or_default();
                    println!("  headers {:?}\n  body    {body}\n  expects {} {}", q.headers, r.status, show(&r.body.bytes()));
                }
                if let Some(v) = &step.out {
                    println!("  expects {}", js::stringify(&v.clone().into()));
                }
                println!("  calls   {}\n  changes {:?}\n", calls.join("\n          "), step.post.keys().collect::<BTreeSet<_>>());
            }
            out.push(Done { route, step: step.step.to_string(), test: step.test.to_string(), request: what, outcome });
        }
        tables.restore(&changed);
        reloaded = !changed.is_empty();
    }
    out
}

// ---- choosing traces -------------------------------------------------------------------------------------------------

/// What each file holds, kept in target/ so that a filtered run opens only the files it needs.
#[derive(Serialize, Deserialize)]
struct IndexEntry {
    file: String,
    bytes: u64,
    test: String,
    routes: BTreeSet<String>,
}

fn read_trace(path: &Path) -> String {
    let mut s = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(path).unwrap()).read_to_string(&mut s).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // The strings of a trace are JavaScript's, as everywhere here.
    js::unescape_halves(&js::from_utf8(s.as_bytes())).into_owned()
}

fn index(dir: &Path) -> Vec<IndexEntry> {
    let mut files: Vec<(String, u64)> = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten()
        .filter_map(|e| Some((e.file_name().into_string().ok()?, e.metadata().ok()?.len()))).filter(|f| f.0.ends_with(".jsonl.gz")).collect();
    files.sort();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/replay-index.json");
    // The key changes with the traces and with the route table.
    let routes: Vec<String> = shrincs_api::app::routes().map(|r| format!("{} {}", r.method, r.path)).collect();
    let key = shrincs_api::util::sha256(format!("{}{files:?}{routes:?}", dir.display()));
    if let Some((k, entries)) = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice::<(String, Vec<IndexEntry>)>(&b).ok()) && k == key {
        return entries;
    }
    #[derive(Deserialize)]
    struct Head {
        test: String,
        req: Option<HeadRequest>,
        call: Option<HeadCall>,
    }
    #[derive(Deserialize)]
    struct HeadCall {
        #[serde(rename = "fn")]
        function: String,
    }
    #[derive(Deserialize)]
    struct HeadRequest {
        method: String,
        path: String,
    }
    let content = Content { policy: Arc::default(), governance: Arc::default(), repo: None, repo_root: "".into() };
    let config = ApiConfig { admin_http_controls: true, ..Default::default() };
    let app = App::new(Box::new(Player::default()), Box::new(Player::default()), Box::new(Served::default()), config, ApiSecrets::default(), Flags::default(), content);
    let entries: Vec<IndexEntry> = files.into_par_iter().map(|(file, bytes)| {
        let text = read_trace(&dir.join(&file));
        let heads: Vec<Head> = text.split('\n').filter(|l| !l.is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect();
        let routes = heads.iter().map(|h| match (&h.req, &h.call) {
            (Some(r), _) => route_name(&app, &r.method, &r.path),
            (_, Some(c)) => format!("call:{}", c.function),
            _ => panic!("{file}: a step without request or call"),
        }).collect();
        IndexEntry { file, bytes, test: heads[0].test.clone(), routes }
    }).collect();
    let _ = std::fs::write(&path, serde_json::to_vec(&(key, &entries)).unwrap());
    entries
}

fn options() -> Result<Options, String> {
    let mut o = Options { show: 10, ..Default::default() };
    let mut dir = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a}: needs a value"));
        match a.as_str() {
            "-r" | "--route" => o.routes.push(value()?),
            "-p" | "--part" => o.part = Some(value()?.parse().map_err(|_| "--part: needs a number")?),
            "-t" | "--test" => o.test = Some(value()?),
            "--trace" => {
                let v = value()?;
                let (id, step) = v.split_once('/').map_or((v.as_str(), None), |(i, s)| (i, Some(s)));
                o.step = step.map(|s| s.parse().map_err(|_| format!("--trace: {s} is not a step number"))).transpose()?;
                o.trace = Some(id.trim_end_matches(".jsonl.gz").to_owned());
            }
            "-n" | "--show" => o.show = value()?.parse().map_err(|_| "--show: needs a number")?,
            "--501" => o.not_ported = true,
            "-f" | "--full" => o.full = true,
            "-s" | "--summary" => o.summary = true,
            "--failing" => o.failing = true,
            "--dir" => dir = Some(value()?),
            "-h" | "--help" => return Err(USAGE.into()),
            _ => return Err(format!("unknown option {a}\n{USAGE}")),
        }
    }
    o.dir = dir.or_else(|| std::env::var("ORACLE_TRACES").ok()).map_or_else(|| PathBuf::from(std::env::var("HOME").unwrap()).join(".cache/shrincs-rust-oracle/traces"), PathBuf::from);
    Ok(o)
}

fn main() -> ExitCode {
    let o = match options() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let started = Instant::now();
    // Deeply nested JSON and contributor text need more than the default 2 MB.
    rayon::ThreadPoolBuilder::new().stack_size(32 << 20).build_global().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut files: Vec<IndexEntry> = index(&o.dir).into_iter().filter(|e| {
        o.trace.as_ref().is_none_or(|t| e.file.trim_end_matches(".jsonl.gz") == t) && o.test.as_ref().is_none_or(|t| e.test.contains(t.as_str()))
            && e.routes.iter().any(|r| o.wants(r))
    }).collect();
    if files.is_empty() {
        eprintln!("no trace matches");
        return ExitCode::from(2);
    }
    // Largest first, so that no thread is left alone with a long one at the end.
    files.sort_by_key(|f| std::cmp::Reverse(f.bytes));
    let broken = AtomicUsize::new(0);
    let mut done: Vec<Done> = files.par_iter().with_max_len(1).flat_map_iter(|f| {
        match catch_unwind(AssertUnwindSafe(|| run_trace(&read_trace(&o.dir.join(&f.file)), &o))) {
            Ok(d) => d,
            Err(p) => {
                broken.fetch_add(1, Ordering::Relaxed);
                println!("REPLAY BROKE on {}: {}", f.file, p.downcast_ref::<String>().map(String::as_str).or(p.downcast_ref::<&str>().copied()).unwrap_or("?"));
                vec![]
            }
        }
    }).collect();
    done.sort_by(|a, b| a.step.cmp(&b.step));

    #[derive(Default)]
    struct Count {
        pass: usize,
        total: usize,
        not_ported: usize,
        unplayable: usize,
    }
    let (mut routes, mut missing, mut shown, mut total) = (BTreeMap::<&str, Count>::new(), BTreeMap::<&str, usize>::new(), 0, Count::default());
    for d in &done {
        let row = routes.entry(&d.route).or_default();
        row.total += 1;
        total.total += 1;
        let text = match &d.outcome {
            Outcome::Pass => {
                row.pass += 1;
                total.pass += 1;
                continue;
            }
            Outcome::NotPorted(what) => {
                row.not_ported += 1;
                total.not_ported += 1;
                *missing.entry(what).or_default() += 1;
                if !o.not_ported {
                    continue;
                }
                format!("not ported: {what}")
            }
            Outcome::Unplayable(why) => {
                row.unplayable += 1;
                total.unplayable += 1;
                if o.trace.is_none() {
                    continue;
                }
                format!("cannot be replayed: {why}")
            }
            Outcome::Fail(text) => text.clone(),
        };
        if shown < o.show && !o.summary {
            println!("FAIL {}  {}\n  {}\n  {text}", d.step, short(&d.request, o.full), short(&d.test, o.full));
        }
        shown += 1;
    }
    if !o.summary {
        if shown > o.show {
            println!("... {} more", shown - o.show);
        }
        println!("\n{:>6} / {:<6} route", "pass", "steps");
        for (route, c) in routes.iter().filter(|(_, c)| !o.failing || c.pass < c.total) {
            let note = [(c.not_ported, "not ported"), (c.unplayable, "cannot be replayed"), (c.total - c.pass - c.not_ported - c.unplayable, "wrong")];
            let note: Vec<String> = note.iter().filter(|(n, _)| *n > 0).map(|(n, w)| format!("{n} {w}")).collect();
            println!("{:>6} / {:<6} {route}{}", c.pass, c.total, if note.is_empty() { String::new() } else { format!("   ({})", note.join(", ")) });
        }
        if !missing.is_empty() {
            println!("\nnot ported: {}", missing.iter().map(|(w, n)| format!("{w} {n}")).collect::<Vec<_>>().join(", "));
        }
    }
    let mut by_part = BTreeMap::<u8, [(usize, usize); 2]>::new();
    for (route, c) in &routes {
        let n = &mut by_part.entry(parts::part_of(route)).or_default()[usize::from(route.starts_with("call:"))];
        (n.0, n.1) = (n.0 + c.pass, n.1 + c.total);
    }
    println!("\n  part       requests          calls");
    for (part, [requests, calls]) in by_part {
        println!("{part:>6} {:>6} / {:<6} {:>6} / {:<6}", requests.0, requests.1, calls.0, calls.1);
    }
    let wrong = total.total - total.pass - total.not_ported - total.unplayable;
    println!(
        "\n{} of {} steps pass; {wrong} wrong, {} not ported, {} cannot be replayed. {} traces, {:.1} s",
        total.pass, total.total, total.not_ported, total.unplayable, files.len(), started.elapsed().as_secs_f64(),
    );
    if total.pass == total.total && broken.into_inner() == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
