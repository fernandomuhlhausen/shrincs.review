//! Direct calls of api/src/implementers.ts.
use super::{Args, Call, undefined};
use serde_json::{Value, json};
use shrincs_api::{implementers::{self, EntryFilter}, util::{Error, Res}};

/// `ImplementerEntryFilter | LegacyEntryFilterLiteral`.
fn filter<'a>(a: &'a Args) -> Res<EntryFilter<'a>> {
    let Some(f) = a.at(0) else { return Ok(EntryFilter::All) };
    let field = |k: &str| f.get(k).and_then(Value::as_str);
    Ok(match (f.as_str().or(field("kind")), field("entryKind"), field("subject"), field("id")) {
        (Some("all" | "1 = 1"), ..) => EntryFilter::All,
        (Some("implementer-only" | "kind != 'question'"), ..) => EntryFilter::ImplementerOnly,
        (Some("kind = 'focus'"), ..) => EntryFilter::Kind("focus"),
        (Some("kind = 'context'"), ..) => EntryFilter::Kind("context"),
        (Some("entry-kind"), Some(kind), ..) => EntryFilter::Kind(kind),
        (Some("subject"), _, Some(subject), _) => EntryFilter::Subject(subject),
        (Some("id"), _, _, Some(id)) => EntryFilter::Id(id),
        _ => return Err(Error::Internal("ImplementerEntryFilter: unsupported filter".into())),
    })
}

pub const CALLS: &[Call] = &[
    ("implementers.addContext", |ctx, a| implementers::add_context(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("implementers.addAddressed", |ctx, a| implementers::add_addressed(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("implementers.addAnswer", |ctx, a| implementers::add_answer(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("implementers.requestSecondLook", |ctx, a| implementers::request_second_look(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("implementers.verifyFixed", |ctx, a| implementers::verify_fixed(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?)),
    ("implementers.proposeFocus", |ctx, a| implementers::propose_focus(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("implementers.respond", |ctx, a| implementers::respond(ctx, a.get(0)?, a.get(1)?, &a.get::<String>(2)?)),
    ("implementers.allEntries", |ctx, a| Ok(json!(implementers::all_entries(ctx, filter(a)?)?))),
    ("implementers.contextIndex", |ctx, _| implementers::context_index(ctx)),
    ("implementers.snapshotSection", |ctx, _| implementers::snapshot_section(ctx)),
    ("implementers.subjectView", |ctx, a| implementers::subject_view(ctx, &a.get::<String>(0)?, a.get::<Option<String>>(1)?.as_deref())),
    ("implementers.watchItems", |ctx, a| Ok(json!(implementers::watch_items(ctx, &a.get::<Vec<String>>(0)?)?))),
    ("implementers.reserve", |ctx, a| implementers::reserve(ctx, &a.get::<String>(0)?, &a.get(1)?, &a.get::<String>(2)?, &a.get::<String>(3)?)),
    ("implementers.restoreAskTask", |ctx, a| implementers::restore_ask_task(ctx, &a.get::<String>(0)?, &a.get(1)?).map(undefined)),
    ("implementers.restoreSecondLook", |ctx, a| implementers::restore_second_look(ctx, &a.get::<String>(0)?, &a.get(1)?).map(undefined)),
    ("implementers.offerFor", |ctx, a| implementers::offer_for(ctx, a.get(0)?)),
    ("implementers.operatorAuditEntries", |ctx, _| Ok(implementers::operator_audit_entries(ctx)?.into())),
    ("implementers.reservations", |ctx, _| Ok(implementers::reservations(ctx)?.into())),
    ("implementers.pendingRoster", |ctx, _| Ok(implementers::pending_roster(ctx)?.into())),
];
