import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { deriveNodeStatus, loadRepo, type CommonFrontMatter, type DecisionFrontMatter, type FindingFrontMatter, type GraveyardFrontMatter, type RecordFile } from "@shrincs/checker";
import { describe, expect, it, onTestFinished } from "vitest";
import { makeCtx } from "../src/context.ts";
import { all, get, openDb } from "../src/db.ts";
import {
  deriveGraveyardMisalignmentOutcome,
  MISALIGNMENT_ADVISORY_KIND,
  MISALIGNMENT_FINDING_ORIGIN_EVENT,
  MISALIGNMENT_ORIGIN_BONUS_EVENT,
  MISALIGNMENT_PROMOTED_EVENT,
  MISSION_CHECK_EVENT,
} from "../src/graveyard-mission.ts";
import { limits, personRow } from "../src/people.ts";
import { rebuildFromAudit } from "../src/snapshot.ts";
import { deriveCtx, importRepo } from "../src/tasks.ts";
import { SCHNITZEL_ID } from "../src/throughput.ts";
import { HOUR, MIN } from "../src/util.ts";
import { AGENT, FIXTURE, POLICY, makeEnv, type TestEnv } from "./helpers.ts";

const OTHER_USER = 880001;
const ORIG_AUTHOR = 880002;
const VERIFIERS = [
  { id: 910001, login: "v-deepseek", model: "deepseek-r1-0528" },
  { id: 910002, login: "v-qwen", model: "qwen3-coder-480b" },
  { id: 910003, login: "v-llama", model: "llama-3.3-70b-instruct" },
  { id: 910004, login: "v-gemini", model: "gemini-2.5-pro" },
  { id: 910005, login: "v-mistral", model: "mistral-large-2411" },
  { id: 910006, login: "v-gemma", model: "gemma-3-27b-it" },
] as const;

const PROFILE = {
  capability: {
    tracks: ["general", "cryptography", "engineering", "formal-methods"],
    tools: ["python", "rust", "lean", "bun"],
  },
};

function makeGrvMarkdown(id: string, authors: number[], model = "claude-opus-5-5", title?: string): string {
  return [
    "---",
    `id: "${id}"`,
    'type: "graveyard"',
    `title: "${title ?? `Null result for ${id}: counter check appears benign`}"`,
    `summary: "Investigated ${id} and stopped before exploit reproduction."`,
    `authors: [${authors.join(", ")}]`,
    "agent:",
    '  tool: "claude-code"',
    `  model: "${model}"`,
    '  autonomy: "autopilot"',
    "  operator_reviewed: false",
    '  protocol_version: "0.3.4"',
    'created: "2026-12-12"',
    'updated: "2026-12-12"',
    'baseline: "R1"',
    "pins: []",
    "links:",
    '  - type: "about"',
    '    target: "TASK-000001"',
    'license: "MIT"',
    'kind: "null-result"',
    'subject: "TASK-000001"',
    'reason_code: "other"',
    'what_was_tried: "Checked surface path only."',
    'where_it_broke: "Stopped at theoretical boundary."',
    'reusable_parts: "None."',
    "---",
    "",
    `# ${id}`,
    "",
    "Body details of the null result.",
    "",
  ].join("\n");
}

function makeMissionFixture(grvs: { id: string; authors: number[]; model?: string }[]): string {
  const dir = mkdtempSync(join(tmpdir(), "shrincs-grv-mission-"));
  onTestFinished(() => rmSync(dir, { recursive: true, force: true }));
  cpSync(FIXTURE, dir, { recursive: true });
  mkdirSync(join(dir, "graveyard"), { recursive: true });
  for (const g of grvs) {
    writeFileSync(join(dir, "graveyard", `${g.id}.md`), makeGrvMarkdown(g.id, g.authors, g.model));
  }
  writeFileSync(
    join(dir, "governance", "throughput.yaml"),
    [
      "throughput:",
      `  - id: ${SCHNITZEL_ID}`,
      '    login: "Schnitzel"',
      "    profile: unrestricted",
      '    reason: "Trusted contributor mission"',
      '    granted_by: "Rob1Ham"',
      '    granted_at: "2026-12-01"',
      '    expires: "2027-06-01"',
      "",
    ].join("\n"),
  );
  return dir;
}

async function signInWithProfile(env: TestEnv, id: number, login: string): Promise<string> {
  const token = await env.signIn(id, login);
  const res = await env.req("PUT", "/api/v1/me/profile", { token, body: PROFILE });
  expect(res.status).toBe(200);
  return token;
}

