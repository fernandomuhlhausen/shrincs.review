//! Direct calls of api/src/mcp/views.ts.
use super::Call;
use serde_json::Value;
use shrincs_api::mcp::{corpus::Entry, views::{brief_of, full_of}};

pub const CALLS: &[Call] = &[
    ("mcp/views.brief", |ctx, a| {
        let e = Entry::from_json(&a.get::<Value>(0)?);
        Ok(brief_of(ctx, &e, e.state.as_deref(), e.severity.as_deref(), &a.get::<String>(1)?).into())
    }),
    ("mcp/views.full", |ctx, a| {
        let (v, o) = (a.get::<Value>(0)?, a.get::<Value>(1)?);
        let e = Entry::from_json(&v);
        let n = |k: &str| o.get(k).and_then(Value::as_i64);
        let facts = v["facts"].as_object().cloned().unwrap_or_default();
        Ok(full_of(ctx, &e, (e.state.as_deref(), e.severity.as_deref()), facts, o["boundary"].as_str().unwrap(), n("bodyOffset"), n("bodyMax")).into())
    }),
];
