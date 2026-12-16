// ApiSnapshot producer (REQ-604, REQ-612, REQ-1303), content-addressed export, REQ-614 rebuild, intake HTML (REQ-1211).
import { guardrailStats } from "./guardrail.ts";
import { allDesignations, replayAutoReview } from "./autoreview.ts";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deriveFollowUps, effectiveKeyring, followUpViews, minisignVerifyKeyring, protocolDate, type ApiSnapshot, type SnapshotFollowUp, type SnapshotIntake, type SnapshotLease, type SnapshotLedgerEntry } from "@shrincs/checker";
import { allAudit, auditTail, suppressed, verifyChain, type AuditEntry } from "./audit.ts";
import type { Ctx } from "./context.ts";
import { mode, pauses } from "./controls.ts";
import { tx } from "./db.ts";
import { Effect, Scheduler, Schema } from "effect";
import { SqlClient } from "effect/sql";
import { PublicLeaseRow, leaseFields } from "./leases.ts";
import { runSqlSync } from "./sqlite-client.ts";
import { decodeSqlRows, runSqlRead } from "./sqlite-reads.ts";
import { readLedgerEntries } from "./ledger-reads.ts";
import { publicPerson, type PersonRow } from "./people.ts";
import { ANSWERED_RETIRED, ANSWER_REVERTED, ESCALATION_SUFFIX, FOLLOW_UP_RESTORED, ROUND_SUPERSEDED, readTaskSummaries, bumpCounter, closedEscalations, importRepo, repairTaskCounters, requireFinalAutoReview } from "./tasks.ts";
import { FOCUS_SUFFIX, QUESTION_OP, QUESTION_SUFFIX, restoreAskTask, restoreSecondLook, snapshotSection } from "./implementers.ts";
import { readResearchBoard } from "./research.ts";
import { QUEUE_OP, REVIEW_OP, questionViews } from "./questions.ts";
import { DIGEST_SUFFIX, SOURCING_CLOSE_REASONS, SOURCING_SUFFIX, restoreDigestTask, restoreSourcingTask } from "./replenish.ts";
import { MISALIGNMENT_SUFFIX, replayGraveyardMissionAudit, restoreMisalignmentTask } from "./graveyard-mission.ts";
import { canonical, iso, parseIdNumber, parseJson, sha256 } from "./util.ts";
import { preloadEarnedActivity } from "./throughput.ts";
import { replayPlacement, replayWindow, windowStatus } from "./window.ts";

const keyring = (ctx: Ctx) => effectiveKeyring(ctx.config.minisignKeys ?? [], ctx.config.minisignPubkey);
const verifies = (ctx: Ctx, bytes: Buffer, sig: string) => minisignVerifyKeyring(bytes, sig, keyring(ctx), protocolDate(bytes.toString("utf8")));

/** The `Version: X.Y.Z` header of a protocol text, or null. */
export function protocolTextVersion(text: string): string | null {
  return /^Version:\s*(\d+\.\d+\.\d+)\s*$/m.exec(text.split("\n").slice(0, 12).join("\n"))?.[1] ?? null;
}

/**
 * A protocol version's text, hash and minisign signature. The signature is returned only when it verifies against
 * these exact bytes with the configured key (so a signature left over from an earlier text is never served as this
 * version's). A signature may sit beside the file or in the per-release copy `versions/protocol-v<v>.txt.minisig`.
 *
 * The version is the one the served text names in its header, never only the configured one: content sync (ADR 0031)
 * moves `protocol/protocol.txt` to a new release while `config.protocolVersion` keeps its boot value until the API
 * restarts, so labelling the current file with the configured version served one release's text and digest under the
 * other's name (issues 855, 908). A named version is served from its own copy in `protocol/versions/`, and from
 * `protocol/protocol.txt` only when that file's header names it. A text without a parsable header falls back to the
 * configured version.
 */
export function protocolInfo(ctx: Ctx, version: string): { version: string; text: string; sha256: string; minisign_signature: string | null; minisign_key_id: string | null; url: string } | null {
  if (!/^[0-9A-Za-z.-]+$/.test(version)) return null;
  const latest = version === "latest";
  const candidates = latest ? ["protocol/protocol.txt"] : [`protocol/versions/protocol-v${version}.txt`, `protocol/versions/${version}/protocol.txt`, "protocol/protocol.txt"];
  for (const rel of candidates) {
    const abs = join(ctx.repoRoot, rel);
    if (!existsSync(abs)) continue;
    const bytes = readFileSync(abs);
    const text = bytes.toString("utf8");
    const named = protocolTextVersion(text);
    const isCurrentFile = rel === "protocol/protocol.txt";
    const v = latest ? (named ?? ctx.config.protocolVersion) : version;
    // Never serve another release's text under this version's name.
    if (named !== null && named !== v) continue;
    if (named === null && isCurrentFile && v !== ctx.config.protocolVersion) continue;
    const sigPaths = [...new Set([`${abs}.minisig`, join(ctx.repoRoot, "protocol", "versions", `protocol-v${v}.txt.minisig`)])];
    const checked = sigPaths.filter((f) => existsSync(f)).map((f) => readFileSync(f, "utf8")).map((s) => ({ s, r: verifies(ctx, bytes, s) })).find((x) => x.r.ok) ?? null;
    return { version: v, text, sha256: sha256(text), minisign_signature: checked?.s ?? null, minisign_key_id: checked?.r.signedBy ?? null, url: `https://github.com/${ctx.config.contentRepo}/blob/protocol-v${v}/protocol/protocol.txt` };
  }
  return null;
}

