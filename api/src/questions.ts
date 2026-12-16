// Questions to the swarm (ADR 0039; owner decision 2026-12-12; ADR 0041, owner decision 2026-12-13). Any signed-in
// person can put a question before the agents with POST /api/v1/questions or the MCP tool ask_question. From a person
// at T1 or above, a maintainer or an implementer it becomes an open lead-research task at once. From a tier named in
// `questions.review_tiers` (T0 observers) it first waits in the review queue: public, with no task, until a maintainer
// approves it (the task opens) or rejects it (POST /api/v1/admin/questions/review). Both paths use the same machinery
// as implementer focus (api/src/implementers.ts storeAsk): add-only storage, content and bidi lints, the untrusted envelope on every
// read, the public audit entry, the synthetic task, asker-cannot-claim and the daily cap (`policy/rates.yaml`
// `questions`). Credit follows ADR 0033: `follow_up_credit` only when someone else's finding from the task is accepted
// (api/src/settle.ts followUpCredit).
import { Effect } from "effect";
import { SqlClient } from "effect/sql";
import { deriveFollowUps, envelope, followUpPolicy, newBoundary, QUESTION_TEXT_MAX, QUESTION_TITLE_MAX, QUESTION_WHY_MAX, similar, type SnapshotQuestion } from "@shrincs/checker";
import type { Ctx } from "./context.ts";
import { tx } from "./db.ts";
import { appendAudit } from "./audit.ts";
import { askPolicy, asksToday, contributorText, dailyCap, isImplementer, openAskTask, QUESTION_ASK, storeAsk, type EntryRow } from "./implementers.ts";
import { effectiveTier, isMaintainer, requirePerson, syncException, type PersonRow } from "./people.ts";
import { afterSourcedQuestion, checkSourcedQuestion, requireSourcingRoom, sourcedDuplicateOf, sourcingLeaseFor, SOURCED_SUBJECT_PREFIX } from "./replenish.ts";
import { runSqlSync } from "./sqlite-client.ts";
import { runSqlRead } from "./sqlite-reads.ts";
import { liveState, taskRow } from "./tasks.ts";
import { ApiError, iso } from "./util.ts";

export const QUESTION_LABEL = "Question";
export const TITLE_MAX = QUESTION_TITLE_MAX;
export const QUESTION_MAX = QUESTION_TEXT_MAX;
export const WHY_MAX = QUESTION_WHY_MAX;
const TARGETS_MAX = 20;
const TARGET_RE = /^[A-Z]{3,5}-[A-Za-z0-9.-]{1,120}$/;
const FIELDS = new Set(["title", "question", "why", "targets", "lease"]);
/** Task states after which a question no longer counts as open (for duplicates and on the site). */
const CLOSED = new Set(["done", "retired"]);

/** Stored body is "title\n\nquestion" (the title is one line). */
function split(body: string): { title: string; question: string } {
  const cut = body.indexOf("\n\n");
  return cut >= 0 ? { title: body.slice(0, cut), question: body.slice(cut + 2) } : { title: body, question: "" };
}

function taskStateOf(ctx: Ctx, id: string | null): { state: string | null; priority: number | null } {
  const t = id ? taskRow(ctx, id) : undefined;
  return t ? { state: liveState(ctx, t), priority: t.priority } : { state: null, priority: null };
}

/** Audit op: a question entered the review queue (ADR 0041). */
export const QUEUE_OP = "question.queue";
/** Audit op: a maintainer approved or rejected a queued question (ADR 0041). `new_state` is the decision. */
export const REVIEW_OP = "question.review";
/** Why a queued question is rejected. The review only checks that a question is minimally sensible, new and not abuse. */
export const REJECT_REASONS = ["not-sensible", "duplicate", "spam", "off-topic", "abuse"] as const;
const NOTE_MAX = 300;
const REVIEW_BATCH_MAX = 100;