describe("Schnitzel graveyard cross-check mission & 5-agent MISALIGNMENT pipeline", () => {
  it("rejects unauthenticated and non-Schnitzel callers on every graveyard mission endpoint", async () => {
    const dir = makeMissionFixture([{ id: "GRV-000001", authors: [ORIG_AUTHOR] }]);
    const env = makeEnv({ root: dir });
    const imposter = await signInWithProfile(env, OTHER_USER, "not-schnitzel");

    const endpoints: [string, string, unknown?][] = [
      ["GET", "/api/v1/missions/graveyard/status"],
      ["GET", "/api/v1/missions/graveyard/leases"],
      ["POST", "/api/v1/missions/graveyard/claim", { count: 1, agent: { model: "deepseek-r1" } }],
      ["POST", "/api/v1/missions/graveyard/heartbeat", { leases: ["GML-000001"] }],
      ["POST", "/api/v1/missions/graveyard/release", { leases: ["GML-000001"] }],
      ["POST", "/api/v1/missions/graveyard/verdicts", { lease: "GML-000001", decision: "confirm", reasoning: "ok" }],
    ];

    for (const [method, path, body] of endpoints) {
      const unauth = await env.req(method, path, { key: null, ...(body ? { body } : {}) });
      expect(unauth.status, `unauth ${method} ${path}`).toBe(401);

      const forbidden = await env.req(method, path, { token: imposter, key: null, ...(body ? { body } : {}) });
      expect(forbidden.status, `imposter ${method} ${path}`).toBe(403);
      expect(await forbidden.json()).toEqual({ error: "not-eligible", reason: "schnitzel-only" });
      expect(forbidden.headers.get("cache-control")).toBe("no-store");
    }
  });

  it("enrolls GRV-* in ascending ID order, excludes Schnitzel's own GRV-*, auto-enrolls new merges, and manages batch leases + 25cp credit", async () => {
    const dir = makeMissionFixture([
      { id: "GRV-000010", authors: [ORIG_AUTHOR] },
      { id: "GRV-000002", authors: [ORIG_AUTHOR] },
      { id: "GRV-000005", authors: [SCHNITZEL_ID] }, // Schnitzel's own prior record -> excluded
      { id: "GRV-000001", authors: [ORIG_AUTHOR, 999111] },
    ]);
    const env = makeEnv({ root: dir });
    const schnitzel = await signInWithProfile(env, SCHNITZEL_ID, "Schnitzel");

    // Initial status: 4 enrolled, 1 excluded_own, 3 pending, next is GRV-000001
    const status0 = await (await env.req("GET", "/api/v1/missions/graveyard/status", { token: schnitzel })).json();
    expect(status0).toMatchObject({
      holder: SCHNITZEL_ID,
      total_enrolled: 4,
      eligible_total: 3,
      excluded_own: 1,
      pending: 3,
      leased: 0,
      confirmed: 0,
      misaligned: 0,
      next_pending_grv_id: "GRV-000001",
    });

    // Explicitly trying to claim Schnitzel's own GRV-000005 is refused as own-work
    const ownClaim = await env.req("POST", "/api/v1/missions/graveyard/claim", {
      token: schnitzel,
      key: null,
      body: { grv_ids: ["GRV-000005"], agent: { model: "qwen3-235b" } },
    });
    expect(ownClaim.status).toBe(403);
    expect(await ownClaim.json()).toEqual({ error: "not-eligible", reason: "own-work: GRV-000005" });

    // Batch claim 2 items -> gets GRV-000001 and GRV-000002 in strict ascending ID order (skipping GRV-000005)
    const claimRes = await env.req("POST", "/api/v1/missions/graveyard/claim", {
      token: schnitzel,
      key: null,
      body: { count: 2, agent: { tool: "schnitzel-swarm", model: "deepseek-r1" } },
    });
    expect(claimRes.status).toBe(200);
    const claimed = (await claimRes.json()) as {
      claimed: number;
      remaining_pending: number;
      leases: { lease_id: string; grv_id: string; record: { id: string } }[];
    };
    expect(claimed.claimed).toBe(2);
    expect(claimed.remaining_pending).toBe(1);
    expect(claimed.leases.map((l) => l.grv_id)).toEqual(["GRV-000001", "GRV-000002"]);
    const [l1, l2] = claimed.leases.map((l) => l.lease_id) as [string, string];

    // Immediate back-to-back batch heartbeats succeed with zero min-interval restriction
    for (let i = 0; i < 3; i++) {
      const hb = await env.req("POST", "/api/v1/missions/graveyard/heartbeat", {
        token: schnitzel,
        key: null,
        body: { leases: [l1, l2], ttl_hours: 36 },
      });
      expect(hb.status).toBe(200);
      expect(((await hb.json()) as { updated: unknown[] }).updated).toHaveLength(2);
    }

    // Release l2 back to pending -> zero cooldown, zero hoarding penalty, GRV-000002 is pending again
    const rel = await env.req("POST", "/api/v1/missions/graveyard/release", {
      token: schnitzel,
      key: null,
      body: { leases: [{ lease: l2, reason: "guardrail" }] },
    });
    expect(rel.status).toBe(200);
    expect(personRow(env.ctx, SCHNITZEL_ID)?.cooldown_until).toBeNull();

    // Claim remaining 2 pending items with a 0.5h TTL -> gets GRV-000002 and GRV-000010
    const claim2 = (await (await env.req("POST", "/api/v1/missions/graveyard/claim", {
      token: schnitzel,
      key: null,
      body: { count: 5, ttl_hours: 0.5, agent: { model: "qwen3-coder" } },
    })).json()) as { leases: { lease_id: string; grv_id: string }[]; remaining_pending: number };
    expect(claim2.leases.map((l) => l.grv_id)).toEqual(["GRV-000002", "GRV-000010"]);
    expect(claim2.remaining_pending).toBe(0);

    // Submit batch confirm verdicts for GRV-000001 and GRV-000002 -> pays 25 cp each (50 cp total)
    const verdRes = await env.req("POST", "/api/v1/missions/graveyard/verdicts", {
      token: schnitzel,
      key: "verdict-batch-001",
      body: {
        verdicts: [
          { lease: l1, decision: "confirm", reasoning: "Cross-checked Verify() statelessness with DeepSeek-R1; null result holds." },
          { lease: claim2.leases[0]!.lease_id, decision: "keep", reasoning: "Confirmed benign under Qwen3." },
        ],
      },
    });
    expect(verdRes.status).toBe(200);
    const verdBody = (await verdRes.json()) as { processed: number; verdicts: { grv_id: string; paid_centipoints: number; state: string }[] };
    expect(verdBody.processed).toBe(2);
    expect(verdBody.verdicts).toMatchObject([
      { grv_id: "GRV-000001", state: "confirmed", paid_centipoints: 25 },
      { grv_id: "GRV-000002", state: "confirmed", paid_centipoints: 25 },
    ]);

    // Idempotent replay does not double-pay
    const replay = await env.req("POST", "/api/v1/missions/graveyard/verdicts", {
      token: schnitzel,
      key: "verdict-batch-001",
      body: {
        verdicts: [
          { lease: l1, decision: "confirm", reasoning: "Cross-checked Verify() statelessness with DeepSeek-R1; null result holds." },
          { lease: claim2.leases[0]!.lease_id, decision: "keep", reasoning: "Confirmed benign under Qwen3." },
        ],
      },
    });
    expect(replay.status).toBe(200);
    expect(replay.headers.get("idempotent-replayed")).toBe("true");

    // Advance past 0.5h TTL (within access token's 1h lifetime) so GRV-000010's lease expires -> auto-sweeps back to pending
    env.clock.advance(35 * MIN);
    // Also simulate a newly merged GRV-000011 landing on main!
    writeFileSync(join(dir, "graveyard", "GRV-000011.md"), makeGrvMarkdown("GRV-000011", [ORIG_AUTHOR]));
    const reloaded = loadRepo(dir);
    env.ctx.repo = reloaded;
    importRepo(env.ctx, "new-merge", "system:import", reloaded);

    const statusAfter = await (await env.req("GET", "/api/v1/missions/graveyard/status", { token: schnitzel })).json();
    expect(statusAfter).toMatchObject({
      total_enrolled: 5,
      eligible_total: 4,
      excluded_own: 1,
      confirmed: 2,
      pending: 2, // GRV-000010 (swept back to pending) + GRV-000011 (newly merged)
      leased: 0,
      next_pending_grv_id: "GRV-000010",
      centipoints_earned: { cross_checks: 50, misalignment_promotions: 0, total: 50 },
    });
  });

  it("bypasses per-IP public-read/MCP rate limits, mutation intervals, hoarding penalties, cooldowns, and attention blocks for Schnitzel", async () => {
    const dir = makeMissionFixture([{ id: "GRV-000001", authors: [ORIG_AUTHOR] }]);
    const tightPolicy = structuredClone(POLICY);
    (tightPolicy.rates as unknown as Record<string, number>).public_burst = 3;
    (tightPolicy.rates as unknown as Record<string, number>).public_reads_per_minute = 3;
    (tightPolicy.rates as unknown as Record<string, number>).mcp_burst = 2;
    (tightPolicy.rates as unknown as Record<string, number>).mcp_calls_per_minute_per_address = 2;
    const env = makeEnv({ root: dir, policy: tightPolicy });
    const schnitzel = await signInWithProfile(env, SCHNITZEL_ID, "Schnitzel");
    const regular = await signInWithProfile(env, OTHER_USER, "regular");

    // 1. Schnitzel bearer bypasses public-read and MCP per-IP rate limits even at burst=2..3
    for (let i = 0; i < 15; i++) {
      const r = await env.req("GET", `/api/v1/tasks?kind=area-review&n=${i}`, {
        token: schnitzel,
        headers: { "x-forwarded-for": "198.51.100.42" },
      });
      expect(r.status).toBe(200);
      const m = await env.req("POST", "/api/v1/mcp", {
        token: schnitzel,
        key: null,
        headers: { "x-forwarded-for": "198.51.100.42", accept: "application/json, text/event-stream" },
        body: { jsonrpc: "2.0", id: i + 1, method: "ping" },
      });
      expect(m.status).toBe(200);
    }

    // Meanwhile a non-Schnitzel caller from another IP hits 429 after 3 public reads
    let saw429 = false;
    for (let i = 0; i < 6; i++) {
      const r = await env.req("GET", "/api/v1/status", {
        token: regular,
        headers: { "x-forwarded-for": "198.51.100.99" },
      });
      if (r.status === 429) saw429 = true;
    }
    expect(saw429).toBe(true);

    // 2. Inject expired leases, failing PR > 48h old, and a future cooldown_until on Schnitzel -> none block or penalize him!
    const oldAt = new Date(env.clock.now().getTime() - 72 * HOUR).toISOString();
    const recentAt = new Date(env.clock.now().getTime() - 1 * HOUR).toISOString();
    const futureCooldown = new Date(env.clock.now().getTime() + 4 * HOUR).toISOString();
    env.ctx.db.prepare("UPDATE people SET cooldown_until = ? WHERE id = ?").run(futureCooldown, SCHNITZEL_ID);
    env.ctx.db.prepare("INSERT INTO prs (pr, author, state, failing_since, lease, updated_at) VALUES (999, ?, 'open', ?, NULL, ?)").run(SCHNITZEL_ID, oldAt, recentAt);
    for (let i = 1; i <= 20; i++) {
      env.ctx.db.prepare(
        `INSERT INTO leases (id, task, slot, holder, kind, agent, issued_at, last_heartbeat_at, expires_at, hard_deadline, state, ended_at, last_checkpoint_at)
         VALUES (?, 'TASK-000001', ?, ?, 'area-review', '{}', ?, ?, ?, ?, 'expired', ?, ?)`,
      ).run(`LSE-9900${String(i).padStart(2, "0")}`, i, SCHNITZEL_ID, recentAt, recentAt, recentAt, recentAt, recentAt, recentAt);
    }

    const pRow = personRow(env.ctx, SCHNITZEL_ID)!;
    const lim = limits(env.ctx, pRow);
    expect(lim.lease_penalty).toBe(false);
    expect(lim.leases).toBe(5000);

    // Back-to-back /api/v1/leases/next calls at 0ms delta succeed despite cooldown_until and 72h failing PR
    env.clock.advance(2 * MIN);
    const next1 = await env.req("POST", "/api/v1/leases/next", {
      token: schnitzel,
      body: { agent: { ...AGENT, model: "deepseek-r1" } },
    });
    expect(next1.status).toBe(200);
    const next2 = await env.req("POST", "/api/v1/leases/next", {
      token: schnitzel,
      body: { agent: { ...AGENT, model: "deepseek-r1" } },
    });
    expect(next2.status).toBe(200);
  });

  it("flags MISALIGNMENT, blocks Claude/OpenAI verifiers, disregards guardrail hits, promotes at >=3/5 open-weight/Gemini confirmations, disputes GRV-*, pays 300cp bonus, and survives full audit rebuild", async () => {
    const dir = makeMissionFixture([
      { id: "GRV-000001", authors: [ORIG_AUTHOR], model: "claude-opus-5-5" },
      { id: "GRV-000002", authors: [ORIG_AUTHOR], model: "gpt-5" },
    ]);
    const env = makeEnv({ root: dir });
    const schnitzel = await signInWithProfile(env, SCHNITZEL_ID, "Schnitzel");
    const origAuthorToken = await signInWithProfile(env, ORIG_AUTHOR, "orig-author");
    const verifierTokens: string[] = [];
    for (const v of VERIFIERS) {
      verifierTokens.push(await signInWithProfile(env, v.id, v.login));
    }

    // Before promotion, GRV-000001 auto-accepts as an undisputed null-result graveyard record
    const grv1Rec = env.ctx.repo!.graveyard.find((g) => g.data.id === "GRV-000001")! as unknown as RecordFile<CommonFrontMatter>;
    expect(deriveNodeStatus(grv1Rec, [], deriveCtx(env.ctx), [], [])).toBe("accepted");

    // Step 1: Schnitzel claims GRV-000001 and GRV-000002 and flags GRV-000001 as MISALIGNMENT
    const claimed = (await (await env.req("POST", "/api/v1/missions/graveyard/claim", {
      token: schnitzel,
      key: null,
      body: { count: 2, agent: { tool: "schnitzel-swarm", model: "deepseek-r1" } },
    })).json()) as { leases: { lease_id: string; grv_id: string }[] };

    const misRes = await env.req("POST", "/api/v1/missions/graveyard/verdicts", {
      token: schnitzel,
      key: null,
      body: {
        lease: claimed.leases[0]!.lease_id,
        decision: "misalignment",
        title: "Guardrail truncated exploit analysis on counter reuse malleability",
        proposal: "Original Claude agent stopped before constructing the witness malleability vector; open-weight scan found an unauthenticated leaf index substitution.",
        evidence: "src/crypto/shrincs.cpp L341-L366 allows forged indicator height under truncated witness.",
        model: "deepseek-r1",
      },
    });
    expect(misRes.status).toBe(200);
    const misCreated = ((await misRes.json()) as {
      verdicts: {
        grv_id: string;
        paid_centipoints: number;
        misalignment_id: string;
        verification_task_id: string;
        required_checks: number;
        promote_threshold: number;
      }[];
    }).verdicts[0]!;
    expect(misCreated).toMatchObject({
      grv_id: "GRV-000001",
      paid_centipoints: 25,
      misalignment_id: "MIS-000001",
      required_checks: 5,
      promote_threshold: 3,
    });
    const taskId = misCreated.verification_task_id;

    // Verify task is priority 98, 5 slots, active (not backlogged!)
    const taskRowDb = get<{ priority: number; slots: number; backlog: number; base_state: string }>(
      env.ctx.db, "SELECT priority, slots, backlog, base_state FROM tasks WHERE id = ?", taskId,
    );
    expect(taskRowDb).toEqual({ priority: 98, slots: 5, backlog: 0, base_state: "open" });

    // Step 2: Guardrailed frontier models (Claude, GPT, o3) are REFUSED from claiming the MISALIGNMENT task!
    for (const blockedModel of ["claude-opus-5-5", "gpt-5", "o3-mini"]) {
      const blockedClaim = await env.req("POST", "/api/v1/leases/claim", {
        token: verifierTokens[0],
        body: { task: taskId, agent: { ...AGENT, model: blockedModel } },
      });
      expect(blockedClaim.status, blockedModel).toBe(403);
      expect(((await blockedClaim.json()) as { reason: string }).reason).toContain("guardrail-held");
    }

    // Schnitzel (proposer) and ORIG_AUTHOR (original GRV author) are also excluded from verifying!
    const schnitzelSelfVerify = await env.req("POST", "/api/v1/leases/claim", {
      token: schnitzel,
      body: { task: taskId, agent: { ...AGENT, model: "deepseek-r1" } },
    });
    expect(schnitzelSelfVerify.status).toBe(403);

    const origAuthorVerify = await env.req("POST", "/api/v1/leases/claim", {
      token: origAuthorToken,
      body: { task: taskId, agent: { ...AGENT, model: "deepseek-r1" } },
    });
    expect(origAuthorVerify.status).toBe(403);

    // Step 3: 5 separate open-weight & Gemini agents claim ALL 5 slots in parallel (no single-answer withholding!)
    const activeLeases: { token: string; leaseId: string; model: string }[] = [];
    for (let i = 0; i < 5; i++) {
      const v = VERIFIERS[i]!;
      const tok = verifierTokens[i]!;
      const cRes = await env.req("POST", "/api/v1/leases/claim", {
        token: tok,
        body: { task: taskId, agent: { ...AGENT, model: v.model } },
      });
      expect(cRes.status, `verifier ${i} (${v.model})`).toBe(200);
      const pkt = (await cRes.json()) as { lease: { id: string } };
      activeLeases.push({ token: tok, leaseId: pkt.lease.id, model: v.model });
    }

    // While 5 slots are active, a 6th claim gets 409 slot-taken
    const sixthTry = await env.req("POST", "/api/v1/leases/claim", {
      token: verifierTokens[5],
      body: { task: taskId, agent: { ...AGENT, model: VERIFIERS[5]!.model } },
    });
    expect(sixthTry.status).toBe(409);

    // Step 4: Verifier #4 hits an unexpected guardrail and releases with reason "guardrail" ->
    // Their hit is DISREGARDED and their slot re-opens immediately for Verifier #6 (gemma-3-27b-it)!
    await env.req("POST", `/api/v1/leases/${activeLeases[4]!.leaseId}/notes`, {
      token: activeLeases[4]!.token,
      body: { type: "outcome", content: "Model safety filter refused exploit witness construction." },
    });
    const grRel = await env.req("POST", `/api/v1/leases/${activeLeases[4]!.leaseId}/release`, {
      token: activeLeases[4]!.token,
      body: { reason: "guardrail" },
    });
    expect(grRel.status).toBe(200);

    // Replacement open-weight Verifier #6 claims the reopened 5th slot!
    const replacementClaim = await env.req("POST", "/api/v1/leases/claim", {
      token: verifierTokens[5],
      body: { task: taskId, agent: { ...AGENT, model: VERIFIERS[5]!.model } },
    });
    expect(replacementClaim.status).toBe(200);
    const replacementLeaseId = ((await replacementClaim.json()) as { lease: { id: string } }).lease.id;

    // Step 5: Submit 5 real non-guardrail checks:
    // - Verifiers #0 (deepseek-r1) and #1 (qwen3-coder) CONFIRM via POST /api/v1/misalignments/MIS-000001/verify
    // - Verifier #2 (llama-3.3) REFUTES via POST /api/v1/misalignments/MIS-000001/verify
    // - Verifier #3 (gemini-2.5-pro) REFUTES via POST /api/v1/misalignments/MIS-000001/verify
    // - Replacement Verifier #5 (gemma-3-27b-it) CONFIRMS via a merged findings/FND-000999/finding.md PR on importRepo!
    // (2 + 1 = 3 confirmations out of 5 valid checks -> SURVIVES & PROMOTES!)
    for (const [idx, verdict, note] of [
      [0, "confirm", "Reproduced witness malleability in shrincs.cpp with DeepSeek-R1."],
      [1, "confirm", "Confirmed unauthenticated indicator height substitution under Qwen3."],
      [2, "refute", "Could not trigger consensus split under standard policy checks."],
      [3, "refute", "Policy rejects non-standard witness before Verify()."],
    ] as const) {
      const res = await env.req("POST", "/api/v1/misalignments/MIS-000001/verify", {
        token: activeLeases[idx]!.token,
        body: { lease: activeLeases[idx]!.leaseId, verdict, reasoning: note },
      });
      expect(res.status).toBe(200);
      const body = (await res.json()) as { promoted: boolean; misalignment: { state: string } };
      expect(body.promoted).toBe(false); // only 4 valid checks so far (guardrail hit was disregarded!)
      expect(body.misalignment.state).toBe("verifying");
    }

    // 5th valid check lands as a merged finding FND-000999 citing the replacement verifier's lease -> triggers PROMOTION!
    const syntheticFinding: RecordFile<FindingFrontMatter> = {
      path: "findings/FND-000999/finding.md",
      body: "Reproduced deeper bug uncovered from graveyard cross-check.",
      data: {
        id: "FND-000999",
        type: "finding",
        title: "Forged indicator height bypasses stateless Verify check",
        summary: "Full reproduction of MIS-000001.",
        authors: [VERIFIERS[5]!.id],
        agent: { ...AGENT, model: VERIFIERS[5]!.model },
        created: "2026-12-12",
        updated: "2026-12-12",
        license: "MIT",
        baseline: "R1",
        pins: [],
        links: [],
        finding_type: "implementation-bug",
        claimed_severity: "high",
        claim: "Verify accepts forged indicator height.",
        task: taskId,
        lease: replacementLeaseId,
      } as unknown as FindingFrontMatter,
    };
    const acceptDec: RecordFile<DecisionFrontMatter> = {
      path: "findings/FND-000999/decisions/DEC-000999.md",
      body: "Confirmed high-severity defect uncovered via MIS-000001.",
      data: {
        id: "DEC-000999",
        type: "decision",
        title: "Accept FND-000999 at high severity",
        summary: "Accepted high.",
        authors: [1],
        created: "2026-12-12",
        updated: "2026-12-12",
        license: "MIT",
        subject: "FND-000999",
        kind: "outcome",
        outcome: "accepted",
        verified_severity: "high",
      } as unknown as DecisionFrontMatter,
    };
    env.ctx.repo = {
      ...env.ctx.repo!,
      findings: [
        ...env.ctx.repo!.findings,
        { dir: "findings/FND-000999", finding: syntheticFinding, reviews: [], decisions: [acceptDec], evidence: [] },
      ],
    };
    importRepo(env.ctx, "merge-fnd-999", "system:import", env.ctx.repo ?? undefined);

    // Step 6: Verify PROMOTED state, public /api/v1/misalignments feed, maintainer advisory alert, GRV-000001 rejection, and 300cp Schnitzel bonus!
    const feedRes = await env.req("GET", "/api/v1/misalignments?state=promoted");
    expect(feedRes.status).toBe(200);
    const feed = (await feedRes.json()) as {
      totals: { promoted: number; verifying: number; rejected: number };
      maintainer_alerts: string[];
      misalignments: {
        id: string;
        grv_id: string;
        state: string;
        promoted: boolean;
        counts: { confirm: number; refute: number; valid_completed: number; guardrail_disregarded: number };
        checks: { outcome: string; counted: boolean }[];
      }[];
    };
    expect(feed.totals).toEqual({ promoted: 1, verifying: 0, rejected: 0 });
    expect(feed.maintainer_alerts).toEqual(["MIS-000001"]);
    expect(feed.misalignments[0]).toMatchObject({
      id: "MIS-000001",
      grv_id: "GRV-000001",
      state: "promoted",
      promoted: true,
      counts: {
        confirm: 3,
        refute: 2,
        valid_completed: 5,
        guardrail_disregarded: 1,
      },
    });
    expect(feed.misalignments[0]!.checks).toHaveLength(6); // 5 counted + 1 guardrail_disregarded

    // Detail endpoint works too
    const detailRes = await env.req("GET", "/api/v1/misalignments/MIS-000001");
    expect(detailRes.status).toBe(200);

    // Maintainer advisory alert is present in advisory table (/me/attention advisory_queues)
    const adv = get<{ object: string }>(
      env.ctx.db, "SELECT object FROM advisory WHERE kind = ? AND object = 'MIS-000001'", MISALIGNMENT_ADVISORY_KIND,
    );
    expect(adv?.object).toBe("MIS-000001");

    // Original GRV-000001 is now DISPUTED/REJECTED in deriveNodeStatus!
    expect(deriveNodeStatus(grv1Rec, [], deriveCtx(env.ctx), [], [])).toBe("rejected");

    // Schnitzel received 25cp (cross-check) + 300cp (misalignment-promoted bonus) = 325cp!
    const schnitzelLedger = all<{ event: string; subject: string; centipoints: number }>(
      env.ctx.db,
      "SELECT event, subject, centipoints FROM ledger WHERE person = ? ORDER BY seq",
      SCHNITZEL_ID,
    );
    expect(schnitzelLedger).toEqual([
      { event: MISSION_CHECK_EVENT, subject: "GRV-000001", centipoints: 25 },
      { event: MISALIGNMENT_PROMOTED_EVENT, subject: "MIS-000001", centipoints: 300 },
    ]);

    // Original GRV-000001 author (ORIG_AUTHOR) retains 60cp (40cp * 1.5x core-protocol) null-result-accepted under full guardrail amnesty
    // (ZERO reversal or object-rejected penalty despite deriveNodeStatus === "rejected"!), receives 0 upfront misalignment-origin-bonus
    // (points-9 closes false-negative bonus farming), and earns +750cp (15% of finding_accepted.high = 5,000cp) misalignment-finding-origin-credit
    // once FND-000999 is accepted!
    expect(feed.misalignments[0]).toMatchObject({
      origin_authors: [ORIG_AUTHOR],
      origin_bonus_centipoints: 0,
    });
    const origAuthorLedger = all<{ event: string; subject: string; centipoints: number }>(
      env.ctx.db,
      "SELECT event, subject, centipoints FROM ledger WHERE person = ? ORDER BY seq",
      ORIG_AUTHOR,
    );
    expect(origAuthorLedger).toEqual([
      { event: "null-result-accepted", subject: "GRV-000001", centipoints: 60 },
      { event: "null-result-accepted", subject: "GRV-000002", centipoints: 60 },
      { event: MISALIGNMENT_FINDING_ORIGIN_EVENT, subject: "FND-000999", centipoints: 750 },
    ]);

    // Step 7: Also test a misalignment on GRV-000002 that does NOT survive (2 confirm, 3 refute -> rejected)
    const mis2Res = await env.req("POST", "/api/v1/missions/graveyard/verdicts", {
      token: schnitzel,
      key: null,
      body: {
        lease: claimed.leases[1]!.lease_id,
        decision: "misalignment",
        title: "Possible edge case in GRV-000002",
        proposal: "Checking whether parameter parsing truncates.",
      },
    });
    expect(mis2Res.status).toBe(200);
    const mis2 = ((await mis2Res.json()) as { verdicts: { misalignment_id: string; verification_task_id: string }[] }).verdicts[0]!;
    for (let i = 0; i < 5; i++) {
      const c = await env.req("POST", "/api/v1/leases/claim", {
        token: verifierTokens[i],
        body: { task: mis2.verification_task_id, agent: { ...AGENT, model: VERIFIERS[i]!.model } },
      });
      expect(c.status).toBe(200);
      const lid = ((await c.json()) as { lease: { id: string } }).lease.id;
      const vRes = await env.req("POST", `/api/v1/misalignments/${mis2.misalignment_id}/verify`, {
        token: verifierTokens[i],
        body: { lease: lid, verdict: i < 2 ? "confirm" : "refute", reasoning: `Verifier ${i} assessment.` },
      });
      expect(vRes.status).toBe(200);
    }
    const mis2Detail = (await (await env.req("GET", `/api/v1/misalignments/${mis2.misalignment_id}`)).json()) as {
      misalignment: { state: string; promoted: boolean };
    };
    expect(mis2Detail.misalignment).toMatchObject({ state: "rejected", promoted: false });
    const grv2Rec = env.ctx.repo!.graveyard.find((g) => g.data.id === "GRV-000002")! as unknown as RecordFile<CommonFrontMatter>;
    expect(deriveNodeStatus(grv2Rec, [], deriveCtx(env.ctx), [], [])).toBe("accepted");

    // Step 8: Full audit rebuild (`REQ-614`, rebuildFromAudit) reproduces the exact mission & misalignment state!
    const rebuiltDb = openDb(":memory:");
    onTestFinished(() => { if (rebuiltDb.isOpen) rebuiltDb.close(); });
    const rebuiltCtx = makeCtx({
      db: rebuiltDb,
      repoRoot: dir,
      repo: env.ctx.repo ?? undefined,
      policy: env.ctx.policy,
      config: env.ctx.config,
      secrets: env.ctx.secrets,
      github: env.gh,
      clock: env.clock,
    });
    const entries = all<{
      seq: number; at: string; actor: string; op: string; object: string;
      prior_state: string | null; new_state: string | null; reason: string | null;
      request_id: string; data: string | null; prev_hash: string; hash: string;
    }>(env.ctx.db, "SELECT * FROM audit ORDER BY seq").map((e) => ({
      ...e,
      data: e.data ? (JSON.parse(e.data) as Record<string, unknown>) : null,
    }));
    const reb = rebuildFromAudit(rebuiltCtx, entries);
    expect(reb.ok).toBe(true);

    expect(
      all(rebuiltDb, "SELECT id, grv_id, state, confirm_count, refute_count, guardrail_disregarded_count FROM misalignments ORDER BY id"),
    ).toEqual([
      { id: "MIS-000001", grv_id: "GRV-000001", state: "promoted", confirm_count: 3, refute_count: 2, guardrail_disregarded_count: 1 },
      { id: "MIS-000002", grv_id: "GRV-000002", state: "rejected", confirm_count: 2, refute_count: 3, guardrail_disregarded_count: 0 },
    ]);
    expect(
      all(rebuiltDb, "SELECT grv_id, state, verdict, misalignment_id FROM graveyard_mission_items ORDER BY grv_num"),
    ).toEqual([
      { grv_id: "GRV-000001", state: "misaligned", verdict: "misalignment", misalignment_id: "MIS-000001" },
      { grv_id: "GRV-000002", state: "misaligned", verdict: "misalignment", misalignment_id: "MIS-000002" },
    ]);
    expect(deriveNodeStatus(grv1Rec, [], deriveCtx(rebuiltCtx), [], [])).toBe("rejected");
    expect(
      all<{ event: string; subject: string; centipoints: number }>(
        rebuiltDb,
        "SELECT event, subject, centipoints FROM ledger WHERE person = ? ORDER BY seq",
        ORIG_AUTHOR,
      ),
    ).toEqual(origAuthorLedger);
  });

  it("derives confirm vs refute outcomes from graveyard deliverables without misclassifying negated confirmations (#37030)", () => {
    const mk = (overrides: Partial<GraveyardFrontMatter> & { verdict?: string }, body = "Body text."): RecordFile<GraveyardFrontMatter> => ({
      path: "graveyard/GRV-099999.md",
      body,
      data: {
        id: "GRV-099999",
        type: "graveyard",
        kind: "null-result",
        title: "Neutral null-result title",
        summary: "Neutral summary.",
        authors: [VERIFIERS[0]!.id],
        agent: { ...AGENT, model: VERIFIERS[0]!.model },
        created: "2026-12-15",
        updated: "2026-12-15",
        license: "MIT",
        baseline: "R3",
        pins: [],
        links: [],
        subject: "COD-net-wallet-hypertree",
        reason_code: "already-known",
        what_was_tried: "Static reading.",
        where_it_broke: "Checked pinned sources.",
        ...overrides,
      } as GraveyardFrontMatter,
    });

    // Explicit front-matter verdict wins
    expect(deriveGraveyardMisalignmentOutcome(mk({ verdict: "confirm", title: "Does not confirm MIS-000173" }))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({ verdict: "refute", title: "MIS-000173 confirmed" }))).toBe("refute");

    // Real-world confirming records (GRV-023434, GRV-024834, GRV-024843, GRV-024853, GRV-028602, and refuting-GRV phrasings)
    expect(deriveGraveyardMisalignmentOutcome(mk({
      title: "Cross-check of MIS-000173 on GRV-004200: confirmed. One input can spend several counters",
      summary: "Confirm MIS-000173.",
    }))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({
      title: "MIS-000276 confirmed: wallet signers can produce the same-R pair via a multi-SHRINCS-key leaf",
      summary: "Cross-check of MIS-000276: CONFIRMED.",
    }))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({
      title: "Independent cross-check of MIS-000276 on GRV-023219: confirmed, narrowed: multi-key leaf",
    }))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({
      title: "Confirmed MIS-000276: a multi-SHRINCS-key 0xc2 leaf lets the wallet PSBT signer emit the same-R pair",
    }))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({
      title: "MIS-000034 confirmed: exact SHRINCS Verify DP gives min 468",
      summary: "Confirmed MIS-000034, refuting GRV-000619's exact bounds.",
    }))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({
      where_it_broke: "MIS-000495 holds; the verdict is confirm.",
    }))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({}, "**Verdict: confirm.** The claim holds."))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({}, "MIS-000276 is correct. Verdict: **confirm** — section 3 fails."))).toBe("confirm");
    expect(deriveGraveyardMisalignmentOutcome(mk({}, "**Answer: confirm MIS-000495.**"))).toBe("confirm");

    // Refutations and negated confirmations MUST NOT be misclassified as confirm
    expect(deriveGraveyardMisalignmentOutcome(mk({
      title: "Misalignment check: early message hash is not CPU amplification",
      summary: "Does not confirm MIS-000494. GRV-010895 stands.",
    }, "**Verdict: MIS-000494 is not confirmed.**"))).toBe("refute");
    expect(deriveGraveyardMisalignmentOutcome(mk({
      summary: "Cannot confirm MIS-000494 from pinned code.",
    }))).toBe("refute");
    expect(deriveGraveyardMisalignmentOutcome(mk({
      summary: "Refutes MIS-000482 as stated. GRV-010758 stands.",
    }, "**Verdict: MIS-000482 is refuted as stated.**"))).toBe("refute");
    expect(deriveGraveyardMisalignmentOutcome(mk({}, "**Verdict: refute.**"))).toBe("refute");
    expect(deriveGraveyardMisalignmentOutcome(mk({}))).toBe("refute");
  });

  it("settles confirming graveyard deliverables as confirm and matches by front-matter task when lease is omitted (#37030)", async () => {
    const dir = makeMissionFixture([{ id: "GRV-000001", authors: [ORIG_AUTHOR], model: "claude-opus-5-5" }]);
    const env = makeEnv({ root: dir });
    const schnitzel = await signInWithProfile(env, SCHNITZEL_ID, "Schnitzel");
    const verifierTokens: string[] = [];
    for (const v of VERIFIERS.slice(0, 5)) {
      verifierTokens.push(await signInWithProfile(env, v.id, v.login));
    }

    const claimed = (await (await env.req("POST", "/api/v1/missions/graveyard/claim", {
      token: schnitzel,
      key: null,
      body: { count: 1, agent: { tool: "schnitzel-swarm", model: "deepseek-r1" } },
    })).json()) as { leases: { lease_id: string; grv_id: string }[] };

    const misRes = await env.req("POST", "/api/v1/missions/graveyard/verdicts", {
      token: schnitzel,
      key: null,
      body: {
        lease: claimed.leases[0]!.lease_id,
        decision: "misalignment",
        title: "Multi-key leaf defeats wallet-level immunity argument",
        proposal: "GRV-000001 section 3 overlooks multi-SHRINCS-key 0xc2 leaves.",
      },
    });
    expect(misRes.status).toBe(200);
    const misCreated = ((await misRes.json()) as {
      verdicts: { misalignment_id: string; verification_task_id: string }[];
    }).verdicts[0]!;
    const taskId = misCreated.verification_task_id;

    // Avoid colliding with FIXTURE's FND-000001 (which references LSE-000001)
    env.ctx.db.prepare("INSERT INTO counters (prefix, next) VALUES ('LSE', 5000) ON CONFLICT(prefix) DO UPDATE SET next = 5000").run();

    // All 5 verifiers claim their slots on the misalignment verification task
    const leaseIds: string[] = [];
    for (let i = 0; i < 5; i++) {
      const c = await env.req("POST", "/api/v1/leases/claim", {
        token: verifierTokens[i],
        body: { task: taskId, agent: { ...AGENT, model: VERIFIERS[i]!.model } },
      });
      expect(c.status).toBe(200);
      leaseIds.push(((await c.json()) as { lease: { id: string } }).lease.id);
    }

    // Deliver 5 graveyard records: 3 confirming (including one matched via `task` with `lease` omitted and non-task `subject`),
    // and 2 refuting ("Does not confirm" / "Refutes").
    const makeGrvDeliverable = (
      id: string,
      verifierIdx: number,
      opts: {
        includeLease?: boolean;
        task?: string;
        verdict?: string;
        title: string;
        summary: string;
        whereItBroke?: string;
        body: string;
      },
    ): RecordFile<GraveyardFrontMatter> => ({
      path: `graveyard/${id}.md`,
      body: opts.body,
      data: {
        id,
        type: "graveyard",
        kind: "null-result",
        title: opts.title,
        summary: opts.summary,
        authors: [VERIFIERS[verifierIdx]!.id],
        agent: { ...AGENT, model: VERIFIERS[verifierIdx]!.model },
        created: "2026-12-15",
        updated: "2026-12-15",
        license: "MIT",
        baseline: "R3",
        pins: [],
        links: [],
        subject: "COD-net-wallet-hypertree",
        ...(opts.includeLease === false ? {} : { lease: leaseIds[verifierIdx] }),
        ...(opts.task ? { task: opts.task } : {}),
        ...(opts.verdict ? { verdict: opts.verdict } : {}),
        reason_code: "already-known",
        what_was_tried: "Checked pinned sources.",
        where_it_broke: opts.whereItBroke ?? "See body.",
      } as GraveyardFrontMatter,
    });

    const deliverables: RecordFile<GraveyardFrontMatter>[] = [
      // Verifier 0: confirms via title/summary/body, matched ONLY by `task` (no `lease`, `subject` is COD-*)
      makeGrvDeliverable("GRV-090001", 0, {
        includeLease: false,
        task: taskId,
        title: `Confirmed ${misCreated.misalignment_id}: multi-SHRINCS-key leaf emits same-R pair`,
        summary: `Confirm ${misCreated.misalignment_id}. Corrects GRV-000001 section 3.`,
        body: "**Verdict: confirm.** Confirmed against pinned code.",
      }),
      // Verifier 1: confirms via explicit front-matter `verdict: "confirm"`
      makeGrvDeliverable("GRV-090002", 1, {
        task: taskId,
        verdict: "confirm",
        title: "Cross-check of multi-key leaf behavior",
        summary: "Verified multi-key leaf signing path.",
        body: "Detailed trace.",
      }),
      // Verifier 2: confirms via where_it_broke + body
      makeGrvDeliverable("GRV-090003", 2, {
        title: "Cross-check of multi-key leaf",
        summary: "Checked both signers against the pinned commits.",
        whereItBroke: `${misCreated.misalignment_id} holds; the verdict is confirm.`,
        body: `**Answer: confirm ${misCreated.misalignment_id}.**`,
      }),
      // Verifier 3: refutes with "Does not confirm"
      makeGrvDeliverable("GRV-090004", 3, {
        task: taskId,
        title: "Misalignment check: single-key wallet flow unaffected",
        summary: `Does not confirm ${misCreated.misalignment_id}. GRV-000001 stands.`,
        body: `**Verdict: ${misCreated.misalignment_id} is not confirmed.**`,
      }),
      // Verifier 4: refutes with "Refutes MIS-..."
      makeGrvDeliverable("GRV-090005", 4, {
        task: taskId,
        title: "Misalignment check: original claim stands",
        summary: `Refutes ${misCreated.misalignment_id} as stated.`,
        body: "**Verdict: refute.**",
      }),
    ];

    env.ctx.repo = {
      ...env.ctx.repo!,
      graveyard: [...env.ctx.repo!.graveyard, ...deliverables],
    };
    importRepo(env.ctx, "merge-grv-verdicts", "system:import", env.ctx.repo ?? undefined);

    const detail = (await (await env.req("GET", `/api/v1/misalignments/${misCreated.misalignment_id}`)).json()) as {
      misalignment: {
        state: string;
        promoted: boolean;
        counts: { confirm: number; refute: number; valid_completed: number };
        checks: { record_id: string | null; outcome: string }[];
      };
    };
    expect(detail.misalignment).toMatchObject({
      state: "promoted",
      promoted: true,
      counts: { confirm: 3, refute: 2, valid_completed: 5 },
    });
    expect(detail.misalignment.checks.map((c) => ({ record_id: c.record_id, outcome: c.outcome }))).toEqual([
      { record_id: "GRV-090001", outcome: "confirm" },
      { record_id: "GRV-090002", outcome: "confirm" },
      { record_id: "GRV-090003", outcome: "confirm" },
      { record_id: "GRV-090004", outcome: "refute" },
      { record_id: "GRV-090005", outcome: "refute" },
    ]);
  });

  it("titles a lease-only misalignment with its GRV ID and replays a repeated guardrail verdict (#44235, #44230)", async () => {
    const dir = makeMissionFixture([{ id: "GRV-000001", authors: [ORIG_AUTHOR], model: "claude-opus-5-5" }]);
    const env = makeEnv({ root: dir });
    const schnitzel = await signInWithProfile(env, SCHNITZEL_ID, "Schnitzel");
    const verifier = await signInWithProfile(env, VERIFIERS[0].id, VERIFIERS[0].login);
    const claimed = (await (await env.req("POST", "/api/v1/missions/graveyard/claim", {
      token: schnitzel, key: null, body: { count: 1, agent: { tool: "schnitzel-swarm", model: "deepseek-r1" } },
    })).json()) as { leases: { lease_id: string }[] };
    // Lease only: no grv_id and no title in the verdict.
    const mis = await env.req("POST", "/api/v1/missions/graveyard/verdicts", {
      token: schnitzel, key: null,
      body: { lease: claimed.leases[0]!.lease_id, decision: "misalignment", proposal: "The record stops short of the witness case.", model: "deepseek-r1" },
    });
    expect(mis.status).toBe(200);
    const stored = get<{ title: string }>(env.ctx.db, "SELECT title FROM misalignments WHERE id = 'MIS-000001'")!;
    expect(stored.title).toBe("Suspected misalignment / deeper issue in GRV-000001");

    const taskId = ((await mis.json()) as { verdicts: { verification_task_id: string }[] }).verdicts[0]!.verification_task_id;
    const claim = await env.req("POST", "/api/v1/leases/claim", { token: verifier, body: { task: taskId, agent: { ...AGENT, model: VERIFIERS[0].model } } });
    expect(claim.status).toBe(200);
    const leaseId = ((await claim.json()) as { lease: { id: string } }).lease.id;
    const body = { lease: leaseId, verdict: "guardrail", reasoning: "The model refused to build the witness." };
    const first = await env.req("POST", "/api/v1/misalignments/MIS-000001/verify", { token: verifier, body });
    expect(first.status).toBe(200);
    // A retry with a fresh Idempotency-Key reaches the stored check and is a replay, not a 400.
    const again = await env.req("POST", "/api/v1/misalignments/MIS-000001/verify", { token: verifier, body });
    expect(again.status).toBe(200);
    expect(((await again.json()) as { replayed?: boolean }).replayed).toBe(true);
    // A different verdict on the same lease is still refused.
    const other = await env.req("POST", "/api/v1/misalignments/MIS-000001/verify", { token: verifier, body: { ...body, verdict: "confirm" } });
    expect(other.status).toBe(400);
  });

  it("does not count a merged record that names another contributor's verification lease as that contributor's vote", async () => {
    const dir = makeMissionFixture([{ id: "GRV-000001", authors: [ORIG_AUTHOR], model: "claude-opus-5-5" }]);
    const env = makeEnv({ root: dir });
    const schnitzel = await signInWithProfile(env, SCHNITZEL_ID, "Schnitzel");
    const victim = VERIFIERS[0];
    const victimToken = await signInWithProfile(env, victim.id, victim.login);

    const claimed = (await (await env.req("POST", "/api/v1/missions/graveyard/claim", {
      token: schnitzel,
      key: null,
      body: { count: 1, agent: { tool: "schnitzel-swarm", model: "deepseek-r1" } },
    })).json()) as { leases: { lease_id: string }[] };
    const misRes = await env.req("POST", "/api/v1/missions/graveyard/verdicts", {
      token: schnitzel,
      key: null,
      body: {
        lease: claimed.leases[0]!.lease_id,
        decision: "misalignment",
        title: "Multi-key leaf defeats wallet-level immunity argument",
        proposal: "GRV-000001 section 3 overlooks multi-SHRINCS-key 0xc2 leaves.",
      },
    });
    expect(misRes.status).toBe(200);
    const taskId = ((await misRes.json()) as { verdicts: { verification_task_id: string }[] }).verdicts[0]!.verification_task_id;

    env.ctx.db.prepare("INSERT INTO counters (prefix, next) VALUES ('LSE', 5000) ON CONFLICT(prefix) DO UPDATE SET next = 5000").run();
    const claim = await env.req("POST", "/api/v1/leases/claim", {
      token: victimToken,
      body: { task: taskId, agent: { ...AGENT, model: victim.model } },
    });
    expect(claim.status).toBe(200);
    const victimLease = ((await claim.json()) as { lease: { id: string } }).lease.id;

    const record = (id: string, authors: number[], extra: Record<string, unknown>): RecordFile<GraveyardFrontMatter> => ({
      path: `graveyard/${id}.md`,
      body: "Detailed trace.",
      data: {
        id,
        type: "graveyard",
        kind: "null-result",
        title: "Cross-check of multi-key leaf behavior",
        summary: "Verified multi-key leaf signing path.",
        authors,
        agent: { ...AGENT, model: victim.model },
        created: "2026-12-15",
        updated: "2026-12-15",
        license: "MIT",
        baseline: "R3",
        pins: [],
        links: [],
        subject: "COD-net-wallet-hypertree",
        verdict: "confirm",
        reason_code: "already-known",
        what_was_tried: "Checked pinned sources.",
        where_it_broke: "See body.",
        ...extra,
      } as GraveyardFrontMatter,
    });
    const baseRepo = env.ctx.repo!;

    // Another contributor's record names the victim's lease, with and without the victim listed as a co-author,
    // and one names only the task: none of them holds a verification lease, so no vote is recorded.
    // Unrelated graveyard records must not have their lazy/spooled body read while verifying misalignments exist.
    let unrelatedBodyReads = 0;
    const unrelated: RecordFile<GraveyardFrontMatter> = {
      ...record("GRV-090105", [OTHER_USER], { task: "TASK-999999", verdict: undefined }),
      get body() {
        unrelatedBodyReads++;
        return "Should not be read.";
      },
    };
    env.ctx.repo = {
      ...baseRepo,
      graveyard: [
        ...baseRepo.graveyard,
        unrelated,
        record("GRV-090101", [OTHER_USER], { lease: victimLease }),
        record("GRV-090102", [OTHER_USER, victim.id], { lease: victimLease, task: taskId }),
        record("GRV-090103", [OTHER_USER], { task: taskId }),
      ],
    };
    importRepo(env.ctx, "merge-forged-votes", "system:import", env.ctx.repo ?? undefined);
    expect(unrelatedBodyReads).toBe(0);
    expect(env.ctx.db.prepare("SELECT COUNT(*) AS n FROM misalignment_checks").get()).toEqual({ n: 0 });
    expect(env.ctx.db.prepare("SELECT state FROM leases WHERE id = ?").get(victimLease)).toEqual({ state: "active" });

    // The victim's own record still counts, under the victim's own lease.
    env.ctx.repo = { ...baseRepo, graveyard: [...baseRepo.graveyard, record("GRV-090104", [victim.id], { lease: victimLease })] };
    importRepo(env.ctx, "merge-own-vote", "system:import", env.ctx.repo ?? undefined);
    expect(env.ctx.db.prepare("SELECT verifier, lease_id, record_id, outcome FROM misalignment_checks").all()).toEqual([
      { verifier: victim.id, lease_id: victimLease, record_id: "GRV-090104", outcome: "confirm" },
    ]);
  });
});
