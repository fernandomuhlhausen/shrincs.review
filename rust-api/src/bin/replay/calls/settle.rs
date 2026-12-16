//! Direct calls of api/src/settle.ts.
use super::{Call, map};
use serde_json::json;
use shrincs_api::{settle, util::Error};

pub const CALLS: &[Call] = &[
    ("settle.settleLedger", |ctx, a| {
        let repo = a.repo(ctx, 0).ok_or_else(|| Error::Internal("no repo".into()))?;
        Ok(settle::settle_ledger(ctx, &repo, &a.get::<String>(1)?)?.into())
    }),
    ("settle.desiredLedger", |ctx, a| {
        let repo = a.repo(ctx, 0).ok_or_else(|| Error::Internal("no repo".into()))?;
        Ok(json!(settle::desired_ledger(ctx, &repo)?))
    }),
    ("settle.acceptedSince", |ctx, _| Ok(map(settle::accepted_since(ctx)?))),
    ("settle.followUpCredit", |ctx, a| Ok(json!(settle::follow_up_credit(ctx, &a.get::<Vec<_>>(0)?, &a.get::<Vec<_>>(1)?, &a.get(2)?)?))),
];
