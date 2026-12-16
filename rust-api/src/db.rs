//! SQLite access (ADR 0002): WAL, busy_timeout = 5000, BEGIN IMMEDIATE per mutation. Mirrors api/src/db.ts.
//!
//! `Db` is one request's hold on a connection. The API has one writer connection; a request that may write holds it from
//! its first statement to its last, except during outbound calls. That gives what TypeScript has from its single thread:
//! everything between two `await`s happens at once.
use crate::{js, migrations::MIGRATIONS, turns::{Turn, Turns}, util::{Error, Res}};
use parking_lot::{ArcMutexGuard, Mutex, RawMutex};
pub use rusqlite::{params, types::{FromSql, ToSql, ValueRef}};
use rusqlite::{Connection, OpenFlags, RowIndex, Statement, types::{ToSqlOutput, Value as Sql}};
use serde_json::{Map, Value};
use std::{borrow::Cow, cell::{Cell, RefCell}, path::Path, sync::Arc, time::Duration};

pub type Shared = Arc<Mutex<Connection>>;

pub struct Db {
    source: Shared,
    held: RefCell<Option<ArcMutexGuard<RawMutex, Connection>>>,
    /// The place at the writer of a request, given back during an outbound call. After `held`: the next one finds the connection free.
    turn: RefCell<Option<(Arc<Turns>, Option<Turn>)>>,
    depth: Cell<u32>,
    /// A read-only connection: the request sees one state of the database from start to end, as TypeScript's one thread does.
    reader: bool,
    /// Set while the database is being rebuilt from an audit export: state replays must not write new entries.
    pub suppressed: Cell<bool>,
    /// Set when somebody tried to write on a reader.
    write_wanted: Cell<bool>,
    /// `after_commit`
    later: RefCell<Vec<Box<dyn FnOnce()>>>,
}

impl Db {
    /// Waits for the connection.
    pub fn hold(source: &Shared) -> Db {
        Db {
            source: source.clone(), held: RefCell::new(Some(source.lock_arc())), turn: RefCell::default(), depth: Cell::new(0), reader: false, suppressed: Cell::new(false),
            write_wanted: Cell::new(false), later: RefCell::default(),
        }
    }
    /// The writer, for a request that has its turn.
    pub fn hold_in_turn(source: &Shared, turns: &Arc<Turns>, turn: Turn) -> Db {
        let db = Db::hold(source);
        *db.turn.borrow_mut() = Some((turns.clone(), Some(turn)));
        db
    }
    /// Whether this request has to be answered on the writer: it runs on a reader and tried to write.
    pub fn write_wanted(&self) -> bool {
        self.write_wanted.get()
    }
    /// Call it before changing something in memory that goes with a write. Fails on a reader, as the write itself will.
    pub fn about_to_write(&self) -> Res {
        if !self.reader {
            return Ok(());
        }
        self.write_wanted.set(true);
        Err(Error::Internal("attempt to write a readonly database".into()))
    }
    /// A hold on a connection of the pool. `App::ctx` starts its snapshot.
    pub fn hold_reader(source: &Shared) -> Db {
        let mut db = Db::hold(source);
        db.reader = true;
        db
    }
    pub fn is_reader(&self) -> bool {
        self.reader
    }
    pub fn end_snapshot(&self) {
        if self.reader && !self.with(Connection::is_autocommit) {
            let _ = self.batch("COMMIT");
        }
    }
    /// Starts the read transaction of a reader. A failure leaves each query its own snapshot, and the next query reports it.
    pub fn begin_snapshot(&self) {
        if self.reader && self.with(Connection::is_autocommit) {
            // BEGIN alone takes no snapshot: the first read does.
            let _ = self.batch("BEGIN; SELECT 1 FROM sqlite_schema LIMIT 1");
        }
    }

    fn with<T>(&self, f: impl FnOnce(&Connection) -> T) -> T {
        f(self.held.borrow().as_ref().expect("database used during an outbound call"))
    }

    /// Runs `f` (a network call) without holding the connection. Refused inside a transaction.
    pub fn released<T>(&self, f: impl FnOnce() -> Res<T>) -> Res<T> {
        if self.depth.get() > 0 {
            return Err(Error::Internal("outbound call inside a transaction".into()));
        }
        self.end_snapshot();
        *self.held.borrow_mut() = None;
        if let Some((_, turn)) = &mut *self.turn.borrow_mut() {
            *turn = None;
        }
        let out = f();
        if let Some((turns, turn)) = &mut *self.turn.borrow_mut() {
            *turn = Some(turns.back());
        }
        *self.held.borrow_mut() = Some(self.source.lock_arc());
        self.begin_snapshot();
        out
    }

