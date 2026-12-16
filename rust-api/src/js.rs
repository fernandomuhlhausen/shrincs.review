//! JavaScript semantics the TypeScript relies on: JSON text, numbers, dates, UTF-16 lengths, URI decoding, sorting.
//! Every function here gives the same result as the built-in it is named after. Use these instead of the Rust
//! equivalents wherever a result is stored, hashed, sent or compared.
use serde_json::Value;
use std::{borrow::Cow, cmp::Ordering, collections::HashMap, sync::{Arc, LazyLock}};

/// Milliseconds since 1970, what `Date.getTime()` returns.
pub type Ms = i64;

const MAX_SAFE: f64 = 9_007_199_254_740_991.0;
/// Deeper JSON than this is refused, to bound the stack. Bun has no limit (see PORTING.md, differences kept).
const MAX_DEPTH: usize = 2_000;

// ---- halves of characters -------------------------------------------------------------------------
//
// A JavaScript string can hold half of a surrogate pair: a cut in the middle of an emoji leaves one, and so does "\ud83d" in
// JSON. A Rust string cannot. So every string that stands for a JavaScript string has this form:
//
// - The characters U+10F800 to U+10FFFF each stand for one UTF-16 unit, U+D800 to U+DFFF.
// - Real characters of that range, which nobody uses, are written as their two units.
// - All other characters stand for themselves.
//
// Text takes this form where bytes come in: `from_utf8`, `parse`, `db::Row`. It leaves it where bytes go out: `Utf8`, which
// the hashes of `util`, `Reply::new` and the parameters of `db` use. There two halves that meet become a character again, and
// any other half U+FFFD, as everywhere in Bun: `TextEncoder`, `Buffer.from`, hashes, SQLite, `URLSearchParams`. `quote` writes
// a half as `\ud83d`. In between, use `len`, `points`, `units`, `cmp`, `slice` and `byte_len` of this file.

const HALVES: u32 = 0x10_f800 - 0xd800;

fn half(unit: u16) -> char {
    char::from_u32(u32::from(unit) + HALVES).expect("a surrogate")
}
pub fn unit_of(c: char) -> Option<u16> {
    (c >= '\u{10f800}').then(|| (u32::from(c) - HALVES) as u16)
}
/// The half that starts at byte `i`.
fn half_at(b: &[u8], i: usize) -> Option<u16> {
    match b.get(i..i + 4)? {
        [0xf4, 0x8f, x @ 0xa0..=0xbf, y] => Some(0xd000 | u16::from(x & 0x3f) << 6 | u16::from(y & 0x3f)),
        _ => None,
    }
}
fn is_high(unit: u16) -> bool {
    (0xd800..0xdc00).contains(&unit)
}
fn is_low(unit: u16) -> bool {
    (0xdc00..0xe000).contains(&unit)
}
/// Only characters from U+100000 up have this byte: without it a text is the same in both forms.
fn may_hold_halves(b: &[u8]) -> bool {
    b.contains(&0xf4)
}

/// `new TextDecoder().decode(b)` without its byte order mark, `buffer.toString()`: text that comes from outside.
pub fn from_utf8(b: &[u8]) -> Cow<'_, str> {
    let text = String::from_utf8_lossy(b);
    if !may_hold_halves(b) || !text.contains(|c| unit_of(c).is_some()) {
        return text;
    }
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        if unit_of(c).is_some() { out.extend(c.encode_utf16(&mut [0; 2]).iter().map(|u| half(*u))) } else { out.push(c) }
    }
    out.into()
}

/// `s.toWellFormed()`, as text for code that knows nothing of halves.
pub fn to_utf8(s: &str) -> Cow<'_, str> {
    if !may_hold_halves(s.as_bytes()) {
        return s.into();
    }
    let (mut out, mut rest) = (String::with_capacity(s.len()), s.chars().peekable());
    while let Some(c) = rest.next() {
        out.push(match unit_of(c) {
            None => c,
            Some(high) => match rest.peek().and_then(|c| unit_of(*c)).filter(|low| is_high(high) && is_low(*low)) {
                Some(low) => {
                    rest.next();
                    char::from_u32(0x1_0000 + (u32::from(high & 0x3ff) << 10) + u32::from(low & 0x3ff)).expect("a character")
                }
                None => char::REPLACEMENT_CHARACTER,
            },
        });
    }
    out.into()
}

/// What goes out as bytes: `Buffer.from(s)` of a string, and bytes as they are.
pub trait Utf8 {
    fn utf8(&self) -> Cow<'_, [u8]>;
    fn into_utf8(self) -> Vec<u8> where Self: Sized {
        self.utf8().into_owned()
    }
}
impl Utf8 for str {
    fn utf8(&self) -> Cow<'_, [u8]> {
        match to_utf8(self) { Cow::Borrowed(s) => Cow::Borrowed(s.as_bytes()), Cow::Owned(s) => Cow::Owned(s.into_bytes()) }
    }
}
impl Utf8 for String {
    fn utf8(&self) -> Cow<'_, [u8]> {
        self.as_str().utf8()
    }
    fn into_utf8(self) -> Vec<u8> {
        if may_hold_halves(self.as_bytes()) { self.utf8().into_owned() } else { self.into_bytes() }
    }
}
impl Utf8 for Cow<'_, str> {
    fn utf8(&self) -> Cow<'_, [u8]> {
        (**self).utf8()
    }
}
impl Utf8 for [u8] {
    fn utf8(&self) -> Cow<'_, [u8]> {
        self.into()
    }
}
impl Utf8 for Vec<u8> {
    fn utf8(&self) -> Cow<'_, [u8]> {
        self.into()
    }
    fn into_utf8(self) -> Vec<u8> {
        self
    }
}
impl<T: Utf8 + ?Sized> Utf8 for &T {
    fn utf8(&self) -> Cow<'_, [u8]> {
        (**self).utf8()
    }
}

