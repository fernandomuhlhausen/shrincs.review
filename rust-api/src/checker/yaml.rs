//! YAML as the `yaml` package reads it with `{ schema: "core", uniqueKeys: true, maxAliasCount: 0 }`: YAML 1.2 scalars, dates
//! stay strings, a repeated key or an alias is an error, and `<<` is a key like any other.
//!
//! `serde_yaml` takes repeated keys and aliases and reads `012` as text, and gives no way to see any of it. So this module
//! works on the events of libyaml, which `serde_yaml` uses itself. libyaml reads YAML 1.1; what differs in 1.2 and matters
//! for text is handled here: U+0085, U+2028 and U+2029 end no line, and `"\ud83d\ude00"` is one character.
use crate::{js, util::Object};
use serde_json::Value;
use std::{borrow::Cow, collections::{HashMap, HashSet}, ffi::CStr, mem::MaybeUninit, sync::LazyLock};
use unsafe_libyaml as unsafe_yaml;

/// The numbers that JSON does not have, `.nan` and `.inf`, and where they are: the document holds a null there. The checks of a
/// record must see them, because a null is a field that was left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NonFinite(Vec<(Vec<Step>, f64)>);

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Key(String),
    Item(usize),
}

impl NonFinite {
    /// Whether the document has none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// The number of a field of the document itself.
    pub fn field(&self, key: &str) -> Option<f64> {
        self.0.iter().find(|(path, _)| matches!(&path[..], [Step::Key(k)] if k == key)).map(|(_, n)| *n)
    }
    /// The nulls of `document`, by their address.
    pub fn nulls(&self, document: &Object) -> HashMap<*const Value, f64> {
        let at = |path: &[Step]| {
            let (Step::Key(first), rest) = path.split_first()? else { return None };
            rest.iter().try_fold(document.get(first)?, |v, step| match step { Step::Key(k) => v.get(k), Step::Item(i) => v.get(i) })
        };
        self.0.iter().filter_map(|(path, n)| Some((std::ptr::from_ref(at(path)?), *n))).collect()
    }
}

/// Deeper documents are refused, to bound the stack.
const MAX_DEPTH: usize = 1_000;

enum Event {
    Start,
    End,
    DocumentStart,
    Alias,
    Scalar { text: String, style: Style, tag: Option<String> },
    Sequence,
    SequenceEnd,
    Mapping,
    MappingEnd,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Plain,
    Single,
    Double,
    /// `|` or `>`.
    Block,
}

/// Where an event is in the text.
struct Place {
    /// From 1.
    line: u64,
    column: u64,
    /// Lines from 0, for the text between its start and its end.
    lines: std::ops::Range<usize>,
    /// Block mappings and sequences: what is inside must be indented further than this.
    block: bool,
    /// A node whose first line or continuation lines libyaml takes at any indentation.
    loose: bool,
    anchor: bool,
}

/// A libyaml parser over `text`, which it borrows.
struct Parser<'a> {
    sys: Box<MaybeUninit<unsafe_yaml::yaml_parser_t>>,
    text: &'a str,
    lines: Vec<&'a str>,
    /// Replaced characters and what they stand for, see `Disguise`.
    disguise: &'a Disguise,
    /// The place of the value that is read now.
    path: Vec<Step>,
    non_finite: NonFinite,
}

impl Drop for Parser<'_> {
    fn drop(&mut self) {
        // SAFETY: `new` initialised it.
        unsafe { unsafe_yaml::yaml_parser_delete(self.sys.as_mut_ptr()) }
    }
}

/// SAFETY: `p` is null or a NUL-terminated string of libyaml.
unsafe fn owned(p: *const u8) -> Option<String> {
    if p.is_null() { None } else { Some(unsafe { CStr::from_ptr(p.cast()) }.to_string_lossy().into_owned()) }
}

