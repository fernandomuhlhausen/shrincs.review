# Porting the Task API to Rust

**Goal:** a Rust server that answers every request as the TypeScript API does and leaves the same rows in the database.
**Status:** experiment. Nothing here is deployed. Do not deploy it, and do not copy production data off its host.

**Ported commit: `2eef1b574a`** (first `2e1720d27`, then 22 commits up to `bb028bea4e`, then 8 more that change `api/src`, `checker/src` or `policy`). `main` changes hourly: port this commit only, and list later API changes at the end instead of following them.

## What "done" means

1. **Recorded tests.** `oracle/` runs the TypeScript API's own tests and records 958 traces with 11,759 steps: 7,143 HTTP requests and 4,616 direct calls of 207 API functions. 6,867 steps write. Each step holds the request, clock, outbound calls, state the test changed itself, the response, and every table that changed. A step passes when status, body, headers and tables are all equal, byte for byte.
2. **Real content.** Import five real commits in turn with both versions and compare every table. The test fixtures are small and miss scale and odd records.
3. **Mock traffic with writes.** Sign-in, next, claim, heartbeat, submissions, events, a sync and a sweep against both, then compare the database. Then speed.

Record again with:

    ORACLE_OUT=<dir> bunx vitest run -c rust-api/oracle/vitest.config.ts     # runs under Node, see below
    python3 rust-api/oracle/coverage.py <dir>

**The recorded traces come from Node 22.22.1, not from Bun.** `bunx vitest` starts Node, and the recorder's fixed random bytes only work there. Production runs Bun. Where the two differ, the port follows Bun. Known so far: Node reads a text with a NUL from SQLite only up to the NUL, Bun reads all of it. To run the API under Bun with fixed random bytes, use `oracle/diff/vitest.config.ts` with `bun x --bun vitest`.

## Trace format

Gzipped JSON lines, one file per app, in order. In-memory state (rate limits, 15 s caches) carries over between the steps of a file.

| Field | Meaning |
|---|---|
| `test`, `step` | Where it came from. `step` also seeds the random bytes. |
| `at` | Clock in ms. |
| `pre` | State to set before the step: `db` (whole tables as value arrays in column order), `policy`, `governance`, `repo`, `config`, `secrets`, `repoRoot`, `flags`. Absent = unchanged. |
| `calls` | Outbound calls the step made, in order: `dep`, `fn`, `args`, and `ok` or `err`. Replay answers from this list and fails if the calls differ. |
| `randoms` | Values `ctx.random()` returned, in order. |
| `pre.schema` | Every table, index and trigger, when a test changed one. |
| `drawn` | Number of random-byte draws. |
| `call`, `out` | Instead of `req` and `res`: a direct call `fn(ctx, ...args)` by the test, as `{fn: "file.name", args}`, and its `ok` or `err`. `{"$": ...}` marks what JSON cannot hold: `undefined`, `date`, `map`, `set`, `number`, and `ctx.repo` for the app's own content. |
| `loaded` | State the step itself replaced, such as the content and governance an import read from a directory that no longer exists. Replay serves these when the code loads that directory. |
| `req`, `res` | Method, path, headers, body as `text` or `base64`. |
| `post` | Every table the step changed, whole. |

Random bytes: draw `i` of a step, block `b`, is `SHA-256("<step>:<i>:<b>")`, cut to length. `randomUUID` is one 16-byte draw with the version and variant bits set. Draws must happen in the same order as in TypeScript, or tokens, IDs and audit hashes will differ. The request ID is draw 0.

The test's stand-in for GitHub draws too: `startDeviceFlow` makes its device code from 6 random bytes. The replay makes that draw when it answers the call, if the recorded code is the one the draw gives.

## Steps that cannot be replayed

They count as failing. The replay names the reason when you select the trace with `--trace`.

The steps are listed in `UNPLAYABLE` in `src/bin/replay/main.rs`:

- 2 bug reports: two more requests overlap the recorded one, and the trace counts the draws of their request IDs. Everything else of the step is equal.
- 6 sign-in steps: the test aborts a request, shuts the app down, overlaps requests, or starts a poll outside the recorder.
- 6 passes of `autoreview.dispatch`: two passes overlap, the server shuts down or the job's result arrives during the outbound call, or reading a field of the thrown error throws. `tests/dispatch.rs` checks these cases against the port.
- 3 requests overlap others of the same test: the trace counts the draws of all, and holds one answer.
- 2 work packets read a template from a temporary directory that is gone. `PACKETS=20` with the generator `changes` compares packets with the templates of this checkout.
- 2 searches have no seed for their order and take the real time.
- 6 steps read signed protocol releases, 3 a copy of `protocol/protocol.txt`, 1 a finding file and 2 evidence files from a temporary directory that is gone. The recorder does not store files that a step reads outside an import. About 30 traces run in such a directory: a step of parts 7, 9 or 10 that needs `protocol/` there will fail too. Check the trace's `pre.repoRoot` before you look for a fault, and add the step to the list with its reason.