/// JSON text with its escaped halves as characters, which is what `serde_json` can read.
pub fn unescape_halves(text: &str) -> Cow<'_, str> {
    let b = text.as_bytes();
    let unit = |i: usize| {
        let digits = b.get(i..i + 6)?.strip_prefix(b"\\u")?;
        digits.iter().try_fold(0u16, |n, d| Some(n << 4 | (*d as char).to_digit(16)? as u16))
    };
    let (mut out, mut from, mut i) = (String::new(), 0, 0);
    while let Some(at) = b.get(i..).and_then(|rest| rest.iter().position(|c| *c == b'\\')).map(|n| i + n) {
        i = at + 2;
        let Some(high) = unit(at).filter(|u| is_high(*u) || is_low(*u)) else { continue };
        i = at + 6;
        let low = unit(i).filter(|low| is_high(high) && is_low(*low));
        if low.is_some() {
            i += 6;
            if high < 0xdbfe {
                continue; // A character that stands for itself.
            }
        }
        out.push_str(&text[from..at]);
        out.extend(std::iter::once(high).chain(low).map(half));
        from = i;
    }
    if from == 0 { text.into() } else { (out + &text[from..]).into() }
}

// ---- numbers --------------------------------------------------------------------------------------

/// `String(n)`.
pub fn number_text(n: f64) -> String {
    ryu_js::Buffer::new().format(n).to_owned()
}

/// A JSON value for a computed number: `3.0` becomes the integer 3, so that it equals a parsed `3`.
pub fn num(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() <= MAX_SAFE { (n as i64).into() } else { serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number) }
}

/// `Math.round`: halves go up.
pub fn round(n: f64) -> f64 {
    let f = n.floor();
    if n - f >= 0.5 { f + 1.0 } else { f }
}

/// `Math.min(a, b)`: NaN when either is NaN, where `f64::min` gives the other one.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// `Math.max(a, b)`: NaN when either is NaN.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// `Number(s)`; NaN when it is not a number.
pub fn to_number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    let radix = |p: &str, r| t.strip_prefix(p).or_else(|| t.strip_prefix(&p.to_uppercase())).map(|d| {
        if d.is_empty() || !d.chars().all(|c| c.is_digit(r)) { return f64::NAN }
        d.chars().fold(0.0, |n, c| n * f64::from(r) + f64::from(c.to_digit(r).unwrap()))
    });
    if let Some(n) = radix("0x", 16).or_else(|| radix("0o", 8)).or_else(|| radix("0b", 2)) {
        return n;
    }
    match t {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ if t.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b)) => t.parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// `#[serde(serialize_with = "js::serialize_num")]`: an `f64` field as `num` writes it.
pub fn serialize_num<S: serde::Serializer>(n: &f64, s: S) -> Result<S::Ok, S::Error> {
    serde::Serialize::serialize(&num(*n), s)
}

/// `Number(v)` of a JSON value; a missing key (`undefined`) is NaN.
pub fn number_of(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => to_number(s),
        Some(Value::Array(a)) => match a.as_slice() {
            [] => 0.0,
            [one @ (Value::String(_) | Value::Number(_))] => number_of(Some(one)),
            [Value::Null] => 0.0,
            _ => f64::NAN,
        },
        Some(Value::Object(_)) => f64::NAN,
    }
}

/// `${v}` of a JSON value: what a missing key, a number or a list gives in a template.
pub fn text_of(v: Option<&Value>) -> Cow<'_, str> {
    match v {
        None => "undefined".into(),
        Some(Value::String(s)) => Cow::Borrowed(s),
        Some(Value::Array(a)) => a.iter().map(|x| if x.is_null() { "".into() } else { text_of(Some(x)) }).collect::<Vec<_>>().join(",").into(),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(v) => stringify(v).into(),
    }
}

