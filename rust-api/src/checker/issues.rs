//! Checker findings. Mirrors checker/src/issues.ts.

/// `error` fails CI (REQ-1101); `flag` is a warning that only labels content (REQ-576).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Error,
    Flag,
}

impl Level {
    pub fn text(self) -> &'static str {
        match self { Level::Error => "error", Level::Flag => "flag" }
    }
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub path: String,
    /// Stable rule code, for example `schema.required` or `link.dangling`.
    pub rule: String,
    pub message: String,
    pub level: Level,
}

pub fn err(path: &str, rule: &str, message: impl Into<String>) -> Issue {
    Issue { path: path.into(), rule: rule.into(), message: message.into(), level: Level::Error }
}

pub fn flag(path: &str, rule: &str, message: impl Into<String>) -> Issue {
    Issue { level: Level::Flag, ..err(path, rule, message) }
}