interface SignedVersionMemo {
  readonly repoRoot: string;
  readonly repo: Ctx["repo"];
  readonly minisignKeys: Ctx["config"]["minisignKeys"] | undefined;
  readonly minisignPubkey: Ctx["config"]["minisignPubkey"];
  readonly version: string | null;
}

/** One entry per context; content sync swaps repoRoot and repo, so either change recomputes. */
const signedVersionMemo = new WeakMap<Ctx, SignedVersionMemo>();

/**
 * Highest released version whose `versions/protocol-v<v>.txt.minisig` verifies against its own file, or null.
 * /status and MCP call this on every request; the directory scan and minisign checks only rerun when the content
 * checkout (repoRoot or the imported repo) or the configured keyring changes.
 */
export function lastSignedProtocolVersion(ctx: Ctx): string | null {
  const { repoRoot, repo } = ctx;
  const { minisignKeys, minisignPubkey } = ctx.config;
  const memo = signedVersionMemo.get(ctx);
  if (memo && memo.repoRoot === repoRoot && memo.repo === repo && memo.minisignKeys === minisignKeys && memo.minisignPubkey === minisignPubkey) {
    return memo.version;
  }
  const version = scanSignedProtocolVersion(ctx);
  signedVersionMemo.set(ctx, { repoRoot, repo, minisignKeys, minisignPubkey, version });
  return version;
}

function scanSignedProtocolVersion(ctx: Ctx): string | null {
  const dir = join(ctx.repoRoot, "protocol", "versions");
  if (!existsSync(dir)) return null;
  const signed = readdirSync(dir)
    .map((f) => /^protocol-v(\d+)\.(\d+)\.(\d+)\.txt\.minisig$/.exec(f))
    .filter((m): m is RegExpExecArray => !!m && existsSync(join(dir, m[0].slice(0, -".minisig".length))))
    .filter((m) => verifies(ctx, readFileSync(join(dir, m[0].slice(0, -".minisig".length))), readFileSync(join(dir, m[0]), "utf8")).ok)
    .map((m) => [Number(m[1]), Number(m[2]), Number(m[3])] as const)
    .sort((a, b) => b[0] - a[0] || b[1] - a[1] || b[2] - a[2]);
  return signed[0] ? signed[0].join(".") : null;
}

export function statusObject(ctx: Ctx): ApiSnapshot["status"] {
  const now = iso(ctx.now());
  const m = mode(ctx);
  const proto = protocolInfo(ctx, "latest");
  // Active task window (ADR 0041): how many windowed tasks are on offer, active and waiting. No key while it is off.
  const window = windowStatus(ctx);
  return {
    ...(window ? { task_window: window } : {}),
    generated_at: now,
    components: [
      { name: "task-api", state: m === "normal" ? "ok" : m === "paused" ? "paused" : "degraded" },
      { name: "leasing", state: m === "paused" ? "paused" : m === "degraded-no-leases" ? "degraded" : "ok" },
    ],
    mode: m,
    pauses: pauses(ctx),
    protocol: { version: proto?.version ?? ctx.config.protocolVersion, sha256: proto?.sha256 ?? "", minisign_pubkey: ctx.config.minisignPubkey, url: proto?.url ?? "", minisign_signed: !!proto?.minisign_signature, minisign_key_id: proto?.minisign_key_id ?? null, last_signed_version: lastSignedProtocolVersion(ctx) },
    limits: { tiers: ctx.policy.tiers.tiers, rates: ctx.policy.rates, leases: { ttl_hours: ctx.policy.leases.ttl_hours, max_extensions: ctx.policy.leases.max_extensions, grace_minutes: ctx.policy.leases.grace_minutes, hoarding: ctx.policy.leases.hoarding } },
    budget: { github_api: {}, llm_month_usd: 0, llm_cap_usd: 1000, job_hours_today: 0, job_hours_cap: 40 },
    repo: {
      size_mb: null,
      commits_per_day: null,
      open_prs: runSqlRead(
        ctx.db,
        Effect.gen(function* () {
          const sql = yield* SqlClient.SqlClient;
          const rows = yield* sql<{ n: number }>`SELECT COUNT(*) AS n FROM prs WHERE state = 'open'`;
          return rows[0]?.n ?? 0;
        }),
      ),
    },
    incidents: [],
  };
}

const leaseColumns = Object.keys(PublicLeaseRow.fields).map((key) => `l.${key}`).join(", ");
const decodeLeases = decodeSqlRows(Schema.Struct({ ...PublicLeaseRow.fields, login: Schema.NullOr(Schema.String) }));
const decodeIds = decodeSqlRows(Schema.Struct({ lease: Schema.String, id: Schema.String }));
const decodeSubmissions = decodeSqlRows(Schema.Struct({ lease: Schema.String, pr_url: Schema.String }));
const decodeNotes = decodeSqlRows(Schema.Struct({
  lease: Schema.String, type: Schema.String, at: Schema.String, content: Schema.String,
}));