/// `Boolean(v)`.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|n| n != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `String(v)`; a missing key (`undefined`) is "undefined".
pub fn string_of(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => number_text(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a.iter().map(|x| if x.is_null() { String::new() } else { string_of(Some(x)) }).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// `typeof v === "number" && Number.isInteger(v)`.
pub fn integer(v: Option<&Value>) -> Option<i64> {
    let n = v?.as_f64()?;
    (n.fract() == 0.0 && n.abs() <= MAX_SAFE).then_some(n as i64)
}

// ---- JSON -----------------------------------------------------------------------------------------

/// A key JavaScript keeps before all others, in ascending order.
fn index_key(k: &str) -> Option<u32> {
    let b = k.as_bytes();
    (matches!(b.len(), 1..=10) && b.iter().all(u8::is_ascii_digit) && (b.len() == 1 || b[0] != b'0'))
        .then(|| k.parse().ok().filter(|n| *n != u32::MAX)).flatten()
}

/// Gives a parsed document JavaScript's numbers (doubles) and key order (integer keys first).
pub fn normalise(v: &mut Value) {
    match v {
        Value::Number(n) => {
            if let Some(f) = n.as_f64() && (n.is_f64() || f.abs() > MAX_SAFE) {
                *v = num(f);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(normalise),
        Value::Object(o) => {
            o.values_mut().for_each(normalise);
            if o.keys().any(|k| index_key(k).is_some()) {
                let (mut ints, rest): (Vec<_>, Vec<_>) = std::mem::take(o).into_iter().partition(|(k, _)| index_key(k).is_some());
                ints.sort_by_key(|(k, _)| index_key(k));
                o.extend(ints.into_iter().chain(rest));
            }
        }
        _ => {}
    }
}

/// `JSON.parse`; None where it throws.
pub fn parse(text: &str) -> Option<Value> {
    let b = text.as_bytes();
    let (mut depth, mut deepest, mut escapes, mut i) = (0usize, 0, false, 0);
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                loop {
                    i += first_special(&b[i.min(b.len())..]);
                    match b.get(i) {
                        None | Some(b'"') => break,
                        Some(b'\\') => { escapes |= b.get(i + 1) == Some(&b'u'); i += 2 }
                        _ => i += 1,
                    }
                }
            }
            b'[' | b'{' => { depth += 1; deepest = deepest.max(depth) }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    if deepest > MAX_DEPTH {
        return None;
    }
    let text = if escapes { unescape_halves(text) } else { text.into() };
    let mut de = serde_json::Deserializer::from_str(&text);
    de.disable_recursion_limit();
    let mut v: Value = serde::Deserialize::deserialize(&mut de).ok()?;
    de.end().ok()?;
    normalise(&mut v);
    Some(v)
}

/// Where the first control character, `"`, `\` or first byte of a half is, or the length. It reads eight bytes at a time.
fn first_special(b: &[u8]) -> usize {
    const ONES: u64 = u64::MAX / 255;
    let below = |w: u64, n: u8| w.wrapping_sub(ONES * u64::from(n)) & !w & (ONES * 0x80); // The lowest bit set is right.
    let (words, rest) = b.as_chunks::<8>();
    for (i, w) in words.iter().enumerate() {
        let w = u64::from_le_bytes(*w);
        let equal = |c: u8| below(w ^ (ONES * u64::from(c)), 1);
        let found = below(w, 32) | equal(b'"') | equal(b'\\') | equal(0xf4);
        if found != 0 {
            return i * 8 + found.trailing_zeros() as usize / 8;
        }
    }
    b.len() - rest.len() + rest.iter().position(|c| matches!(c, 0..=31 | b'"' | b'\\' | 0xf4)).unwrap_or(rest.len())
}

pub fn quote(s: &str, out: &mut String) {
    out.push('"');
    let bytes = s.as_bytes();
    let (mut from, mut next) = (0, 0);
    while let Some(i) = Some(next + first_special(&bytes[next..])).filter(|i| *i < bytes.len()) {
        next = i + 1;
        let b = bytes[i];
        let short = match b {
            b'"' => "\\\"", b'\\' => "\\\\", b'\n' => "\\n", b'\r' => "\\r", b'\t' => "\\t", 8 => "\\b", 12 => "\\f",
            0..=31 => "",
            0xf4 => {
                let Some(unit) = half_at(bytes, i) else { continue };
                let met = if is_high(unit) { half_at(bytes, i + 4).is_some_and(is_low) } else { i >= 4 && half_at(bytes, i - 4).is_some_and(is_high) };
                if !met {
                    out.push_str(&s[from..i]);
                    out.push_str(&format!("\\u{unit:04x}"));
                    from = i + 4;
                }
                continue;
            }
            _ => continue,
        };
        out.push_str(&s[from..i]);
        if short.is_empty() { out.push_str(&format!("\\u{b:04x}")) } else { out.push_str(short) }
        from = i + 1;
    }
    out.push_str(&s[from..]);
    out.push('"');
}

pub fn write_number(n: &serde_json::Number, out: &mut String) {
    if n.is_f64() { out.push_str(ryu_js::Buffer::new().format(n.as_f64().unwrap())) } else { out.push_str(&n.to_string()) }
}

pub fn write(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => write_number(n, out),
        Value::String(s) => quote(s, out),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 { out.push(',') }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 { out.push(',') }
                quote(k, out);
                out.push(':');
                write(x, out);
            }
            out.push('}');
        }
    }
}

/// `JSON.stringify(v)`.
pub fn stringify(v: &Value) -> String {
    let mut out = String::with_capacity(128);
    write(v, &mut out);
    out
}

/// `JSON.stringify(v, null, width)`.
pub fn stringify_indented(v: &Value, width: usize) -> String {
    fn put(v: &Value, depth: usize, width: usize, out: &mut String) {
        let line = |out: &mut String, depth: usize| { out.push('\n'); out.extend(std::iter::repeat_n(' ', depth * width)) };
        match v {
            Value::Array(a) if !a.is_empty() => {
                for (i, x) in a.iter().enumerate() {
                    out.push(if i > 0 { ',' } else { '[' });
                    line(out, depth + 1);
                    put(x, depth + 1, width, out);
                }
                line(out, depth);
                out.push(']');
            }
            Value::Object(o) if !o.is_empty() => {
                for (i, (k, x)) in o.iter().enumerate() {
                    out.push(if i > 0 { ',' } else { '{' });
                    line(out, depth + 1);
                    quote(k, out);
                    out.push_str(": ");
                    put(x, depth + 1, width, out);
                }
                line(out, depth);
                out.push('}');
            }
            _ => write(v, out),
        }
    }
    let mut out = String::with_capacity(512);
    put(v, 0, width, &mut out);
    out
}

// ---- strings --------------------------------------------------------------------------------------

/// `s.length`.
pub fn len(s: &str) -> usize {
    if s.is_ascii() {
        return s.len();
    }
    let halves = if may_hold_halves(s.as_bytes()) { s.chars().filter(|c| unit_of(*c).is_some()).count() } else { 0 };
    // One for the first byte of a character, one more when it has four.
    let count = |part: &[u8]| usize::from(part.iter().fold(0u8, |n, b| n + u8::from(b & 0xc0 != 0x80) + u8::from(*b >= 0xf0)));
    s.as_bytes().chunks(127).map(count).sum::<usize>() - halves
}

/// `[...s].length`.
pub fn points(s: &str) -> usize {
    to_utf8(s).chars().count()
}

/// `Buffer.byteLength(s)`.
pub fn byte_len(s: &str) -> usize {
    to_utf8(s).len()
}

/// `s.charCodeAt(i)` for every i.
pub fn units(s: &str) -> impl Iterator<Item = u16> {
    s.chars().flat_map(|c| {
        let mut pair = [0; 2];
        let n = match unit_of(c) {
            Some(unit) => { pair[0] = unit; 1 }
            None => c.encode_utf16(&mut pair).len(),
        };
        pair.into_iter().take(n)
    })
}