**Not compared:** the files `snapshot.exportData` writes (their hashes are), the sizes of memory in the live status (the replay answers with the recorded ones), and the bytes of a gzip body (its content is). JSON cannot hold an infinity: the recorder wrote `null`, and the replay loads a `null` in a NOT NULL column as infinity.

Eight tests fail while recording, because they count database reads or milliseconds and the recorder adds its own. Their traces end at the failure.

**Issue searches:** the tests' issue filer answers `searchOpenBugs` with its own list, and the recorder wrote that list down after `create` had added to it. The replay takes the issue that the same step creates later out of the answer. It also reads `createEffect` as `create`: one operation that a filer can offer in two forms.

## Rules

- **Read the TypeScript, then write it.** Keep its names, so that both can be read side by side. Keep the comments that explain a rule.
- **Never change a trace, a test or the TypeScript to make a step pass.** If TypeScript looks wrong, copy what it does and add a line under "Oddities".
- **Never hide a gap.** A route or branch that is not ported answers 501 and is counted as failing. So is a direct call without an entry in `calls/`.
- **Strings:** `.length`, `.slice` and caps count UTF-16 units. Some results are hashed.
- **Regular expressions:** policy files supply JavaScript patterns. Use `regress` for those, and for literals with lookaround. `\b`, `\w`, `\d` and `i` are ASCII in JavaScript without the `u` flag.
- **Sorting:** `localeCompare` is not byte order. `text::locale_cmp` covers ASCII; check what each call sorts.
- **Numbers:** JavaScript writes `1.0` as `1`. Division gives a float. Key order in JSON objects is insertion order.
- **YAML:** `checker::yaml::parse` only. It refuses repeated keys and aliases and reads numbers as YAML 1.2 does; `serde_yaml` does neither.
- **SQLite:** Bun uses 3.54.1, and so does `rusqlite` 0.43 (the same source ID). Do not upgrade it: 0.44 bundles 3.55. A query without `ORDER BY` may return rows in another order on another version.
- **Transactions:** `tx` is `BEGIN IMMEDIATE`, nested ones are savepoints. One writer, many readers.

## Layout

One Rust module per TypeScript file of `api/src`, with the same name; functions keep their names in snake case. A file that is only partly ported says so at its top.

| Module | What it gives you |
|---|---|
| `context` | `App` (the process), `Ctx` (one request: `ctx.db`, `ctx.policy`, `ctx.governance`, `ctx.repo`, `ctx.now()`, `ctx.random_token()`, `ctx.call()`) |
| `app` | Routes, lanes, rate limits, the 15 s cache, `require_auth`, `optional_person` |
| `http_*` | One table of routes (`ROUTES`) per TypeScript file, with their handlers |
| `http_boundary` | `TaskRequest`, `Reply`, body limits, headers, path decoding |
| `mutation_boundary` | Roles, CSRF, idempotency, for every `mutation(...)` route |
| `db` | Queries, `row!`, `Args` for `IN (...)`, `tx` |
| `turns` | Who writes next: three classes of writes take turns, each with a bounded queue (503 above it) |
| `links` | The answered tasks, kept for the writer and corrected row by row. Debug builds compare them with the tables |
| `prepared` | Builds the knowledge atlas on a reader before somebody needs it on the writer |
| `js` | JavaScript semantics: `stringify`, `parse`, `iso`, `parse_date`, `len`, `slice`, `trim`, `regex`, `num` |
| `util` | `ApiError`, `Error`, `Res`, `canonical`, `sha256`, `aliased` |
| `checker/*` | The parts of `checker/src` the API uses |
| `src/main.rs` | The server. It runs the same `App::run` as the replay |
| `src/bin/replay/` | The replay tool. `calls/` maps direct calls to Rust functions, `parts.rs` steps to parts |
| `src/bin/first_slice/` | The first experiment. Parts 9 and 10 are done: it can be deleted |

**Choices that affect every part**

