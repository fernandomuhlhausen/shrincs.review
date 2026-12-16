//! The public board. Mirrors api/src/http-board.ts.
use crate::{app::{Lane, Route, cached}, board::public_board, context::Ctx, http_boundary::{Reply, TaskRequest}, util::Res};

pub const ROUTES: &[Route] = &[cached("/api/v1/board", Lane::Read, board)];

/// The public board exposes logins, never lease or holder IDs.
fn board(ctx: &Ctx, _: &TaskRequest) -> Res<Reply> {
    Ok(Reply::json(200, &public_board(ctx)?))
}