    /// Every row.
    pub fn all<T: FromRow>(&self, sql: &str, params: impl Params) -> Res<Vec<T>> {
        self.with(|c| {
            let mut s = c.prepare_cached(sql)?;
            params.bind(&mut s)?;
            let (mut rows, mut out) = (s.raw_query(), vec![]);
            while let Some(r) = rows.next()? {
                out.push(T::from_row(&Row(r))?);
            }
            Ok(out)
        })
    }
    /// The first row.
    pub fn get<T: FromRow>(&self, sql: &str, params: impl Params) -> Res<Option<T>> {
        self.with(|c| {
            let mut s = c.prepare_cached(sql)?;
            params.bind(&mut s)?;
            let mut rows = s.raw_query();
            Ok(rows.next()?.map(|r| T::from_row(&Row(r))).transpose()?)
        })
    }
    /// The first column of the first row of a `COUNT(*)` or similar; 0 without a row or for NULL.
    pub fn count(&self, sql: &str, params: impl Params) -> Res<i64> {
        Ok(self.get::<Option<i64>>(sql, params)?.flatten().unwrap_or(0))
    }
    pub fn exists(&self, sql: &str, params: impl Params) -> Res<bool> {
        self.with(|c| {
            let mut s = c.prepare_cached(sql)?;
            params.bind(&mut s)?;
            Ok(s.raw_query().next()?.is_some())
        })
    }
    /// A write; returns the number of rows changed. The rusqlite error is kept so that callers can look for a constraint.
    pub fn try_run(&self, sql: &str, params: impl Params) -> rusqlite::Result<usize> {
        if self.reader {
            self.write_wanted.set(true);
        }
        self.with(|c| {
            let mut s = c.prepare_cached(sql)?;
            params.bind(&mut s)?;
            s.raw_execute()
        })
    }
    pub fn run(&self, sql: &str, params: impl Params) -> Res<usize> {
        Ok(self.try_run(sql, params)?)
    }
    pub fn batch(&self, sql: &str) -> Res {
        self.with(|c| Ok(c.execute_batch(sql)?))
    }

    /// Run `f` inside BEGIN IMMEDIATE (nested calls use savepoints, so a caught inner error rolls back cleanly).
    pub fn tx<T>(&self, f: impl FnOnce() -> Res<T>) -> Res<T> {
        if self.reader {
            return f(); // The whole request is one read transaction.
        }
        let depth = self.depth.get();
        let (begin, commit, rollback) = match depth {
            0 => ("BEGIN IMMEDIATE".to_owned(), "COMMIT".to_owned(), "ROLLBACK".to_owned()),
            n => (format!("SAVEPOINT s{n}"), format!("RELEASE s{n}"), format!("ROLLBACK TO s{n}; RELEASE s{n}")),
        };
        self.batch(&begin)?;
        let later = self.later.borrow().len();
        self.depth.set(depth + 1);
        let out = f().and_then(|v| self.batch(&commit).map(|()| v));
        self.depth.set(depth);
        if out.is_err() {
            self.later.borrow_mut().truncate(later);
            if !self.with(Connection::is_autocommit) {
                self.batch(&rollback)?;
            }
        } else if depth == 0 {
            let later = self.later.take();
            later.into_iter().for_each(|f| f());
        }
        out
    }
    /// Runs `f` once what is written now is committed: at the end of the outermost transaction, or at once without one. Not after a
    /// rollback. For state in memory that says what the database holds.
    pub fn after_commit(&self, f: impl FnOnce() + 'static) {
        if self.depth.get() == 0 { f() } else { self.later.borrow_mut().push(Box::new(f)) }
    }

    /// Runs `f`, which may hold transactions and fail after some of them, as one: the disk is waited for once. What `f` gives is not
    /// looked at, so an error rolls back no more than without this.
    pub fn at_once<T>(&self, f: impl FnOnce() -> T) -> Res<T> {
        let mut out = None;
        self.tx(|| { out = Some(f()); Ok(()) })?;
        Ok(out.expect("it ran"))
    }

    pub fn get_meta(&self, key: &str) -> Res<Option<String>> {
        self.get("SELECT value FROM meta WHERE key = ?", [key])
    }
    pub fn set_meta(&self, key: &str, value: &str) -> Res {
        self.run("INSERT INTO meta (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value", [key, value]).map(drop)
    }
}