- **Handlers are plain synchronous functions.** `Ctx` holds the connection. There is one writer; a request of `Lane::Write` holds it from start to end, so everything between two outbound calls is atomic, as between two `await`s in TypeScript.
- **Choose the lane by what the code can write.** Authenticating can apply an exception; `throughput` can write an audit entry. `probation` only reads. A read that writes only in rare cases is `Lane::Try`: it runs on a reader and starts over on the writer when it tries to write. Call `ctx.db.about_to_write()?` before changing something in memory that goes with a write, as `sweep` does. In the replay a `Lane::Read` route runs with `query_only`, so a wrong choice fails with "attempt to write a readonly database".
- **Outbound calls go through `ctx.call(dep, function, args)`,** with the names the trace uses. The writer is released during the call. A call inside `tx` is an error. `ctx.tell` is for `autoReview.log`, which is allowed there. `CallError::Pending` means that no answer came.
- **Content is replaced, not changed.** Load it through `ctx.app.loader`, and put it in force with `ctx.replace_content(...)`, which returns a context with the new content. Shadow `ctx` with it. A caller that goes on after an import takes `ctx.current()`.
- **Half of an emoji.** JavaScript strings can hold half of a surrogate pair: a cut leaves one, and `"\ud83d"` is valid JSON. `src/js.rs` ("halves of characters") says how Rust strings hold them. A text takes that form where bytes come in and loses it where they go out, so most code needs nothing. Do this: read bytes with `js::from_utf8`, not `String::from_utf8_lossy`. Send a string with `js::Utf8` or `Reply`, not `into_bytes`. Count with `js::len`, `js::points` (`[...s].length`) and `js::byte_len` (`Buffer.byteLength`). Use `db::Params`, `db::params_from_iter` and `db::Row`, not those of rusqlite. Give `js::to_utf8(s)` to a crate that makes bytes or a URL of it.
- **Three kinds of error.** `Error::Api` is an `ApiError`. `Error::Internal` is any other exception. `Error::NotPorted` is 501. Where TypeScript has `if (e instanceof ApiError)`, match `Error::Api` only, or a gap will look like an answer.
- **`json_reply` or `json`.** `Reply::json_reply` is `jsonReply`. `Reply::json` is for values that an `HttpApi` handler returns, `jsonUnsafe` and `publicProjectionJson`: only those are stored by the 15 s cache.
- **Policy, governance extras and front matter stay JSON.** Read them with `ctx.policy.num(&["leases", "grace_minutes"])` and the like. Absent and wrongly typed values must do what TypeScript does.
- **Caches:** `repo.memo` replaces `WeakMap<RepoContent, T>`, `ctx.app.state` module variables and `WeakMap<Db, T>`, `ctx.memo` `WeakMap<Ctx, T>`. Wrap the value in a type of your own.
- **`Map` and `Set` iterate in insertion order.** Use `IndexMap` and `IndexSet` where the order can be seen.
- **JSON objects:** use `shift_remove`; `remove` changes the order. `None` in `json!` is `null`, but `undefined` in TypeScript drops the key.

## The replay tool

    cd rust-api && cargo build
    target/debug/replay                               # everything, about 6 s
    target/debug/replay -p 6                          # what counts for part 6
    target/debug/replay -r leases/claim -n 3          # one route, three failing steps
    target/debug/replay -r call:settle.settleLedger   # one function that tests call directly
    target/debug/replay -t "answered questions"       # by test name
    target/debug/replay --trace GAMu2kaG7pdYDhth/4 -f # one step in full, with its input and calls
    target/debug/replay -s                            # totals per part

It prints the first difference of each failing step, then a table per route and function. It exits with 0 only when every selected step passes. `--help` lists the options.

Each trace file runs on one app and one database in memory. All its steps run, also those a filter leaves out, because rate limits and caches carry over. After a failing step the recorded rows, `AUTOINCREMENT` counters and content are loaded, so the next step starts from the right state. A limit or cache in memory cannot be restored: it stays wrong until the step that should change it passes.

Compared for a request: status, headers and body. For a direct call: the result with its key order, or the error. For both: outbound calls, number of random draws, changed tables, and the content in force. A table that changes without being in `post` is a difference.

Parts 3 and 4 have no steps of their own: the functions of parts 5 to 10 run their code.

## Working in parallel

Give each agent its own worktree. The replay finds the test fixtures from its own checkout. Every TypeScript file that is still to be ported has an empty module, and an empty table in `src/bin/replay/calls/`, so the module lists need no edits. Files that two parts would share are split:

| TypeScript | Rust |
|---|---|
| `tasks.ts` | `tasks.rs` (part 5), `task_catalog.rs` (part 9) |
| `ops.ts` | `ops.rs` (part 8), `ops_community.rs` (part 7) |
| checker `knowledge-web.ts` | `locus.rs` (its section 1: strata, sublayers, mission tiers; part 4), `knowledge_web.rs` (the atlas; part 10) |
| routes in `app.ts` | `http_issue_map.rs` (6), `http_community.rs` (7), `http_public.rs` (9), `http_mcp.rs` (10) |

`calls/ops_community.rs` and `calls/task_catalog.rs` belong to the same parts. Still shared: `Cargo.toml`, `UNPLAYABLE`, and the tables in this file.

### Shared functions

These are ported. Call them; do not write a second version.