impl<'a> Parser<'a> {
    fn new(text: &'a str, disguise: &'a Disguise) -> Result<Parser<'a>, String> {
        let mut parser = Box::new(MaybeUninit::uninit());
        // SAFETY: libyaml initialises the parser here, and the text outlives it. The box keeps its address.
        unsafe {
            if unsafe_yaml::yaml_parser_initialize(parser.as_mut_ptr()).fail {
                return Err("out of memory".into());
            }
            unsafe_yaml::yaml_parser_set_encoding(parser.as_mut_ptr(), unsafe_yaml::YAML_UTF8_ENCODING);
            unsafe_yaml::yaml_parser_set_input_string(parser.as_mut_ptr(), text.as_ptr(), text.len() as u64);
        }
        Ok(Parser { sys: parser, text, lines: text.split('\n').collect(), disguise, path: vec![], non_finite: NonFinite::default() })
    }

    fn next(&mut self) -> Result<(Event, Place), String> {
        let mut event = MaybeUninit::<unsafe_yaml::yaml_event_t>::uninit();
        // SAFETY: the parser is initialised. After a success the event is too, the part of its data named by its type is
        // the one in use, and its strings live until `yaml_event_delete`.
        unsafe {
            if unsafe_yaml::yaml_parser_parse(self.sys.as_mut_ptr(), event.as_mut_ptr()).fail {
                let why = serde_yaml::from_str::<serde::de::IgnoredAny>(self.text).err();
                return Err(why.map_or_else(|| "unreadable".into(), |e| e.to_string()));
            }
            let e = event.assume_init_ref();
            let anchor = match e.type_ {
                unsafe_yaml::YAML_SCALAR_EVENT => e.data.scalar.anchor,
                unsafe_yaml::YAML_SEQUENCE_START_EVENT => e.data.sequence_start.anchor,
                unsafe_yaml::YAML_MAPPING_START_EVENT => e.data.mapping_start.anchor,
                _ => std::ptr::null_mut(),
            };
            let out = match e.type_ {
                unsafe_yaml::YAML_STREAM_START_EVENT => Event::Start,
                unsafe_yaml::YAML_STREAM_END_EVENT => Event::End,
                unsafe_yaml::YAML_DOCUMENT_START_EVENT => Event::DocumentStart,
                unsafe_yaml::YAML_ALIAS_EVENT => Event::Alias,
                unsafe_yaml::YAML_SCALAR_EVENT => {
                    let s = &e.data.scalar;
                    let text = String::from_utf8_lossy(std::slice::from_raw_parts(s.value, s.length as usize)).into_owned();
                    let style = match s.style { unsafe_yaml::YAML_PLAIN_SCALAR_STYLE => Style::Plain, unsafe_yaml::YAML_DOUBLE_QUOTED_SCALAR_STYLE => Style::Double, unsafe_yaml::YAML_SINGLE_QUOTED_SCALAR_STYLE => Style::Single, _ => Style::Block };
                    Event::Scalar { text: self.disguise.remove(text, style), style, tag: owned(s.tag) }
                }
                unsafe_yaml::YAML_SEQUENCE_START_EVENT => Event::Sequence,
                unsafe_yaml::YAML_SEQUENCE_END_EVENT => Event::SequenceEnd,
                unsafe_yaml::YAML_MAPPING_START_EVENT => Event::Mapping,
                unsafe_yaml::YAML_MAPPING_END_EVENT => Event::MappingEnd,
                _ => Event::Other,
            };
            let (start, end) = (e.start_mark, e.end_mark);
            let block = match e.type_ {
                unsafe_yaml::YAML_SEQUENCE_START_EVENT => e.data.sequence_start.style == unsafe_yaml::YAML_BLOCK_SEQUENCE_STYLE,
                unsafe_yaml::YAML_MAPPING_START_EVENT => e.data.mapping_start.style == unsafe_yaml::YAML_BLOCK_MAPPING_STYLE,
                _ => false,
            };
            let loose = match e.type_ {
                unsafe_yaml::YAML_SCALAR_EVENT => e.data.scalar.style != unsafe_yaml::YAML_PLAIN_SCALAR_STYLE,
                unsafe_yaml::YAML_SEQUENCE_START_EVENT | unsafe_yaml::YAML_MAPPING_START_EVENT => !block,
                _ => false,
            };
            unsafe_yaml::yaml_event_delete(event.as_mut_ptr());
            Ok((out, Place { line: start.line + 1, column: start.column, lines: start.line as usize..end.line as usize, block, loose, anchor: !anchor.is_null() }))
        }
    }

    /// The column of a place in the text as it was before the disguise, from 0.
    fn column(&self, at: &Place) -> usize {
        let before: String = self.lines.get(at.line as usize - 1).copied().unwrap_or("").chars().take(at.column as usize).collect();
        js::len(&self.disguise.remove(before, Style::Plain))
    }

    /// The line of a place and a mark below it, as the `yaml` package shows them (`prettifyError`).
    fn source(&self, at: &Place) -> String {
        let line_at = |n: u64| self.disguise.remove(self.lines.get(n as usize - 1).copied().unwrap_or("").to_owned(), Style::Plain);
        let (mut line, mut column) = (line_at(at.line), self.column(at));
        // At most 80 characters, the place near the middle.
        if column >= 60 && js::len(&line) > 80 {
            let from = (column - 39).min(js::len(&line) - 79);
            line = format!("…{}", js::slice(&line, from, usize::MAX));
            column -= from - 1;
        }
        if js::len(&line) > 80 {
            line = format!("{}…", js::slice(&line, 0, 79));
        }
        if at.line > 1 && js::slice(&line, 0, column).bytes().all(|b| b == b' ') {
            let before = line_at(at.line - 1);
            // With its line end.
            let before = if js::len(&before) >= 80 { format!("{}…", js::slice(&before, 0, 79)) } else { before };
            line = format!("{before}\n{line}");
        }
        format!("{line}\n{}^", " ".repeat(column))
    }

    /// `indent`: the column of the block collection that holds the node, which every line of the node must be right of.
    fn value(&mut self, event: Event, place: &Place, indent: Option<u64>, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err("nested too deeply".into());
        }
        if let Some(indent) = indent.filter(|_| place.loose) {
            let short = |l: &&str| (l.len() - l.trim_start_matches(' ').len()) as u64 <= indent && !js::trim(l).is_empty();
            let block_scalar = matches!(event, Event::Scalar { style: Style::Block, .. });
            let more = if block_scalar { None } else { self.lines.get(place.lines.start + 1..=place.lines.end) };
            if place.column <= indent || more.is_some_and(|l| l.iter().any(short)) {
                return Err(format!("All lines of a value must be indented further than its key at line {}", place.line));
            }
        }
        let indent = if place.block { Some(place.column) } else { None };
        match event {
            Event::Scalar { text, style, tag } => {
                let (value, number) = scalar(text, style == Style::Plain, tag.as_deref());
                if let Some(n) = number {
                    self.non_finite.0.push((self.path.clone(), n));
                }
                Ok(value)
            }
            Event::Alias => Err("Alias resolution is disabled".into()),
            Event::Sequence => {
                let mut out = vec![];
                loop {
                    match self.next()? {
                        (Event::SequenceEnd, _) => return Ok(Value::Array(out)),
                        (e, at) => {
                            self.path.push(Step::Item(out.len()));
                            out.push(self.value(e, &at, indent, depth + 1)?);
                            self.path.pop();
                        }
                    }
                }
            }
            Event::Mapping => {
                let (mut out, mut keys): (Object, Vec<(Value, Option<f64>)>) = Default::default();
                loop {
                    let (event, at) = self.next()?;
                    if matches!(event, Event::MappingEnd) {
                        return Ok(Value::Object(out));
                    }
                    if at.anchor && matches!(&event, Event::Scalar { text, style: Style::Plain, .. } if text.is_empty()) {
                        return Err(format!("Anchor ending in : is ambiguous at line {}", at.line));
                    }
                    let before = self.non_finite.0.len();
                    let key = self.value(event, &at, None, depth + 1)?;
                    // A list or mapping as a key is refused below, so this can only be the key itself.
                    let number = self.non_finite.0.drain(before..).next().map(|(_, n)| n);
                    let name = match &key {
                        Value::Null => number.map_or(String::new(), js::number_text),
                        Value::Array(_) | Value::Object(_) => return Err(format!("a list or mapping is a key at line {}", at.line)),
                        k => js::text_of(Some(k)).into_owned(),
                    };
                    // `1` and `"1"` are two keys of one name: no error, and the later value counts.
                    // Two `.nan` are two keys too.
                    if out.contains_key(&name) && number.is_none_or(|n| !n.is_nan()) && keys.contains(&(key.clone(), number)) {
                        return Err(format!("Map keys must be unique at line {}, column {}:\n\n{}\n", at.line, self.column(&at) + 1, self.source(&at)));
                    }
                    keys.push((key, number));
                    let (event, at) = self.next()?;
                    self.path.push(Step::Key(name.clone()));
                    if out.contains_key(&name) {
                        self.non_finite.0.retain(|(path, _)| !path.starts_with(&self.path));
                    }
                    let value = self.value(event, &at, indent, depth + 1)?;
                    self.path.pop();
                    out.insert(name, value);
                }
            }
            _ => Err("unexpected end".into()),
        }
    }
}