/// `s.slice(from, to)` for indices from the start.
pub fn slice(s: &str, from: usize, to: usize) -> Cow<'_, str> {
    if s.is_ascii() {
        let to = to.min(s.len());
        return Cow::Borrowed(&s[from.min(to)..to]);
    }
    if from >= to {
        return "".into();
    }
    let (mut at, mut start, mut end, mut first, mut last) = (0, None, s.len(), None, None);
    for (i, c) in s.char_indices() {
        if at >= from && start.is_none() {
            start = Some(i);
        }
        if at >= to {
            end = i;
            break;
        }
        if u32::from(c) < 0x1_0000 || unit_of(c).is_some() {
            at += 1;
            continue;
        }
        let mut pair = [0; 2];
        c.encode_utf16(&mut pair);
        if at + 1 == to {
            (end, last) = (i, Some(half(pair[0])));
            break;
        }
        if at + 1 == from {
            first = Some(half(pair[1]));
        }
        at += 2;
    }
    let whole = &s[start.unwrap_or(s.len())..end];
    if first.is_none() && last.is_none() { whole.into() } else { first.into_iter().chain(whole.chars()).chain(last).collect::<String>().into() }
}

/// `\s` of a regular expression, which is also what `trim` removes.
pub fn is_space(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// The default order of `sort()`: by UTF-16 unit.
pub fn cmp(a: &str, b: &str) -> Ordering {
    if a.is_ascii() || b.is_ascii() { a.cmp(b) } else { units(a).cmp(units(b)) }
}

/// `s.padStart(n, "0")` of a number.
pub fn pad(n: i64, width: usize) -> String {
    format!("{n:0width$}")
}

/// A compiled JavaScript regular expression without the `u` flag.
///
/// With the `i` flag, `regress` lets `ſ` (U+017F) and `ı` (U+0131) match `s` and `i`, and the Kelvin sign (U+212A) `k`.
/// JavaScript does not: without `u`, no other character matches an ASCII letter. So these three are replaced in the text
/// before the search, by characters of the same length that are no letter in any case: ranges stay valid.
///
/// `regress` also takes two things that JavaScript does not, and `scan` handles them: a repeated `\b`, and `\u{61}`,
/// which without `u` means the letter u 61 times.
pub struct Regex {
    re: regress::Regex,
    disguise: bool,
}

impl Regex {
    fn new(pattern: &str, flags: &str) -> Option<Regex> {
        let Scanned { pattern, .. } = scan(pattern).filter(|s| !s.unsafe_here)?;
        Some(Regex { re: regress::Regex::with_flags(&pattern, flags).ok()?, disguise: flags.contains('i') && highest_char(&pattern) < 0x131 })
    }
    /// The text to search.
    fn text<'t>(&self, text: &'t str) -> Cow<'t, str> {
        const SAME: [(char, &str); 3] = [('\u{17f}', "\u{2c7}"), ('\u{131}', "\u{2c7}"), ('\u{212a}', "\u{2190}")];
        let mut out = Cow::Borrowed(text);
        if self.disguise && !text.is_ascii() {
            for (c, like) in SAME.iter().filter(|(c, _)| text.contains(*c)) {
                out = Cow::Owned(out.replace(*c, like));
            }
        }
        out
    }
    /// Whether it matches anywhere: `re.test(text)`.
    pub fn is_match(&self, text: &str) -> bool {
        self.find(text).is_some()
    }
    /// The first match; its ranges are byte positions in `text`.
    pub fn find(&self, text: &str) -> Option<regress::Match> {
        self.re.find(&self.text(text))
    }
    /// The first match that starts at byte `from` or later. Lookbehind sees the text before it.
    pub fn find_from(&self, text: &str, from: usize) -> Option<regress::Match> {
        self.re.find_from(&self.text(text), from).next()
    }
    pub fn find_all(&self, text: &str) -> Vec<regress::Match> {
        self.re.find_iter(&self.text(text)).collect()
    }
    /// `text.replace(re, with)` for a regular expression with the `g` flag and a `with` without `$`.
    pub fn replace_all(&self, text: &str, with: &str) -> String {
        let (mut out, mut from) = (String::with_capacity(text.len()), 0);
        for m in self.find_all(text) {
            out.push_str(&text[from..m.start()]);
            out.push_str(with);
            from = m.end();
        }
        out + &text[from..]
    }
}

/// The highest character a pattern names, as itself or as an escape. A range covers nothing above it.
fn highest_char(pattern: &str) -> u32 {
    let escapes = pattern.match_indices("\\u").filter_map(|(i, _)| u32::from_str_radix(pattern.get(i + 2..i + 6)?, 16).ok());
    pattern.chars().map(u32::from).chain(escapes).max().unwrap_or(0)
}

/// The quantifier at the start of `s`: its length and its minimum.
fn quantifier(s: &str) -> Option<(usize, usize)> {
    match s.as_bytes().first()? {
        b'*' | b'?' => Some((1, 0)),
        b'+' => Some((1, 1)),
        b'{' => {
            let (inner, _) = s[1..].split_once('}')?;
            let (min, max) = inner.split_once(',').unwrap_or((inner, ""));
            let digits = |d: &str| d.bytes().all(|b| b.is_ascii_digit());
            (!min.is_empty() && digits(min) && digits(max)).then(|| (inner.len() + 2, min.parse().unwrap_or(usize::MAX)))
        }
        _ => None,
    }
}

/// `regress` writes out each loop with a minimum of up to 5, and loops in loops multiply. A pattern that comes to more
/// terms than this is refused: compiling it can take all memory.
const MAX_TERMS: usize = 20_000;

/// What `scan` finds out about a pattern.
struct Scanned {
    /// With `\u{` as `u{`.
    pattern: String,
    /// JavaScript takes it, but `regress` could use all memory on it: it has too many terms, or it repeats a group that
    /// can match nothing, as in `(a?)*`, on which `regress` can loop without end.
    unsafe_here: bool,
}

/// Whether a pattern that JavaScript accepts is refused here. The policy loader stops at such a pattern.
pub fn is_unsafe_pattern(pattern: &str) -> bool {
    scan(pattern).is_some_and(|s| s.unsafe_here)
}