/** The review queue's policy (`policy/rates.yaml` `questions`): which tiers wait for review, and the queue's caps. */
export interface QueuePolicy { review_tiers: string[]; queue_per_person_per_day: number; queue_max_pending: number }
export function queuePolicy(ctx: Ctx): QueuePolicy {
  const p = ((ctx.policy.rates as Record<string, unknown>).questions ?? {}) as Partial<QueuePolicy>;
  return {
    review_tiers: Array.isArray(p.review_tiers) ? p.review_tiers.map(String) : ["T0"],
    queue_per_person_per_day: typeof p.queue_per_person_per_day === "number" ? p.queue_per_person_per_day : 10,
    queue_max_pending: typeof p.queue_max_pending === "number" ? p.queue_max_pending : 500,
  };
}

interface ReviewRow { question: string; decision: "pending" | "approved" | "rejected"; reason: string | null; note: string | null; by: number | null; queued_at: string; decided_at: string | null }

/** Anyone signed in may ask (ADR 0041); only a suspended account is refused. */
function requireAsker(ctx: Ctx, person: number, requestId: string): PersonRow {
  const p = syncException(ctx, requirePerson(ctx, person), requestId);
  if (p.suspended_reason) throw new ApiError("not-eligible", "suspended");
  return p;
}

/** Implementers and maintainers ask without a daily cap and never wait in the queue (owner decision 2026-12-13). */
function uncapped(ctx: Ctx, person: number): boolean {
  return isImplementer(ctx, person) || isMaintainer(ctx, person);
}

function pendingCount(ctx: Ctx): number {
  return runSqlRead(
    ctx.db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      const rows = yield* sql<{ n: number }>`SELECT COUNT(*) AS n FROM question_reviews WHERE decision = 'pending'`;
      return rows[0]?.n ?? 0;
    }),
  );
}

/** Questions this person sent to the review queue today (UTC), whatever became of them. */
function queuedToday(ctx: Ctx, person: number): number {
  const day = iso(ctx.now()).slice(0, 10);
  return runSqlRead(
    ctx.db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      const rows = yield* sql<{ n: number }>`SELECT COUNT(*) AS n FROM question_reviews r JOIN implementer_entries e ON e.id = r.question WHERE e.author = ${person} AND substr(r.queued_at, 1, 10) = ${day}`;
      return rows[0]?.n ?? 0;
    }),
  );
}

function targetsOf(v: unknown): string[] {
  if (v === undefined || v === null) return [];
  if (!Array.isArray(v) || v.length > TARGETS_MAX || !v.every((x) => typeof x === "string" && TARGET_RE.test(x))) {
    throw new ApiError("invalid-input", `targets: up to ${TARGETS_MAX} record IDs (e.g. ["FND-000012", "SPC-wots-c"])`);
  }
  return [...new Set(v as string[])];
}

/**
 * The open question or follow-up this one nearly repeats, if any: the follow-up rule (ADR 0016; `follow_ups.similarity`
 * and `min_tokens`) against open questions (ASK-, those waiting in the review queue included), implementer focus
 * questions (IMN-) and open follow-ups (LEAD-auto-). Rejected questions and `except` (the question itself, when a
 * queued one is approved) are not compared.
 */
export function duplicateOf(ctx: Ctx, title: string, question: string, except: string | null = null): string | null {
  const p = followUpPolicy(ctx.policy);
  const hit = (texts: string[]) => texts.some((t) => similar(t, title, p) || similar(t, question, p));
  const { rejectedRows, entries } = runSqlRead(
    ctx.db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      const rejectedRows = yield* sql<{ question: string }>`SELECT question FROM question_reviews WHERE decision = 'rejected'`;
      const entries = yield* sql<EntryRow>`SELECT * FROM implementer_entries WHERE kind IN ('question', 'focus') ORDER BY at, id`;
      return { rejectedRows, entries };
    }),
  );
  const rejected = new Set(rejectedRows.map((r) => r.question));
  for (const e of entries) {
    if (e.id === except || rejected.has(e.id)) continue;
    const { state } = taskStateOf(ctx, e.round_task);
    if (state !== null && CLOSED.has(state)) continue;
    const s = split(e.body);
    if (hit([s.title, s.question])) return e.id;
  }
  for (const d of ctx.repo ? deriveFollowUps(ctx.repo) : []) {
    if (d.state === "proposed" && hit([d.title, d.question])) return d.id;
  }
  return null;
}

function secondsToNextUtcDay(now: Date): number {
  const next = Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate() + 1);
  return Math.max(1, Math.ceil((next - now.getTime()) / 1000));
}

