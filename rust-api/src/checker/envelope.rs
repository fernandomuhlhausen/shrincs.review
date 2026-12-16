//! Untrusted envelope (REQ-572, 01 §6.2). One boundary token per response. Mirrors checker/src/envelope.ts.
use crate::context::Ctx;
use serde_json::{Value, json};

/// `newBoundary()`: one random draw.
pub fn new_boundary(ctx: &Ctx) -> String {
    ctx.random_hex(16)
}

/// Wrap user-written text. If the text already contains the boundary marker, a new boundary is drawn.
/// `boundary`: None draws one here, as the default argument does.
pub fn envelope(ctx: &Ctx, text: &str, object_id: &str, author_id: Option<i64>, boundary: Option<&str>) -> Value {
    let mut b = boundary.map_or_else(|| new_boundary(ctx), str::to_owned);
    while text.contains(&b) {
        b = new_boundary(ctx);
    }
    json!({
        "_untrusted": true, "boundary": b, "object_id": object_id, "author_id": author_id,
        "content": format!("<<<UNTRUSTED_{b}>>>\n{text}\n<<<END_UNTRUSTED_{b}>>>"),
    })
}

pub fn is_envelope(v: &Value) -> bool {
    v.get("_untrusted") == Some(&Value::Bool(true)) && v.get("boundary").is_some_and(Value::is_string)
}