/// None for a repeated `\b` or `\B`, which JavaScript refuses and `regress` does not.
fn scan(pattern: &str) -> Option<Scanned> {
    /// An open group: its terms, whether the current alternative can match nothing, and whether an earlier one can.
    struct Group {
        terms: usize,
        empty: bool,
        earlier: bool,
        lookaround: bool,
    }
    let group = |lookaround| Group { terms: 0, empty: true, earlier: false, lookaround };
    let (mut open, mut class, mut unsafe_here) = (vec![group(false)], false, false);
    let mut out = String::with_capacity(pattern.len());
    let mut rest = pattern;
    while let Some(c) = rest.chars().next() {
        let mut len = c.len_utf8();
        let escaped = if c == '\\' { rest[1..].chars().next() } else { None };
        len += escaped.map_or(0, char::len_utf8);
        if escaped == Some('u') && rest[len..].starts_with('{') {
            out.push('u');
        } else {
            out.push_str(&rest[..len]);
        }
        rest = &rest[len..];
        // The term that ends here: its size, and whether it can match nothing.
        let (terms, empty) = match c {
            '[' if !class => { class = true; continue }
            ']' if class => { class = false; (1, false) }
            _ if class => continue,
            '(' => {
                open.push(group(["?=", "?!", "?<=", "?<!"].iter().any(|p| rest.starts_with(p))));
                // The rest of `(?:`, `(?=` or `(?<name>` is no term.
                let prefix = if rest.starts_with("?<") && !rest.starts_with("?<=") && !rest.starts_with("?<!") { rest.find('>').map_or(0, |i| i + 1) }
                    else if rest.starts_with("?<") { 3 } else if rest.starts_with('?') { 2.min(rest.len()) } else { 0 };
                if let Some(p) = rest.get(..prefix) {
                    out.push_str(p);
                    rest = &rest[prefix..];
                }
                continue;
            }
            '|' => {
                if let Some(g) = open.last_mut() {
                    g.earlier |= g.empty;
                    g.empty = true;
                }
                continue;
            }
            ')' if open.len() > 1 => open.pop().map_or((1, false), |g| (g.terms.saturating_add(1), g.empty || g.earlier || g.lookaround)),
            '^' | '$' => (1, true),
            _ => {
                let boundary = matches!(escaped, Some('b' | 'B'));
                if boundary && quantifier(rest).is_some() {
                    return None;
                }
                (1, boundary || escaped.is_some_and(|e| matches!(e, '1'..='9' | 'k')))
            }
        };
        let (mut terms, mut empty) = (terms, empty);
        if let Some((len, min)) = quantifier(rest) {
            unsafe_here |= empty && &rest[..len] != "?";
            empty |= min == 0;
            if (1..=5).contains(&min) {
                terms = terms.saturating_mul(min + 1);
            }
            out.push_str(&rest[..len]);
            rest = &rest[len..];
            if let Some(lazy) = rest.strip_prefix('?') {
                out.push('?');
                rest = lazy;
            }
        }
        if let Some(g) = open.last_mut() {
            g.terms = g.terms.saturating_add(terms);
            g.empty &= empty;
        }
    }
    let terms = open.iter().fold(0usize, |n, g| n.saturating_add(g.terms));
    Some(Scanned { pattern: out, unsafe_here: unsafe_here || terms > MAX_TERMS })
}

/// A JavaScript regular expression, compiled once per process. `None` when the pattern is invalid.
pub fn regex(pattern: &str, flags: &str) -> Option<Arc<Regex>> {
    type Cache = HashMap<(String, String), Option<Arc<Regex>>>;
    static CACHE: LazyLock<parking_lot::Mutex<Cache>> = LazyLock::new(Default::default);
    CACHE.lock().entry((pattern.to_owned(), flags.to_owned())).or_insert_with(|| Regex::new(pattern, flags).map(Arc::new)).clone()
}

/// A fixed JavaScript pattern with the `i` flag, for rules that read every record: it runs in linear time, several times
/// faster than `regex`. The pattern is ASCII, has no lookaround and no back-references, no escape with a capital letter, and
/// `\s` only within `[...]`. `i` then means: compare ASCII letters without regard to case, and nothing else.
pub struct Folded(regex::Regex);

impl Folded {
    /// Panics when the pattern is invalid.
    pub fn new(pattern: &str) -> Folded {
        const SPACE: &str = r"\t-\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}";
        assert!(pattern.is_ascii() && !pattern.contains("(?=") && !pattern.contains("(?!") && !pattern.contains("(?<"), "{pattern}");
        let pattern = pattern.to_ascii_lowercase().replace(r"\/", "/").replace(r"\b", r"(?-u:\b)").replace(r"\d", "[0-9]").replace(r"\s", SPACE);
        Folded(regex::Regex::new(&pattern).expect("a valid pattern"))
    }
    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(&text.to_ascii_lowercase())
    }
    /// `is_match` for a text that is in lowercase already.
    pub fn is_match_lower(&self, text: &str) -> bool {
        self.0.is_match(text)
    }
    /// `text.replace(re, " ")` with the `g` flag, in lowercase.
    pub fn blank(&self, text: &str) -> String {
        self.0.replace_all(&text.to_ascii_lowercase(), " ").into_owned()
    }
}

// ---- dates ----------------------------------------------------------------------------------------

pub const MIN: Ms = 60_000;
pub const HOUR: Ms = 60 * MIN;
pub const DAY: Ms = 24 * HOUR;

fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719_468
}

/// `new Date(ms).toISOString()`.
pub fn iso(ms: Ms) -> String {
    let (day, t) = (ms.div_euclid(DAY), ms.rem_euclid(DAY));
    let z = day + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    let year = if (0..=9999).contains(&y) { format!("{y:04}") } else { format!("{}{:06}", if y < 0 { '-' } else { '+' }, y.abs()) };
    format!("{year}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", t / HOUR, t / MIN % 60, t / 1000 % 60, t % 1000)
}