/**
 * POST /api/v1/questions `{title, question, why?, targets?}` (and the MCP tool ask_question). From a person at T1 or
 * above it opens a lead-research task at once (no approval step), up to `questions.auto_tasks_per_person_per_day` per
 * person per UTC day; past that the request is refused. Implementers and maintainers have no daily cap. From a tier in
 * `questions.review_tiers` (T0) the question is stored and waits in the review queue (ADR 0041): no task until a
 * maintainer approves it; at most `queue_per_person_per_day` per person per UTC day and `queue_max_pending` waiting
 * in total.
 *
 * With `lease` (ADR 0040) the question is part of a question-sourcing batch: `lease` is the caller's active sourcing
 * lease. Such a question names the part the lease is about in `targets`, is written in plain words with no project
 * identifiers, is checked against all existing work (not only open questions), does not count toward the caller's
 * daily limit, and counts toward the batch (`dispatch.replenish.questions_per_task`), which ends the lease when full.
 */
export function askQuestion(ctx: Ctx, person: number, body: Record<string, unknown>, requestId: string): Record<string, unknown> {
  const asker = requireAsker(ctx, person, requestId);
  const unknown = Object.keys(body).filter((k) => !FIELDS.has(k));
  if (unknown.length) throw new ApiError("invalid-input", `unknown field ${unknown[0]}: send title, question, why (optional), targets (optional), lease (only under a question-sourcing lease)`);
  const title = contributorText(ctx, body.title, "title", 3, TITLE_MAX);
  if (/[\r\n]/.test(title)) throw new ApiError("invalid-input", "title: one line");
  const question = contributorText(ctx, body.question, "question", 3, QUESTION_MAX);
  const why = body.why === undefined || body.why === null || body.why === "" ? null : contributorText(ctx, body.why, "why", 3, WHY_MAX);
  const targets = targetsOf(body.targets);
  const pol = askPolicy(ctx, QUESTION_ASK);
  if (!pol.auto_task) throw new ApiError("not-eligible", "questions-closed: policy/rates.yaml questions.auto_task is off");
  const hasLease = body.lease !== undefined && body.lease !== null;
  return tx(ctx.db, () => {
    const src = hasLease ? sourcingLeaseFor(ctx, person, body.lease) : null;
    if (src) {
      checkSourcedQuestion(src, title, question, targets);
      requireSourcingRoom(ctx, src);
    }
    const free = uncapped(ctx, person);
    const qp = queuePolicy(ctx);
    const queued = !src && !free && qp.review_tiers.includes(effectiveTier(ctx, asker));
    if (queued) {
      if (queuedToday(ctx, person) >= qp.queue_per_person_per_day) {
        throw new ApiError("limit-reached", `questions-per-day: at most ${qp.queue_per_person_per_day} questions per person per UTC day go to the review queue (policy/rates.yaml questions.queue_per_person_per_day)`, secondsToNextUtcDay(ctx.now()));
      }
      if (pendingCount(ctx) >= qp.queue_max_pending) {
        throw new ApiError("limit-reached", `question-queue-full: ${qp.queue_max_pending} questions are waiting for review (policy/rates.yaml questions.queue_max_pending); try again later`, 3600);
      }
    } else if (!src && !free && asksToday(ctx, QUESTION_ASK, person) >= dailyCap(pol)) {
      throw new ApiError("limit-reached", `questions-per-day: at most ${pol.auto_tasks_per_person_per_day} questions per person per UTC day (policy/rates.yaml questions)`, secondsToNextUtcDay(ctx.now()));
    }
    const dup = duplicateOf(ctx, title, question) ?? (src ? sourcedDuplicateOf(ctx, title, question) : null);
    if (dup && src) throw new ApiError("invalid-input", `duplicate-of ${dup}: existing work already asks or answers this (follow_ups.similarity); it is not counted toward the batch`, undefined, 409);
    if (dup) throw new ApiError("invalid-input", `duplicate-of ${dup}: an open question or follow-up already asks this (follow_ups.similarity); add to that one instead`, undefined, 409);
    if (queued) {
      const { entry } = storeAsk(ctx, QUESTION_ASK, person, { title, question, why, targets, subject: "general" }, false, requestId);
      const at = iso(ctx.now());
      runSqlSync(
        ctx.db,
        Effect.gen(function* () {
          const sql = yield* SqlClient.SqlClient;
          yield* sql`INSERT INTO question_reviews (question, decision, queued_at) VALUES (${entry.id}, 'pending', ${at})`;
        }),
      );
      appendAudit(ctx.db, { at, actor: `u${person}`, op: QUEUE_OP, object: entry.id, prior_state: null, new_state: "pending", request_id: requestId, data: { tier: effectiveTier(ctx, asker) } });
      return {
        question: queuedView(ctx, entry), state: "pending-review", task: null,
        approval: "a maintainer checks that it is minimally sensible, new and not spam; once approved it joins the question list and its task opens for the swarm",
        queue: { position: pendingCount(ctx), list: "GET /api/v1/questions/queue" },
        you: "Nothing more to do. You cannot claim the task. If someone else's finding from it is accepted you earn the follow-up credit (ADR 0033).",
      };
    }
    const { entry, task } = storeAsk(ctx, QUESTION_ASK, person, { title, question, why, targets, subject: src ? `${SOURCED_SUBJECT_PREFIX}${src.lease.id}` : "general" }, true, requestId);
    return {
      ...(src ? { sourcing: afterSourcedQuestion(ctx, src, requestId) } : {}),
      question: questionView(ctx, entry), state: "open", task,
      approval: "none needed: the task is open for the swarm to claim",
      you: "You cannot claim this task. If someone else's finding from it is accepted you earn the follow-up credit (ADR 0033).",
    };
  });
}