| Module | Functions |
|---|---|
| `tasks` | `task_row`, `next_id`, `bump_counter`, `repair_task_counters`, `ensure_synthetic` with `SynthSpec`, `slot_counts`, `all_slot_counts`, `live_slot_counts`, `merged_slots`, `all_merged_slots`, `live_state`, `answer_of`, `withheld`, `withheld_sets`, `closed_as_decided`, `retired_as_answered`, `question_pick_embargo`, `record_review_history`, `mark_matched`, `escalation_closed`, `closed_escalations`, `derive_ctx`, `derive_ctx_without_designations`, `memoized_reads`, `require_final_auto_review`, the reasons of `task.state` |
| `window` | `task_window`, `windowed`, `place_new_task`, `with_placement`, `window_on_offer`, `backlog_count`, `window_status`, `replay_window`, `replay_placement` |
| `leases` | all; often needed: `lease_row`, `parse_agent`, `parse_guardrail_flag`, `parse_guardrail_note`, `lease_fields`, `lease_public`, `in_grace`, `has_active_lease_room`, `stuck_state` |
| `guardrail` | all |
| `lint` | all |
| `people` | `probation`, `on_probation`, `limits`, `new_account_allowance`. The argument `on_probation` of the last two and of `throughput::throughput` spares reading it again: None reads it |
| `question_match` | `QuestionMatchIndex`, `QuestionScope`: which question repeats another, by exact text, baseline and targets. `dedup::TitleIndex` (similar titles) is left to the task window |
| `ledger_reads` | `read_ledger_entries` with the reason of each adjustment, `read_ledger_watermark` |
| `research` | `read_research_board`, `read_research_brief` |
| `implementers` | all |
| `questions` | all |
| `bugreport`, `ops_community` | all |
| `issuefiler` | the calls to the issue filer. The client is part 11: it must return within `FILING_BUDGET` and set `Flags::issue_filer` and `issue_filer_searches_labels` |
| `graveyard_mission` | all |
| `autoreview` | `designation_row`, `designation_lookup`, `effective_designations`, `designations_fingerprint`, `claimed_severity_of`, `public_designation`, `all_designations`, `hash_record`, `finding_content_hash` |
| `ops` | `post_ledger`, `reverse_ledger`, `ledger_entries` (the whole ledger, for the snapshot), `record_delivery`, `verify_hmac` |
| `http_internal` | every route; `verify_request` for a signed GET elsewhere (`GET /leases?include_grace=1`, part 9) |
| `release` | `release_version` |
| `snapshot` | `protocol_info`, `last_signed_protocol_version`, `status_object`, `follow_up_items`, `read_leases`, `build_snapshot`, `export_data`, `rebuild_from_audit` |
| `checker::knowledge_web`, `finding_web` | `build_knowledge_atlas`, `build_lease_knowledge_context`, `plan_digest_shards`, `research_source_preview`, `compare_source_pin`, `is_current_topic`, `build_finding_web`, `lineage_tree`, `synthetic_task_lineage_tree` |
| `checker::research_evidence`, `research_methods`, `research_whiteboard`, `ledger_reasons` | how a status was reached, the methods of an assignment, the shortlist of questions, the note of a ledger adjustment |
| `research`, `ledger_reads` | `read_research_board`, `read_research_brief`, `read_ledger_entries`, `read_ledger_watermark` |
| `mcp::related_records` | `rank_related_records`: its index is kept with the content, only derived and retired records are counted again |
| `mcp::corpus` | `corpus`: every record with its live state, search, duplicates and the atlas; built once per content and state of the designations, and shared |
| `task_catalog` | `task_public`, `all_tasks_public`, `one_task_public`, `read_task_catalog_page`, `read_research_catalog`, `read_task_summaries`; `Loose` for `slots` and `priority` that hold text |
| `checker` | `envelope`, `lint_content`, `internal_hmac`, `minisign`, `campaigns` (lookups), `auto_review`, `derive`, `points`, `follow_ups`, `locus` (strata, sublayers, mission tiers; with many records make one `Strata`), `schema::{validate_record, node_kind_of}`, `yaml`, `loader`, `knowledge_web::{record_content_sha256, compute_inputs_merkle_root}`, `text::neutralize` (= `neutralizeForContext`) |

### Functions that another part will port

They exist with their final signature and return the not-ported error, so you can write the calls now. `grep -n -A40 'signatures!' -r src` lists them. Each is in the file of the part that owns it; that part deletes the line and writes the function there.

| Owner | Signatures |
|---|---|
| 5 | `tasks::{import_repo, settle_answered}`, `settle::settle_ledger`, `window::refill_window`, `follow_ups::auto_task_follow_ups`, `replenish::{replenish, sourcing_lease_for, check_sourced_question, require_sourcing_room, sourced_duplicate_of, after_sourced_question, sourcing_done, restore_sourcing_task, restore_digest_task}` |

**Rules for signatures**

- **Change one only if it is wrong, in a commit of its own,** and tell the others. The result stays `Res<T>`, also when the function cannot fail.
- **Port such a function whole.** Until then its callers stop with 501, and that is right. A half of it that returns would look like an answer.
- **A missing one** that two parts need: add it to the owner's file with `signatures!` and push that first.

**How default arguments are written**

- **`boundary = newBoundary()`:** the parameter is `Option<&str>`. Pass None, and the function draws it where TypeScript would. `envelope` takes the `ctx` because it may have to draw again.
- **`now = ctx.now()` and `repo = ctx.repo`:** the caller passes them: `ctx.now()`, `ctx.repo.as_ref()`. None means null.
- **Other defaults:** the comment of the function names the value.