/// `Date.parse(s)` for the ISO forms; None is NaN. A date alone is UTC. A time without a zone is local time, which is
/// UTC on the API host. Other forms JavaScript accepts ("Dec 3 2026") are not covered and give None.
pub fn parse_date(s: &str) -> Option<Ms> {
    let b = s.as_bytes();
    let n = |from: usize, to: usize| -> Option<i64> {
        let p = b.get(from..to)?;
        p.iter().all(u8::is_ascii_digit).then(|| p.iter().fold(0, |n, d| n * 10 + i64::from(d - b'0')))
    };
    let (y, mut at, mut mo, mut d) = (n(0, 4)?, 4, 1, 1);
    if b.get(at) == Some(&b'-') {
        (mo, at) = (n(at + 1, at + 3)?, at + 3);
        if b.get(at) == Some(&b'-') {
            (d, at) = (n(at + 1, at + 3)?, at + 3);
        }
    }
    // JavaScriptCore takes day 31 in every month and rolls it over: 2026-02-30 is 2 March.
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    let date = days(y, mo, d) * DAY;
    if at == b.len() {
        return Some(date);
    }
    if !matches!(b[at], b'T' | b't' | b' ') || b.get(at + 3) != Some(&b':') {
        return None;
    }
    let (h, mi) = (n(at + 1, at + 3)?, n(at + 4, at + 6)?);
    at += 6;
    let (mut sec, mut ms) = (0, 0);
    if b.get(at) == Some(&b':') {
        (sec, at) = (n(at + 1, at + 3)?, at + 3);
        if b.get(at) == Some(&b'.') {
            let digits = b[at + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            if digits == 0 {
                return None;
            }
            ms = (0..3).fold(0, |v, i| v * 10 + if i < digits { i64::from(b[at + 1 + i] - b'0') } else { 0 });
            at += 1 + digits;
        }
    }
    if h > 24 || mi > 59 || sec > 59 || (h == 24 && (mi, sec, ms) != (0, 0, 0)) {
        return None;
    }
    let zone = match b.get(at) {
        None => 0,
        Some(b'Z' | b'z') if at + 1 == b.len() => 0,
        Some(sign @ (b'+' | b'-')) => {
            let colon = usize::from(b.get(at + 3) == Some(&b':'));
            if at + 5 + colon != b.len() {
                return None;
            }
            let (hours, minutes) = (n(at + 1, at + 3)?, n(at + 3 + colon, at + 5 + colon)?);
            if hours > 23 || minutes > 59 {
                return None;
            }
            let off = hours * HOUR + minutes * MIN;
            if *sign == b'+' { off } else { -off }
        }
        _ => return None,
    };
    Some(date + h * HOUR + mi * MIN + sec * 1000 + ms - zone)
}

/// `new Date(x).toISOString().slice(0, 10)`.
pub fn utc_day(ms: Ms) -> String {
    let mut s = iso(ms);
    s.truncate(s.len() - 14);
    s
}

/// `new Date(ms).toUTCString()`.
pub fn utc_string(ms: Ms) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let t = iso(ms);
    let [date, time] = [&t[..t.len() - 14], &t[t.len() - 13..t.len() - 5]];
    let (rest, day) = date.rsplit_once('-').unwrap();
    let (year, month) = rest.rsplit_once('-').unwrap();
    format!("{}, {day} {} {year} {time} GMT", DAYS[ms.div_euclid(DAY).rem_euclid(7) as usize], MONTHS[month.parse::<usize>().unwrap() - 1])
}

// ---- URIs -----------------------------------------------------------------------------------------

fn escape(b: &[u8], i: usize) -> Option<u8> {
    let h = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    (b.get(i) == Some(&b'%')).then(|| Some(h(*b.get(i + 1)?)? << 4 | h(*b.get(i + 2)?)?)).flatten()
}

/// `decodeURI` (`keep` = the reserved characters that stay escaped) or `decodeURIComponent` (`keep` empty); None where it throws.
fn decode(s: &str, keep: &[u8]) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'%' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let first = escape(b, i)?;
        let n = match first { 0..=0x7f => 1, 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => return None };
        if n == 1 && keep.contains(&first) {
            out.extend(&b[i..i + 3]);
        } else {
            let run: Vec<u8> = (0..n).map(|k| escape(b, i + 3 * k)).collect::<Option<_>>()?;
            std::str::from_utf8(&run).ok()?;
            out.extend(from_utf8(&run).bytes());
        }
        i += 3 * n;
    }
    String::from_utf8(out).ok()
}

pub fn decode_uri(s: &str) -> Option<String> {
    decode(s, b";/?:@&=+$,#")
}
pub fn decode_uri_component(s: &str) -> Option<String> {
    decode(s, b"")
}

/// `RegExp.source` of a pattern: a `/` outside a class is escaped.
pub fn regex_source(pattern: &str) -> String {
    let (mut out, mut escaped, mut class) = (String::with_capacity(pattern.len()), false, false);
    for c in pattern.chars() {
        match c {
            '/' if !escaped && !class => out.push('\\'),
            '[' if !escaped => class = true,
            ']' if !escaped => class = false,
            _ => {}
        }
        escaped = c == '\\' && !escaped;
        out.push(c);
    }
    out
}

/// `Buffer.from(s, "base64")`: both alphabets, characters outside them skipped, the end at `=`, padding not needed.
pub fn base64_decode(s: &str) -> Vec<u8> {
    let text: String = s.chars().take_while(|c| *c != '=').filter_map(|c| match c {
        'A'..='Z' | 'a'..='z' | '0'..='9' | '+' | '/' => Some(c),
        '-' => Some('+'),
        '_' => Some('/'),
        _ => None,
    }).collect();
    let config = base64::engine::general_purpose::GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true).with_decode_padding_mode(base64::engine::DecodePaddingMode::RequireNone);
    let engine = base64::engine::GeneralPurpose::new(&base64::alphabet::STANDARD, config);
    // One character left over holds no byte.
    let whole = if text.len() % 4 == 1 { &text[..text.len() - 1] } else { &text };
    base64::Engine::decode(&engine, whole).unwrap_or_default()
}

/// `encodeURIComponent(s)`, which throws on half of a character. No caller has one.
pub fn encode_uri_component(s: &str) -> String {
    to_utf8(s).bytes().fold(String::with_capacity(s.len()), |mut out, b| {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { out.push(b as char) } else { out.push_str(&format!("%{b:02X}")) }
        out
    })
}