impl Drop for Db {
    /// A panic can leave a transaction open.
    fn drop(&mut self) {
        if let Some(c) = self.held.get_mut() && !c.is_autocommit() {
            let _ = c.execute_batch("ROLLBACK");
        }
    }
}

// ---- text in and out ----------------------------------------------------------------------------------------------
//
// rusqlite's own `Params`, `params_from_iter` and `Row` know nothing of the halves of `js`. These take their place.

/// Parameters of a statement: `params![...]`, an array or `params_from_iter`. Text is stored as Bun stores it: half of a
/// character as U+FFFD.
pub trait Params {
    fn bind(self, s: &mut Statement) -> rusqlite::Result<()>;
}

fn bind_all<T: ToSql>(s: &mut Statement, values: impl IntoIterator<Item = T>) -> rusqlite::Result<()> {
    let mut n = 0;
    for v in values {
        n += 1;
        let v = v.to_sql()?;
        let text = match &v {
            ToSqlOutput::Borrowed(ValueRef::Text(t)) => std::str::from_utf8(t).ok(),
            ToSqlOutput::Owned(Sql::Text(t)) => Some(t.as_str()),
            _ => None,
        };
        match text.map(js::to_utf8) {
            Some(Cow::Owned(t)) => s.raw_bind_parameter(n, t)?,
            _ => s.raw_bind_parameter(n, &v)?,
        }
    }
    if n == s.parameter_count() { Ok(()) } else { Err(rusqlite::Error::InvalidParameterCount(n, s.parameter_count())) }
}

impl Params for &[&dyn ToSql] {
    fn bind(self, s: &mut Statement) -> rusqlite::Result<()> {
        bind_all(s, self)
    }
}
// For `[]` as for any other array, the compiler must find one type: hence no `const N: usize`.
impl Params for [&dyn ToSql; 0] {
    fn bind(self, s: &mut Statement) -> rusqlite::Result<()> {
        bind_all(s, self)
    }
}
macro_rules! arrays {
    ($($n:literal)*) => { $(impl<T: ToSql> Params for [T; $n] { fn bind(self, s: &mut Statement) -> rusqlite::Result<()> { bind_all(s, self) } })* };
}
arrays!(1 2 3 4 5 6 7 8);

#[derive(Clone)]
pub struct ParamsFromIter<I>(I);
pub fn params_from_iter<I: IntoIterator<Item: ToSql>>(values: I) -> ParamsFromIter<I> {
    ParamsFromIter(values)
}
impl<I: IntoIterator<Item: ToSql>> Params for ParamsFromIter<I> {
    fn bind(self, s: &mut Statement) -> rusqlite::Result<()> {
        bind_all(s, self.0)
    }
}

/// A row whose text has the form that `js` describes.
pub struct Row<'a>(&'a rusqlite::Row<'a>);

impl Row<'_> {
    pub fn get<I: RowIndex + Copy, T: FromSql>(&self, i: I) -> rusqlite::Result<T> {
        let v = self.0.get_ref(i)?;
        let bytes = match v { ValueRef::Text(t) => t, _ => b"" };
        let read = match js::from_utf8(bytes) {
            // Halves, or what is no UTF-8: `json_extract` makes three such bytes of "\ud83d".
            Cow::Owned(t) => T::column_result(ValueRef::Text(t.as_bytes())),
            Cow::Borrowed(_) => T::column_result(v),
        };
        // rusqlite knows how to word the error.
        read.or_else(|_| self.0.get(i))
    }
}
impl<'a> AsRef<Statement<'a>> for Row<'a> {
    fn as_ref(&self) -> &Statement<'a> {
        self.0.as_ref()
    }
}

/// A result row. Implemented for single values, tuples (by position), `Value` (an object with every column, in order)
/// and the structs made with `row!` (by column name).
pub trait FromRow: Sized {
    fn from_row(r: &Row) -> rusqlite::Result<Self>;
}

macro_rules! single {
    ($($t:ty),*) => { $(impl FromRow for $t { fn from_row(r: &Row) -> rusqlite::Result<Self> { r.get(0) } })* };
}
single!(i64, f64, String, Option<i64>, Option<f64>, Option<String>);