**`DeriveContext`** holds closures that own a clone of the `Ctx`, and with it the database connection. Drop it before the request ends: never put it in `ctx.memo` or `ctx.app.state`. Override a field with `DeriveContext { field: .., ..dctx.clone() }`.

**A rebuild** (part 9) sets `ctx.db.suppressed`; then `append_audit` writes nothing and new tasks start active. `AuditEntry` is the parsed form that the `replay_*` functions take.

## Random states

**Imports of real content:** `oracle/diff/run.sh` imports content trees in turn with both versions, with the same clock and random source, and compares results, draws, schema and every row after each import. Build the example first: copy `imports.rs` to `examples/`.

    BUN=<bun 1.4.5> rust-api/oracle/diff/run.sh <out> - 1,2,3,4,5 -                    # t1 to t5, from an empty database
    bun rust-api/oracle/diff/seed.ts <worktree> <trees>/t1 <database after t1> seed.db  # leases, designations, questions, ledger rows to take back
    python3 -I rust-api/oracle/diff/edit-tree.py <trees>/t5 <trees>/t6                  # tasks gone and changed, other points
    BUN=... TREES=<trees> rust-api/oracle/diff/run.sh <out> seed.db 1,6,5 sweep,auto-review,no-digests

The tests leave many rules at one value. `oracle/diff/*.fuzz.ts` makes random databases, calls the API under Bun with the recorder on, and the replay checks the traces: the same answers, rows and draws.

    ORACLE_OUT=<dir> CASES=200 SEED=1 bun x --bun vitest run -c rust-api/oracle/diff/vitest.config.ts leases   # or mission, events, admin, autoreview, community, changes
    target/release/replay --dir <dir>

`bunx vitest`, without `--bun`, runs under Node. Where the two differ, Bun is right: production runs it.

- `reads` covers part 9: every read route as each kind of caller on random states, the export, and the rebuild from random audit logs. Rows whose `slots` or `priority` hold text make `GET /me` and `/me/attention` fail in Rust (see "Row types"): 35 of 99,620 steps of seeds 1 to 4.
- `compare/reads-db.ts`, `reads-server.ts` and `reads.ts` do the same on a real content tree with generated leases, over HTTP between the two servers; `reads-time.ts` measures them.
- `leases` covers part 6: random states, then 26 rules one at a time, at their limit, below and above it (`RULES`). `REAL=1` also searches the content of this checkout.

**Rules without steps of their own** (parts 3 and 4): `oracle/diff/rules-<name>.ts` writes inputs and results under Bun 1.4.5, `rules-<name>.rs` compares. Copy the latter to `examples/`, and set the paths at the top of both.

| Name | Compares |
|---|---|
| `trees` | derivation, strata and mission tiers, points with and without caps, the desired ledger, on five real commits: freshly imported, and with random designations, leases, audit log, locked points |
| `cases` | the same rules on small random repos with changed policies |
| `load`, `fm` | every record of a checkout; damaged front matter |
| `marks` | `validate_record` on drafts with `.nan`, `.inf` and nulls in place of values |
| `schema`, `parse`, `fu`, `regex`, `folded` | `validate_record`, `parse_auto_review_output`, follow-ups and similarity, `js::regex`, the fixed patterns |
- `events` sends webhook events in random order, twice and late, with the reads of the gate and passes of `reconcilePrs` between them. `admin` tries every role, session and signature on every admin and internal route, then random controls, quotas and caps. `autoreview` mixes passes, provider errors, results, changed content, timeouts, caps and maintainer actions, and rebuilds the tables from the audit log. `CASES` is the last seed of `events` and `autoreview`, `FROM` the first.
- `changes` covers the rules that came with `bb028bea4e`: probation, tier rates, exact duplicate questions and changed task files on import, digest tasks from claim to publication, freed verification slots. `PACKETS=<n>` adds n work packets of each kind on the content of this checkout.
- `atlas.ts` and `atlas.rs` write the whole atlas of a content tree, built in the four ways the API builds it, with digest shards and the knowledge context of one task in EVERY: `cmp` the two files, some 350 MB each. `atlas-gen.ts` and `atlas-gen.rs` do it for random small trees, with finding webs and lineage.
- `rules-quotes.ts` and `rules-quotes.rs` compare the quotation limits on random quotes, attributions and pins.
- `listing.ts` writes `src/mcp/listing.json` from the TypeScript server. Run it when a tool, resource or prompt changes.
- `mcp.ts` and `mcp.rs` call every MCP tool on a content tree with random arguments, damaged drafts and raw JSON-RPC requests. `mcp.ts` also checks that the word index of the read worker gives what `score()` gives.
- `reviews.ts` and `reviews.rs` run automatic reviews on a whole content tree: the payloads and the databases must be equal.
- `random.ts` changes three of ten texts so that cuts leave half of an emoji, or the text holds such halves. `community`, `mission`, `leases`, `reads`, `events`, `admin`, `autoreview` and `mcp` use it.
- `audit.ts` and `audit.rs` write the same entries with such halves in every field, and verify each other's chain.