/// `new URLSearchParams(query)`, in order, for a query without its "?".
pub fn search_params(query: &str) -> Vec<(String, String)> {
    let text = |s: &str| {
        let b = s.as_bytes();
        let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
        while i < b.len() {
            match escape(b, i) {
                Some(x) => { out.push(x); i += 3 }
                None => { out.push(if b[i] == b'+' { b' ' } else { b[i] }); i += 1 }
            }
        }
        from_utf8(&out).into_owned()
    };
    query.split('&').filter(|p| !p.is_empty()).map(|p| { let (k, v) = p.split_once('=').unwrap_or((p, "")); (text(k), text(v)) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn json() {
        let same = |s: &str| assert_eq!(stringify(&parse(s).unwrap()), s);
        same("{\"b\":1,\"a\":[1.5,1e+21,\"\\u0001\\né\u{2028}\"]}");
        same(r#"{"a":"\u001f\b\f","z":0.1}"#);
        assert_eq!(stringify(&parse(r#"{"b":1.0,"10":2,"2":-0,"01":1e2}"#).unwrap()), r#"{"2":0,"10":2,"b":1,"01":100}"#);
        assert_eq!(stringify(&parse("12345678901234567890").unwrap()), "12345678901234567000");
        assert!(parse("[1,]").is_none() && parse(&"[".repeat(5000)).is_none() && parse("1 2").is_none());
    }

    #[test]
    fn texts() {
        let v = parse(r#"{"a":[1,{"b":[]}],"c":{},"d":null}"#).unwrap();
        assert_eq!(stringify_indented(&v, 1), "{\n \"a\": [\n  1,\n  {\n   \"b\": []\n  }\n ],\n \"c\": {},\n \"d\": null\n}");
        assert_eq!([None, v.get("a"), v.get("d")].map(string_of), ["undefined", "1,[object Object]", "null"]);
    }

    #[test]
    fn numbers() {
        assert_eq!(["", " 12 ", "0x10", "1e3", ".5"].map(to_number), [0.0, 12.0, 16.0, 1000.0, 0.5]);
        assert!(["abc", "1_0", "inf", "nan", "1 2", "--1"].iter().all(|s| to_number(s).is_nan()));
        assert_eq!((round(2.5), round(-2.5), round(0.49999999999999994), round(4503599627370497.0)), (3.0, -2.0, 0.0, 4503599627370497.0));
        assert!(min(1.0, f64::NAN).is_nan() && max(f64::NAN, 1.0).is_nan() && (min(1.0, 2.0), max(1.0, 2.0)) == (1.0, 2.0));
    }

    #[test]
    fn dates() {
        for s in ["2026-12-15T22:00:00.000Z", "2024-02-29T23:59:59.999Z", "1970-01-01T00:00:00.000Z"] {
            assert_eq!(iso(parse_date(s).unwrap()), s);
        }
        assert_eq!(parse_date("2026-12-15"), Some(1_797_292_800_000));
        assert_eq!(parse_date("2026-12-15T22:00:00+02:00"), parse_date("2026-12-15T20:00Z"));
        assert_eq!(parse_date("2026-02-30"), parse_date("2026-03-02"));
        // What Date.parse gives under Bun 1.4.5.
        for (zone, want) in [
            ("+23:59", Some(1_797_285_660_000)), ("-23:59", Some(1_797_458_340_000)), ("+2359", Some(1_797_285_660_000)), ("+02:59", Some(1_797_361_260_000)), ("+24:00", None), ("-24:00", None),
            ("+2400", None), ("+02:60", None), ("+0260", None), ("-00:60", None), ("+99:00", None),
        ] {
            assert_eq!(parse_date(&format!("2026-12-15T22:00:00{zone}")), want, "{zone}");
        }
        assert!(["2026-02-32", "2026-13-01", "x", "2026-12-15T25:00Z", ""].iter().all(|s| parse_date(s).is_none()));
        assert_eq!(utc_day(1_797_372_000_000), "2026-12-15");
        assert_eq!(utc_string(1_797_372_000_000), "Tue, 15 Dec 2026 22:00:00 GMT");
    }

    #[test]
    fn regexes() {
        let test = |p: &str, t: &str| regex(p, "i").unwrap().is_match(t);
        assert!(test("^secret$", "SECRET") && !test("^secret$", "\u{17f}ecret") && !test("^[a-z]$", "\u{212a}") && !test("^i$", "\u{131}"));
        assert!(test(r"^\W$", "\u{17f}") && test("^[^a-z]$", "\u{212a}") && test("^\u{17f}$", "\u{17f}") && test(r"^\u017f$", "\u{17f}") && test("^.$", "\u{131}"));
        assert_eq!(regex("a|\u{e9}", "i").unwrap().replace_all("xA\u{17f}\u{c9}", "-"), "x-\u{17f}-");
        assert_eq!([r"\u017f", r"\u00e9f", "a\u{e9}", "a\\u\u{e9}b"].map(highest_char), [0x17f, 0xe9, 0xe9, 0xe9]);
        // What JavaScript refuses, and what it takes.
        assert!([r"\b+", r"a\B{2}", r"\b{1,}x", r"\u{61}+", "a**"].iter().all(|p| regex(p, "i").is_none()));
        assert!([r"\b{", r"\b{a}", r"[\b]+", r"\\b+", "a{2}?b+?", r"(?:a+)+"].iter().all(|p| regex(p, "i").is_some()));
        assert!(test(r"^\u{3}$", "uuu") && !test(r"^\u{61}$", "a") && test(r"^[\u{61}]+$", "u{61}"));
        // `regress` loops without end on the first, and nested repeats multiply.
        assert!([r"(K?|(x?)*$){2,3}\\", "(a?)*", "(?:|a)+", "(?:^)*", "(?=a)+"].iter().all(|p| is_unsafe_pattern(p) && regex(p, "i").is_none()));
        assert!(["(a?)?", "(?:a|b?c)*", "(?<n>a)+", "(?:[?]*x)+", "(^|x)o"].iter().all(|p| !is_unsafe_pattern(p)));
        let nested = |n: usize| format!("{}a{}", "(?:".repeat(n), "){5}".repeat(n));
        assert!(!is_unsafe_pattern(&nested(3)) && is_unsafe_pattern(&nested(12)) && regex(&nested(12), "").is_none() && !is_unsafe_pattern(r"\b+"));
    }

    #[test]
    fn folded() {
        let re = Folded::new(r#"\bAb\d\/|[\s"]x"#);
        assert!(["-aB7/", "\u{e9}ab7/", "\u{a0}X", "\u{feff}x", "\"x"].iter().all(|t| re.is_match(t)));
        assert!(["_ab7/", "ab\u{663}/", "\u{85}x", "a\u{17f}x"].iter().all(|t| !re.is_match(t)));
        assert_eq!(re.blank("É AB1/ab2/ X"), "É    ");
    }

    #[test]
    fn halves() {
        let (high, low) = (slice("a😀b", 0, 2), slice("a😀b", 2, 9));
        assert_eq!((stringify(&json!(high)), stringify(&json!(low))), (r#""a\ud83d""#.into(), r#""\ude00b""#.into()));
        assert_eq!((len(&high), len(&low), points(&high), byte_len(&high)), (2, 2, 2, 4));
        assert_eq!((to_utf8(&high), to_utf8(&low)), ("a\u{fffd}".into(), "\u{fffd}b".into()));
        // They meet again.
        let both = format!("{high}{low}");
        assert_eq!((to_utf8(&both), len(&both), points(&both), slice(&both, 0, 2)), ("a😀b".into(), 4, 3, high.clone()));
        assert_eq!((stringify(&json!(both)).into_utf8(), stringify(&json!(format!("{high}{both}")))), ("\"a😀b\"".into(), format!("\"a\\ud83d{both}\"")));
        // What needs an escape, at every distance from the last one.
        for n in 0..20 {
            for (c, escaped) in [("\"", "\\\""), ("\\", "\\\\"), ("\u{1}", "\\u0001"), (&*slice("😀", 1, 2), "\\ude00"), ("\u{7f}é😀\u{100000}", "\u{7f}é😀\u{100000}")] {
                let (text, json) = (format!("{}{c}é", "x".repeat(n)), format!("\"{}{escaped}é\"", "x".repeat(n)));
                assert_eq!((stringify(&json!(text)), parse(&json).unwrap()), (json, json!(text)));
            }
        }
        // JSON, also in JSON, and as a key.
        for s in [r#"["\ud83d","\ude00\ud83d","\ud83dx\ude00","\\ud83d","\\\ud83d","\ud83d\\ude00"]"#, r#"{"\udfff":"\ud800"}"#, r#""{\"a\":\"\\ud83d\"}""#] {
            let v = parse(s).unwrap();
            assert_eq!((stringify(&v).as_str(), parse(&stringify(&json!(stringify(&v)))).unwrap()), (s, json!(s)));
        }
        assert_eq!(parse(r#""\uD83D\uDE00\uD83D\uD83D\uDE00""#).unwrap(), format!("😀{}😀", half(0xd83d)));
        assert!([r#""\ud83""#, r#""\ud83d"#, r#"\ud83d"#, r#""\ud83d\u""#, r#""\ud83d\"#].iter().all(|s| parse(s).is_none()));
        // Characters that look like halves.
        let real = "x\u{10f800}\u{10fc3d}\u{10ffff}\u{10f7ff}";
        let inside = from_utf8(real.as_bytes());
        assert_eq!((to_utf8(&inside), len(&inside), points(&inside), byte_len(&inside)), (real.into(), 9, 5, 17));
        assert_eq!(units(&inside).collect::<Vec<_>>(), real.encode_utf16().collect::<Vec<_>>());
        assert_eq!(parse(r#""x\udbfe\udc00\udbff\udc3d\udbff\udfff\udbfd\udfff""#).unwrap(), *inside);
        assert_eq!(stringify(&json!(inside)).into_utf8(), format!("\"{real}\"").into_bytes());
        assert_eq!(stringify(&json!(slice(&inside, 2, 4))), r#""\udc00\udbff""#);
        assert_eq!((decode_uri_component("%F4%8F%BF%BFz"), encode_uri_component(&from_utf8("\u{10ffff}".as_bytes()))), (Some(format!("{}{}z", half(0xdbff), half(0xdfff))), "%F4%8F%BF%BF".into()));
        // The order of `sort()`.
        let mut v = ["\u{ffff}", "😀", &slice("😀", 1, 2), &slice("😀", 0, 1)];
        v.sort_by(|a, b| cmp(a, b));
        assert_eq!(v, [&*slice("😀", 0, 1), "😀", &*slice("😀", 1, 2), "\u{ffff}"]);
    }

    #[test]
    fn strings() {
        assert_eq!(parse(r#"[[1,null,["x",true]],{},null]"#).unwrap().as_array().unwrap().iter().map(|v| text_of(Some(v))).collect::<Vec<_>>(), ["1,,x,true", "[object Object]", "null"]);
        assert_eq!((len("a😀"), slice("a😀b", 3, 9)), (3, "b".into()));
        assert_eq!((slice("a😀b", 1, 3), slice("é😀", 0, 1), slice("é", 1, 1), slice("é", 2, 9)), ("😀".into(), "é".into(), "".into(), "".into()));
        assert_eq!(trim("\u{feff} a\u{85}"), "a\u{85}");
        assert_eq!(decode_uri("%41%2F%E0%A4%85").as_deref(), Some("A%2Fअ"));
        assert!(decode_uri("%E0%A4%A").is_none() && decode_uri("%FF").is_none());
        assert_eq!(search_params("a=1&a=%zz+b&&c"), [("a", "1"), ("a", "%zz b"), ("c", "")].map(|(k, v)| (k.to_owned(), v.to_owned())));
    }
}