/// What libyaml would misread, replaced before it reads the text and put back in the scalars.
#[derive(Default)]
struct Disguise {
    /// A private-use character that the text does not have, for each line end of YAML 1.1 that it does have.
    breaks: Vec<(char, char)>,
    /// A character that the text does not have, for each spelling of an escape that libyaml refuses or misreads: what the escape
    /// stands for, half of a character in the form of `js`, and the spelling itself, for where a backslash is no escape.
    escapes: HashMap<char, (String, String)>,
}

impl Disguise {
    fn new(text: &str) -> (Cow<'_, str>, Disguise) {
        static PAIR: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(concat!(
            r"\\\\", // An escaped backslash, so that what follows is no escape.
            r"|\\u([dD][89abAB][0-9a-fA-F]{2})\\u([dD][c-fC-F][0-9a-fA-F]{2})",
            r"|\\(?:u|U0000)[dD]([89a-fA-F][0-9a-fA-F]{2})",
            r"|\\U(0010[fF][89a-fA-F][0-9a-fA-F]{2})",
        )).unwrap());
        let (mut text, mut d) = (Cow::Borrowed(text), Disguise::default());
        let mut free = '\u{e000}'..='\u{f8ff}';
        for c in ['\u{85}', '\u{2028}', '\u{2029}'] {
            if text.contains(c) && let Some(stand_in) = free.find(|f| !text.contains(*f)) {
                text = Cow::Owned(text.replace(c, &stand_in.to_string()));
                d.breaks.push((stand_in, c));
            }
        }
        if (text.contains("\\u") || text.contains("\\U")) && PAIR.is_match(&text) {
            let used: HashSet<char> = text.chars().filter(|c| *c >= '\u{f0000}').collect();
            let mut free = ('\u{f0000}'..='\u{ffffd}').filter(|c| !used.contains(c));
            let mut known: HashMap<String, char> = HashMap::new();
            text = Cow::Owned(PAIR.replace_all(&text, |m: &regex::Captures| {
                let code = |s: &str| u32::from_str_radix(s, 16).unwrap();
                let whole = |n: u32| js::from_utf8(char::from_u32(n).expect("a character").to_string().as_bytes()).into_owned();
                let means = match (m.get(1), m.get(3), m.get(4)) {
                    (Some(high), ..) => whole(0x10000 + ((code(high.as_str()) & 0x3ff) << 10) + (code(&m[2]) & 0x3ff)),
                    (_, Some(half), _) => char::from_u32(0x10f000 + code(half.as_str())).expect("a character").into(),
                    (.., Some(real)) => whole(code(real.as_str())),
                    _ => return m[0].to_owned(),
                };
                if let Some(stand_in) = known.get(&m[0]) {
                    return stand_in.to_string();
                }
                // A text with more than 65,534 different spellings keeps the rest, and the parser refuses it.
                let Some(stand_in) = free.next() else { return m[0].to_owned() };
                known.insert(m[0].to_owned(), stand_in);
                d.escapes.insert(stand_in, (means, m[0].to_owned()));
                stand_in.to_string()
            }).into_owned());
        }
        (text, d)
    }
    fn remove(&self, mut s: String, style: Style) -> String {
        for (stand_in, c) in self.breaks.iter().filter(|b| s.contains(b.0)).collect::<Vec<_>>() {
            s = s.replace(*stand_in, &c.to_string());
        }
        if !self.escapes.is_empty() && s.contains(|c| self.escapes.contains_key(&c)) {
            s = s.chars().fold(String::with_capacity(s.len()), |mut out, c| {
                match self.escapes.get(&c) { Some((means, spelling)) => out.push_str(if style == Style::Double { means } else { spelling }), None => out.push(c) }
                out
            });
        }
        s
    }
}