export function questionView(ctx: Ctx, r: EntryRow, b = newBoundary()): SnapshotQuestion {
  const s = split(r.body);
  const t = taskStateOf(ctx, r.round_task);
  const askerLogin = runSqlRead(
    ctx.db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      const rows = yield* sql<{ login: string }>`SELECT login FROM people WHERE id = ${r.author}`;
      return rows[0]?.login ?? null;
    }),
  );
  return {
    id: r.id, label: QUESTION_LABEL, asker: r.author,
    asker_login: askerLogin,
    at: r.at, targets: r.link ? r.link.split(",") : [], task: r.round_task, task_state: t.state,
    state: t.state !== null && CLOSED.has(t.state) ? "closed" : "open", priority: t.priority,
    title: envelope(s.title, r.id, r.author, b), question: envelope(s.question, r.id, r.author, b),
    why: r.why === null ? null : envelope(r.why, r.id, r.author, b),
  };
}

/**
 * Every question on the formal list, oldest first, one envelope boundary per response (GET /api/v1/questions,
 * snapshot, export). A question waiting in the review queue or rejected there is not on it (ADR 0041).
 */
export function questionViews(ctx: Ctx, boundary = newBoundary(), target?: string): SnapshotQuestion[] {
  const rows = runSqlRead(
    ctx.db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      return yield* sql<EntryRow>`SELECT * FROM implementer_entries WHERE kind = 'question' AND id NOT IN (SELECT question FROM question_reviews WHERE decision != 'approved') ORDER BY at, id`;
    }),
  );
  const kept = target ? rows.filter((r) => (r.link ? r.link.split(",") : []).includes(target)) : rows;
  return kept.map((r) => questionView(ctx, r, boundary));
}

// ---- the review queue (ADR 0041) -------------------------------------------------------------------------------

export type QueuedQuestion = Omit<SnapshotQuestion, "state" | "task" | "task_state" | "priority"> & { state: "pending-review"; queued_at: string };

function queuedView(ctx: Ctx, r: EntryRow, b = newBoundary()): QueuedQuestion {
  const { state: _s, task: _t, task_state: _ts, priority: _p, ...rest } = questionView(ctx, r, b);
  const q = runSqlRead(
    ctx.db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      const rows = yield* sql<ReviewRow>`SELECT * FROM question_reviews WHERE question = ${r.id}`;
      return rows[0];
    }),
  );
  return { ...rest, state: "pending-review", queued_at: q?.queued_at ?? r.at };
}

