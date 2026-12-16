//! Which part of the plan in PORTING.md a step counts for, by its route or function name.

/// The part that makes a step pass. Parts 3, 4 and 11 have no steps of their own: other parts run their code.
pub fn part_of(name: &str) -> u8 {
    match name.strip_prefix("call:") {
        Some(call) => {
            let (file, function) = call.rsplit_once('.').unwrap_or((call, ""));
            match (file, function) {
                ("audit" | "controls", _) => 1,
                ("auth" | "people" | "throughput" | "onboarding" | "linked-accounts", _) | ("ops", "me" | "updateProfile" | "myLedger") => 2,
                ("tasks", "taskPublic" | "allTasksPublic") | ("snapshot" | "board" | "live-status", _) => 9,
                ("tasks" | "settle" | "window" | "replenish", _) => 5,
                ("leases" | "guardrail" | "issue-map", _) => 6,
                ("implementers" | "questions" | "bugreport" | "graveyard-mission", _) | ("ops", "report" | "confirmHuman" | "acceptAnswer") => 7,
                ("ops" | "autoreview" | "pr-reconcile" | "internal", _) => 8,
                _ if file.starts_with("mcp/") => 10,
                _ => 0,
            }
        }
        None => {
            let (method, path) = name.split_once(' ').unwrap_or(("", name));
            let has = |words: &[&str]| words.iter().any(|w| path.contains(w));
            if name.starts_with("(no route") || has(&["/audit"]) {
                1
            } else if has(&["/me/implementer"]) {
                7
            } else if has(&["auth/", "/api/v1/me"]) {
                2
            } else if has(&["/mcp"]) {
                10
            } else if has(&["/admin/", "/internal/"]) {
                8
            } else if has(&["question", "implementer", "/reports/", "misalignments", "missions", "confirm-human", "follow-ups"]) {
                7
            } else if has(&["claimability", "/tasks/map", "/tasks/search", "/guardrails", "/ids/reserve"]) || (method == "POST" && has(&["/leases/"])) {
                6
            } else {
                9
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts() {
        for (name, part) in [
            ("GET /api/v1/me", 2), ("POST /api/v1/leases/claim", 6), ("GET /api/v1/leases/:id", 9), ("POST /api/v1/admin/leases/:id/revoke", 8), ("GET /internal/leases/verify", 8),
            ("POST /api/v1/missions/graveyard/claim", 7), ("call:mcp/tools.callTool", 10), ("call:tasks.importRepo", 5), ("call:ops.postLedger", 8), ("(no route: 404)", 1),
        ] {
            assert_eq!(part_of(name), part, "{name}");
        }
        assert!(shrincs_api::app::routes().all(|r| part_of(&format!("{} {}", r.method, r.path)) > 0));
    }
}
