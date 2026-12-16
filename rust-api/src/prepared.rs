//! The knowledge atlas that work packets and the sweep use takes seconds to build, after each new content and each new designation.
//! The server has it built on a reader before a request or the sweep that needs it takes the writer. Without this module both build
//! it themselves, with the same result.
use crate::{context::Ctx, leases, replenish, util::Res};

/// Whether nothing is left to build for this content and these designations.
pub fn ready(ctx: &Ctx) -> bool {
    // An error shows again, and is reported, where the atlas is used.
    matches!((leases::lease_atlas_ready(ctx), replenish::digest_atlas_ready(ctx)), (Ok(true) | Err(_), Ok(true) | Err(_)))
}

/// Builds what is missing.
pub fn prepare(ctx: &Ctx) -> Res {
    let built = !leases::lease_atlas_ready(ctx)?;
    let atlas = leases::prepare_lease_atlas(ctx)?;
    if replenish::digest_atlas_ready(ctx)? { Ok(()) } else { replenish::prepare_digest_atlas(ctx, atlas.filter(|_| built)) }
}
