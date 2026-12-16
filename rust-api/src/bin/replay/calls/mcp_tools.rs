//! Direct calls of api/src/mcp/tools.ts.
use super::{Args, Call};
use serde_json::Value;
use shrincs_api::{context::Ctx, mcp::tools::{ToolCaller, ToolError, call_tool}, util::{Error, Res}};

/// `runTool` without a read worker is `callTool`.
fn call(ctx: &Ctx, a: &Args) -> Res<Value> {
    let auth = a.at(2);
    let caller = ToolCaller { person: auth.and_then(|x| x.get("person")?.as_i64()), request_id: auth.and_then(|x| Some(x.get("requestId")?.as_str()?.to_owned())) };
    call_tool(ctx, &a.get::<String>(0)?, a.at(1), &caller).map(Value::from).map_err(|e| match e {
        ToolError::InvalidParams(m) | ToolError::TooLarge(m) => Error::Internal(m),
        ToolError::Other(e) => e,
    })
}

pub const CALLS: &[Call] = &[("mcp/tools.callTool", call), ("mcp/tools.runTool", call)];
