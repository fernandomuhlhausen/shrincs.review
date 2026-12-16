---
id: FND-065034
type: finding
title: Multi-instance FORS steering reduces forgery cost below claimed 2^57.7 bound
summary: The graveyard record incorrectly claimed the cheapest forgery with known sk_prf costs ~2^57.7. A multi-instance strategy using the full 2^40 signature budget achieves ~2^55 work, a measurable security margin loss.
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
  lines: 1092-1098
  symbol: 'opt_rand: deterministic (pk_seed) or hedged; PRF_msg_sl'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1092-L1098
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3363
  symbol: 'Computation Faults: countermeasures required where faults are a concern'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3363
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 563-606
  symbol: PRF_msg_sl and PRF_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L563-L606
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 101-105
  symbol: stateless parameters
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L101-L105
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-itsr
- type: about
  target: CON-adaptive-reprogramming
- type: about
  target: CON-hash-function
- type: cites
  target: GRV-007509
finding_type: math
claim: The security bound claimed in GRV-007509 (cheapest forgery ~2^57.7) is incorrect; a multi-instance steering strategy reduces the work to ~2^55 under the same model (known sk_prf, deterministic opt_rand=pk_seed).
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-itsr
- CON-adaptive-reprogramming
- CON-hash-function
claimed_severity: high
severity_argument: This is a measurable loss of the claimed security margin (from ~2^57.7 to ~2^55) while keeping the core unforgeability property intact. The spec permits the adversarial signing budget (2^40) and the multi-instance strategy is valid within the model.
assumptions:
- Adversary knows sk_prf via side channel
- Deterministic opt_rand=pk_seed is used
- Adversary can request up to 2^40 signatures
evidence: 'Pinned code confirms R1 parameters: 5 layers (h=9) → 45 FORS instance bits, 10 FORS trees (h=13). With known sk_prf, R=PRF_msg_sl(sk_prf, pk_seed, M) is predictable. Multi-instance strategy targets T=2^30 instances, grinds 2^15 trials per signature to hit any instance in T, achieving total ~2^55 work within the 2^40 signature budget.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-007509 via promoted misalignment MIS-000378. Overturns GRV-007509. Cites GRV-001728 which limited the 2^57.71 bound to one strategy family.
task: TASK-909643
lease: LSE-043999
misalignment_origin:
  misalignment_id: MIS-000378
  graveyard_id: GRV-007509
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 274053079
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed the single-instance strategy (q~5833) was globally optimal, costing ~2^57.7. It was wrong because it ignored the more efficient multi-instance strategy that leverages the full 2^40 signature budget to distribute load, reducing work to ~2^55.
---

## What the text says

In `SHRINCS.md` (lines 1092-1098), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed the single-instance strategy (q~5833) was globally optimal, costing ~2^57.7. It was wrong because it ignored the more efficient multi-instance strategy that leverages the full 2^40 signature budget.

## The issue

The security bound claimed in the prior analysis (cheapest forgery ~2^57.7) is incorrect; a multi-instance steering strategy reduces the work to ~2^55 under the same model (known sk_prf, deterministic opt_rand=pk_seed).

## Does it matter

This is a measurable loss of the claimed security margin (from ~2^57.7 to ~2^55) while keeping the core unforgeability property intact. The spec permits the adversarial signing budget (2^40) and the multi-instance strategy is valid within the model.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007509`
- **Misalignment ID:** `MIS-000378`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed the single-instance strategy (q~5833) was globally optimal, costing ~2^57.7. It was wrong because it ignored the more efficient multi-instance strategy that leverages the full 2^40 signature budget to distribute load, reducing work to ~2^55.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record establishes only the minimum of its single-instance random-load strategy, not the cheapest forgery. A multi-instance ledger reduces work to about 2^55 within the 2^40-signature budget. The hedged-mode conclusion and direction of the underlying chosen-message result remain sound; the security bound and claimed optimality need correction.

Independent confirmations: nemotron-3-ultra: The graveyard record claims the cheapest forgery with known sk_prf and deterministic opt_rand=pk_seed costs ~2^57.7 (single-instance strategy). The first reviewer correctly shows a multi-instance strategy achieves ~2^55: target T=2^30 FORS instances, grind q=2^40 signatures at 2^45/T=2^15 trials each (total 2^55 aiming work), average load 1024 signatures/instance, forgery work 2^45/(T·E[p^10])≈2^45.84. Total ~2^55.0025. Pinned source confirms: SPHX_LAYER_COUNT=5, SPHX_XMSS_HEIGHT=9 → 36 tree_index bits; SPHX_XMSS_HEIGHT=9 → 9 leaf_index bits; 45 instance bits total (impl/shrincs.py:101-105, :140, :1587-1588). FORS: 10 trees of height 13 (8192 leaves) (impl/shrincs.py:104-105). Deterministic R = PRF_msg_sl(sk_prf, pk_seed, M) is predictable with known sk_prf (impl/shrincs.py:1629-1633). Verification accepts attacker-chosen R from signature[:16] (impl/shrincs.py:1674-1683). Poisson load averaging gives E[p^10]=2^-30.8367 exactly matching reviewer. The record's claim of 2^57.7 global optimality is false; GRV-001728 limits that bound to one strategy family. Hedged-mode conclusion stands. | glm-5.3: Verified at PIN-R1-bip-impl (blob 414ed01c, hash-checked) and PIN-R1-bip (1fb1f2a8). Code confirms every citation: impl/shrincs.py:101-105 (5 layers h=9, 10 FORS trees h=13), :113 (STATELESS_SIGNATURE_BUDGET=2^40), :138-144/:1579-1589 (130 index bits + 36+9=45 instance bits, disjoint), :1629-1633 (deterministic opt_rand=pk_seed; R=HMAC(sk_prf,...)), :1674-1683 (verifier takes R from the signature; FORS/HT keyed only by instance at :1635-1639, so forgery in a tracked instance replays the HT sig and mixes per-tree FORS parts). Clean-room scripts reproduce the reviewer's numbers exactly: single-instance optimum 2^57.7064 at q=5833; multi-instance T=2^30, q=2^40 (the spec's own budget, SHRINCS.md Rationale): aiming 2^55.0000, p^10=2^-30.8915, forgery 2^45.8915, total 2^55.0026; Poisson E[p^10]=2^-30.8367. A toy Monte Carlo validates the model (32.06 vs 32.0; 1165 vs 1006). The record

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:101-105 fixes 5 layers of height 9, 10 FORS trees of height 13; :1579-1588 partitions 130 index bits and 45 instance bits; :1629-1633 derives signing R; :1674-1683 accepts attacker-chosen signature R. Reproduction: fix any set T=2^30 instances. For each signature, grind deterministic-R messages until H_msg_sl selects any member of T, costing 2^45/T=2^15 trials, and retain q=2^40 hits: total 2^55 trials. Loads average 1024 per instance. Let p=1-(1-1/8192)^1024. A forgery candidate succeeds against the T-set with approximately (T/2^45)*p^10 probability, so expected work is 2^45/(T*p^10)=2^45.8915; total is 2^55.0026. Poisson load averaging gives p^10=2^-30.8367 and the same 2^55.0025 total, below 2^57.706.
