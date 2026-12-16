//! ID formats (01 §3, REQ-1101). Mirrors checker/src/ids.ts.
//! Ported: the limit of generated task IDs, the node types, URLs. The patterns go with the code that uses them.

/// Repo task files and reservations use `TASK-` numbers up to this one; the API generates tasks above it.
pub const GENERATED_TASK_ID_FLOOR: i64 = 900_000;

/// `NODE_TYPES` of checker/src/model.ts: the type and the ID prefix.
pub const NODE_TYPES: [(&str, &str); 19] = [
    ("concept", "CON"), ("spec-section", "SPC"), ("code-location", "COD"), ("implementation", "IMP"), ("finding", "FND"), ("review", "REV"), ("proof", "PRF"), ("test-vector-set", "TVS"),
    ("adapter", "ADP"), ("task", "TASK"), ("decision", "DEC"), ("question", "QST"), ("lead", "LEAD"), ("graveyard", "GRV"), ("explainer", "EXP"), ("baseline-pin", "PIN"), ("coverage", "COV"),
    ("web-digest", "DIG"), ("web-topic", "TOP"),
];

/// The type when it is one of a graph node.
pub fn node_type(name: &str) -> Option<&'static str> {
    NODE_TYPES.iter().find(|(t, _)| *t == name).map(|(t, _)| *t)
}

/// The node type an ID denotes, or None when the prefix is unknown. Does not check the full format.
pub fn type_of_id(id: &str) -> Option<&'static str> {
    let prefix = id.split_once('-')?.0;
    NODE_TYPES.iter().find(|(_, p)| *p == prefix).map(|(t, _)| *t)
}

/// `/^https?:\/\/[^\s/]+/`
pub fn is_url(s: &str) -> bool {
    s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).and_then(|rest| rest.chars().next()).is_some_and(|c| c != '/' && !crate::js::is_space(c))
}
