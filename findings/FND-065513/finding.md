---
id: FND-065513
type: finding
title: HTTP request memory bound miscalculated, peak exceeds claimed 32 MiB
summary: The graveyard record's peak memory calculation omitted coexisting allocations and misstated the header rejection order, leading to a 4.6 MiB underestimate of the worst-case heap usage for 64 concurrent workers.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next+mistral.mistral-large-3-675b-instruct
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
  path: node/src/lib.rs
  lines: 103-116
  symbol: node::run
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/lib.rs#L103-L116
- pin: PIN-R1-impl-mpc
  path: node/src/http.rs
  lines: 55-82
  symbol: http::serve
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/http.rs#L55-L82
links:
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-015689
finding_type: math
claim: The worst-case peak heap memory for 64 concurrent HTTP /sign requests in the SHRINCS-MPC node implementation is at least 36.622 MiB, exceeding the bound of <=32 MiB claimed in GRV-015689.
targets:
- PIN-R1-impl-mpc
claimed_severity: medium
severity_argument: 'This is a low-severity math error: a measurable loss of security margin (memory exhaustion resistance) that keeps the core property (bounded allocation) intact. The bound is wrong by a non-trivial margin (~14%), but the system remains fundamentally bounded.'
assumptions:
- Vec capacity doubles on reallocation
- MAX_HTTP constant is 64
- All concurrent workers hold peak allocations simultaneously
evidence: Analysis of http.rs lines 57-69 shows the CRLFCRLF completion check occurs before the MAX_HEAD length check, allowing a complete header of MAX_HEAD+4096 bytes. Accounting for coexisting allocations (head Vec, request-line String, query msg String, decoded msg Vec) per worker yields 600,015 B. For 64 workers, total is 38,400,960 B (36.622 MiB).
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-015689 via promoted misalignment MIS-000683. Distinct from prior target record FND-000289. Overturns GRV-015689. No existing FND covers this specific numerical bound error.
task: TASK-910167
lease: LSE-048720
misalignment_origin:
  misalignment_id: MIS-000683
  graveyard_id: GRV-015689
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-015689 falsely claimed that oversized headers are always rejected with a 400 error before query()/hex::decode(), and that the peak heap across 64 threads is <=32 MiB. It was wrong because it missed the header acceptance edge case and omitted several coexisting allocations in its calculation.
---

## What the text says

In `node/src/lib.rs` (lines 103-116), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed that oversized headers are always rejected with a 400 error before query()/hex::decode(), and that the peak heap across 64 threads is <=32 MiB. It was wrong because.

## The issue

The worst-case peak heap memory for 64 concurrent HTTP /sign requests in the SHRINCS-MPC node implementation is at least 36.622 MiB, exceeding the bound of <=32 MiB claimed in the prior analysis.

## Does it matter

This is a low-severity math error: a measurable loss of security margin (memory exhaustion resistance) that keeps the core property (bounded allocation) intact. The bound is wrong by a non-trivial margin (~14%), but the system remains fundamentally bounded.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015689`
- **Misalignment ID:** `MIS-000683`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** GRV-015689 falsely claimed that oversized headers are always rejected with a 400 error before query()/hex::decode(), and that the peak heap across 64 threads is <=32 MiB. It was wrong because it missed the header acceptance edge case and omitted several coexisting allocations in its calculation.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Withdraw the claimed <=32 MiB bound. The code does bound these allocations, but a complete head in the one-read overshoot is valid and the record omits coexisting request-line and query allocations when calculating the peak. A feasible 64-worker maximum gives at least 36.622 MiB before map and allocator overhead; this is an accounting error, not evidence that memory is unbounded.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's misalignment verdict. In PIN-R1-impl-mpc node/src/http.rs:57-64, the CRLFCRLF completion check (L59-60) runs before the MAX_HEAD length check (L62-63). A request of 135,168 bytes (MAX_HEAD + 4096) with CRLFCRLF at the end is accepted as 'complete'. During the wait at L133-145, four allocations coexist per worker: head Vec (capacity 262,144 after Vec doubling), request-line String (~135,164 B), query msg String (135,138 B hex), and decoded msg Vec (67,569 B). Total per worker = 600,015 B. For MAX_HTTP=64 (lib.rs:23,106), peak = 38,400,960 B = 36.622 MiB, exceeding the record's claimed ≤32 MiB bound by ~4.6 MiB. The cap exists but the numerical bound in the record is wrong. | glm-5.3: Independently confirmed at PIN-R1-impl-mpc 431a014. http.rs:57-69 checks CRLFCRLF (L59-61) BEFORE head.len()>MAX_HEAD (L62-64), so a complete 135,168 B head (MAX_HEAD=131,072 at L13 plus one full 4096 B read, L56/L65-68) is accepted: 32 full reads reach exactly 131,072 (not >MAX_HEAD), the 33rd adds 4096 and the terminator is found in the L58 tail window. The record's claim that oversized headers are rejected with 400 before hex::decode is therefore false for complete heads (only !complete ones 400, L73-79). The evidence request b'POST /sign?msg='+b'00'*67569+b'&ctx= HTTP/ CRLFCRLF' (135,168 B, reproduced in a clean-room simulation) passes the L73 gate (third token 'HTTP/'), reaches query() L81, hex::decode L82, Op::Sign L106-109, ev.send L135, and waits at L143-145 holding coexisting allocations: head Vec capacity 262,144 B (amortized doubling), line String 135,164 B (L70), q['msg'] String 135,138 B (L15-24), decoded msg 67,569 B = 600,015 B per worker. MAX_HTTP=64 (lib.rs:23,106-114) gives 38,400,960 B = 36.622 MiB, exceeding the record's <=32 MiB bound before HashMap/allocator overhead. All cited lines and arithmetic reproduce; the defect is real, in scope for TASK-027523, and c

## Supporting evidence

PIN-R1-impl-mpc node/src/http.rs:13,55-69 (MAX_HEAD and completion-before-length ordering),70 (line copy),15-24 (owned query values),81-109 (hex decode),133-145 (waiting worker), and node/src/lib.rs:23,106-114 (64 workers). Construct each request as b'POST /sign?msg=' + b'00'*67569 + b'&ctx= HTTP/\r\n\r\n', sent as full 4,096-byte reads. It is 135,168 B, ends in CRLFCRLF, has a valid HTTP/ token, empty valid ctx, and 135,138 hex msg characters. Standard Vec doubling leaves head capacity 262,144 B; request line is 135,164 B and decoded msg is 67,569 B. (262144+135164+135138+67569)*64 = 38,400,960 B = 36.622 MiB.
