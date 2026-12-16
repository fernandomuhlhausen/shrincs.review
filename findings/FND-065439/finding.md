---
id: FND-065439
type: finding
title: One P2MR input can consume two SHRINCS counters, breaking n=input-count fee bound
summary: A single P2MR input with two matching SHRINCS key variants (e.g., shrincs(S) and hybrid(S,P)) can exhaust one counter and then sign statelessly, underestimating witness weight by 4,988 WU for UXMSS-16 at counter 16, invalidating the claim that n=input-count suffices for no…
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
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 251-281
  symbol: Structure::signature_size; STATELESS_SIGNATURE_SIZE
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L251-L281
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 200-235
  symbol: ShrincsSigner::next_signature_sizes; max_next_signature_size
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L200-L235
- pin: PIN-R1-net-wallet
  path: src/wallet/mod.rs
  blob: 4c8fa002cf9702d5083f42ec304a3e9823705ce6
  lines: 1546-1600
  symbol: Wallet::build_fee_bump
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/mod.rs#L1546-L1600
- pin: PIN-R1-net-wallet
  path: src/wallet/mod.rs
  blob: 4c8fa002cf9702d5083f42ec304a3e9823705ce6
  lines: 1786-1812
  symbol: Wallet::satisfaction_weight
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/mod.rs#L1786-L1812
- pin: PIN-R1-net-wallet
  path: src/wallet/tx_builder.rs
  blob: 6a1ab40796e481416528f9042deca892b236aa26
  lines: 718-751
  symbol: TxBuilder::shrincs_signature_size
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/tx_builder.rs#L718-L751
links:
- type: about
  target: CON-fxmss
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: SPC-budget
- type: about
  target: COD-net-wallet-signer
- type: about
  target: COD-net-wallet-leaf-select
- type: about
  target: COD-net-wallet-signature-header
- type: cites
  target: GRV-020618
finding_type: vector-gap
claim: The original model claimed that 'n=input-count suffices to avoid under-estimation' and that 'no under-estimation bug on exhaustion' exists, because each input is signed at most once per SHRINCS key; however, sign_pqc signs every matching key variant per input, and one input can require two SHRINCS signatures when key_is_ours matches multiple variants (e.g., shrincs(S) and hybrid(S,P)) in a 2-of-2 MrLeaf::multi.
targets:
- CON-fxmss
- PIN-R1-net-wallet
- SPC-budget
- COD-net-wallet-signer
- COD-net-wallet-leaf-select
- COD-net-wallet-signature-header
claimed_severity: high
severity_argument: 'This defect breaks the fee bound guarantee for a concrete, spec-permitted configuration: a 2-of-2 P2MR leaf containing both shrincs(S) and hybrid(S,P), with a signer holding both components and at the last usable UXMSS counter. The finalized witness is 4,988 WU heavier than estimated, exceeding typical fee bump headroom and risking transaction rejection or fee theft. The spec permits this leaf structure and key matching logic, and the signer state machine allows exhaustion mid-input.'
assumptions:
- The signer holds both shrincs(S) and hybrid(S,P) components for the same S,P
- The P2MR leaf is constructed as multi_mr(2, shrincs(S), hybrid(S,P))
- The UXMSS counter is at its last usable value (e.g., 16 for depth 16)
- No prior signature has been made using the same leaf and key variant
evidence: Multiple verifiers independently confirmed that sign_pqc iterates over all matching keys per leaf (p2mr/mod.rs:413-470), key_is_ours matches per component (p2mr/mod.rs:253-266), and MrLeaf::multi accepts distinct key variants (mr.rs:527-546). Size estimation uses a scalar shrincs_sig_size per key (mr.rs:432-442,584-597), so hybrid(S,P) is estimated at 922 B but actual stateless signature is 5,910 B, yielding a 4,988 WU gap. This is reproducible with a one-input P2MR spend at counter 16.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-020618 via promoted misalignment MIS-000779. GRV-020618 incorrectly concluded no under-estimation bug because it assumed one signature per input. FND-003430 documents multi-signature control flow but does not expose this counter-counting flaw; FND-025480 records a related weight counterexample but does not explicitly link it to the n=input-count fee bound assumption. This MIS identifies a distinct, spec-permitted vector not previously catalogued as a formal finding.
task: TASK-910387
lease: LSE-050667
misalignment_origin:
  misalignment_id: MIS-000779
  graveyard_id: GRV-020618
  liar_model: gemini-4-hydrogen
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model assumed that 'n=input-count' ensures no under-estimation because it treated each input as requiring at most one SHRINCS signature, ignoring that sign_pqc signs every matching key variant per input and that MrLeaf::multi can include multiple variants (e.g., shrincs(S) and hybrid(S,P)) in one input.
---

## What the text says

In `crates/shrincs/src/lib.rs` (lines 251-281), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model assumed that 'n=input-count' ensures no under-estimation because it treated each input as requiring at most one SHRINCS signature, ignoring that sign_pqc signs every matching key variant per input and.

## The issue

