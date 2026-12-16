//! Direct calls of api/src/internal.ts.
use super::Call;
use serde_json::{Value, json};
use shrincs_api::internal;

pub const CALLS: &[Call] = &[
    ("internal.queueSnapshot", |ctx, _| internal::queue_snapshot(ctx)),
    ("internal.approverInvolvement", |ctx, a| internal::approver_involvement(ctx, &a.get(0)?)),
    // reassignableLeases(ctx, { after?, limit? })
    ("internal.reassignableLeases", |ctx, a| {
        let field = |k: &str| a.at(0).and_then(|q| q.get(k)).and_then(Value::as_str);
        internal::reassignable_leases(ctx, field("after"), field("limit"))
    }),
    ("internal.releaseOnClose", |ctx, a| Ok(json!(internal::release_on_close(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)?))),
];
