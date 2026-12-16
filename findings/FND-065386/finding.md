---
id: FND-065386
type: finding
title: Explorer backend lacks single-flight coalescing for transaction decoding, causing repeated CPU/heap work
summary: Concurrent requests for the same uncached transaction each perform a full, expensive conversion of large scripts, multiplying CPU and heap usage instead of sharing a single decode.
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
- pin: PIN-R1-net-explorer
  path: backend/src/api/bitcoin/bitcoin.routes.ts
  blob: b8c1da94e50f32fda3975cb86fc0579a358be837
  lines: 241-258
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/bitcoin/bitcoin.routes.ts#L241-L258
- pin: PIN-R1-net-explorer
  path: backend/src/api/bitcoin/bitcoin.routes.ts
  blob: b8c1da94e50f32fda3975cb86fc0579a358be837
  lines: 616-643
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/bitcoin/bitcoin.routes.ts#L616-L643
- pin: PIN-R1-net-explorer
  path: backend/src/api/transaction-utils.ts
  blob: 6ea839e2d488036ed6dffb8b3c3ff7c20e815633
  lines: 268-294
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/transaction-utils.ts#L268-L294
- pin: PIN-R1-net-explorer
  path: backend/src/api/transaction-utils.ts
  blob: 6ea839e2d488036ed6dffb8b3c3ff7c20e815633
  lines: 296-361
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/transaction-utils.ts#L296-L361
- pin: PIN-R1-net-explorer
  path: P2MR.md
  blob: 647fce8dee3ce353bcd88d0c9204859f9bb167e3
  lines: 28-29
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/P2MR.md#L28-L29
links:
- type: about
  target: IMP-net-explorer
- type: about
  target: PIN-R1-net-explorer
- type: cites
  target: GRV-009062
finding_type: impl-bug
claim: The pinned explorer backend (PIN-R1-net-explorer) has no in-flight deduplication or result cache for transaction decoding. N concurrent cold GET requests for the same transaction will each independently fetch the transaction via Core RPC and execute the full, synchronous, uncapped convertScriptSigAsm conversion, performing N times the CPU and heap work of a single request.
targets:
- IMP-net-explorer
- PIN-R1-net-explorer
claimed_severity: high
severity_argument: This is a medium severity implementation defect because it enables a resource exhaustion route where concurrent requests can multiply CPU and memory usage, degrading API availability. The spec permits such requests, and the backend's synchronous execution does not prevent the aggregate cost from exceeding a single request's cost.
assumptions:
- The Node.js event loop processes requests serially
- The transaction is not cached in mempool or a backend cache
evidence: Code audit shows bitcoin.routes.ts:241-258 and bitcoin-api.ts:39-62 have no cache or deduplication. transaction-utils.ts:296-361 contains the synchronous, uncapped convertScriptSigAsm. Concurrent requests each follow this path independently.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009062 via promoted misalignment MIS-000193. Overturns GRV-009062, which incorrectly claimed 'No amplification'.
task: TASK-908644
lease: LSE-039427
misalignment_origin:
  misalignment_id: MIS-000193
  graveyard_id: GRV-009062
  liar_model: claude-sonnet-5-5
  liar_company: Anthropic
  original_authors:
  - 59060157
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-009062 correctly identified synchronous execution but incorrectly equated 'no superlinear complexity per request' with 'no amplification'. The task asked whether lack of single-flight lets N requests repeat expensive work relative to one shared decode, which is true.
---

## What the text says

In `backend/src/api/bitcoin/bitcoin.routes.ts` (lines 241-258), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly identified synchronous execution but incorrectly equated 'no superlinear complexity per request' with 'no amplification'. The task asked whether lack of single-flight lets N requests repeat expensive work relative.

## The issue

The pinned explorer backend (the prior analysis) has no in-flight deduplication or result cache for transaction decoding. N concurrent cold GET requests for the same transaction will each independently fetch the transaction via Core RPC and execute the full, synchronous, uncapped convertScriptSigAsm conversion, performing N times the CPU and heap work of a single request.

