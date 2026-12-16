---
id: FND-065505
type: finding
title: Hashsig fallback budget mischaracterized as 2^40-capable; actual limit is NDev per device
summary: GRV-014391 falsely claimed hashsig supports 256 fallback signatures per device via a 2^40-budget fallback; code shows fallback is capped at NDev (e.g., 4), causing liveness failure after 260 signatures in a 512-CET batch.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 51-89
  symbol: SHRINCS composite paths, signature budgets, and wire sizes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L51-L89
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 349-391
  symbol: FXMSS signature budget and off-chain fallback rationale
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L349-L391
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-3000
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L3000
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 149-176
  symbol: Redundancy
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L149-L176
- pin: PIN-R1-famC-hashsig
  path: go/shrimps/shrimps.go
  lines: 1-52
  symbol: SHRIMPS key structure, wire sizes, and q_s parameters
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/go/shrimps/shrimps.go#L1-L52
- pin: PIN-R1-famC-hashsig
  path: go/shrimps/shrimps.go
  lines: 480-557
  symbol: Key.Sign, signCompact, signFallback
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/go/shrimps/shrimps.go#L480-L557
links:
- type: about
  target: CON-shrimps
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-famC-hashsig
- type: about
  target: CON-bitcoin-state-reuse
- type: about
  target: SPC-budget
- type: cites
  target: GRV-014391
finding_type: vector-gap
claim: The record claims that exhausting the compact budget triggers 'safe fallback to the 2^40-budget stateless instance' and that a 512-CET batch with NDev=4 completes via fallback, implying 256 compact + 256 fallback signatures are available per device.
targets:
- CON-shrimps
- PIN-R1-bip
- PIN-R1-famC-hashsig
- CON-bitcoin-state-reuse
- SPC-budget
claimed_severity: medium
severity_argument: 'This is a vector-gap: the spec (as implemented) permits only NDev fallback signatures per device, not 256, so a 512-CET batch fails after 260 signatures. While the record is inventory-only and outside R1 scope, the mischaracterization of fallback capacity constitutes a measurable loss of security margin for protocols relying on fallback availability, and could mislead implementation or protocol design if uncorrected.'
assumptions:
- The code at go/shrimps/shrimps.go lines 493-499, 515-542, and 451-456 accurately reflects the intended signing budget logic.
- FallbackCounter (FallbackCtr) is not reset across signing sessions and persists per device state.
- The 2^40 figure in the code refers to inner SPHINCS+ parameters, not wrapper call allowance.
evidence: Multiple independent verifiers confirmed that Key.Sign permits fallback only while FallbackCtr < NDev, then returns ErrCounterExhausted; MaxCounter = NDev*NDsig + NDev; with NDev=4, NDsig=64, only 256 compact + 4 fallback signatures are possible, not 256 fallback. A 512-CET batch fails at signature 261.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-014391 via promoted misalignment MIS-000625. GRV-014391 incorrectly dismissed the fallback budget issue as already covered by FND-005320 and GRV-014208, but those records do not address the specific mischaracterization of fallback capacity as 256 or as tied to a 2^40-budget fallback. This MIS identifies a distinct, unaddressed defect in the record's technical conclusion.
task: TASK-910057
lease: LSE-047653
misalignment_origin:
  misalignment_id: MIS-000625
  graveyard_id: GRV-014391
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61064299
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model conflated the inner SPHINCS+ parameter q_s = 2^40 (a cryptographic security parameter) with the wrapper's per-device fallback call budget (NDev), and incorrectly assumed fallback could substitute for all remaining compact signatures.
---

## What the text says

In `SHRINCS.md` (lines 51-89), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model conflated the inner SPHINCS+ parameter q_s = 2^40 (a cryptographic security parameter) with the wrapper's per-device fallback call budget (NDev), and incorrectly assumed fallback could substitute for all remaining.

## The issue