macro_rules! tuple {
    ($($t:ident $i:tt),*) => {
        impl<$($t: FromSql),*> FromRow for ($($t,)*) { fn from_row(r: &Row) -> rusqlite::Result<Self> { Ok(($(r.get($i)?,)*)) } }
    };
}
tuple!(A 0, B 1);
tuple!(A 0, B 1, C 2);
tuple!(A 0, B 1, C 2, D 3);
tuple!(A 0, B 1, C 2, D 3, E 4);
tuple!(A 0, B 1, C 2, D 3, E 4, F 5);
tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6);
tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);

impl FromRow for Value {
    fn from_row(r: &Row) -> rusqlite::Result<Self> {
        let s = r.as_ref();
        let mut o = Map::with_capacity(s.column_count());
        for i in 0..s.column_count() {
            o.insert(s.column_name(i)?.to_owned(), r.get::<_, AnyCell>(i)?.0);
        }
        Ok(o.into())
    }
}

/// A column value as JavaScript sees it.
fn cell(v: ValueRef) -> Value {
    match v {
        ValueRef::Null | ValueRef::Blob(_) => Value::Null,
        ValueRef::Integer(n) => n.into(),
        ValueRef::Real(f) => js::num(f),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into(),
    }
}

/// Declares a struct read from the columns of the same names. A column that can hold a fraction or text needs `f64` or
/// `AnyCell`; a nullable one needs `Option`. A row that the traces pass or return whole needs every column, in the order of
/// the table: as JSON it must equal what `SELECT *` gives in TypeScript.
#[macro_export]
macro_rules! row {
    ($($(#[$m:meta])* $v:vis struct $name:ident { $($(#[$fm:meta])* $fv:vis $f:ident: $t:ty),* $(,)? })*) => { $(
        $(#[$m])*
        #[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
        #[serde(default)]
        $v struct $name { $($(#[$fm])* $fv $f: $t),* }
        impl $crate::db::FromRow for $name {
            fn from_row(r: &$crate::db::Row) -> rusqlite::Result<Self> {
                Ok(Self { $($f: r.get(stringify!($f).trim_start_matches("r#"))?),* })
            }
        }
    )* };
}

/// A column of any type, as JSON.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AnyCell(pub Value);
impl FromSql for AnyCell {
    fn column_result(v: ValueRef) -> rusqlite::types::FromSqlResult<Self> {
        Ok(AnyCell(cell(v)))
    }
}

/// A JavaScript number as a parameter: an integer while it is exact, else a REAL.
pub fn number(n: f64) -> Sql {
    if n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 { Sql::Integer(n as i64) } else { Sql::Real(n) }
}

/// A JSON value as a parameter, as `normalizeBindParams` of api/src/sqlite-client.ts binds it: a missing key is NULL, a boolean
/// 1 or 0, and a list or an object is refused. node:sqlite binds every number as a REAL: a TEXT column gets "1.0" for 1.
pub fn bind(v: Option<&Value>) -> Res<Sql> {
    Ok(match v {
        None | Some(Value::Null) => Sql::Null,
        Some(Value::Bool(b)) => Sql::Real(f64::from(u8::from(*b))),
        Some(Value::Number(n)) => Sql::Real(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => Sql::Text(s.clone()),
        Some(_) => return Err(Error::Internal("sqlite: Unsupported SQLite bind parameter type".into())),
    })
}

/// Collects parameters for SQL built in parts. `sql.in([...])` is `IN {list}`.
#[derive(Default)]
pub struct Args(Vec<Sql>);

impl Args {
    pub fn put(&mut self, v: impl Into<Sql>) -> String {
        self.0.push(v.into());
        format!("?{}", self.0.len())
    }
    pub fn list<T: Into<Sql>>(&mut self, v: impl IntoIterator<Item = T>) -> String {
        format!("({})", v.into_iter().map(|x| self.put(x)).collect::<Vec<_>>().join(","))
    }
    pub fn params(self) -> impl Params {
        params_from_iter(self.0)
    }
    /// The values, to use them for more than one statement.
    pub fn into_inner(self) -> Vec<Sql> {
        self.0
    }
}

/// True for a UNIQUE or PRIMARY KEY violation.
pub fn is_unique_violation(e: &rusqlite::Error) -> bool {
    matches!(e, rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::ConstraintViolation) && e.to_string().contains("UNIQUE")
}

// ---- opening ----------------------------------------------------------------------------------------------------

fn tune(c: &Connection) -> rusqlite::Result<()> {
    // rusqlite's build turns foreign keys on by default; Bun's does not. No table declares one.
    c.execute_batch("PRAGMA foreign_keys = OFF")?;
    c.busy_timeout(Duration::from_millis(5000))?;
    c.set_prepared_statement_cache_capacity(512);
    Ok(())
}

/// The writer: opens or creates the database and brings its schema up to date.
pub fn open_db(path: Option<&Path>) -> Res<Shared> {
    let c = match path { Some(p) => Connection::open(p)?, None => Connection::open_in_memory()? };
    tune(&c)?;
    if path.is_some() {
        c.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
    }
    let shared = Arc::new(Mutex::new(c));
    migrate(&Db::hold(&shared))?;
    Ok(shared)
}

/// A database in memory from the bytes of another, already migrated (the replay makes one per trace).
pub fn open_image(image: &[u8]) -> Res<Shared> {
    let mut c = Connection::open_in_memory()?;
    c.deserialize_read_exact("main", image, image.len(), false)?;
    tune(&c)?;
    Ok(Arc::new(Mutex::new(c)))
}

/// One of the pool of read-only connections.
pub fn open_reader(path: &Path) -> Res<Shared> {
    let c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    tune(&c)?;
    Ok(Arc::new(Mutex::new(c)))
}

pub fn migrate(db: &Db) -> Res {
    db.batch("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)")?;
    let version = match db.get::<i64>("SELECT version FROM schema_version", [])? {
        Some(v) => v,
        None => { db.run("INSERT INTO schema_version (version) VALUES (0)", [])?; 0 }
    };
    for (i, ddl) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        db.tx(|| {
            db.batch(ddl)?;
            db.run("UPDATE schema_version SET version = ?", [i as i64 + 1]).map(drop)
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::{Category, fail};

    /// The same SQLite as Bun 1.4.5: another version may return rows in another order (PORTING.md).
    #[test]
    fn version() {
        let shared = open_db(None).unwrap();
        let v = Db::hold(&shared).get::<(String, String)>("SELECT sqlite_version(), sqlite_source_id()", []).unwrap().unwrap();
        assert_eq!(v, ("3.54.1".into(), "2026-10-16 14:45:20 555e07ef33f69a0957d24d8e555b702464a131d6f1607f4c3c1e4551e8e6ca76".into()));
    }

    /// What node:sqlite under Bun 1.4.5 stores and gives back.
    #[test]
    fn halves() {
        let shared = open_db(None).unwrap();
        let db = Db::hold(&shared);
        let high = js::slice("😀", 0, 1).into_owned();
        let hex = |t: &str| db.get::<(String, String)>("SELECT hex(?1), ?1", [t]).unwrap().unwrap();
        assert_eq!(hex(&format!("a{high}")), ("61EFBFBD".into(), "a\u{fffd}".into()));
        assert_eq!(hex(&format!("{high}{}", js::slice("😀", 1, 2))).1, "😀");
        let real = js::from_utf8("\u{10fffe}".as_bytes()).into_owned();
        assert_eq!((hex(&real), js::len(&real)), (("F48FBFBE".into(), real.clone()), 2));
        assert_eq!(db.get::<Value>("SELECT ? AS x", params![real]).unwrap().unwrap()["x"], *real);
        let json = r#"{"a":"x\ud83d"}"#;
        assert_eq!(db.get::<String>("SELECT json_extract(?, '$.a')", [json]).unwrap().unwrap(), "x\u{fffd}\u{fffd}\u{fffd}");
        assert!(db.get::<i64>("SELECT ?", params![high]).is_err() && db.get::<i64>("SELECT ?, ?", [1]).is_err() && db.run("DELETE FROM meta", [1]).is_err());
    }

    #[test]
    fn transactions() {
        let shared = open_db(None).unwrap();
        let db = Db::hold(&shared);
        let set = |k: &str| db.set_meta(k, "1");
        let out: Res = db.tx(|| {
            set("outer")?;
            let inner: Res = db.tx(|| { set("inner")?; fail(Category::Paused, "x") });
            assert!(inner.is_err());
            db.tx(|| set("second"))
        });
        out.unwrap();
        assert_eq!(db.all::<String>("SELECT key FROM meta ORDER BY key", []).unwrap(), ["outer", "second"]);
        let failed: Res = db.tx(|| { set("gone")?; db.released(|| Ok(())) });
        assert!(failed.is_err() && db.get_meta("gone").unwrap().is_none());
        assert_eq!(db.count("SELECT version FROM schema_version", []).unwrap(), MIGRATIONS.len() as i64);
    }
}