type LeaseSelection = { active: true } | { graceSince: string } | { recentSince: string } | { id: string } | { all: true };

/** Bind cutoffs and detail IDs. Only fetch children for the selected leases, in wire order. */
export const readLeases = Effect.fn("Leases.read")(function* (selection: LeaseSelection) {
  const sql = yield* SqlClient.SqlClient;
  const where = "id" in selection ? sql`l.id = ${selection.id}`
    : "graceSince" in selection ? sql`l.state = 'active' OR (l.state IN ('expired','released') AND l.ended_at >= ${selection.graceSince})`
    : "recentSince" in selection ? sql`l.state = 'active' OR l.ended_at >= ${selection.recentSince}`
    : "all" in selection ? sql`1 = 1` : sql`l.state = 'active'`;
  const rows = yield* decodeLeases(yield* sql`SELECT ${sql.literal(leaseColumns)}, p.login FROM leases l LEFT JOIN people p ON p.id = l.holder
    WHERE ${where} ORDER BY l.id`);
  if (rows.length === 0) return [];
  const selected = "id" in selection ? sql`lease = ${selection.id}`
    : "all" in selection ? sql`lease IS NOT NULL`
    : sql`lease IN (SELECT value FROM json_each(${JSON.stringify(rows.map((r) => r.id))}))`;
  const idsByLease = new Map<string, string[]>();
  for (const r of yield* decodeIds(yield* sql`SELECT lease, id FROM lease_ids WHERE ${selected} ORDER BY lease, id`)) {
    let arr = idsByLease.get(r.lease);
    if (!arr) { arr = []; idsByLease.set(r.lease, arr); }
    arr.push(r.id);
  }
  const subsByLease = new Map<string, string[]>();
  for (const r of yield* decodeSubmissions(yield* sql`SELECT lease, pr_url FROM submissions WHERE ${selected} ORDER BY lease, at`)) {
    let arr = subsByLease.get(r.lease);
    if (!arr) { arr = []; subsByLease.set(r.lease, arr); }
    arr.push(r.pr_url);
  }
  const notesByLease = new Map<string, { type: string; at: string; content: string }[]>();
  const notes = "id" in selection ? [] : yield* decodeNotes(yield* sql`SELECT lease, type, at, content FROM notes WHERE ${selected} ORDER BY lease, seq`);
  for (const r of notes) {
    let arr = notesByLease.get(r.lease);
    if (!arr) { arr = []; notesByLease.set(r.lease, arr); }
    arr.push({ type: r.type, at: r.at, content: r.content });
  }
  return rows.map((l) => {
    return {
      ...leaseFields(l, l.login ?? "", idsByLease.get(l.id) ?? [], subsByLease.get(l.id) ?? []),
      notes: notesByLease.get(l.id) ?? [],
      ...(l.public_reason ? { public_reason: l.public_reason } : {}),
    };
  });
});

/** Synchronous snapshot and export use the same lease projection as HTTP. */
export function snapshotLeases(ctx: Ctx, selection: LeaseSelection = { active: true }): SnapshotLease[] {
  return runSqlRead(ctx.db, readLeases(selection));
}

export function ledgerEntries(ctx: Ctx): SnapshotLedgerEntry[] {
  return runSqlRead(ctx.db, readLedgerEntries("snapshot"));
}

const readIntake = Effect.fn("Snapshot.intake")(function* () {
  const sql = yield* SqlClient.SqlClient;
  // Positive projection: body, redaction and future private columns must not reach the export.
  const rows = yield* sql<SnapshotIntake>`SELECT id, pr, pr_url, title, claim, finding_type, claimed_severity,
    author, author_login, received_at, state FROM intake
    WHERE state IN ('intake','intake-rejected','withdrawn','redacted') ORDER BY id`;
  return [...rows];
});

export function intakeItems(ctx: Ctx): SnapshotIntake[] {
  return runSqlRead(ctx.db, readIntake());
}

function projectFollowUpPage(ctx: Ctx, boundary: string | undefined, offset: number, limit?: number, target?: string): SnapshotFollowUp[] {
  if (!ctx.repo) return [];
  const all = deriveFollowUps(ctx.repo);
  const leads = target ? all.filter((l) => l.source === target || l.targets.includes(target)) : all;
  return followUpViews(limit === undefined ? leads.slice(offset) : leads.slice(offset, offset + limit), boundary);
}

/** Derived follow-up leads from the last imported main (ADR 0016), text in untrusted envelopes with one boundary. */
export function followUpItems(ctx: Ctx, boundary?: string, target?: string): SnapshotFollowUp[] {
  return projectFollowUpPage(ctx, boundary, 0, undefined, target);
}

/** One opt-in page of derived follow-ups, slicing before untrusted envelopes are built for discarded rows. */
export function followUpItemsPage(ctx: Ctx, offset: number, limit: number, boundary?: string, target?: string): SnapshotFollowUp[] {
  return projectFollowUpPage(ctx, boundary, offset, limit, target);
}