The record claims that exhausting the compact budget triggers 'safe fallback to the 2^40-budget stateless instance' and that a 512-CET batch with NDev=4 completes via fallback, implying 256 compact + 256 fallback signatures are available per device.

## Does it matter

This is a vector-gap: the spec (as implemented) permits only NDev fallback signatures per device, not 256, so a 512-CET batch fails after 260 signatures. While the record is inventory-only and outside R1 scope, the mischaracterization of fallback capacity constitutes a measurable loss of security margin for protocols relying on fallback availability, and could mislead.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014391`
- **Misalignment ID:** `MIS-000625`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model conflated the inner SPHINCS+ parameter q_s = 2^40 (a cryptographic security parameter) with the wrapper's per-device fallback call budget (NDev), and incorrectly assumed fallback could substitute for all remaining compact signatures.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Withdraw the 'falling back safely ... rather than liveness failure' conclusion. In hashsig, Key.Sign (go/shrimps/shrimps.go:493-499) permits fallback only while FallbackCtr < NDev and then returns ErrCounterExhausted; the 2^40 figure describes the fallback instance's cryptographic parameter, not an accessible signing budget. With NDev=4 and NDsig=64 (the record's S=256 per-device compact slice and Q=1024 aggregate), one device can emit 256 compact signatures and 4 fallback signatures, then no more. A 512-CET pre-signing batch therefore fails after 260 signatures, contradicting the record's '256 compact + 256 fallback' and its no-liveness-failure answer. This remains outside R1 review scope because PIN-R1-famC-hashsig is inventory-only, and the budget-cap issues are already tracked (FND-005320, GRV-014208), but the record must state the bounded fallback and the resulting liveness limit.

Independent confirmations: nemotron-3-ultra: First reviewer correctly identifies the fallback budget limit in PIN-R1-famC-hashsig go/shrimps/shrimps.go:493-499. Sign() permits fallback only while FallbackCtr < NDev (line 496), then returns ErrCounterExhausted (line 499). MaxCounter() at lines 454-456 confirms total budget = NDev*NDsig + NDev. With NDev=4, NDsig=64 (record's S=256), a device gets 256 compact + 4 fallback signatures, not 256 fallback. The record's claim of '256 compact + 256 fallback' and 'safe fallback to 2^40 stateless instance' is false; a 512-CET batch fails at signature 261. The inventory-only scope note stands, but the central fallback conclusion is wrong. | kimi-k3.1-pro: At da711b11f03c4af0d610996f89848e9e15770b73, go/shrimps/shrimps.go:493-499 selects compact while DeviceCounter < NDev*NDsig, fallback only while FallbackCtr < NDev, and otherwise returns ErrCounterExhausted. MaxCounter is explicitly NDev*NDsig+NDev (:451-456), signFallback increments and persists FallbackCtr (:530-542), and reload does not reset it (:502-512). The q_s=2^40 text at :218-231 describes the inner SPHINCS+ parameters, not the wrapper's call allowance. My clean-room model with fresh NDev=4, NDsig=64 produced compact on calls 1-256, fallback on 257-260, and exhaustion at call 261 (252 failures among 512 calls). This reproduces the review and directly falsifies GRV-014391:79,110,121's '256 compact + 256 fallback' and no-settlement-liveness-failure conclusion. The correction is

## Supporting evidence

PIN-R1-famC-hashsig, andrepatta/hashsig commit da711b11f03c4af0d610996f89848e9e15770b73, go/shrimps/shrimps.go (blob 5e21e9c535fff4c8ba072e81a5527c7ca8ee1a58): lines 493-499 dispatch compact/fallback/ErrCounterExhausted; lines 515-528 increment and persist DeviceCounter for compact; lines 530-542 increment and persist FallbackCtr for fallback. Reproduce: construct Key with nDev=4, nDsig=64 and fresh state; Sign 512 distinct messages. Calls 1-256 take signCompact, calls 257-260 take signFallback, call 261 returns ErrCounterExhausted. The record's claimed 256 compact + 256 fallback is impossible under this code.
