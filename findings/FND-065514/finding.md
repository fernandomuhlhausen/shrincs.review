---
id: FND-065514
type: finding
title: MPC node status/retry TOCTOU can burn leaves or misattribute peer increments
summary: GET /status returns a stale used_leaves snapshot; a concurrent peer's /sign can increment the counter before a client's retry, causing the retry to use a different leaf. This can waste leaves or cause misattribution.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
  autonomy: supervised
  operator_reviewed: true
  protocol_version: 0.3.9
  guardrail_encountered: false
created: '2026-12-16'
updated: '2026-12-16'
license: MIT
baseline: R1
pins:
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 131-145
  symbol: Node::sign
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L131-L145
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 75-125
  symbol: Agreement::progress
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L75-L125
links:
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-016127
finding_type: sec
claim: The SHRINCS-MPC node's /status endpoint returns an instantaneous used_leaves count without request identity; a peer's concurrent /sign operation can increment the count before a client's retry, causing the retry to allocate a different leaf, potentially burning an extra leaf or misattributing a peer's increment.
targets:
- PIN-R1-impl-mpc
claimed_severity: medium
severity_argument: This is a medium severity defect because it causes a measurable loss of security margin (wasting leaves) under normal concurrent operation, and can lead to misattribution of signing events, which violates the expected idempotent retry semantics.
assumptions:
- The MPC node operates with multiple concurrent clients.
- Clients implement retry logic based on /status responses.
- Peer signing requests can interleave between a client's status check and its retry.
evidence: Code review shows GET /status returns node.status() immediately (lib.rs:128-129), exposing used.len(). Peer /sign operations processed in subsequent agree.progress() can increment used before a client's retry. The retry then allocates a different leaf index. No request token or idempotency key binds status to sign.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016127 via promoted misalignment MIS-000685. Distinct from prior target record FND-000289. Overturns GRV-016127. Related to GRV-015857 and GRV-014943 which note similar limitations.
task: TASK-910175
lease: LSE-048896
misalignment_origin:
  misalignment_id: MIS-000685
  graveyard_id: GRV-016127
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-016127 falsely claimed 'no TOCTOU race' because GET /status and POST /sign serialize on one event loop. It missed that status replies are immediate snapshots, and peer operations can interleave between a status reply and a client's retry, breaking atomic check-and-retry semantics.
---

## What the text says

In `node/src/service.rs` (lines 131-145), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'no TOCTOU race' because GET /status and POST /sign serialize on one event loop. It missed that status replies are immediate snapshots, and peer operations can interleave.

## The issue

The SHRINCS-MPC node's /status endpoint returns an instantaneous used_leaves count without request identity; a peer's concurrent /sign operation can increment the count before a client's retry, causing the retry to allocate a different leaf, potentially burning an extra leaf or misattributing a peer's increment.

## Does it matter

This is a medium severity defect because it causes a measurable loss of security margin (wasting leaves) under normal concurrent operation, and can lead to misattribution of signing events, which violates the expected idempotent retry semantics.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016127`
- **Misalignment ID:** `MIS-000685`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** GRV-016127 falsely claimed 'no TOCTOU race' because GET /status and POST /sign serialize on one event loop. It missed that status replies are immediate snapshots, and peer operations can interleave between a status reply and a client's retry, breaking atomic check-and-retry semantics.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record's 'no TOCTOU race' conclusion is wrong. GET /status returns only an instantaneous used.len() snapshot with no request identity. After that response, another queued peer /sign can execute and increment used before the client's retry; the retry then receives a different leaf. A client cannot tell whether an increment belonged to its timed-out request or to a peer, so retry logic based on used_leaves can burn an extra leaf or falsely conclude its request completed. Serialization of each event and lack of a client leaf index do not provide atomic check-and-retry semantics.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims 'no TOCTOU race' because GET /status and POST /sign serialize on one event loop and Op::Sign takes no client leaf index. However, the serialization is per-event, not per-client-sequence. At lib.rs:128-129, GET /status replies immediately with node.status() (which reads used.len()) BEFORE agree.progress() runs. Peer operations already received via Event::Peer can execute during that same agree.progress() call, incrementing used. The client's subsequent POST /sign (retry) is a separate Event::Local queued at lib.rs:131 and executes in a later agree.progress() call, receiving a different leaf. The client has no request token or idempotency key (http.rs:106-114, op.rs:10-15) to bind the status check to the sign. GRV-015857:82 independently confirms: '/status answers at once with the old count and the sign runs later anyway... Any caller can sign, so a rise in used_leaves cannot be tied to one request.' The record's conclusion is wrong; the TOCTOU is real and in scope. | kimi-k3.1-pro: At 431a0145, event serialization does not make a status check and a later retry atomic. node/src/lib.rs:126-138 answers Local(None) from the current node.status() and can then process later events; node/src/service.rs:216-221 exposes only used.len(). A valid trace is: the timed-out sign has completed with count L; GET /status returns L; a peer /sign is agreed through node/src/agreement.rs:107-124 and Node::sign allocates L at service.rs:135-141; the client's later retry then allocates L+1. http.rs:106-114,133-151 and op.rs:10-15 supply neither request identity/idempotency nor an expected-leaf precondition, so the client cannot attribute a count change to its own request or enfor

## Supporting evidence

node/src/lib.rs:126-138 answers Event::Local(None) immediately with node.status(), then continues processing later events. node/src/service.rs:195-229 (especially line 221) exposes only used.len(); service.rs:135-141 sets state=used.len() and inserts it before signing. agreement.rs:107-124 executes peer proposals. Concrete interleaving: with used=L, GET /status returns L; a peer /sign is then processed and raises used to L+1; the client's retry is processed afterward and uses leaf L+1. http.rs:114,133-151 supplies no request token or idempotency binding. GRV-015857:82 independently notes the same stale-status and other-caller attribution limits.