## Running the server

    CONTENT_ROOT=<tree> DB_PATH=<file> API_PORT=8102 INTERNAL_HMAC_KEY=k ADDRESS_HASH_KEY=a BOT_REQUEST_KEY=b target/release/shrincs-api

It imports the tree at the start, listens on 127.0.0.1 and reaches nothing outside: a client exists only when its address is set, and an address that is not on 127.0.0.1 also needs `ALLOW_REAL_CLIENTS=1` (`src/api_config.rs`). `src/server.rs` lists the limits.

**Content sync** needs `GITHUB_API_BASE=http://127.0.0.1:<port>` and `CONTENT_STATE_DIR=<empty directory>`; `CONTENT_SYNC_MIN_GAP_SECONDS=0` lets every push start one. The fake GitHub answers four GETs below `/repos/<contentRepo>/`: `commits/main` and `commits/<sha>` with `{"sha": ...}`, `compare/<sha>...<current>` with `{"status": "diverged"}`, `tarball/<sha>` with a gzip tarball whose one top directory ends in `-<first 7 digits of sha>`.

## Adding a route

Every route is already in a table and answers 501. As an example, this is `GET /api/v1/auth/sessions`.

1. **Find the stub.** In `src/http_accounts.rs` the route was in `ROUTES`, and its handler in the list of stubs:

       plain("GET", "/api/v1/auth/sessions", Lane::Write, sessions),

       crate::stubs! {
           handler sessions "listSessions";
       }

2. **Port the function** into the module named after its TypeScript file, here `src/auth.rs`:

       pub fn list_sessions(ctx: &Ctx, person: i64, current: &str) -> Res<Value> {
           let now = ctx.now_iso();
           let rows = ctx.db.all::<SessionRow>("SELECT * FROM sessions WHERE person = ? AND ...", params![person, now, now])?;
           Ok(rows.into_iter().map(|s| json!({ "session_id": s.id, "role": s.role, ... })).collect())
       }

3. **Delete the stub line and write the handler:**

       fn sessions(ctx: &Ctx, c: &TaskRequest) -> Res<Reply> {
           let a = app::require_auth(ctx, c)?;
           Ok(Reply::json_reply(&json!({ "sessions": list_sessions(ctx, a.person, &a.session.id)? })))
       }

4. **Replay it:** `cargo build && target/debug/replay -r auth/sessions`. Read the first difference, fix, repeat.
5. **Check the rest** with `target/debug/replay -s`. No step that passed may fail now.

A route with an `Idempotency-Key` is a `mutation(...)`. Its function only returns the body of the 200: `profile` in `src/http_community_writes.rs` is the shortest example. A branch you leave out returns `not_ported("name")`.

## Adding a direct call

4,616 steps call a TypeScript function straight from a test, as `people.limits(ctx, person)`. They need an entry in `src/bin/replay/calls/<file>.rs`: the name in the trace, and a closure that decodes the arguments and encodes the result.

    ("people.limits", |ctx, a| Ok(people::limits(ctx, &a.get(0)?)?.to_json())),
    ("people.projectInputs", |ctx, a| Ok(people::project_inputs(ctx, a.get(0)?, a.date(1).unwrap())?.to_object().into())),

- **Arguments:** `a.get(0)?` is the first one after `ctx`, as any type that reads from JSON. A struct made with `row!` takes a whole or partial row. `a.date(i)` and `a.repo(ctx, i)` read a `Date` and a `RepoContent`; `a.at(i)` is the raw value.
- **Results:** `undefined(..)` for a function that returns nothing, `or_undefined(..)` for `T | undefined`, `json!(option)` for `T | null`, `set(..)` and `map(..)` for a `Set` and a `Map`.
- **No logic here.** If the Rust function returns less than the TypeScript one, change the Rust function.

Then `cargo build && target/debug/replay -r call:people.limits`. A function without an entry counts as not ported, and `-p N` lists those that are missing.

## Order

Status is `steps passing / steps`, from `replay -s`, for requests and for direct calls. Update it with every merge. A request of an unported route can pass when a check before the handler answers it (401, 403, 429).

