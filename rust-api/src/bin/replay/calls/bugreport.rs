//! Direct calls of api/src/bugreport.ts.
use super::Call;
use shrincs_api::bugreport;

pub const CALLS: &[Call] = &[("bugreport.previewBug", |ctx, a| bugreport::preview_bug(ctx, &a.get(0)?))];
