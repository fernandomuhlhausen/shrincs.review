//! Direct calls of api/src/questions.ts.
use super::Call;
use serde_json::json;
use shrincs_api::questions;

pub const CALLS: &[Call] = &[
    ("questions.askQuestion", |ctx, a| questions::ask_question(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
    ("questions.duplicateOf", |ctx, a| Ok(json!(questions::duplicate_of(ctx, &a.get::<String>(0)?, &a.get::<String>(1)?, a.get::<Option<String>>(2)?.as_deref())?))),
    ("questions.howToAsk", |ctx, _| questions::how_to_ask(ctx)),
    ("questions.questionViews", |ctx, a| Ok(questions::question_views(ctx, a.get::<Option<String>>(0)?.as_deref(), a.get::<Option<String>>(1)?.as_deref())?.into())),
    ("questions.queueView", |ctx, a| questions::queue_view(ctx, a.get::<Option<String>>(0)?.as_deref())),
    ("questions.reviewQuestions", |ctx, a| questions::review_questions(ctx, a.get(0)?, &a.get(1)?, &a.get::<String>(2)?)),
];