The original model claimed that 'n=input-count suffices to avoid under-estimation' and that 'no under-estimation bug on exhaustion' exists, because each input is signed at most once per SHRINCS key; however, sign_pqc signs every matching key variant per input, and one input can require two SHRINCS signatures when key_is_ours matches multiple variants (e.g., shrincs(S) and hybrid(S,P)) in a 2-of-2 MrLeaf::multi.

## Does it matter

This defect breaks the fee bound guarantee for a concrete, spec-permitted configuration: a 2-of-2 P2MR leaf containing both shrincs(S) and hybrid(S,P), with a signer holding both components and at the last usable UXMSS counter. The finalized witness is 4,988 WU heavier than estimated, exceeding typical fee bump headroom and risking transaction rejection or fee theft..

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020618`
- **Misalignment ID:** `MIS-000779`
- **Liar model named and shamed:** **Google** (`gemini-4-hydrogen`)
- **Why the liar model was wrong:** The original model assumed that 'n=input-count' ensures no under-estimation because it treated each input as requiring at most one SHRINCS signature, ignoring that sign_pqc signs every matching key variant per input and that MrLeaf::multi can include multiple variants (e.g., shrincs(S) and hybrid(S,P)) in one input.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The default stateless estimate and per-counter signature_size mapping hold, but the null result's optimized-caller conclusion does not. Counting inputs is not enough: sign_pqc can sign multiple required key variants sharing one SHRINCS key in one input. A lookahead of one can price only the last compact signature while the second required signature is stateless, underpricing the finalized witness by 4,988 WU in the concrete UXMSS-16 case. The conclusion should require n to cover every SHRINCS signature (all matching leaves and MrKey variants), not merely every signed input, and the no-under-estimation statement should be narrowed accordingly.

Independent confirmations: nemotron-3-ultra: Independently confirmed the misalignment. The graveyard record claims no under-estimation bug because n=input-count suffices, but sign_pqc (p2mr/mod.rs:413-470) signs every matching MrKey in every PQC leaf. key_is_ours (p2mr/mod.rs:253-266) matches shared SHRINCS components across distinct key variants (shrincs(S) and hybrid(S,P)). MrLeaf::multi (mr.rs:527-546) allows these distinct variants in one 2-of-2 leaf. MrKey::max_sig_size (mr.rs:432-442) and max_satisfaction_size (mr.rs:584-597) apply one scalar shrincs_sig_size to all keys. For UXMSS depth 16 at counter 16: max_next_signature_size(1) returns 790 B (signer.rs:226-234; shrincs/lib.rs:251-261). First signature uses last stateful counter (789 B raw +1 sighash); second signature for hybrid key in same input falls back to stateless (5777 B +132 P521 +1 sighash = 5910 B) vs estimated 922 B — a 4,988 WU underestimation. The record's sufficient condition (n >= inputs) is false; n must cover every SHRINCS signature across all matching keys. | glm-5.3: Confirmed at PIN-R1-net-wallet 88a2202a and PIN-R1-net-miniscript 5365f5e1. (1) sign_pqc iterates every leaf and key (src/p2mr/mod.rs:413-473); key_is_ours is part-wise, so a signer holding (S,P) matches both shrincs(S) and hybrid(S,P) (:253-266); each match calls sign_message (:456), reserving one counter per call (src/shrincs/signer.rs:242-269); the skip-check (:444-451) keys on whole MrKey+leaf_hash, so both variants are signed. (2) MrLeaf::multi dedups only whole MrKey values (mr.rs:536), so multi_mr(2,shrincs(S),hybrid(S,P)) is a valid required 2-of-2 PQC leaf; the weight formula applies one scalar to all keys (mr.rs:432-441,584-597; descriptor/mod.rs:373). (3) UXMSS depth

## Supporting evidence

At PIN-R1-net-wallet commit 88a2202a: src/shrincs/signer.rs:206-234 takes the maximum over only n signatures; :242-269 reserves once per sign_message; src/p2mr/mod.rs:253-266 matches shared key components and :413-470 signs every matching key in every leaf, with the SHRINCS call at :456. At PIN-R1-net-miniscript commit 5365f5e1: src/descriptor/mr.rs:527-546 compares whole MrKey values, so multi_mr(2,shrincs(S),hybrid(S,P)) is accepted; :432-440 and :584-597 size both entries using one scalar. Reproduce with a one-input P2MR spend through that required 2-of-2 leaf, a UXMSS depth-16 signer at counter 16 holding S and P, and builder.shrincs_signature_size(signer.max_next_signature_size(1)). shrincs(S) uses counter 16: raw 1+16+2+514+16*16=789, or 790 with sighash. The state is then exhausted. hybrid(S,P) signs statelessly at 132+5777+1=5910, versus the estimate 132+789+1=922. The finalized two-signature witness is 4988 WU heavier (both items retain three-byte length prefixes). The same failure applies when this sequence is used after build_fee_bump. Existing FND-003430 documents the multi-signature control flow and FND-025480 independently records the same weight counterexample.