| # | Part | TypeScript | Requests | Calls | Ported |
|---|---|---|---|---|---|
| 1 | Foundation: replay tool, state, clock, random, outbound calls, migrations, `tx`, canonical JSON, audit log, errors, HTTP boundary, idempotency, rate limits | `context` `db` `audit` `util` `http-boundary` `mutation-boundary` `ratelimit` `controls` | 62 / 62 | 31 / 31 | **done** |
| 2 | Sign-in, sessions, people, tiers, throughput | `auth` `http-session-writes` `people` `throughput` `onboarding`, checker `governance` `throughput` | 2,791 / 2,798 | 1,133 / 1,133 | **done**; the other 7 cannot be replayed |
| 3 | Content: loader, policy, governance, schema | checker `loader` `frontmatter` `policy` `schema` | none | none | **done** for what the API uses: refusals, links, `validate_record`. Not ported: what only the command-line tools use (`validateGovernance`, `validatePointsPolicy`, campaign validation) |
| 4 | Decisions and points | checker `derive` `points` `follow-ups` `auto-review` | none | none | **done** for what the API uses. Not ported: `answerPoints`, `validateFollowUps`, the panel and prompts of the Lambda |
| 5 | Import and settlement | `tasks` `settle` `window` `replenish` `question-match` `dedup` `linked-accounts` | none | 1,224 / 1,224 | **done**. Five real commits give the same database as TypeScript, from an empty database and from one that the port of `2e1720d27` had written (2,047 tasks rewritten by the first import) |
| 6 | Leases and dispatch | `leases` `http-lease-writes` `guardrail` `issue-map` `lint` | 1,956 / 1,958 | 728 / 733 | **done**; the other 7 cannot be replayed |
| 7 | Questions, implementers, reports, missions | `implementers` `questions` `bugreport` `issuefiler` `http-community*` `graveyard-mission` | 622 / 625 | 120 / 120 | **done**, without the client that reaches GitHub (part 11); the other 3 cannot be replayed |
| 8 | Events, admin, auto-review | `ops` `autoreview` `internal` `pr-reconcile` `http-admin*` `http-internal` | 1,025 / 1,025 | 542 / 548 | **done**; the other 6 cannot be replayed. The clients behind `autoReview.invoke` and `pullReader`, and the timers that call `dispatch` and `reconcile_prs`, belong to part 11 |
| 9 | Reads: snapshot, board, live status, catalog, history | `snapshot` `snapshot-service` `live-status` `board` `http-catalog` `http-leases` | 413 / 417 | 706 / 712 | **done**; the other 10 cannot be replayed, 9 of them because they read signed releases from a directory that is gone |
| 10 | Atlas and MCP | checker `knowledge-web`, `mcp/*`, and what `validate_draft` uses: `pins` `plain-writing` `lint-quotes` `validate` | 280 / 285 | 84 / 94 | **done**; the other 15 cannot be replayed. Not ported: `validateKnowledgeWeb`, `rankGraveyardForReverification`, the gate's checks over the whole repository |
| 11 | Runtime: content sync, GitHub client, workers, shutdown | `contentsync` `github` `api-workers` `server` | none | none | **written and tested** over HTTP against fake servers on 127.0.0.1 (`tests/clients.rs`, `contentsync.rs`, `workers.rs`, `config.rs`, `server.rs`). No client ever ran against the real services |

All: 11,719 / 11,767, the other 48 cannot be replayed, on the traces of `2eef1b574a`.

Part 2 reaches into parts 5 and 6: signing in and `GET /me` name a first task, so they run the whole ranking of next-task without taking a lease. `next_task` can start from `rank_candidates`.

## Oddities

TypeScript behavior that looks wrong and was copied.

- **An audit entry with half an emoji in a column** (`reason`, `actor`, `object`, a state) does not verify: its hash is made of the half, but SQLite stores U+FFFD. `verifyDbChain` then names it as `bad_seq` although nobody changed it. Reasons of administrators (1,000 units) and of automatic reviews (300 and 500) are cut this way. A half in `data` is fine: JSON keeps it.

- **Dates:** JavaScriptCore reads 2026-02-30 as 2 March. An unreadable `authenticated_at` is never too old for a maintainer check, and an unreadable OAuth state time never expires.
- **Search order without a seed:** `searchOpenTasks` without `viewerSeed`, cursor or person seeds its order with the real time, not with the clock of `ctx`. The routes always give a seed, and the MCP tools the person or the request ID.
- **`area=constructor` and `area=__proto__`:** the lookup of area names finds what every JavaScript object inherits. The search then answers with no task, and with `filters.area` absent or `{}`, instead of the short answer for an unknown area.
- **Stuck rule without a pattern:** without `leases.stuck.blocked_note_pattern`, every note of a blocked type says blocked.
- **Public task list and task detail can disagree:** a record that names no task but a lease of this one answers the task in `GET /tasks` whoever wrote it (`readCatalogWithheldSets`). `GET /tasks/:id` and dispatch count it only when the lease's holder is an author.
- **Reservations in the task list:** a reserved task outside `single_answer_kinds` is `in-progress` in the detail, and not in the list, unless `single_answer_kinds` is empty.
- **Live status:** what it derives from the content is kept until the number or the latest time of the designations changes. A change of people, reviews' confirmations or policy does not show before that.
- **Holds switched off:** with `guardrail.hold_after_releases: 0`, `isGuardrailHeld` compares 0 holders with 0 and says that every task is held: no model that the hold covers can claim by name, and one task by itself reads `guardrail-held`. `guardrailHeldTaskIds`, which next-task and the lists use, holds none. The policy has 2.
- **Throughput audit:** reading a person's limits can write an audit entry (`throughput.apply`, `throughput.expire`), also on a GET.

- **Bug reports:** a field that is named like a member of every JavaScript object (`toString`, `constructor`, ...) is not refused as unknown, and is ignored.