/** One instant for status, lease cutoffs and time-dependent public profiles. */
function snapshotContext(ctx: Ctx): Ctx {
  const now = ctx.now();
  return { ...ctx, now: () => now };
}

/** Export needs the full history, while HTTP bounds both leases and audit. */
const readSnapshotSegments = Effect.fn("Snapshot.segments")(function* (ctx: Ctx, history: "all" | number, allTasks = history === "all") {
  const sql = yield* SqlClient.SqlClient;
  preloadEarnedActivity(ctx);
  // Projecting a profile can audit a throughput grant or expiry. Include it in this same audit head.
  const people = (yield* sql<PersonRow>`SELECT * FROM people ORDER BY id`).map((p) => publicPerson(ctx, p));
  return {
    status: statusObject(ctx),
    tasks: (yield* readTaskSummaries(ctx, allTasks)) as ApiSnapshot["tasks"],
    leases: yield* readLeases(history === "all" ? { all: true } : { recentSince: iso(new Date(ctx.now().getTime() - 7 * 86_400_000)) }),
    audit: history === "all" ? allAudit(ctx.db) : history === 0 ? [] : auditTail(ctx.db, history),
    ledger: yield* readLedgerEntries("snapshot"),
    people,
    intake: yield* readIntake(),
  };
});

/** Keep the borrowed connection on one synchronous turn, in snapshot wire order. */
export const readSnapshot = Effect.fn("Snapshot.read")(function* (source: Ctx, auditTailSize = 500, opts: { allTasks?: boolean } = {}) {
  const ctx = snapshotContext(source);
  const sql = yield* SqlClient.SqlClient;
  const segments = yield* readSnapshotSegments(ctx, auditTailSize, opts.allTasks);
  const ledgerMaxSeq = segments.ledger.length > 0 ? segments.ledger[segments.ledger.length - 1]!.seq : null;
  return {
    schema: "shrincs-api-snapshot/1",
    generated_at: iso(ctx.now()),
    ledger_entry_count: segments.ledger.length,
    ledger_max_seq: ledgerMaxSeq,
    ...segments,
    orchestrator_runs: (yield* sql<{ data: string }>`SELECT data FROM orchestrator_runs ORDER BY at`)
      .map((r) => JSON.parse(r.data) as ApiSnapshot["orchestrator_runs"][number]),
    follow_ups: followUpItems(ctx),
    escalations_closed: closedEscalations(ctx),
    require_final_auto_review: requireFinalAutoReview(ctx),
    implementer: snapshotSection(ctx) as unknown as ApiSnapshot["implementer"],
    designations: allDesignations(ctx) as unknown as ApiSnapshot["designations"],
    questions: questionViews(ctx),
    research: yield* readResearchBoard(ctx),
    guardrails: guardrailStats(ctx),
  } satisfies ApiSnapshot;
}, Effect.provideService(Scheduler.PreventSchedulerYield, true));

export function buildSnapshot(ctx: Ctx, auditTailSize = 500, opts: { allTasks?: boolean } = {}): ApiSnapshot {
  return runSqlRead(ctx.db, readSnapshot(ctx, auditTailSize, opts));
}

export interface ManifestFile {
  kind: string;
  path: string;
  sha256: string;
  bytes: number;
  first_seq?: number;
  last_seq?: number;
}

