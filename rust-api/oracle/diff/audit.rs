//! The Rust side of audit.ts: DIR.
use serde_json::Value;
use shrincs_api::{audit::{AuditInput, append_audit, verify_db_chain}, context::*, db::{Db, open_db}, js};
use std::{path::Path, sync::Arc};

struct H;
impl Host for H {
    fn now(&self) -> i64 { 0 }
    fn random(&self) -> f64 { 0.5 }
    fn random_bytes(&self, n: usize) -> Vec<u8> { vec![7; n] }
}
impl Outbound for H {
    fn call(&self, _: &str, _: &str, _: &[Value]) -> Result<Value, CallError> { Ok(Value::Null) }
}

fn main() {
    let dir = std::env::args().nth(1).expect("DIR");
    let content = Content { policy: Arc::default(), governance: Arc::default(), repo: None, repo_root: "".into() };
    let app = Arc::new(App::new(Box::new(H), Box::new(H), Box::new(DiskLoader), ApiConfig::default(), ApiSecrets::default(), Flags::default(), content));
    for n in 0..2 {
        let file = |name: &str| format!("{dir}/{name}{n}.db");
        println!("ts{n}.db: {}", js::stringify(&verify_db_chain(&Db::hold(&open_db(Some(Path::new(&file("ts")))).unwrap())).unwrap()));
        let _ = std::fs::remove_file(file("rust"));
        let shared = open_db(Some(Path::new(&file("rust")))).unwrap();
        let ctx = app.ctx(Db::hold(&shared));
        let entries = js::parse(&js::from_utf8(&std::fs::read(format!("{dir}/entries{n}.json")).unwrap())).unwrap();
        for e in entries.as_array().unwrap() {
            let text = |k: &str| e[k].as_str().map(str::to_owned);
            append_audit(&ctx, AuditInput {
                at: text("at").unwrap(), actor: text("actor").unwrap(), op: "a.b", object: text("object").unwrap(), prior_state: text("prior_state"), new_state: text("new_state"), reason: text("reason"),
                request_id: text("request_id").unwrap(), data: e["data"].clone(),
            }).unwrap();
        }
        println!("rust{n}.db: {}", js::stringify(&verify_db_chain(&ctx.db).unwrap()));
    }
}
