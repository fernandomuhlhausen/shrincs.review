---
id: FND-065495
type: finding
title: Fee-bump leaf exhaustion formula undercounts multi-leaf descriptors
summary: The formula for leaf exhaustion from rejected fee bumps incorrectly assumes one signature per input. For valid multi-leaf descriptors, each input can consume multiple counters per signing attempt, leading to higher exhaustion.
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
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 400-475
  symbol: sign_pqc
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L400-L475
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 242-269
  symbol: sign_message
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L242-L269
- pin: PIN-R1-net-wallet
  path: src/wallet/tx_builder.rs
  blob: 6a1ab40796e481416528f9042deca892b236aa26
  lines: 717-745
  symbol: TxBuilder::shrincs_signature_size
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/tx_builder.rs#L717-L745
links:
- type: about
  target: COD-net-wallet-p2mr-pqc
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: COD-net-wallet-signer
- type: cites
  target: GRV-011292
finding_type: math
claim: The leaf exhaustion formula in GRV-011292 (n*k for k rejected attempts on n inputs) is incorrect for valid multi-leaf/multi-slot descriptors, which can consume >1 counter per input per attempt, leading to undercounting.
targets:
- COD-net-wallet-p2mr-pqc
- PIN-R1-net-wallet
- COD-net-wallet-signer
claimed_severity: medium
severity_argument: 'This is a low-severity math discrepancy: the core safety property (no leaf reuse) holds, but the quantitative security margin estimate is wrong for a class of valid descriptors, affecting capacity planning.'
assumptions:
- The descriptor mr({pk_mr(shrincs(S)),multi_mr(1,shrincs(S),shrincs(S2))}) is valid and in scope
- The signer owns key S
evidence: Code review shows sign_pqc iterates all InputLeaf values and keys per leaf, signing each matching (key, leaf_hash) pair. A counterexample descriptor with two leaves matching the same key consumes two counters per input per signing attempt.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011292 via promoted misalignment MIS-000495. Overturns GRV-011292; related to GRV-001712 (per-leaf behavior) and TASK-025275.
task: TASK-909880
lease: LSE-045668
misalignment_origin:
  misalignment_id: MIS-000495
  graveyard_id: GRV-011292
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265171537
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed each SHRINCS input consumes exactly one counter per fee-bump attempt, ignoring that one input can have multiple matching (key, leaf) slots in valid multi-leaf descriptors.
---

## What the text says

In `src/p2mr/mod.rs` (lines 400-475), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed each SHRINCS input consumes exactly one counter per fee-bump attempt, ignoring that one input can have multiple matching (key, leaf) slots in valid multi-leaf descriptors.

## The issue

The leaf exhaustion formula in the prior analysis (n*k for k rejected attempts on n inputs) is incorrect for valid multi-leaf/multi-slot descriptors, which can consume >1 counter per input per attempt, leading to undercounting.

## Does it matter

This is a low-severity math discrepancy: the core safety property (no leaf reuse) holds, but the quantitative security margin estimate is wrong for a class of valid descriptors, affecting capacity planning.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011292`
- **Misalignment ID:** `MIS-000495`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed each SHRINCS input consumes exactly one counter per fee-bump attempt, ignoring that one input can have multiple matching (key, leaf) slots in valid multi-leaf descriptors.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's central quantitative claim, that k rejected bumps on n inputs use n*k UXMSS leaves, assumes exactly one signature per input. sign_pqc signs every owned key in every committed leaf, so one input can consume several counters per attempt. The safety conclusion (no leaf reuse) is correct, but the exhaustion estimate must be k times the number of matching (key, leaf) slots across the inputs, not n*k. This matters for valid descriptors that repeat a SHRINCS root across leaves or encodings, which are explicitly in scope elsewhere in this batch.

Independent confirmations: nemotron-3-ultra: The graveyard record claims k rejected fee bumps on n inputs use n×k UXMSS-d leaves. This is false for valid multi-leaf/multi-slot descriptors. In sign_pqc (src/p2mr/mod.rs:419-456), the loop iterates every InputLeaf (419) and every key in that leaf (420-421), filters for owned PQC keys (422-431), and calls sign_message for each match (432-456). signer.rs:254-256 reserves one counter per call. The PSBT signature key is key_bytes||leaf_hash (mr.rs:444-452), so distinct leaves/encodings do not deduplicate. build_fee_bump (mod.rs:1546-1603) drains inputs and constructs a fresh TxBuilder/PSBT, so each retry signs all matching slots again. Counterexample: one input with descriptor mr({pk_mr(shrincs(S)),multi_mr(1,shrincs(S),shrincs(S2))}) and a signer for S. Both leaves match S with different leaf_hashes, so one sign_pqc pass reserves two counters; k rejected attempts use 2k, not k. The no-reuse safety conclusion holds (counters persisted first), but the exhaustion formula is wrong. GRV-001712 records the per-leaf behavior. | kimi-k3.1-pro: Independently confirmed. At wallet commit 88a2202a87c4cce92db474c5c0c4997ada2d4cab, src/p2mr/mod.rs:413-421 iterates inputs, leaves and keys; :422-431 selects owned PQC keys; :432-456 computes each key/leaf-specific message and calls sign_message per match. src/shrincs/signer.rs:242-256 reserves before each signature, while src/shrincs/state.rs:151-165 advances that key's counter. Suppression is keyed by encoded key plus leaf_hash (miniscript commit 5365f5e14b8cd98ed564e226441faf93ed03565c, src/descriptor/mr.rs:444-452). The counterexample is valid: mr.rs:525-545 permits multi_mr(1,S,S2), and :919-927 permits the two-leaf tree, so pk_mr(S) plus multi_mr(1,S,S2) yields two distinct matching leaves for one input. Fresh fee-bump inputs do

## Supporting evidence

Pinned bdk-dev: src/p2mr/mod.rs:419-421 loops all InputLeaf values and leaf.keys(); :422-431 filters owned PQC keys; :432-456 computes a message and calls signer.sign_message for each match; :441 and PIN-R1-net-miniscript src/descriptor/mr.rs:444-452 make the PSBT key key-bytes||leaf_hash, so distinct leaves/encodings do not deduplicate; src/shrincs/signer.rs:254-256 reserves one counter per call. Counterexample: one input with descriptor mr({pk_mr(shrincs(S)),multi_mr(1,shrincs(S),shrincs(S2))}) and a signer for S. Both leaves match S and have different leaf hashes, so one sign_pqc pass reserves two counters; k rejected build_fee_bump attempts use 2k, not k. build_fee_bump drains the old inputs and constructs a new TxBuilder/PSBT (src/wallet/mod.rs:1546-1603), so each retry signs both leaves again.