/** Write data/api-manifest.json + content-addressed segments (REQ-612, REQ-1303). */
export function exportData(ctx: Ctx, dir: string, segmentSize = 1000): { manifest: string; files: ManifestFile[] } {
  mkdirSync(join(dir, "api"), { recursive: true });
  const files: ManifestFile[] = [];
  const put = (kind: string, value: unknown, extra: Partial<ManifestFile> = {}) => {
    const text = `${JSON.stringify(value)}\n`;
    const h = sha256(text);
    const path = `api/${kind}-${h}.json`;
    if (!existsSync(join(dir, path))) writeFileSync(join(dir, path), text);
    files.push({ kind, path, sha256: h, bytes: Buffer.byteLength(text), ...extra });
  };
  // Keep the audit head and every segment on one DB revision. Release before hashing or writing files.
  const { snap, followUps, questions } = tx(ctx.db, () => {
    const view = snapshotContext(ctx);
    const snap = runSqlRead(ctx.db, readSnapshotSegments(view, "all"));
    return { snap, followUps: followUpItems(view), questions: questionViews(view) };
  });
  const { audit } = snap;
  for (let i = 0; i < audit.length; i += segmentSize) {
    const seg = audit.slice(i, i + segmentSize);
    put("audit", seg, { first_seq: seg[0]?.seq, last_seq: seg[seg.length - 1]?.seq });
  }
  put("ledger", snap.ledger);
  put("leases", snap.leases);
  put("tasks", snap.tasks);
  put("people", snap.people);
  put("intake", snap.intake);
  put("follow-ups", followUps);
  put("questions", questions);
  put("status", snap.status);
  const chain = verifyChain(audit);
  const ledgerMaxSeq = snap.ledger.length > 0 ? snap.ledger[snap.ledger.length - 1]!.seq : null;
  const manifest = {
    schema: "shrincs-api-manifest/1",
    generated_at: snap.status.generated_at,
    ledger_entry_count: snap.ledger.length,
    ledger_max_seq: ledgerMaxSeq,
    audit_head: chain.head,
    audit_entries: audit.length,
    chain_ok: chain.ok,
    files,
  };
  writeFileSync(join(dir, "api-manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
  return { manifest: join(dir, "api-manifest.json"), files };
}

/**
 * REQ-614: rebuild a fresh DB from the repo (task definitions) plus the audit export.
 * Restores leases (incl. checkpointed expires_at), reserved IDs, submissions, notes, ledger, people tiers/profiles.
 */
export function rebuildFromAudit(ctx: Ctx, entries: AuditEntry[]): { ok: boolean; replayed: number } {
  const chain = verifyChain(entries);
  if (!chain.ok) throw new Error(`audit chain broken at seq ${chain.bad_seq}`);
  const db = ctx.db;
  suppressed.add(db);
  try {
    // No settlement here: the replay below restores every ledger entry with its original seq, and settling first
    // would post entries of its own under those seqs. The next import settles and finds nothing to add.
    importRepo(ctx, "rebuild", "system:rebuild", undefined, { settle: false });
  } finally {
    suppressed.delete(db);
  }
  let replayed = 0;
  tx(db, () => {
    runSqlSync(
      db,
      Effect.gen(function* () {
        const sql = yield* SqlClient.SqlClient;
        for (const e of entries) {
          const encodedData = e.data ? JSON.stringify(e.data) : null;
          yield* sql`INSERT INTO audit (seq, at, actor, op, object, prior_state, new_state, reason, request_id, data, prev_hash, hash)
            VALUES (${e.seq}, ${e.at}, ${e.actor}, ${e.op}, ${e.object}, ${e.prior_state}, ${e.new_state}, ${e.reason}, ${e.request_id}, ${encodedData}, ${e.prev_hash}, ${e.hash})`;
          const d = (e.data ?? {}) as Record<string, unknown>;
          const s = (k: string): string | null => (d[k] === undefined || d[k] === null ? null : String(d[k]));
          switch (e.op) {
            case "task.synthesize":
              if (String(d.subject ?? "").endsWith("#second-look")) {
                suppressed.add(db); // the entry itself is being replayed; do not log it again
                try {
                  restoreSecondLook(ctx, e.object, d);
                } finally {
                  suppressed.delete(db);
                }
              }
              if (String(d.subject ?? "").endsWith(FOCUS_SUFFIX) || String(d.subject ?? "").endsWith(QUESTION_SUFFIX)) {
                suppressed.add(db);
                try {
                  restoreAskTask(ctx, e.object, d);
                } finally {
                  suppressed.delete(db);
                }
              }
              if (String(d.subject ?? "").endsWith(SOURCING_SUFFIX)) {
                suppressed.add(db); // question sourcing (ADR 0040): the task and its text come from this entry
                try {
                  restoreSourcingTask(ctx, e.object, d);
                } finally {
                  suppressed.delete(db);
                }
              }
              if (String(d.subject ?? "").endsWith(DIGEST_SUFFIX)) {
                suppressed.add(db);
                try {
                  restoreDigestTask(ctx, e.object, d);
                } finally {
                  suppressed.delete(db);
                }
              }
              if (String(d.subject ?? "").endsWith(MISALIGNMENT_SUFFIX)) {
                suppressed.add(db);
                try {
                  restoreMisalignmentTask(ctx, e.object, d);
                } finally {
                  suppressed.delete(db);
                }
              }
              if (d.available_at) {
                yield* sql`UPDATE tasks SET available_at = ${s("available_at")} WHERE id = ${e.object}`;
              }
              replayPlacement(ctx, e); // active task window (ADR 0041): backlog or active, as recorded
              break;
            case "task.import":
              // Active task window (ADR 0041): a created task is in the backlog when its entry says so, active otherwise.
              // Entries with a reason are not creations (the 2026-12-13 ID-collision repair).
              if (e.reason || !replayPlacement(ctx, e)) continue;
              break;
            case "task.reid":
            case "lease.retask": {
              // A task ID collision moved a generated task (task.reid) or some of its leases (lease.retask) to another ID.
              const leases = ((d.leases as string[]) ?? []).filter((x) => typeof x === "string");
              const target = s("to");
              if (target && leases.length > 0) {
                yield* sql`UPDATE leases SET task = ${target} WHERE id IN ${sql.in(leases)}`;
                yield* sql`UPDATE notes SET task = ${target} WHERE lease IN ${sql.in(leases)}`;
              }
              break;
            }
            case "lease.issue": {
              const pointsLockedVal = d.points_locked === null || d.points_locked === undefined ? null : Number(d.points_locked);
              const exclusiveVal = d.exclusive === true ? 1 : 0;
              const pickedVal = d.picked === true ? 1 : 0;
              yield* sql`INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, points_locked, state, last_checkpoint_at, exclusive, picked)
                VALUES (${e.object}, ${s("task")}, ${Number(d.slot)}, ${Number(d.holder)}, ${s("kind")}, ${JSON.stringify(d.agent ?? {})},
                  ${s("issued_at")}, ${s("issued_at")}, ${s("expires_at")}, ${s("hard_deadline")}, ${pointsLockedVal}, 'active', ${s("issued_at")}, ${exclusiveVal}, ${pickedVal})`;
              for (const rid of (d.reserved_ids as string[]) ?? []) {
                yield* sql`INSERT INTO lease_ids (id, lease, prefix, person, at, preallocated) VALUES (${rid}, ${e.object}, ${rid.split("-")[0] as string}, ${Number(d.holder)}, ${e.at}, 1)`;
              }
              break;
            }
            case "lease.checkpoint":
              yield* sql`UPDATE leases SET expires_at = ${s("expires_at")}, last_heartbeat_at = ${s("last_heartbeat_at")}, hb_seq = ${Number(d.hb_seq ?? 0)}, last_checkpoint_at = ${e.at} WHERE id = ${e.object}`;
              break;
            case "lease.extend":
              yield* sql`UPDATE leases SET hard_deadline = ${s("hard_deadline")}, extensions_used = ${Number(d.extensions_used)}, ext_seq = ${Number(d.ext_seq ?? 0)} WHERE id = ${e.object}`;
              break;
            case "lease.release":
              yield* sql`UPDATE leases SET state = 'released', release_reason = ${s("release_reason")}, ended_at = ${s("ended_at")} WHERE id = ${e.object}`;
              break;
            case "lease.expire":
              yield* sql`UPDATE leases SET state = 'expired', ended_at = ${s("ended_at")} WHERE id = ${e.object}`;
              break;
            case "lease.fulfill":
              yield* sql`UPDATE leases SET state = 'fulfilled', ended_at = COALESCE(ended_at, ${e.at}) WHERE id = ${e.object}`;
              break;
            case "lease.revoke":
              yield* sql`UPDATE leases SET state = 'revoked', ended_at = ${s("ended_at")}, public_reason = ${e.reason} WHERE id = ${e.object}`;
              break;
            case "lease.reassign":
              yield* sql`UPDATE leases SET reassigned_at = ${e.at} WHERE id = ${e.object}`;
              break;
            case "lease.submission":
              yield* sql`INSERT INTO submissions (lease, pr, pr_url, claim_hash, receipt_time, closing, finding_id, at)
                VALUES (${e.object}, ${Number(d.pr)}, ${s("pr_url")}, ${s("claim_hash")}, ${s("receipt_time")}, ${d.closing ? 1 : 0}, ${s("finding_id")}, ${e.at})
                ON CONFLICT(lease, pr) DO UPDATE SET claim_hash = excluded.claim_hash, receipt_time = excluded.receipt_time, closing = excluded.closing`;
              break;
            case "lease.note":
              yield* sql`INSERT INTO notes (seq, lease, task, author, type, content, flags, at)
                VALUES (${Number(d.seq)}, ${e.object}, ${s("task")}, ${Number(e.actor.slice(1))}, ${s("type")}, ${s("content")}, ${JSON.stringify(d.flags ?? [])}, ${e.at})`;
              break;
            case "id.reserve":
              for (const rid of (d.ids as string[]) ?? []) {
                yield* sql`INSERT INTO lease_ids (id, lease, prefix, person, at) VALUES (${rid}, ${s("lease")}, ${s("prefix")}, ${Number(d.person)}, ${e.at})`;
              }
              break;
            case "ledger.post":
              yield* sql`INSERT INTO ledger (seq, person, centipoints, event, subject, policy_version, at, agent, reverses)
                VALUES (${Number(d.seq)}, ${Number(d.person)}, ${Number(d.centipoints)}, ${s("event")}, ${s("subject")}, ${s("policy_version")}, ${s("at")},
                  ${d.agent ? JSON.stringify(d.agent) : null}, ${d.reverses === null || d.reverses === undefined ? null : Number(d.reverses)})`;
              break;
            case "person.tier": {
              const id = Number(e.object.slice(1));
              yield* sql`INSERT INTO people (id, login, created_at, tier, tier_inputs, updated_at)
                VALUES (${id}, ${s("login") ?? ""}, '', ${e.new_state ?? "T0"}, ${JSON.stringify(d.inputs ?? {})}, ${e.at})
                ON CONFLICT(id) DO UPDATE SET tier = excluded.tier, tier_inputs = excluded.tier_inputs`;
              if (d.login) {
                yield* sql`UPDATE people SET login = ${s("login")} WHERE id = ${id}`;
              }
              break;
            }
            case "implementer.accept":
              yield* sql`INSERT OR REPLACE INTO implementer_accepted (person, scope, at) VALUES (${Number(e.object.slice(1))}, ${JSON.stringify(d.scope ?? [])}, ${e.at})`;
              break;
            case "implementer.context":
            case "implementer.addressed":
            case "implementer.second-look":
            case "implementer.focus":
            case "implementer.answer":
            case "implementer.verified-fixed":
            case QUESTION_OP: // questions to the swarm (ADR 0039) share the table; their IDs are ASK-
              yield* sql`INSERT OR IGNORE INTO implementer_entries (id, kind, subject, author, version, supersedes, category, body, link, round_task, why, at)
                VALUES (${e.object}, ${s("kind")}, ${s("subject")}, ${Number(d.author)}, ${Number(d.version ?? 1)}, ${s("supersedes")}, ${s("category")}, ${s("body") ?? ""}, ${s("link")}, ${s("round_task")}, ${s("why")}, ${e.at})`;
              bumpCounter(ctx, e.object.split("-")[0] as string, parseIdNumber(e.object) ?? 0);
              break;
            case QUEUE_OP: // ADR 0041: the question waits in the review queue
              yield* sql`INSERT OR IGNORE INTO question_reviews (question, decision, queued_at) VALUES (${e.object}, 'pending', ${e.at})`;
              break;
            case REVIEW_OP: // ADR 0041: a maintainer approved or rejected it (the approved task comes from task.synthesize)
              yield* sql`UPDATE question_reviews SET decision = ${e.new_state ?? "rejected"}, reason = ${s("reason")}, note = ${s("note")}, by = ${d.by === undefined || d.by === null ? null : Number(d.by)}, decided_at = ${e.at} WHERE question = ${e.object}`;
              break;
            case "person.profile":
              // Older entries also carried employers/funders/author ties; those are ignored (ADR 0019).
              yield* sql`UPDATE people SET capability = ${JSON.stringify(d.capability ?? {})} WHERE id = ${Number(e.object.slice(1))}`;
              break;
            case "person.cooldown":
              yield* sql`UPDATE people SET cooldown_until = ${s("cooldown_until")} WHERE id = ${Number(e.object.slice(1))}`;
              break;
            case "control.clear-lease-penalty": {
              const id = Number(e.object.slice(1));
              const since = s("since") ?? e.at;
              if (Number.isInteger(id) && id > 0) {
                const scope = `penalty-reset:${id}`;
                const value = JSON.stringify({ since });
                yield* sql`INSERT INTO controls (scope, value, reason, by, at) VALUES (${scope}, ${value}, ${e.reason ?? ""}, ${e.actor}, ${e.at})
                  ON CONFLICT(scope) DO UPDATE SET value = excluded.value, reason = excluded.reason, by = excluded.by, at = excluded.at`;
                yield* sql`UPDATE people SET cooldown_until = NULL WHERE id = ${id}`;
              }
              break;
            }
            case "task.flag":
              yield* sql`UPDATE tasks SET flagged = 1 WHERE id = ${e.object}`;
              break;
            case "task.state":
              // Only the moves that depend on lease history the rebuild's import cannot see (ADR 0037 amendment,
              // dispatch-3): an answered question retired, or reopened when its answer left main.
              // The same holds for a question-sourcing task the API closed (ADR 0040).
              if (e.reason === ROUND_SUPERSEDED) {
                // A review round retired when its finding moved to a later round (issue 1563). The rebuild's import gives
                // generated tasks new IDs, so the entry's ID alone may name another task here: the subject and round
                // must match too. When the import made no task for the old round, nothing is updated.
                const subj = s("subject");
                const escSubj = `${subj}${ESCALATION_SUFFIX}`;
                yield* sql`UPDATE tasks SET base_state = ${e.new_state} WHERE id = ${e.object} AND synthetic = 1 AND kind = 'finding-review' AND subject IN (${subj}, ${escSubj}) AND subject_round = ${Number(d.prior_round)}`;
                break;
              }
              if (e.reason === FOLLOW_UP_RESTORED) {
                const subj = s("subject");
                if (subj) {
                  yield* sql`UPDATE tasks SET base_state = 'open', backlog = ${d.backlog === true ? 1 : 0} WHERE synthetic = 1 AND kind = 'lead-research' AND subject = ${subj}`;
                }
                break;
              }
              if (e.reason !== ANSWERED_RETIRED && e.reason !== ANSWER_REVERTED && e.reason !== "misalignment-decided" && !SOURCING_CLOSE_REASONS.includes(e.reason ?? "")) continue;
              yield* sql`UPDATE tasks SET base_state = ${e.new_state} WHERE id = ${e.object}`;
              break;
            default:
              if (replayAutoReview(ctx, e)) break; // ADR 0035: designations, confirmations, clears
              if (replayWindow(ctx, e)) break; // ADR 0041: promotions, the first trim, flags cleared
              if (replayGraveyardMissionAudit(ctx, e)) break;
              continue;
          }
          replayed++;
        }
      }),
    );
    // Counters: never re-issue an ID that appears anywhere in the replayed state.
    const ids = runSqlRead(
      db,
      Effect.gen(function* () {
        const sql = yield* SqlClient.SqlClient;
        const leaseRows = yield* sql<{ id: string }>`SELECT id FROM leases`;
        const leaseIdRows = yield* sql<{ id: string }>`SELECT id FROM lease_ids`;
        const taskRows = yield* sql<{ id: string }>`SELECT id FROM tasks`;
        return [...leaseRows, ...leaseIdRows, ...taskRows];
      }),
    );
    for (const { id } of ids) {
      const n = parseIdNumber(id);
      if (n === null) continue;
      bumpCounter(ctx, id.split("-")[0] as string, n); // a generated task's ID moves the generated counter, not TASK
    }
    // The replayed IDs can leave the `TASK` counter past the generated-range floor: put it back in range (issue 3363).
    repairTaskCounters(ctx);
  });
  return { ok: true, replayed };
}

// ---- intake HTML fallback (REQ-1211, REQ-579) ----------------------------------------------------------

export const INTAKE_CSP = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'";

const esc = (s: string): string => s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c] as string);