/// The value of a scalar: YAML 1.2 core schema. The number too, when JSON has none for it and the value is null.
fn scalar(text: String, plain: bool, tag: Option<&str>) -> (Value, Option<f64>) {
    if !plain && tag.is_none() {
        return (text.into(), None);
    }
    let resolved = resolve(&text).map(|r| match r { Core::Number(n) => (js::num(n), Some(n).filter(|n| !n.is_finite())), Core::Other(v) => (v, None) });
    match tag {
        None => resolved.unwrap_or_else(|| (text.into(), None)),
        // `!!int 5` and the like take the value when it has the type that the tag names; anything else stays text.
        Some(tag) => match (tag.strip_prefix("tag:yaml.org,2002:"), resolved) {
            (Some("null"), Some(v @ (Value::Null, None))) | (Some("bool"), Some(v @ (Value::Bool(_), _))) | (Some("int" | "float"), Some(v @ ((Value::Number(_), _) | (_, Some(_))))) => v,
            _ => (text.into(), None),
        },
    }
}

enum Core {
    Number(f64),
    Other(Value),
}

fn resolve(text: &str) -> Option<Core> {
    static FLOAT: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)(?:[eE][-+]?[0-9]+)?$").unwrap());
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return Some(Core::Other(Value::Null)),
        "true" | "True" | "TRUE" => return Some(Core::Other(true.into())),
        "false" | "False" | "FALSE" => return Some(Core::Other(false.into())),
        ".nan" | ".NaN" | ".NAN" => return Some(Core::Number(f64::NAN)),
        _ => {}
    }
    if !text.as_bytes()[0].is_ascii_digit() && !matches!(text.as_bytes()[0], b'-' | b'+' | b'.') {
        return None;
    }
    if matches!(text.trim_start_matches(['-', '+']), ".inf" | ".Inf" | ".INF") && text.len() <= 5 {
        return Some(Core::Number(if text.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }));
    }
    let digits = |prefix: &str, radix: u32| {
        let d = text.strip_prefix(prefix).filter(|d| !d.is_empty() && d.chars().all(|c| c.is_digit(radix)))?;
        Some(d.chars().fold(0.0, |n, c| n * f64::from(radix) + f64::from(c.to_digit(radix).unwrap())))
    };
    digits("0x", 16).or_else(|| digits("0o", 8)).or_else(|| FLOAT.is_match(text).then(|| js::to_number(text))).map(Core::Number)
}

