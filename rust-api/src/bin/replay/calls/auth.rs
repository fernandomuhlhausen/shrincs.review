//! Direct calls of api/src/auth.ts.
use super::{Call, or_undefined, undefined};
use serde_json::json;
use shrincs_api::{auth::{self, SessionOptions}, util::Res};

/// Optional text.
fn text(a: &super::Args, i: usize) -> Res<Option<String>> {
    a.get(i)
}

pub const CALLS: &[Call] = &[
    ("auth.createSession", |ctx, a| {
        let opts = a.get::<Option<SessionOptions>>(3)?.unwrap_or_default();
        Ok(auth::create_session(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?, opts)?.to_object().into())
    }),
    ("auth.sessionByAccess", |ctx, a| Ok(or_undefined(auth::session_by_access(ctx, &a.get::<String>(0)?)?))),
    ("auth.authenticate", |ctx, a| Ok(json!(auth::authenticate(ctx, text(a, 0)?.as_deref(), text(a, 1)?.as_deref())?))),
    ("auth.checkMaintainerFresh", |ctx, a| auth::check_maintainer_fresh(ctx, &a.get(0)?).map(undefined)),
    ("auth.checkOriginAndCsrf", |ctx, a| auth::check_origin_and_csrf(ctx, &a.get(0)?, text(a, 1)?.as_deref(), text(a, 2)?.as_deref()).map(undefined)),
    ("auth.refreshSession", |ctx, a| Ok(auth::refresh_session(ctx, &a.get::<String>(0)?, &a.get::<String>(1)?)?.into())),
    ("auth.listSessions", |ctx, a| auth::list_sessions(ctx, a.get(0)?, text(a, 1)?.as_deref().unwrap_or(""))),
    ("auth.revokeSession", |ctx, a| auth::revoke_session(ctx, a.get(0)?, &a.get::<String>(1)?, &a.get::<String>(2)?)),
];