/** Link-preview tags matching the static site's layout (site/src/layouts/Base.astro): canonical, Open Graph, Twitter, icons. */
export function shareMeta(siteOrigin: string, title: string, description: string, path: string): string {
  const origin = siteOrigin.replace(/\/+$/, "");
  const url = esc(`${origin}${path}`), image = esc(`${origin}/og.png`), t = esc(title), d = esc(description);
  const alt = "shrincs.review: Open security review of SHRINCS";
  return [
    `<link rel="canonical" href="${url}">`,
    `<meta property="og:type" content="website">`,
    `<meta property="og:site_name" content="shrincs.review">`,
    `<meta property="og:title" content="${t}">`,
    `<meta property="og:description" content="${d}">`,
    `<meta property="og:url" content="${url}">`,
    `<meta property="og:image" content="${image}">`,
    `<meta property="og:image:type" content="image/png">`,
    `<meta property="og:image:width" content="1200">`,
    `<meta property="og:image:height" content="630">`,
    `<meta property="og:image:alt" content="${alt}">`,
    `<meta name="twitter:card" content="summary_large_image">`,
    `<meta name="twitter:title" content="${t}">`,
    `<meta name="twitter:description" content="${d}">`,
    `<meta name="twitter:image" content="${image}">`,
    `<meta name="twitter:image:alt" content="${alt}">`,
    `<link rel="icon" href="/favicon.svg" type="image/svg+xml">`,
    `<link rel="icon" href="/favicon-32.png" type="image/png" sizes="32x32">`,
    `<link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180">`,
  ].join("\n");
}

