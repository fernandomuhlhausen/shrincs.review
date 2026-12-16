//! Direct calls of api/src/board.ts.
use super::Call;
use shrincs_api::board;

pub const CALLS: &[Call] = &[("board.publicBoard", |ctx, _| board::public_board(ctx))];