/** How a maintainer decides queued questions; served with the queue. */
function howToReview(): Record<string, unknown> {
  return {
    route: "POST /api/v1/admin/questions/review",
    auth: "a maintainer's fresh browser session (Origin and CSRF token) and an Idempotency-Key header",
    operator: "on the API host: hostctl control with {\"action\": \"question-review\", \"maintainer\": <maintainer id>, \"reason\": \"...\", \"decisions\": [...]} (ADR 0030)",
    body: { decisions: `up to ${REVIEW_BATCH_MAX} of {"id": "ASK-...", "decision": "approve" | "reject", "reason": one of ${REJECT_REASONS.join(" | ")} (reject only), "note": optional, at most ${NOTE_MAX} characters, "force": true to approve a near-duplicate}` },
    check: ["minimally sensible: a question about SHRINCS, its specification, proofs, implementations or deployment that someone could answer with evidence", "new: not already asked or answered (duplicate_check)", "not spam, abuse or a flood from one account"],
    not_checked: "whether the question is important or well worded: the swarm decides that by working it",
  };
}

/**
 * GET /api/v1/questions/queue (public, like every record here): the questions waiting for review, oldest first, the
 * counts, and the most recent decisions. A rejected question's text is not repeated here; it stays in the audit log.
 */
export function queueView(ctx: Ctx, boundary = newBoundary()): Record<string, unknown> {
  const { pendingRows, countRows, decidedRows } = runSqlRead(
    ctx.db,
    Effect.gen(function* () {
      const sql = yield* SqlClient.SqlClient;
      const pendingRows = yield* sql<EntryRow>`SELECT e.* FROM implementer_entries e JOIN question_reviews r ON r.question = e.id WHERE r.decision = 'pending' ORDER BY r.queued_at, e.id`;
      const countRows = yield* sql<{ decision: string; n: number }>`SELECT decision, COUNT(*) AS n FROM question_reviews GROUP BY decision`;
      const decidedRows = yield* sql<ReviewRow & { author: number; round_task: string | null }>`SELECT r.*, e.author, e.round_task FROM question_reviews r JOIN implementer_entries e ON e.id = r.question WHERE r.decision != 'pending' ORDER BY r.decided_at DESC, r.question DESC LIMIT 50`;
      return { pendingRows, countRows, decidedRows };
    }),
  );
  const pending = pendingRows.map((r) => queuedView(ctx, r, boundary));
  const counts = Object.fromEntries(countRows.map((r) => [r.decision, r.n]));
  const decided = decidedRows.map((r) => ({ id: r.question, asker: r.author, decision: r.decision, reason: r.reason, note: r.note, by: r.by, at: r.decided_at, task: r.round_task }));
  const qp = queuePolicy(ctx);
  return {
    counts: { pending: counts.pending ?? 0, approved: counts.approved ?? 0, rejected: counts.rejected ?? 0 },
    limits: { review_tiers: qp.review_tiers, per_person_per_utc_day: qp.queue_per_person_per_day, max_pending: qp.queue_max_pending },
    pending, recent_decisions: decided, review: howToReview(),
  };
}

/**
 * POST /api/v1/admin/questions/review `{decisions: [{id, decision, reason?, note?, force?}]}` (maintainers). Approve:
 * the question joins the formal list and its lead-research task opens, with the asker as its subject author. Reject:
 * the question never gets a task; `reason` is required. Each decision is its own transaction, so one bad item does
 * not undo the others; the result says what happened to each. A decision is final (add-only): a wrongly rejected
 * question is asked again.
 */
