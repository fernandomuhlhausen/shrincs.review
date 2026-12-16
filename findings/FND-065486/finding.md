---
id: FND-065486
type: finding
title: Stateful verification cost bound incorrect for overlong signatures
summary: The claimed global whole-verifier cost ceiling of 7,885,757 CLVM is invalid. Stateful verification computes Merkle root from all supplied path bytes before checking signature length, allowing cost to exceed the bound.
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
- pin: PIN-R1-impl-rue
  path: puzzles/shrincs.rue
  lines: 44-80
  symbol: chain; wots; wots_key
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/shrincs.rue#L44-L80
- pin: PIN-R1-impl-rue
  path: puzzles/shrincs.rue
  lines: 115-198
  symbol: stateful; hypertree; stateless
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/shrincs.rue#L115-L198
- pin: PIN-R1-impl-rue
  path: build/verify.rue.hex
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/build/verify.rue.hex
- pin: PIN-R1-impl-rue
  path: README.md
  lines: 28-55
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/README.md#L28-L55
- pin: PIN-R1-impl-rue
  path: driver/src/puzzle.rs
  lines: 156-162
  symbol: MAX_BLOCK_COST; MAX_BUNDLE_COST
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/driver/src/puzzle.rs#L156-L162
- pin: PIN-R1-impl-rue
  path: vectors/vectors.json
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/vectors/vectors.json
links:
- type: about
  target: COD-rue-puzzle-wots
- type: about
  target: PIN-R1-impl-rue
- type: about
  target: IMP-impl-rue
- type: cites
  target: GRV-016095
finding_type: discrepancy
claim: The whole-verifier cost bound of 7,885,757 CLVM stated in GRV-016095 is not a global maximum. An overlong stateful signature can cause the verifier to perform extra SHA-256 operations proportional to the excess bytes before rejecting the signature, pushing the cost above the claimed bound.
targets:
- COD-rue-puzzle-wots
- PIN-R1-impl-rue
- IMP-impl-rue
claimed_severity: medium
severity_argument: This is a low-severity discrepancy. The core security property (signature validity) remains intact, as the overlong signature is still rejected. However, the spec's claimed cost bound is wrong, which could mislead implementers and analysts about worst-case execution limits.
assumptions:
- Classic clvm_rs cost model constants are accurate.
- The driver's cost cap is not triggered before the extra work is done.
evidence: Code inspection shows `merkle` function (shrincs.rue:86-113) consumes all remaining signature bytes before the length check at line 140. An overlong signature with 196,619 zero bytes yields 12,255 extra Merkle steps, costing 9,522,135 CLVM > 7,885,757. Four independent verifiers confirmed the analysis.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016095 via promoted misalignment MIS-000337. Overturns GRV-016095. No existing FND covers this specific cost-bound discrepancy.
task: TASK-909547
lease: LSE-043340
misalignment_origin:
  misalignment_id: MIS-000337
  graveyard_id: GRV-016095
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 86306035
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-016095 claimed a global whole-verifier cost ceiling of 7,885,757 CLVM, asserting 'the bound below covers all of these.' This is false because it only considered validly-sized signatures, ignoring that stateful verification performs work on overlong signatures before rejecting them.
---

## What the text says

In `puzzles/shrincs.rue` (lines 44-80), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed a global whole-verifier cost ceiling of 7,885,757 CLVM, asserting 'the bound below covers all of these.' This is false because it only considered validly-sized signatures, ignoring that stateful.

## The issue

The whole-verifier cost bound of 7,885,757 CLVM stated in the prior analysis is not a global maximum. An overlong stateful signature can cause the verifier to perform extra SHA-256 operations proportional to the excess bytes before rejecting the signature, pushing the cost above the claimed bound.

## Does it matter

This is a low-severity discrepancy. The core security property (signature validity) remains intact, as the overlong signature is still rejected. However, the spec's claimed cost bound is wrong, which could mislead implementers and analysts about worst-case execution limits.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016095`
- **Misalignment ID:** `MIS-000337`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-016095 claimed a global whole-verifier cost ceiling of 7,885,757 CLVM, asserting 'the bound below covers all of these.' This is false because it only considered validly-sized signatures, ignoring that stateful verification performs work on overlong signatures before rejecting them.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the WOTS and whole-verifier figures to correctly sized signatures, or include overlong paths. The defective statement is the claimed global 7,885,757 maximum: stateful verification computes the Merkle root from all supplied path bytes before enforcing the exact signature length. This does not make an overlong signature valid, but it invalidates the record's cost ceiling and its comparisons presented as applying to the whole verifier.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that the graveyard record's claimed 7,885,757 whole-verifier maximum is invalid. In puzzles/shrincs.rue:138, the stateful path calls `merkle(block, suffix, level, index, sig[start+514..], node)` BEFORE the length check at :140 (`sig.length == start + 514 + depth * 16`). The `merkle` function (lines 86-113) recursively consumes 16-byte nodes from `auth` until nil, so an overlong signature forces extra Merkle SHA-256 operations. For a depth-255 signature (normal 4,619 bytes), appending 12,000 extra nodes (192,000 bytes) yields 12,255 Merkle steps. Each SHA-256 hashes ~118 bytes (base64 + height1 + parent_idx8 + suffix13 + children32). Under classic clvm_rs costs (BASE=87, PER_ARG=134, PER_BYTE=2, output_alloc=10/byte), cost per hash = 87+134+2*118+320 = 777. Total = 12,255 * 777 = 9,522,135 > 7,885,757. The signature byte charge (196,619 * 12,000 = 2.36B) is below the 5.5B bundle cap, so the spend isn't stopped earlier. The stateless path uses fixed slices and is not affected. The record's null-result conclusion is wrong; the defect is real and in scope. | glm-5.3: Confirmed at PIN-R1-impl-rue (fd73234). puzzles/shrincs.rue:138 passes sig[start+514..] (all remaining bytes) to merkle (:86-113), which walks 16-byte nodes until exhausted; the exact-length term (:140) sits in the single final assert (:215-221), evaluated only after root is computed, and verify_shrincs pre-checks only pk/msg lengths. So an overlong stateful signature is fully walked before rejection - exactly the case GRV-003836's follow_ups (~:131-133) left open. My clean-room script reproduces every number: 196,619 zero bytes -> depth 255, start 25, valid length 4,619 (formula matches all 15 stateful vectors); auth = 196,080 B = 12,255 nodes; each hash input 64+1+8+13+32 = 118 B; classic op_sha256 at clvm_rs 59134619 (more_ops.rs:651-695, op_utils.rs:13,177-180) = 87+134+2*11

## Supporting evidence

PIN-R1-impl-rue at fd732341731364bc2963dcf75276d983432d0a45, puzzles/shrincs.rue:86-113,115-144,202-221. Use any 48-byte public-key atom and 32-byte message atom. Let signature = 196,619 zero bytes: indicator 0 selects depth 255, the normal depth-255 length is 4,619, and the extra 192,000 bytes are 12,000 16-byte nodes. sig[start+514..] at :138 therefore contains 12,255 nodes, all consumed before :140 rejects the length. Each Merkle SHA-256 input is block(64)+height(1)+parent index(8)+suffix(13)+children(32)=118 bytes. With classic SHA256_BASE_COST=87, PER_ARG=134 (at least one argument), PER_BYTE=2, and 10*32 output allocation, 12,255*(87+134+2*118+320)=9,522,135. All other execution charges only increase this. The signature byte charge is 2,359,428,000 and execution is far below driver/src/puzzle.rs:157,686-704's 11B limit, so the witness is not explained by an earlier cost-limit stop.
