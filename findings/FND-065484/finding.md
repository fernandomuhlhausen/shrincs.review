---
id: FND-065484
type: finding
title: Chia mempool replacement rules allow first-seen padded SHRINCS spend to pin same-fee original
summary: GRV-014397 falsely claimed a padded spend is superseded by the original. Chia's can_replace requires a 10M mojo fee increase, which the same-fee original lacks, enabling pinning.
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
- pin: PIN-R1-impl-chialisp
  path: verify.clsp
  lines: 1-127
  permalink: https://github.com/bramcohen/chialisp-shrincs/blob/285fd6f38ae30e5a55eb55da69b470e6db193ba8/verify.clsp#L1-L127
links:
- type: about
  target: COD-chialisp-entry
- type: about
  target: PIN-R1-impl-chialisp
- type: about
  target: COD-chialisp-tests
- type: cites
  target: GRV-014397
finding_type: sec
claim: Under Chia's mempool replacement rules (can_replace), a valid padded SHRINCS spend arriving first cannot be replaced by the unpadded original with identical fee, because fee_increase=0 fails the MEMPOOL_MIN_FEE_INCREASE (10,000,000 mojo) requirement, forcing the owner to add fee or wait.
targets:
- COD-chialisp-entry
- PIN-R1-impl-chialisp
- COD-chialisp-tests
claimed_severity: medium
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it creates a measurable loss of security margin (pinning delay) under spec-permitted conditions (first-seen transaction), but does not break core unforgeability. The spec does not guard against this misuse hazard.'
assumptions:
- The attacker can broadcast a padded spend before the owner's original
- The padded spend's cost remains below the 5.5B mempool cap
- The original spend fee is identical to the padded spend fee
evidence: verify.clsp L116-125 reads only three atoms, allowing a padded tail. Chia mempool_manager.py L1216-1229 shows can_replace requires strictly higher fee/cost AND fee_increase >= 10,000,000. GRV-014357 confirms 450KB padding is valid and below cap.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-014397 via promoted misalignment MIS-000306. Overturns GRV-014397's 'no mempool-pinning' conclusion. Related to GRV-014357's first-seen delay case. Not covered by any existing FND.
task: TASK-909503
lease: LSE-043154
misalignment_origin:
  misalignment_id: MIS-000306
  graveyard_id: GRV-014397
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-014397 claimed an unpadded copy with higher fee-per-cost automatically supersedes a padded version. This ignored Chia's can_replace requirement for a minimum absolute fee increase, which the same-fee original fails.
---

## What the text says

In `verify.clsp` (lines 1-127), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed an unpadded copy with higher fee-per-cost automatically supersedes a padded version. This ignored Chia's can_replace requirement for a minimum absolute fee increase, which the same-fee original fails.

## The issue

Under Chia's mempool replacement rules (can_replace), a valid padded SHRINCS spend arriving first cannot be replaced by the unpadded original with identical fee, because fee_increase=0 fails the MEMPOOL_MIN_FEE_INCREASE (10,000,000 mojo) requirement, forcing the owner to add fee or wait.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it creates a measurable loss of security margin (pinning delay) under spec-permitted conditions (first-seen transaction), but does not break core unforgeability. The spec does not guard against this misuse hazard.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014397`
- **Misalignment ID:** `MIS-000306`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-014397 claimed an unpadded copy with higher fee-per-cost automatically supersedes a padded version. This ignored Chia's can_replace requirement for a minimum absolute fee increase, which the same-fee original fails.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

GRV-014397 says a pre-broadcast padded copy that enters a mempool is superseded by the unpadded original and concludes that no mempool-pinning applies. That is false under Chia's replacement rules. A padded copy with the same fee and higher cost has lower fee/cost, but the original's replacement attempt also has fee_increase = 0, below MEMPOOL_MIN_FEE_INCREASE = 10,000,000, so can_replace rejects it. The attacker can therefore delay the spend until the owner adds at least 10M mojos or mines it otherwise. The ~900 KB size claim and the rejection of a padded copy arriving second remain correct; the blanket no-pinning conclusion does not.

Independent confirmations: nemotron-3-ultra: The candidate reviewer's 'misalignment' verdict is correct. GRV-014397 claims no mempool-pinning defect because 'an unpadded copy with higher fee-per-cost supersedes any smaller padded version that did enter.' This is false. Chia's can_replace (chia/full_node/mempool_manager.py:1174-1267 at 5bfc79d) requires BOTH fee/cost increase AND fee_increase >= MEMPOOL_MIN_FEE_INCREASE (10,000,000 mojos at L57, L1227). An unpadded replacement has same fee (fee_increase=0), so it fails the minimum fee bump check. A padded copy arriving first (valid under 5.5B cap per GRV-014357's 450KB measurement) forces the owner to add 10M mojos or wait — this IS pinning. verify.clsp L2, L116-125 confirms no nil-tail check, allowing padded solutions. The ~900KB/5.5B cap and second-arrival rejection points in GRV-014397 are correct; only the 'unpadded supersedes padded' claim fails. | kimi-k3.1-pro: At 285fd6f, verify.clsp:2,116-125 reads only three atoms and never checks the tail. My clean-room path/serializer model confirms a 450000-byte fourth element or dotted tail preserves pk/msg/sig and adds 450004/450002 bytes = 5,400,048,000/5,400,024,000 cost; with GRV-014357's 68,995,759 base this is 5,469,043,759/5,469,019,759, below cap, while 900000*12000=10.8B. At Chia 5bfc79d, mempool_manager.py:374-376,825-826 sets/enforces the 5.5B cap; :1216-1229 plus :55-57 requires strictly higher fee/cost AND >=10,000,000 additional fee. With fee 50,000,000,000 (padded fee/cost>5), the original arriving second has higher fee/cost but zero fee increase, so it cannot replace a first-seen padded spend; adding 10M passes both fee predicates. This refutes GRV-014397:48's automatic-supersession claim. Padded-second rej

## Supporting evidence

Pinned verify.clsp L2, L116-125: only the three argument atoms are read; the tail is never checked. Chia-Network/chia-blockchain@5bfc79dd3b64698f9f952bba800153ac347458c8 chia/full_node/mempool_manager.py L374-376 (max_tx_clvm_cost default MAX_BLOCK_COST_CLVM//2), L825-826 (reject cost > cap), L1218-1227 (higher fee/cost and >=10M fee increase). Counterexample: with pinned vector 0-255-0, pass (pk msg sig . junk) through a raw-solution caller, where junk is a 450,000-byte atom. The verifier still returns (); the spend remains below 5.5B, but the same-fee original cannot replace it once it arrives first. GRV-014357 measured 450 KB valid and 460 KB over the cap.