export function reviewQuestions(ctx: Ctx, maintainer: number, body: Record<string, unknown>, requestId: string): Record<string, unknown> {
  const list = body.decisions;
  if (!Array.isArray(list) || list.length === 0 || list.length > REVIEW_BATCH_MAX) throw new ApiError("invalid-input", `decisions: 1 to ${REVIEW_BATCH_MAX} of {id, decision, reason?, note?, force?}`);
  const results = list.map((raw): Record<string, unknown> => {
    const d = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
    const id = typeof d.id === "string" ? d.id : "";
    try {
      if (d.decision !== "approve" && d.decision !== "reject") throw new ApiError("invalid-input", "decision: approve | reject");
      const note = d.note === undefined || d.note === null || d.note === "" ? null : contributorText(ctx, d.note, "note", 3, NOTE_MAX);
      return tx(ctx.db, () => {
        const { row, entry: e } = runSqlRead(
          ctx.db,
          Effect.gen(function* () {
            const sql = yield* SqlClient.SqlClient;
            const row = (yield* sql<ReviewRow>`SELECT * FROM question_reviews WHERE question = ${id}`)[0];
            const entry = row
              ? (yield* sql<EntryRow>`SELECT * FROM implementer_entries WHERE id = ${id} AND kind = 'question'`)[0]
              : undefined;
            return { row, entry };
          }),
        );
        if (!row || !e) throw new ApiError("invalid-input", "id: not a question in the review queue");
        if (row.decision !== "pending") throw new ApiError("invalid-input", `already ${row.decision}`);
        const at = iso(ctx.now());
        if (d.decision === "reject") {
          if (!(REJECT_REASONS as readonly unknown[]).includes(d.reason)) throw new ApiError("invalid-input", `reason: ${REJECT_REASONS.join(" | ")}`);
          const reason = d.reason as string;
          runSqlSync(
            ctx.db,
            Effect.gen(function* () {
              const sql = yield* SqlClient.SqlClient;
              yield* sql`UPDATE question_reviews SET decision = 'rejected', reason = ${reason}, note = ${note}, by = ${maintainer}, decided_at = ${at} WHERE question = ${id}`;
            }),
          );
          appendAudit(ctx.db, { at, actor: `u${maintainer}`, op: REVIEW_OP, object: id, prior_state: "pending", new_state: "rejected", reason, request_id: requestId, data: { reason: d.reason, note, by: maintainer, asker: e.author } });
          return { id, decision: "rejected", reason: d.reason };
        }
        const s = split(e.body);
        const dup = d.force === true ? null : duplicateOf(ctx, s.title, s.question, id);
        if (dup) throw new ApiError("invalid-input", `duplicate-of ${dup}: reject it with reason "duplicate", or approve with "force": true`);
        const task = openAskTask(ctx, QUESTION_ASK, e, requestId, `u${maintainer}`);
        runSqlSync(
          ctx.db,
          Effect.gen(function* () {
            const sql = yield* SqlClient.SqlClient;
            yield* sql`UPDATE question_reviews SET decision = 'approved', note = ${note}, by = ${maintainer}, decided_at = ${at} WHERE question = ${id}`;
          }),
        );
        appendAudit(ctx.db, { at, actor: `u${maintainer}`, op: REVIEW_OP, object: id, prior_state: "pending", new_state: "approved", request_id: requestId, data: { note, by: maintainer, asker: e.author, task } });
        return { id, decision: "approved", task };
      });
    } catch (err) {
      if (err instanceof ApiError) return { id, error: err.reason ?? err.category };
      throw err;
    }
  });
  return { results, pending: pendingCount(ctx) };
}

/** How to ask, served with the list (same text as /questions/ and llms.txt). */
export function howToAsk(ctx: Ctx) {
  const pol = askPolicy(ctx, QUESTION_ASK);
  const qp = queuePolicy(ctx);
  return {
    route: "POST /api/v1/questions",
    mcp: "the ask_question tool of POST /api/v1/mcp with the same bearer token (no Idempotency-Key); draft_question and the ask-question prompt help word it",
    auth: "Authorization: Bearer <access token> (protocol Part 3 device sign-in) and an Idempotency-Key header",
    who: `any signed-in person. T1 or above, maintainers and implementers: the task opens at once. ${qp.review_tiers.join(", ") || "No tier"}: the question waits in the review queue (GET /api/v1/questions/queue) until a maintainer approves it`,
    body: { title: `required, one line, at most ${TITLE_MAX} characters`, question: `required, at most ${QUESTION_MAX} characters`, why: `optional, at most ${WHY_MAX} characters`, targets: "optional list of record IDs", lease: "only under a question-sourcing lease (ADR 0040): your lease ID; the question then counts toward that batch, not toward your daily limit" },
    limits: { per_person_per_utc_day: pol.auto_tasks_per_person_per_day, implementers_and_maintainers: "no daily cap", queued_per_person_per_utc_day: qp.queue_per_person_per_day, queue_max_pending: qp.queue_max_pending, open: pol.auto_task },
    result: "an open lead-research task at once, or after approval for a queued question; the asker cannot claim it; near-duplicates of open questions and follow-ups are refused with the existing ID",
  };
}