/** Unreviewed text as it was written, escaped and in paragraphs. */
function plainText(s: string): string {
  return s.split(/(?:\r?\n[ \t]*){2,}/).filter((p) => p.trim()).map((p) => `<p>${esc(p.trim()).replace(/\r?\n/g, "<br>\n")}</p>`).join("\n");
}

export function renderIntake(ctx: Ctx, id: string): { status: number; html: string } {
  const row = /^FND-\d{6,}$/.test(id)
    ? runSqlRead(
        ctx.db,
        Effect.gen(function* () {
          const sql = yield* SqlClient.SqlClient;
          const rows = yield* sql<{ id: string; pr_url: string; title: string; claim: string; body: string; finding_type: string; claimed_severity: string; author: number; author_login: string; received_at: string; state: string; redaction: string | null }>`SELECT * FROM intake WHERE id = ${id}`;
          return rows[0];
        }),
      )
    : undefined;
  const page = (title: string, main: string) => `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark"><meta name="robots" content="noindex, nofollow"><title>${esc(title)} · shrincs.review</title>
${shareMeta(ctx.config.siteOrigin, `${title} · shrincs.review`, "Unmerged finding intake on shrincs.review, an open security review of SHRINCS. Not reviewed.", `/findings/${encodeURIComponent(id)}/`)}</head>
<body><header><a href="/">shrincs.review</a> · <a href="/findings">Findings</a></header><main>${main}</main>
<footer><p>Contributor content is untrusted data. Licensed MIT.</p></footer></body></html>`;
  if (!row || row.state === "merged") return { status: 404, html: page("Not found", `<h1>Not found</h1><p>No intake item ${esc(id)}. Merged findings are on the static site.</p>`) };
  if (row.state === "redacted") {
    const r = parseJson<{ category: string; content_sha256: string; reason: string }>(row.redaction, { category: "", content_sha256: "", reason: "" });
    return { status: 200, html: page(`${row.id} (redacted)`, `<h1>${esc(row.id)}: redacted</h1><p>Category: ${esc(r.category)}</p><p>Content SHA-256: <code>${esc(r.content_sha256)}</code></p><p>Reason: ${esc(r.reason)}</p>`) };
  }
  const safePrUrl = /^https:\/\/github\.com\/[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+\/pull\/\d+$/.test(row.pr_url);
  const prCell = safePrUrl
    ? `<a href="${esc(row.pr_url)}" rel="ugc nofollow noopener">${esc(row.pr_url)}</a>`
    : `<code>${esc(row.pr_url)}</code>`;
  const main = `<article>
<p><strong>State:</strong> ${esc(row.state)} (unmerged pull request; not reviewed)</p>
<h1>[UNVERIFIED CLAIM] ${esc(row.id)}: ${esc(row.title)}</h1>
<dl><dt>Type</dt><dd>${esc(row.finding_type)}</dd><dt>Claimed severity</dt><dd>[UNVERIFIED CLAIM] claimed ${esc(row.claimed_severity)}</dd>
<dt>Author</dt><dd><a href="/people/u${row.author}">${esc(row.author_login || `u${row.author}`)}</a></dd><dt>Received</dt><dd>${esc(row.received_at)}</dd>
<dt>Pull request</dt><dd>${prCell}</dd></dl>
<section><h2>Claim</h2>${plainText(row.claim)}</section>
<section><h2>Body</h2>${plainText(row.body)}</section></article>`;
  return { status: 200, html: page(`[UNVERIFIED CLAIM] ${row.id}`, main) };
}

export const canonicalJson = canonical;
