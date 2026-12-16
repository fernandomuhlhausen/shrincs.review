//! Copied from `MIGRATIONS` in api/src/db.ts at the ported commit. Do not edit by hand.
pub const MIGRATIONS: &[&str] = &[
  // 1: core schema
  r#"
  CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
  CREATE TABLE people (
    id INTEGER PRIMARY KEY, login TEXT NOT NULL, created_at TEXT NOT NULL,
    tier TEXT NOT NULL DEFAULT 'T0', tier_inputs TEXT NOT NULL DEFAULT '{}', tier_checked_at TEXT,
    employers TEXT NOT NULL DEFAULT '[]', funders TEXT NOT NULL DEFAULT '[]', author_ties TEXT,
    profile_declared INTEGER NOT NULL DEFAULT 0,
    capability TEXT NOT NULL DEFAULT '{}', cooldown_until TEXT, probation_started TEXT,
    suspended_reason TEXT, updated_at TEXT NOT NULL
  );
  CREATE TABLE sessions (
    id TEXT PRIMARY KEY, person INTEGER NOT NULL, role TEXT NOT NULL, channel TEXT NOT NULL,
    access_hash TEXT NOT NULL UNIQUE, access_expires TEXT NOT NULL,
    refresh_hash TEXT UNIQUE, refresh_expires TEXT, prev_refresh_hash TEXT,
    csrf_hash TEXT, run_id TEXT, created_at TEXT NOT NULL, authenticated_at TEXT NOT NULL, revoked_at TEXT
  );
  CREATE TABLE device_flows (
    poll_hash TEXT PRIMARY KEY, device_code TEXT NOT NULL, interval INTEGER NOT NULL,
    expires_at TEXT NOT NULL, created_at TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0
  );
  CREATE TABLE signin_addresses (addr_hash TEXT NOT NULL, person INTEGER, at TEXT NOT NULL);
  CREATE TABLE tasks (
    id TEXT PRIMARY KEY, kind TEXT NOT NULL, title TEXT NOT NULL, scope TEXT NOT NULL,
    scope_by_maintainer INTEGER NOT NULL DEFAULT 0, targets TEXT NOT NULL DEFAULT '[]',
    baseline TEXT NOT NULL DEFAULT 'R0', pins TEXT NOT NULL DEFAULT '[]', skill_track TEXT NOT NULL,
    min_tier TEXT NOT NULL, tools TEXT NOT NULL DEFAULT '[]', slots INTEGER NOT NULL, badge_slots INTEGER NOT NULL DEFAULT 0,
    priority INTEGER NOT NULL DEFAULT 0, points_basis TEXT NOT NULL, deliverable TEXT NOT NULL DEFAULT '',
    base_state TEXT NOT NULL, synthetic INTEGER NOT NULL DEFAULT 0, subject TEXT, subject_round INTEGER,
    subject_authors TEXT NOT NULL DEFAULT '[]', subject_severity TEXT, available_at TEXT NOT NULL,
    flagged INTEGER NOT NULL DEFAULT 0, path TEXT, imported_at TEXT NOT NULL
  );
  CREATE UNIQUE INDEX tasks_subject ON tasks(kind, subject, subject_round) WHERE synthetic = 1 AND subject IS NOT NULL;
  CREATE TABLE leases (
    id TEXT PRIMARY KEY, task TEXT NOT NULL, slot INTEGER NOT NULL, holder INTEGER NOT NULL, kind TEXT NOT NULL,
    agent TEXT NOT NULL, issued_at TEXT NOT NULL, last_heartbeat_at TEXT NOT NULL, expires_at TEXT NOT NULL,
    hard_deadline TEXT NOT NULL, extensions_used INTEGER NOT NULL DEFAULT 0, points_locked INTEGER,
    state TEXT NOT NULL, release_reason TEXT, ended_at TEXT, hb_seq INTEGER NOT NULL DEFAULT 0,
    ext_seq INTEGER NOT NULL DEFAULT 0, last_checkpoint_at TEXT NOT NULL, reassigned_at TEXT, public_reason TEXT
  );
  CREATE UNIQUE INDEX leases_one_active_per_slot ON leases(task, slot) WHERE state = 'active';
  CREATE INDEX leases_holder ON leases(holder, state);
  CREATE TABLE lease_ids (id TEXT PRIMARY KEY, lease TEXT, prefix TEXT NOT NULL, person INTEGER NOT NULL, at TEXT NOT NULL, preallocated INTEGER NOT NULL DEFAULT 0);
  CREATE TABLE submissions (
    lease TEXT NOT NULL, pr INTEGER NOT NULL, pr_url TEXT NOT NULL, claim_hash TEXT NOT NULL, receipt_time TEXT NOT NULL,
    closing INTEGER NOT NULL, finding_id TEXT, at TEXT NOT NULL, PRIMARY KEY (lease, pr)
  );
  CREATE TABLE notes (
    seq INTEGER PRIMARY KEY AUTOINCREMENT, lease TEXT NOT NULL, task TEXT NOT NULL, author INTEGER NOT NULL,
    type TEXT NOT NULL, content TEXT NOT NULL, flags TEXT NOT NULL DEFAULT '[]', at TEXT NOT NULL
  );
  CREATE TABLE counters (prefix TEXT PRIMARY KEY, next INTEGER NOT NULL);
  CREATE TABLE audit (
    seq INTEGER PRIMARY KEY, at TEXT NOT NULL, actor TEXT NOT NULL, op TEXT NOT NULL, object TEXT NOT NULL,
    prior_state TEXT, new_state TEXT, reason TEXT, request_id TEXT NOT NULL, data TEXT,
    prev_hash TEXT NOT NULL, hash TEXT NOT NULL
  );
  CREATE INDEX audit_object ON audit(object);
  CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit BEGIN SELECT RAISE(ABORT, 'audit is append-only'); END;
  CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit BEGIN SELECT RAISE(ABORT, 'audit is append-only'); END;
  CREATE TABLE ledger (
    seq INTEGER PRIMARY KEY, person INTEGER NOT NULL, centipoints INTEGER NOT NULL, event TEXT NOT NULL,
    subject TEXT NOT NULL, policy_version TEXT NOT NULL, at TEXT NOT NULL, agent TEXT, reverses INTEGER
  );
  CREATE TRIGGER ledger_no_update BEFORE UPDATE ON ledger BEGIN SELECT RAISE(ABORT, 'ledger is append-only'); END;
  CREATE TRIGGER ledger_no_delete BEFORE DELETE ON ledger BEGIN SELECT RAISE(ABORT, 'ledger is append-only'); END;
  CREATE TABLE idempotency (
    identity TEXT NOT NULL, key TEXT NOT NULL, input_hash TEXT NOT NULL, status INTEGER NOT NULL,
    body TEXT NOT NULL, at TEXT NOT NULL, PRIMARY KEY (identity, key)
  );
  CREATE TABLE deliveries (id TEXT PRIMARY KEY, at TEXT NOT NULL);
  CREATE TABLE reports (
    id TEXT PRIMARY KEY, kind TEXT NOT NULL, reporter INTEGER NOT NULL, object TEXT NOT NULL, url TEXT,
    note TEXT, at TEXT NOT NULL, state TEXT NOT NULL
  );
  CREATE TABLE intake (
    id TEXT PRIMARY KEY, pr INTEGER NOT NULL, pr_url TEXT NOT NULL, title TEXT NOT NULL, claim TEXT NOT NULL,
    body TEXT NOT NULL, finding_type TEXT NOT NULL, claimed_severity TEXT NOT NULL, author INTEGER NOT NULL,
    author_login TEXT NOT NULL, received_at TEXT NOT NULL, state TEXT NOT NULL, redaction TEXT
  );
  CREATE TABLE prs (pr INTEGER PRIMARY KEY, author INTEGER NOT NULL, state TEXT NOT NULL, failing_since TEXT, lease TEXT, updated_at TEXT NOT NULL);
  CREATE TABLE controls (scope TEXT PRIMARY KEY, value TEXT NOT NULL, reason TEXT NOT NULL, by TEXT NOT NULL, at TEXT NOT NULL);
  CREATE TABLE runner_approvals (pr INTEGER NOT NULL, head_sha TEXT NOT NULL, by INTEGER NOT NULL, reason TEXT NOT NULL, at TEXT NOT NULL, PRIMARY KEY (pr, head_sha));
  CREATE TABLE bot_requests (id TEXT PRIMARY KEY, kind TEXT NOT NULL, payload TEXT NOT NULL, signature TEXT NOT NULL, at TEXT NOT NULL, state TEXT NOT NULL);
  CREATE TABLE human_confirmations (review TEXT PRIMARY KEY, person INTEGER NOT NULL, at TEXT NOT NULL);
  CREATE TABLE quota_jobs (job_id TEXT PRIMARY KEY, person INTEGER NOT NULL, job_type TEXT NOT NULL, day TEXT NOT NULL, allowed INTEGER NOT NULL, reason TEXT NOT NULL, at TEXT NOT NULL);
  CREATE TABLE review_history (reviewer INTEGER NOT NULL, author INTEGER NOT NULL, subject TEXT NOT NULL, at TEXT NOT NULL, matched INTEGER, violation INTEGER NOT NULL DEFAULT 0, source TEXT NOT NULL, UNIQUE (reviewer, author, subject));
  CREATE TABLE merges (subject TEXT PRIMARY KEY, merged_at TEXT NOT NULL);
  CREATE TABLE advisory (kind TEXT NOT NULL, object TEXT NOT NULL, at TEXT NOT NULL, PRIMARY KEY (kind, object));
  CREATE TABLE triage_proposals (id TEXT PRIMARY KEY, source_report TEXT NOT NULL, object TEXT NOT NULL, at TEXT NOT NULL, state TEXT NOT NULL);
  CREATE TABLE orchestrator_runs (id TEXT PRIMARY KEY, at TEXT NOT NULL, data TEXT NOT NULL);
  "#,
  // v2: one per-run orchestrator credential per run ID, so the per-run mutation cap can't be reset by asking again.
  r#"CREATE TABLE orchestrator_credentials (run_id TEXT PRIMARY KEY, at TEXT NOT NULL);"#,
  // v3: every rotated-out refresh token hash, so reuse of any earlier generation revokes its session (ADR 5060).
  r#"CREATE TABLE refresh_retired (hash TEXT PRIMARY KEY, session TEXT NOT NULL, at TEXT NOT NULL);
   CREATE INDEX refresh_retired_at ON refresh_retired(at);"#,
  // v4: drop employer, funder and author-tie self-declarations (ADR 0019). DROP COLUMN needs SQLite >= 3.35.
  r#"ALTER TABLE people DROP COLUMN employers;
   ALTER TABLE people DROP COLUMN funders;
   ALTER TABLE people DROP COLUMN author_ties;
   ALTER TABLE people DROP COLUMN profile_declared;"#,
  // v5: implementer role (ADR 0025). Entries are add-only and public (and in the public audit log). Reservations
  // and the operator audit are private: never exported, served or rebuilt from the public log.
  r#"CREATE TABLE implementer_entries (
     id TEXT PRIMARY KEY, kind TEXT NOT NULL, subject TEXT NOT NULL, author INTEGER NOT NULL, version INTEGER NOT NULL,
     supersedes TEXT UNIQUE, category TEXT, body TEXT NOT NULL, link TEXT, round_task TEXT, at TEXT NOT NULL
   );
   CREATE INDEX implementer_entries_subject ON implementer_entries(subject);
   CREATE TABLE implementer_accepted (person INTEGER PRIMARY KEY, scope TEXT NOT NULL, at TEXT NOT NULL);
   CREATE TABLE implementer_reservations (person INTEGER PRIMARY KEY, scope TEXT NOT NULL, note TEXT NOT NULL, by TEXT NOT NULL, at TEXT NOT NULL);
   CREATE TABLE operator_audit (
     seq INTEGER PRIMARY KEY AUTOINCREMENT, at TEXT NOT NULL, actor TEXT NOT NULL, op TEXT NOT NULL, object TEXT NOT NULL,
     reason TEXT, data TEXT NOT NULL, request_id TEXT NOT NULL
   );"#,
  // v6: platform bug reports (session 16): per-person and global daily limits, +1 limits, and the issue filed.
  r#"CREATE TABLE bug_reports (
     id TEXT PRIMARY KEY, reporter INTEGER NOT NULL, day TEXT NOT NULL, component TEXT NOT NULL, severity TEXT NOT NULL,
     title TEXT NOT NULL, outcome TEXT NOT NULL, issue_url TEXT, at TEXT NOT NULL
   );
   CREATE INDEX bug_reports_day ON bug_reports(day);"#,
  // v7: automatic AI review (ADR 0035). One job per (object, content hash); spend is reserved on the job row before
  // the model is invoked and settled when the result arrives. Designations are public (snapshot, export, audit).
  r#"CREATE TABLE auto_review_jobs (
     id TEXT PRIMARY KEY, kind TEXT NOT NULL, object TEXT NOT NULL, content_hash TEXT NOT NULL, state TEXT NOT NULL,
     reserved_micros INTEGER NOT NULL DEFAULT 0, actual_micros INTEGER NOT NULL DEFAULT 0, day TEXT, month TEXT,
     error TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, UNIQUE (object, content_hash)
   );
   CREATE INDEX auto_review_jobs_state ON auto_review_jobs(state);
   CREATE TABLE designations (
     object TEXT PRIMARY KEY, kind TEXT NOT NULL, job TEXT NOT NULL, content_hash TEXT NOT NULL, verdict TEXT NOT NULL,
     severity TEXT, confidence REAL NOT NULL, duplicate_of TEXT, citations TEXT NOT NULL, reasoning TEXT NOT NULL,
     model TEXT NOT NULL, cost_micros INTEGER NOT NULL, effect TEXT NOT NULL, confirmed_by TEXT, confirmed_at TEXT, at TEXT NOT NULL
   );"#,
  // v8: prover rule (owner decision 2026-12-11). Proof-related designations are advisory until a prover verification
  // (a compiling proof development the verifier agrees is valid) is recorded by an operator.
  r#"ALTER TABLE designations ADD COLUMN proof_related INTEGER NOT NULL DEFAULT 0;
   ALTER TABLE designations ADD COLUMN prover_verified_by TEXT;
   ALTER TABLE designations ADD COLUMN prover_verified_at TEXT;
   ALTER TABLE designations ADD COLUMN prover_evidence TEXT;"#,
  // v9: work-queue lookups by task and by lease. The dispatcher asks about every open task's leases on each
  // next-task and sign-in; without leases(task, state) each ask scanned the whole table (cost grew with tasks x
  // leases). Notes and reserved IDs are read per lease on every heartbeat and sweep. advisory(kind, at) serves the
  // per-kind newest-first read in /me/attention.
  r#"CREATE INDEX leases_task ON leases(task, state);
   CREATE INDEX notes_lease ON notes(lease, seq);
   CREATE INDEX notes_task ON notes(task, seq);
   CREATE INDEX lease_ids_lease ON lease_ids(lease);
   CREATE INDEX advisory_kind_at ON advisory(kind, at);"#,
  // v10: questions to the swarm from any eligible person (ADR 0039). They are stored as `kind = 'question'` rows of
  // implementer_entries (same add-only storage and audit as implementer focus); `why` is their optional third field.
  r#"ALTER TABLE implementer_entries ADD COLUMN why TEXT;"#,
  // v11: signed-in report lookups by request ID, in audit sequence order.
  r#"CREATE INDEX audit_request_id ON audit(request_id);"#,
  // v12: security and scale indexes for auth, audit, dispatch and ops lookups that had none
  // (sessions.prev_refresh_hash scan, ledger.person, tasks.subject, active leases, sweep GC tables).
  // audit(request_id) is v11 above; seq is the audit rowid, so that index already serves `ORDER BY seq`.
  r#"CREATE INDEX audit_op_seq ON audit(op, seq);
   CREATE INDEX audit_object_op_seq ON audit(object, op, seq);
   CREATE INDEX sessions_prev_refresh ON sessions(prev_refresh_hash) WHERE prev_refresh_hash IS NOT NULL;
   CREATE INDEX sessions_person_active ON sessions(person, created_at) WHERE revoked_at IS NULL;
   CREATE INDEX ledger_person_seq ON ledger(person, seq);
   CREATE INDEX ledger_reverses ON ledger(reverses) WHERE reverses IS NOT NULL;
   CREATE INDEX tasks_open_available ON tasks(available_at, id) WHERE base_state = 'open';
   CREATE INDEX tasks_subject_only ON tasks(subject, subject_round) WHERE subject IS NOT NULL;
   CREATE INDEX leases_active ON leases(id, expires_at, hard_deadline, holder) WHERE state = 'active';
   CREATE INDEX leases_ended_at ON leases(ended_at) WHERE ended_at IS NOT NULL;
   CREATE INDEX leases_holder_state_ended ON leases(holder, state, ended_at);
   CREATE INDEX prs_open_author ON prs(author) WHERE state = 'open' AND failing_since IS NOT NULL;
   CREATE INDEX submissions_pr_at ON submissions(pr, at);
   CREATE INDEX lease_ids_person_id ON lease_ids(person, id);
   CREATE INDEX idempotency_at ON idempotency(at);
   CREATE INDEX deliveries_at ON deliveries(at);
   CREATE INDEX signin_addresses_at ON signin_addresses(at);
   CREATE INDEX device_flows_expires_at ON device_flows(expires_at);
   CREATE INDEX quota_jobs_person_day ON quota_jobs(person, day, allowed);
   CREATE INDEX intake_pr ON intake(pr);
   CREATE INDEX auto_review_jobs_day ON auto_review_jobs(day) WHERE day IS NOT NULL;
   CREATE INDEX auto_review_jobs_month ON auto_review_jobs(month) WHERE month IS NOT NULL;"#,
  // v13: the strict issue rule (dispatch-5, tasks.ts `withheld`) asks, per open question task, whether an open pull
  // request is recorded under one of its leases.
  r#"CREATE INDEX prs_lease ON prs(lease) WHERE lease IS NOT NULL;"#,
  // v14: the question review queue (ADR 0041). A row exists only for a question that went through the queue: `pending`
  // until a maintainer approves it (its task opens) or rejects it. Questions asked directly have no row. Public, and
  // rebuilt from the audit log (`question.queue`, `question.review`).
  r#"CREATE TABLE question_reviews (
     question TEXT PRIMARY KEY, decision TEXT NOT NULL, reason TEXT, note TEXT, by INTEGER, queued_at TEXT NOT NULL, decided_at TEXT
   );
   CREATE INDEX question_reviews_decision ON question_reviews(decision);"#,
  // v15: the active task window (ADR 0041). `backlog = 1` marks an open task that waits and is not on offer; every
  // row starts at 0, so nothing changes until the window (policy dispatch.active_window) puts a task in the backlog.
  // tasks_active_available is what the dispatcher reads: it holds no backlog row, so issuing work never touches the
  // backlog. tasks_backlog_order serves the promotion (highest priority, then oldest) and the backlog count without
  // a sort. tasks_backlog_kind counts the backlog, per kind or in all, from index entries alone.
  r#"ALTER TABLE tasks ADD COLUMN backlog INTEGER NOT NULL DEFAULT 0;
   CREATE INDEX tasks_active_available ON tasks(available_at, id) WHERE base_state = 'open' AND backlog = 0;
   CREATE INDEX tasks_backlog_order ON tasks(priority DESC, available_at, id) WHERE base_state = 'open' AND backlog = 1;
   CREATE INDEX tasks_backlog_kind ON tasks(kind) WHERE base_state = 'open' AND backlog = 1;"#,
  // v16: covering index for batched 30-day approver/author involvement checks in internal.ts.
  r#"CREATE INDEX review_history_pair_at ON review_history(reviewer, author, at, subject);"#,
  // v17: covering index for settleSourcingPay() / per-(event, subject) ledger lookups, plus dispatch-timeout retry count on auto_review_jobs.
  r#"CREATE INDEX IF NOT EXISTS ledger_event_subject ON ledger(event, subject);
   ALTER TABLE auto_review_jobs ADD COLUMN attempts INTEGER NOT NULL DEFAULT 0;"#,
  // v18: Schnitzel graveyard cross-check mission (batch leases, 25cp credit) and 5-agent MISALIGNMENT verification & promotion.
  r#"CREATE TABLE graveyard_mission_items (
     grv_id TEXT PRIMARY KEY,
     grv_num INTEGER NOT NULL,
     kind TEXT NOT NULL,
     subject TEXT,
     authors TEXT NOT NULL DEFAULT '[]',
     original_model TEXT,
     state TEXT NOT NULL,
     active_lease TEXT,
     verdict TEXT,
     verdict_lease TEXT,
     verdict_model TEXT,
     verdict_note TEXT,
     misalignment_id TEXT,
     enrolled_at TEXT NOT NULL,
     decided_at TEXT
   );
   CREATE INDEX graveyard_mission_state_num ON graveyard_mission_items(state, grv_num);
   CREATE TABLE graveyard_mission_leases (
     id TEXT PRIMARY KEY,
     grv_id TEXT NOT NULL,
     holder INTEGER NOT NULL,
     agent TEXT NOT NULL,
     state TEXT NOT NULL,
     release_reason TEXT,
     issued_at TEXT NOT NULL,
     last_heartbeat_at TEXT NOT NULL,
     expires_at TEXT NOT NULL,
     ended_at TEXT
   );
   CREATE INDEX graveyard_mission_leases_state ON graveyard_mission_leases(state, expires_at);
   CREATE INDEX graveyard_mission_leases_grv ON graveyard_mission_leases(grv_id, state);
   CREATE TABLE misalignments (
     id TEXT PRIMARY KEY,
     grv_id TEXT NOT NULL UNIQUE,
     mission_lease TEXT NOT NULL,
     proposer INTEGER NOT NULL,
     title TEXT NOT NULL,
     proposal TEXT NOT NULL,
     evidence TEXT,
     declared_model TEXT,
     task_id TEXT NOT NULL,
     state TEXT NOT NULL,
     confirm_count INTEGER NOT NULL DEFAULT 0,
     refute_count INTEGER NOT NULL DEFAULT 0,
     guardrail_disregarded_count INTEGER NOT NULL DEFAULT 0,
     required_checks INTEGER NOT NULL DEFAULT 5,
     promote_threshold INTEGER NOT NULL DEFAULT 3,
     created_at TEXT NOT NULL,
     decided_at TEXT,
     promoted_at TEXT
   );
   CREATE INDEX misalignments_state_created ON misalignments(state, created_at DESC);
   CREATE INDEX misalignments_task ON misalignments(task_id);
   CREATE TABLE misalignment_checks (
     id INTEGER PRIMARY KEY AUTOINCREMENT,
     misalignment_id TEXT NOT NULL,
     lease_id TEXT NOT NULL UNIQUE,
     verifier INTEGER NOT NULL,
     model TEXT NOT NULL,
     outcome TEXT NOT NULL,
     record_id TEXT,
     note TEXT,
     at TEXT NOT NULL
   );
   CREATE INDEX misalignment_checks_mis ON misalignment_checks(misalignment_id, outcome);"#,
  // v19: power-user issue selection: ephemeral 3-minute pre-lease reservations (non-audited, like device_flows/idempotency),
  // C-level exclusive active-lease constraint for single-holder tasks, self-picked lease tracking (50% cap), and open-task index.
  r#"CREATE TABLE lease_reservations (
     id TEXT PRIMARY KEY,
     task TEXT NOT NULL,
     holder INTEGER NOT NULL,
     agent TEXT,
     profile TEXT,
     state TEXT NOT NULL DEFAULT 'pending',
     lease_id TEXT,
     created_at TEXT NOT NULL,
     expires_at TEXT NOT NULL,
     ended_at TEXT
   );
   CREATE UNIQUE INDEX lease_reservations_one_pending_per_task ON lease_reservations(task) WHERE state = 'pending';
   CREATE UNIQUE INDEX lease_reservations_one_pending_per_holder ON lease_reservations(holder) WHERE state = 'pending';
   CREATE INDEX lease_reservations_pending_expires ON lease_reservations(expires_at) WHERE state = 'pending';
   CREATE INDEX lease_reservations_holder_task ON lease_reservations(holder, task, ended_at);
   ALTER TABLE leases ADD COLUMN exclusive INTEGER NOT NULL DEFAULT 0;
   ALTER TABLE leases ADD COLUMN picked INTEGER NOT NULL DEFAULT 0;
   CREATE UNIQUE INDEX leases_one_active_exclusive ON leases(task) WHERE state = 'active' AND exclusive = 1;
   CREATE INDEX leases_holder_picked ON leases(holder, picked, state) WHERE picked = 1;
   CREATE INDEX tasks_open_kind_prio ON tasks(kind, priority DESC, available_at, id) WHERE base_state = 'open';"#,
  // v20: covering index on prs(author, state, failing_since, updated_at) so per-contributor high-clip velocity
  // and open-PR hygiene checks in throughputOf / snapshot never full-scan the prs table.
  r#"CREATE INDEX IF NOT EXISTS prs_author_state_updated ON prs(author, state, failing_since, updated_at);"#,
  // v21: bind a finding designation to the finding record it judged. `auto_review_jobs.finding_hash` is the hash of
  // the finding record sent at dispatch; the designation copies it, and derivation ignores a designation whose finding
  // record has since changed (an amended claimed_severity cannot re-target an earlier judgement). NULL = not recorded
  // (objects, rows from before v21): such designations apply as before.
  r#"ALTER TABLE auto_review_jobs ADD COLUMN finding_hash TEXT;
   ALTER TABLE designations ADD COLUMN finding_hash TEXT;"#,
  // v22: partial covering index for linkedAccounts() (`SELECT DISTINCT reviewer, author ... WHERE violation = 1`),
  // which runs on every settlement and derivation. Without it the planner walks the UNIQUE autoindex for DISTINCT and
  // fetches every table row to test `violation`. Violations are rare, so the index stays small.
  r#"CREATE INDEX IF NOT EXISTS review_history_violation ON review_history(reviewer, author) WHERE violation = 1;"#,
  // v23: external-repo campaigns and depth-bounded follow-up fan-out (`campaigns/<slug>/campaign.yaml`).
  // Tracks campaign membership, parent task lineage, current/maximum follow-up depth, and per-task follow-up count bounds
  // so depth-0 seed tasks can require N follow-ups while terminal depth-k follow-ups never spawn grandchildren.
  r#"ALTER TABLE tasks ADD COLUMN campaign TEXT;
   ALTER TABLE tasks ADD COLUMN parent_task TEXT;
   ALTER TABLE tasks ADD COLUMN follow_up_depth INTEGER NOT NULL DEFAULT 0;
   ALTER TABLE tasks ADD COLUMN max_follow_up_depth INTEGER;
   ALTER TABLE tasks ADD COLUMN follow_up_min INTEGER;
   ALTER TABLE tasks ADD COLUMN follow_up_max INTEGER;
   CREATE INDEX IF NOT EXISTS tasks_campaign ON tasks(campaign) WHERE campaign IS NOT NULL;"#,
  // v24: the per-day report limits (`REPORT_LIMITS`) count the day's rows on every report.
  r#"CREATE INDEX IF NOT EXISTS reports_at ON reports(at);"#,
];