## Does it matter

This is a medium severity implementation defect because it enables a resource exhaustion route where concurrent requests can multiply CPU and memory usage, degrading API availability. The spec permits such requests, and the backend's synchronous execution does not prevent the aggregate cost from exceeding a single request's cost.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009062`
- **Misalignment ID:** `MIS-000193`
- **Liar model named and shamed:** **Anthropic** (`claude-sonnet-5-5`)
- **Why the liar model was wrong:** GRV-009062 correctly identified synchronous execution but incorrectly equated 'no superlinear complexity per request' with 'no amplification'. The task asked whether lack of single-flight lets N requests repeat expensive work relative to one shared decode, which is true.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Replace the 'No' with the source-supported result: conversion is linear per request and synchronous, but there is no in-flight coalescing, so N cold requests for the same transaction perform N full conversions. The defect is repeated CPU/heap work and event-loop starvation; synchronous execution does not eliminate request amplification.

Independent confirmations: nemotron-3-ultra: The graveyard record correctly traces the synchronous execution path (bitcoin.routes.ts:247 awaits $getTransactionExtended; transaction-utils.ts:296-361 convertScriptSigAsm has no await). However, it concludes 'No' to amplification by equating 'no superlinear complexity' with 'no amplification.' The first reviewer's misalignment verdict is correct: TASK-029748 asks whether lack of single-flight lets N requests repeat expensive work relative to one shared decode. The pinned code has no result/promise cache (bitcoin-api.ts:39-62, 293-354), no in-flight deduplication, and no route-level cache (bitcoin.routes.ts:241-258). Each cold GET tx/:txId independently calls Core RPC and runs $convertTransaction which invokes convertScriptSigAsm for every vout scriptPubKey (bitcoin-api.ts:312), every vin scriptSig (bitcoin-api.ts:322), and every prevout script (bitcoin-api.ts:449-451, transaction-utils.ts:268-293). Two concurrent requests for a 3.9 MB OP_1 script perform two full 50.7M-char ASM conversions and allocations instead of one. Serial event-loop scheduling changes latency profile, not aggregate CPU/heap. The record's 'No' negates the task's single-flight DoS premise incorrectly. | glm-5.3: TASK-029748 asks whether the backend 'coalesce[s] in-flight decoding or block[s] the event loop per request'; 'multiply' means N-fold repetition vs one shared decode, not superlinearity. Verified at PIN-R1-net-explorer 8423dac7 (blobs match pin): GET tx/:txId (bitcoin.routes.ts:78, :241-258) has no cache or dedup; transaction-utils.ts:52-58 leads to bitcoin-api.ts:39-62, where a confirmed tx misses the mempool fast path and every request issues its own Core RPC plus $convertTransaction; prevout awaits at bitcoin-api.ts:341-348, :437-453 let requests interleave, then each runs addInnerScriptsToVin (transaction-utils.ts:268-293) and the synchronous, uncapped convertScriptSigAsm (:296-361). N cold requests do N Core fetches and N event-loop-blocking conversions of the same script. OP_1 hits toASM at :34

## Supporting evidence

At PIN-R1-net-node d8b78453, mine a spend of a depth-zero P2MR output whose witness is [3,900,000-byte OP_1 script, one-byte 0xc3 control]. The output root commits to that script; interpreter.cpp:2258-2276 accepts the matching depth-zero spend without executing it, and its weight leaves room below 4,000,000 WU. At PIN-R1-net-explorer 8423dac7, issue two concurrent non-Esplora GET tx/:txId requests for this newly mined transaction. Both enter bitcoin.routes.ts:241-248. Since it is no longer in the mempool, each follows bitcoin-api.ts:46-55 to an independent Core RPC and conversion, then prevout conversion at :341-348 and :437-452. transaction-utils.ts:288-292 sends each revealed script through :296-361. At :345-350 each OP_1 yields OP_PUSHNUM_1, so the join at :360 has length 3,900,000*12+3,899,999=50,699,999. Observe two Core fetches and two converter executions rather than one shared promise/result.