- **Rate limit of `ask_question`:** over MCP the caller sees "internal error" when the allowance for writes is spent; `report_bug` says what it is.
- **`defaultContext`:** the atlas of the task map derives states at the real time, not at the clock of `ctx`. No state reaches the map, so nothing shows it.

## Differences kept

Behavior that is not copied. Only some of the steps that cannot be replayed show any of it.

- **Cancellation:** TypeScript stops an outbound call when the client disconnects or the server shuts down. These handlers finish.
- **Output checks:** TypeScript checks some answers against a schema and turns a mismatch into a 503 (`checkedOutput`). Rust does so only for the payloads of audit entries (`AuditPage`).
- **JSON:** nesting deeper than 2,000 levels is refused. JavaScript accepts it.
- **Row types:** a column read as a number fails with a 503 when it holds text, and one read as a person ID when it holds a fraction. `tasks.slots` can, in some tests of the board and catalog: read it there as `AnyCell`.
- **Policy patterns:** `js::regex` folds case as JavaScript does (`ſ`, `ı` and the Kelvin sign match no ASCII letter). Only a pattern that itself names a character from U+0131 up (as itself or as `\u....`) still folds as `regress` does; no policy file has one. Characters above U+FFFF count as one character, in JavaScript as two.
- **Refused policy patterns:** `regress` can take all memory on a pattern that repeats too much (`(?:(?:a{5}){5}){5}`, deeper) or repeats what can match nothing (`(a?)*`). `load_policy` stops at such a pattern, and `js::regex` answers None. JavaScript takes it. Other patterns can still be slow, as in JavaScript: `regress` backtracks.
- **YAML:** refused here and taken by TypeScript: a list or mapping as a key, a value that starts with a comma. `.inf` and `.nan` are null in the data, as in JSON; the checks of a record see them (`NonFinite`), though a message about pins can say `null` for `Infinity`, and a policy file with one is refused. The text after "invalid YAML:" is libyaml's, so a draft check (`validate_draft`, part 10) words it differently.
- **Links out of the checkout:** also `policy/`, `config/project.json`, `protocol/signing-keys.json`, `AGENTS.md` and `spec-versions.json` are read only within it (`loader::read_content`). TypeScript checks this for records and governance only.
- **Governance files:** an entry without a required field stops the load. TypeScript loads it; CI refuses it before it is merged.
- **Authors that are no whole number** count as nobody. The schema refuses them.
- **Model names that are not ASCII:** `text::locale_cmp` knows the order of ASCII only. `GET /guardrails` shows model labels, which are ASCII.
- **YAML errors:** `validate_draft` and the loader refuse what TypeScript refuses, but libyaml words most errors in its own way. A repeated key, 84% of the errors in damaged real records, reads the same unless its value is empty. In all, 1 of 5 malformed drafts gets another text after "invalid YAML:"; rule and verdict are the same.
- **Where MCP searches run:** TypeScript answers 13 tools on a read worker, with an SQLite FTS5 index on disk. Rust answers them on a reading connection, with two indexes in memory (some 150 MB for 65,000 records, 500 MB while they are built), and holds the writer otherwise. The first call after an import builds the corpus (1 s) and, for a search, the index (1.5 s): part 11 should build both before new content goes live.
- **Too many writes:** a write that finds its queue full, or waits 20 s for its turn, gets `503 unavailable: writes-overloaded` with `Retry-After: 5` and has done nothing. TypeScript lets every request wait.
- **Refusals before the body:** a signed command without signature headers gets its 401 before the body is read. When such a body is also too large and its length is not declared, TypeScript answers 413.
- **Waiting for an answer that others make:** a cached read or snapshot that takes longer than 20 s answers with the last good snapshot, or `503 unavailable: still-building` with `Retry-After: 5`. TypeScript waits without an end.
- **A fallback snapshot** that finds a throughput entry missing in the audit log writes it after the build.
- **One commit per lease command and event:** the idempotency or delivery row, the work and the stored answer are committed together where nobody outside is called. When the process dies in between, nothing is left; in TypeScript the key then answers `mutation-outcome-unknown`.
- **IDs outside ASCII** in the targets of a record sort differently in digest shards. The schema allows none.
- **Stored times that are no date** (`2026-13-01` in `review_history`, text in `outage_grace:`) make TypeScript throw in some functions. Rust goes on without them. The schema and the API write none.
- **Memory in the live status:** Rust has no JavaScript heap. Both heap values are the anonymous resident memory.
- **Large bodies:** both set `Content-Length` from 1 MiB up. Bun's server then drops it and sends chunks; hyper sends it.
- **Slow and failed query warnings** (`sqlite.read_slow` and others) are not written.

- **Whole numbers above 2^53** in a request or event (`"pr": 1e21`) are refused as invalid. JavaScript takes them for integers.
- **`pr.opened` with a finding whose `id` is a number,** and `review.result` with an author that is no whole number: 503. TypeScript records both. The gate sends neither.

## API changes on `main` since the ported commit

None in the copy of `main` this was ported from. Later ones are not followed here.
