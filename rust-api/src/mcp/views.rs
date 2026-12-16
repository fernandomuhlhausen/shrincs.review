//! Public views of corpus entries for MCP responses. Mirrors api/src/mcp/views.ts.
//!
//! Every contributor-written string is wrapped in the protocol Part 8 untrusted envelope with one boundary per response
//! (REQ-572); maintainer-gated text (pins, maintainer-scoped task scopes) is returned as is. A pin reference's `symbol` is
//! free text its record's author wrote, so it is wrapped.
use super::corpus::{Corpus, Entry, Live};
use crate::{checker::{envelope::envelope, text::neutralize}, context::Ctx, js, util::{Object, Res}};
use serde_json::{Value, json};
use std::borrow::Cow;

pub const BODY_MAX_DEFAULT: i64 = 12_000;
pub const BODY_MAX_LIMIT: i64 = 40_000;

fn wrap(ctx: &Ctx, e: &Entry, text: &str, boundary: &str, field: &str) -> Value {
    if e.trusted {
        return text.into();
    }
    let id = if matches!(field, "title" | "summary") { e.id.clone() } else { format!("{}#{field}", e.id) };
    envelope(ctx, text, &id, e.authors.first().copied(), Some(boundary))
}

fn neutral<'a>(e: &Entry, text: &'a str) -> Cow<'a, str> {
    if e.trusted { text.into() } else { neutralize(text).into() }
}

pub fn source_url(ctx: &Ctx, e: &Entry) -> Option<String> {
    e.path.as_ref().filter(|p| !p.is_empty()).map(|p| format!("https://github.com/{}/blob/main/{p}", ctx.config.content_repo))
}

/// Short view: identity, state and enveloped, guardrail-sanitized title/summary. Used by lists, search and the context pack.
pub fn brief(ctx: &Ctx, e: Live, boundary: &str) -> Object {
    brief_of(ctx, &e, e.state, e.severity, boundary)
}

/// For an entry outside a corpus.
pub fn brief_of(ctx: &Ctx, e: &Entry, state: Option<&str>, severity: Option<&str>, boundary: &str) -> Object {
    let mut out = Object::new();
    let mut put = |k: &str, v: Value| drop(out.insert(k.to_owned(), v));
    put("id", e.id.as_str().into());
    put("kind", e.kind.into());
    put("type", e.typ.as_str().into());
    put("state", json!(state));
    put("severity", json!(severity));
    put("baseline", json!(e.baseline));
    put("created", e.created.as_str().into());
    for field in ["title", "summary"] {
        let text = e.text(field);
        if !text.is_empty() {
            put(field, wrap(ctx, e, &neutral(e, text), boundary, field));
        }
    }
    if !e.targets.is_empty() {
        put("targets", json!(&e.targets[..e.targets.len().min(20)]));
    }
    if let Some(url) = source_url(ctx, e) {
        put("source_url", url.into());
    }
    out
}

/// Every text field, and a part of the body: `body_offset` and `body_max` in UTF-16 units.
pub fn full(ctx: &Ctx, c: &Corpus, e: Live, boundary: &str, body_offset: Option<i64>, body_max: Option<i64>) -> Res<Object> {
    Ok(full_of(ctx, &e, (e.state, e.severity), c.facts(&e)?, boundary, body_offset, body_max))
}

/// For an entry outside a corpus, with its facts.
pub fn full_of(ctx: &Ctx, e: &Entry, (state, severity): (Option<&str>, Option<&str>), facts: Object, boundary: &str, body_offset: Option<i64>, body_max: Option<i64>) -> Object {
    let mut out = brief_of(ctx, e, state, severity, boundary);
    let mut put = |k: &str, v: Value| drop(out.insert(k.to_owned(), v));
    // `undefined` writes no key.
    let copy = |from: &Value, keys: &[&str]| keys.iter().filter_map(|k| Some(((*k).to_owned(), from.get(*k)?.clone()))).collect::<Object>();
    let text_in = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_owned);
    put("path", json!(e.path));
    put("updated", e.updated.as_str().into());
    put("authors", json!(e.authors));
    put("targets", json!(e.targets));
    put("links", e.links().map(|l| {
        let mut v = copy(l, &["type", "target"]);
        if let Some(note) = text_in(l, "note") {
            v.insert("note".into(), wrap(ctx, e, &note, boundary, "link-note"));
        }
        Value::Object(v)
    }).collect());
    put("pins", e.pins().map(|p| {
        let mut v = copy(p, &["pin", "path"]);
        for k in ["lines", "blob"] {
            v.extend(p.get(k).filter(|x| js::truthy(Some(x))).map(|x| (k.to_owned(), x.clone())));
        }
        if let Some(symbol) = text_in(p, "symbol") {
            v.insert("symbol".into(), wrap(ctx, e, &neutral(e, &symbol), boundary, "pin-symbol"));
        }
        v.extend(p.get("permalink").filter(|x| js::truthy(Some(x))).map(|x| ("permalink".to_owned(), x.clone())));
        Value::Object(v)
    }).collect());
    put("facts", facts.into());
    let mut texts = Object::new();
    for (field, text) in e.texts().filter(|(k, t)| !t.is_empty() && !matches!(*k, "title" | "summary")) {
        if field == "body" {
            let (from, length) = (body_offset.unwrap_or(0).max(0), js::len(text) as i64);
            let to = from + body_max.unwrap_or(BODY_MAX_DEFAULT).min(BODY_MAX_LIMIT);
            texts.insert("body".into(), wrap(ctx, e, &js::slice(text, from as usize, to as usize), boundary, "body"));
            put("body_chars", length.into());
            put("body_next_offset", if to < length { to.into() } else { Value::Null });
        } else {
            texts.insert(field.to_owned(), wrap(ctx, e, text, boundary, field));
        }
    }
    put("text", texts.into());
    out
}
