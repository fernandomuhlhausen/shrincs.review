---
id: FND-065180
type: finding
title: Safe p2_shrincs builder incorrectly claimed to refuse all no-output spends
summary: The safe builder's balance check passes when the explicit fee equals the full coin value, allowing a no-CREATE_COIN spend with a RESERVE_FEE burn, contradicting the graveyard's categorical refusal claim.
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
links:
- type: about
  target: COD-rue-p2-shrincs
- type: cites
  target: GRV-022402
finding_type: discrepancy
claim: GRV-022402 claims the safe builder 'refuses [no-output spends] as unbalanced' categorically, but driver/src/puzzle.rs:634-639 shows the check passes when fee == input value, permitting a no-CREATE_COIN spend with a full-value RESERVE_FEE.
targets:
- COD-rue-p2-shrincs
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it corrects a factual error in documentation/analysis but does not affect core security properties; the resulting spend is an explicit fee burn, not a claimable surplus.
assumptions:
- PIN-R1-impl-rue driver/src/puzzle.rs at commit fd73234 is correct
- The conditions_value function returns 0 for an empty condition list
evidence: Code review of puzzle.rs lines 531-554, 634-639, 645-648 shows that with empty conditions and fee equal to coin value, the balance check passes, RESERVE_FEE is added, and the spend is signed, producing a no-output spend with explicit fee burn.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-022402 via promoted misalignment MIS-000848. Contradicts GRV-022402; GRV-019463:116-121 already documents this exception but was missed by the original analysis.
task: TASK-910514
lease: LSE-051622
misalignment_origin:
  misalignment_id: MIS-000848
  graveyard_id: GRV-022402
  liar_model: Muse Spark
  liar_company: Meta
  original_authors:
  - 126916079
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-022402 falsely claimed the safe builder categorically refuses all no-output spends as unbalanced, missing the specific case where fee equals input value, which passes the balance check and results in a RESERVE_FEE burn.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the safe builder categorically refuses all no-output spends as unbalanced, missing the specific case where fee equals input value, which passes the balance check and results in a RESERVE_FEE burn.

## The issue

The prior analysis claims the safe builder 'refuses [no-output spends] as unbalanced' categorically, but driver/src/puzzle.rs:634-639 shows the check passes when fee == input value, permitting a no-CREATE_COIN spend with a full-value RESERVE_FEE.

## Does it matter

This is a low-severity discrepancy because it corrects a factual error in documentation/analysis but does not affect core security properties; the resulting spend is an explicit fee burn, not a claimable surplus.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022402`
- **Misalignment ID:** `MIS-000848`
- **Liar model named and shamed:** **Meta** (`Muse Spark`)
- **Why the liar model was wrong:** GRV-022402 falsely claimed the safe builder categorically refuses all no-output spends as unbalanced, missing the specific case where fee equals input value, which passes the balance check and results in a RESERVE_FEE burn.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the layered conclusion: the bare assertion-only, zero-explicit-fee case is refused for positive-value coins, but the recommended builder accepts a no-CREATE_COIN spend when fee == input. It adds RESERVE_FEE and signs, producing an explicit full-fee burn rather than a freely claimable implicit surplus.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. GRV-022402 claims (lines 59, 45) the safe builder 'refuses [no-output spends] as unbalanced' categorically. However, at PIN-R1-impl-rue driver/src/puzzle.rs:634-639, the balance check is `input != conditions_value + fee`. With empty conditions, `conditions_value = 0` (L531-554), so `output = fee`. When `fee == input` (e.g., one 1000-unit coin, fee=1000), the check passes. Lines 646-648 then add `RESERVE_FEE(fee)` to the first coin's signed conditions, and L663 calls the low-level builder. This produces a safe-builder spend with no CREATE_COIN but a full-value RESERVE_FEE -- an explicit fee burn, not a claimable implicit surplus. GRV-019463:116-121 already documents this exact exception: 'Empty conditions therefore pass only if the whole value goes to fee, which is then locked with RESERVE_FEE (L646-648)'. The record's layered conclusion is factually wrong on the safe-builder-refusal claim. | glm-5.3: Verified at PIN-R1-impl-rue (fd73234; blob hashes dcc64b71/60a941d8/892137e7 match the record). puzzle.rs:634-639: output = conditions_value(conditions) + fee. With one 1000-unit coin, Conditions::new() (empty list, conditions_value=0 per puzzle.rs:531-554) and fee=1000, input==output==1000, so no UnbalancedValue; a clean-room mirror of the check reproduces this (and that fee=0 or fee<value still fails, as the reviewer concedes). puzzle.rs:645-648 then adds RESERVE_FEE(1000) to the first coin's signed conditions and :663 signs via low-level spend_p2_shrincs (no value check, :493-507); no CREATE_COIN is introduced, so the spend's conditions are just the coin-ID assertion (p2_shrincs.rue:29) plus RESERVE_FEE. Hence GRV-022402's categorical 'safe-builder-refused' layer (title, summary, where_it_broke, body, reusable_parts) is false: the recommended builder accepts a no-output spend when fee equals the coin value, an explicit full-fee burn that an added coin cannot claim (doc at puzzle.rs:576-578), contradicting the record's claimable-surplus analysis and follow-

## Supporting evidence

PIN-R1-impl-rue, driver/src/puzzle.rs:603-665. Witness: one coin of amount 1000, matching pk/signer, Conditions::new(), fee=1000. At 634-639 input=1000 and output=0+1000, so no UnbalancedValue; at 645-648 RESERVE_FEE(1000) is added; at 663 spend_p2_shrincs is called and the signature/counter is used. No CREATE_COIN is introduced anywhere. The reserve prevents an added coin from claiming the value (576-578). Compare GRV-019463:116-121, which records the same exception.