/// The one document of `text`, with JavaScript's numbers and key order. The error says what is wrong, and where when it can.
/// A number that JSON does not have is null.
pub fn parse(text: &str) -> Result<Value, String> {
    parse_marked(text).map(|(v, _)| v)
}

/// `parse`, with the numbers that JSON does not have.
pub fn parse_marked(text: &str) -> Result<(Value, NonFinite), String> {
    let (text, disguise) = Disguise::new(text);
    let mut p = Parser::new(&text, &disguise)?;
    let mut out = None;
    loop {
        match p.next()?.0 {
            Event::Start | Event::Other => {}
            Event::DocumentStart if out.is_some() => return Err("Source contains multiple documents; please use YAML.parseAllDocuments()".into()),
            Event::DocumentStart => {
                let (event, at) = p.next()?;
                out = Some(p.value(event, &at, None, 0)?);
            }
            _ => break,
        }
    }
    let mut v = out.unwrap_or(Value::Null);
    js::normalise(&mut v);
    Ok((v, std::mem::take(&mut p.non_finite)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        let one = |s: &str| js::stringify(&parse(&format!("k: {s}")).unwrap()["k"]);
        for (text, json) in [
            ("~", "null"), ("", "null"), ("TRUE", "true"), ("yes", "\"yes\""), ("012", "12"), ("+12", "12"), ("-0", "0"), ("1.", "1"), (".5", "0.5"), ("1E+3", "1000"), ("0x1F", "31"), ("0o17", "15"),
            ("0b11", "\"0b11\""), ("1_000", "\"1_000\""), (".inf", "null"), ("2026-12-15", "\"2026-12-15\""), ("298-309", "\"298-309\""), ("12:30", "\"12:30\""), ("\"1\"", "\"1\""), ("!!str 5", "\"5\""),
            ("[a b, \"c\", 1]", "[\"a b\",\"c\",1]"), ("{b: 1, 2: x, a: ~}", "{\"2\":\"x\",\"b\":1,\"a\":null}"), ("12345678901234567890", "12345678901234567000"), ("a #b", "\"a\""), ("<<", "\"<<\""),
        ] {
            assert_eq!(one(text), json, "{text}");
        }
        assert_eq!(js::stringify(&parse("1: a\n\"1\": b\n<<: c").unwrap()), r#"{"1":"b","<<":"c"}"#);
        assert_eq!((one(r#""\uD83D\ude00""#), one(r#"'\ud83d\ude00'"#), one("\"a\u{2028} b\"")), ("\"😀\"".into(), r#""\\ud83d\\ude00""#.into(), "\"a\u{2028} b\"".into()));
        assert_eq!(parse("# nothing"), Ok(Value::Null));
        // Halves of characters, from Bun 1.4.5.
        for (text, json) in [
            (r#""x\\ud83d""#, r#""x\\ud83d""#), (r#""x\\\ud83d y""#, r#""x\\\ud83d y""#), (r#""\\ud83d\ude00""#, r#""\\ud83d\ude00""#), (r"\ud83d \uD83D", r#""\\ud83d \\uD83D""#),
            (r#""\ude00\ud83d""#, r#""\ude00\ud83d""#), (r#""\U0000d83d""#, r#""\ud83d""#), (r#"["\ud83d", "\uD83D\uD83D\uDE00", &x "\udc00", '\udbff\udfff']"#, r#"["\ud83d","\ud83d😀","\udc00","\\udbff\\udfff"]"#),
        ] {
            assert_eq!(one(text), json, "{text}");
        }
        for text in [r#""\udbff\udfff""#, r#""\U0010ffff""#, &js::from_utf8("\u{10ffff}".as_bytes())] {
            assert_eq!(js::to_utf8(&one(text)), "\"\u{10ffff}\"", "{text}");
        }
    }

    /// `bun x --bun` with the `yaml` package and with Bun 1.4.5: numbers, not nulls.
    #[test]
    fn non_finite() {
        let marks = |text: &str| parse_marked(text).map(|(v, n)| (js::stringify(&v), n.nulls(v.as_object().unwrap()).len(), n)).unwrap();
        for (text, n) in [(".inf", f64::INFINITY), ("+.INF", f64::INFINITY), ("-.Inf", f64::NEG_INFINITY), ("1e999", f64::INFINITY), ("!!float .inf", f64::INFINITY)] {
            assert_eq!(marks(&format!("k: {text}")), (r#"{"k":null}"#.into(), 1, NonFinite(vec![(vec![Step::Key("k".into())], n)])), "{text}");
        }
        assert!(marks("k: .NaN").2.field("k").unwrap().is_nan());
        for text in ["k: ~", "k:", "k: \".nan\"", "k: 1e300", "k: .infinity", "k: -.nan"] {
            assert!(marks(text).2.is_empty(), "{text}");
        }
        let (json, found, n) = marks("a: {10: [1, .inf, {b.c: -.inf}], 2: ~}\nb: ~");
        assert_eq!((json.as_str(), found, n.0.len(), n.field("a"), n.field("b")), (r#"{"a":{"2":null,"10":[1,null,{"b.c":null}]},"b":null}"#, 2, 2, None, None));
        // As keys. The later value of one name counts, with its number.
        assert_eq!(js::stringify(&parse(".nan: 1\n.NaN: 2\n-.inf: 3\n~: 4").unwrap()), r#"{"NaN":2,"-Infinity":3,"":4}"#);
        assert!(parse(".inf: 1\n+.inf: 2").is_err());
        assert!(marks("1: .inf\n\"1\": ~").2.is_empty());
    }

    /// Two spellings of one character in one document, each put back as it was where it is no escape.
    #[test]
    fn spellings() {
        for (text, json) in [
            (r#"["\uD83D\uDE00", '\ud83d\ude00', '\U0001F600', \uD83D\ude00]"#, r#"["😀","\\ud83d\\ude00","\\U0001F600","\\uD83D\\ude00"]"#),
            (r#"['\uD83D', "\ud83d", '\U0000d83d', '\U0010F83D']"#, r#"["\\uD83D","\ud83d","\\U0000d83d","\\U0010F83D"]"#),
        ] {
            assert_eq!(js::stringify(&parse(&format!("k: {text}")).unwrap()["k"]), json);
        }
        assert_eq!(js::stringify(&parse("a: \"\\uD83D\\uDE00\"\nb: |\n  \\ud83d\\ude00\n").unwrap()), r#"{"a":"😀","b":"\\ud83d\\ude00\n"}"#);
        assert_eq!(parse(r#"{"\ud83d\ude00": 1, b: 1, b: 2}"#).unwrap_err(), "Map keys must be unique at line 1, column 27:\n\n{\"\\ud83d\\ude00\": 1, b: 1, b: 2}\n                          ^\n");
    }

    #[test]
    fn refusals() {
        for text in ["a: 1\nb: 2\na: 3", "a: &x 1\nb: *x", "a: 1\n---\nb: 2", "a: [1", "a: b: c", "? [a]\n: b", "a: {b: 1, b: 2}", "a: @b", "a: \"b\nc\"", "&a: 1"] {
            assert!(parse(text).is_err(), "{text}");
        }
        assert!(parse(&"[".repeat(100_000)).is_err());
        assert_eq!(parse("a:\n  b: 1\n  b: 2").unwrap_err(), "Map keys must be unique at line 3, column 3:\n\n  b: 1\n  b: 2\n  ^\n");
        let long = "x".repeat(90);
        assert_eq!(parse(&format!("{{a: {long}, a: 1}}")).unwrap_err(), format!("Map keys must be unique at line 1, column 97:\n\n…{}, a: 1}}\n{}^\n", "x".repeat(72), " ".repeat(75)));
    }
}
