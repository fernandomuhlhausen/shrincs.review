---
id: FND-065081
type: finding
title: WOTS+C multi-target security bound understated due to flawed normal approximation
summary: The graveyard record GRV-002587 understates the multi-target security of WOTS+C by using a normal approximation that fails for the easy tail. The correct median work for 1M targets is ~2^31.6, not the claimed ~2^29.1, which is below the absolute minimum possible.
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
  lines: 1600-1630
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1600-L1630
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1802-1843
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1802-L1843
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 825-853
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L825-L853
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 961-998
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L961-L998
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-wots-c
- type: about
  target: COD-bip-impl-wots-c
- type: cites
  target: GRV-002587
finding_type: math
claim: The multi-target security bound for WOTS+C in GRV-002587 is mathematically incorrect. The claimed median work of ~2^29.1 hash trials for the weakest of 1,000,000 signatures is impossible, as it is below the absolute minimum work of 2^29.2812 bits. Correct binned DP yields median work of ~2^31.6.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-wots-c
- COD-bip-impl-wots-c
claimed_severity: medium
severity_argument: This is a low-severity math defect. It is a measurable loss of security margin (2^2.5 bits) in a hypothetical multi-target scenario, but the core security property (unforgeability) remains intact under the stated model. The one-signature security figures are correct.
assumptions:
- The attacker can grind many signatures (R', cnt') for many target messages.
- The verifier omits the constant-sum check, a hypothetical scenario.
evidence: Multiple independent verifiers performed exact dynamic programming over the 32-nibble sum-240 distribution. They confirmed the one-signature figures but found the normal approximation in GRV-002587's multi-target caveat misfits the thin easy tail, yielding impossible bounds. Correct binned DP gives median work of 2^33.4 (1000 targets) and 2^31.6 (1M targets).
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-002587 via promoted misalignment MIS-000136. Overturns GRV-002587's multi-target caveat. Related to GRV-002544 and GRV-004465 which contain similar DP calculations.
task: TASK-908174
lease: LSE-037650
misalignment_origin:
  misalignment_id: MIS-000136
  graveyard_id: GRV-002587
  liar_model: Muse Spark
  liar_company: Meta
  original_authors:
  - 272112916
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-002587) falsely claimed a median work of 'about 2^29' for 1M targets using a normal approximation. This is wrong because the approximation fails for the distribution's easy tail, and the claimed value is below the provable absolute minimum work.
---

## What the text says

In `SHRINCS.md` (lines 1600-1630), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed a median work of 'about 2^29' for 1M targets using a normal approximation. This is wrong because the approximation fails for the distribution's easy.

## The issue

The multi-target security bound for WOTS+C in the prior analysis is mathematically incorrect. The claimed median work of ~2^29.1 hash trials for the weakest of 1,000,000 signatures is impossible, as it is below the absolute minimum work of 2^29.2812 bits. Correct binned DP yields median work of ~2^31.6.

## Does it matter

This is a low-severity math defect. It is a measurable loss of security margin (2^2.5 bits) in a hypothetical multi-target scenario, but the core security property (unforgeability) remains intact under the stated model. The one-signature security figures are correct.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002587`
- **Misalignment ID:** `MIS-000136`
- **Liar model named and shamed:** **Meta** (`Muse Spark`)
- **Why the liar model was wrong:** The original model (GRV-002587) falsely claimed a median work of 'about 2^29' for 1M targets using a normal approximation. This is wrong because the approximation fails for the distribution's easy tail, and the claimed value is below the provable absolute minimum work.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Retain the null result for R1 and the one-signature figures, but correct the multi-target caveat and closing paragraph. The normal approximation used in GRV-002587:135-139 misses the non-normal easy tail. The best-of-one-million median expected work is about 2^31.6 H_grind trials, not 2^29.1 (or 'about 2^29' at lines 199-200); best-of-1000 is about 2^33.4, not 2^32.7.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's 'misalignment' verdict. The pinned R1 verifier correctly enforces the WOTS+C constant-sum check: SHRINCS.md:1661 (sum(indexes)==WOTS_C_CONSTANT_SUM) and impl/shrincs.py:850/984-988 (wots_c_map_digest returns None, wots_c_pubkey_from_sig rejects on None). The one-signature figures in GRV-002587 (median 2^39.3, mean 2^41.2, absolute best 2^29.2812 for sixteen 7s+sixteen 8s) are correct. However, the multi-target caveat (lines 135-139, 199-200) uses a normal approximation that fails for the easy tail. Exact binned DP (resolution 1/512 bit, rounding both ways) gives weakest-of-1000 median work 2^33.414..2^33.463 (not 2^32.7) and weakest-of-1,000,000 median work 2^31.592..2^31.643 (not 2^29.1). The claimed 2^29.1 is below the absolute minimum 2^29.2812, making it impossible. This is an arithmetic misalignment in the record's extrapolation, not an R1 implementation defect. | glm-5.3: Confirmed independently. (1) Null-result core holds: wots_c_map_digest returns None unless sum==240 (impl/shrincs.py:850-853 at PIN-R1-bip-impl), wots_c_pubkey_from_sig rejects None and completes chains d'->15 (:983-997); spec SHRINCS.md:1629,1652-1664 says the same; R' and counter are attacker-chosen (impl:1943, :983); H_grind gives 16 bytes -> 32 nibbles (:480-495). (2) One-signature figures reproduce with my own clean-room DP: N[240]=5181241160064611531897369560287267312, Pr[sum=240]=2^-6.0373, E[p]=2^-37.9123, E[1/p]=2^41.1552, W quantiles 44.70/43.03/40.75/39.24/37.80/35.91/34.72, sd 2.17, floor 2^29.2812, max 2^64 - all match the record's table. (3) The multi-target claims are wrong as the reviewer says: solving F(w)=1-2^(-1/N) on the binned conditional DP (floor/ceil digit rounding, 1/512-bit bins) gives best-of-1000 median easiest work 2^33.414..2^33.463 (record: 'about 2^32.7', GRV-002587.md:137) and best-of-10^6 2^31.592..2^31.642 (record: '2^29.1' at :138 and 'about 2^29' at :200). The normal approximation at :136 misfits

## Supporting evidence

Pinned mechanism: SHRINCS.md:1652-1664 makes each candidate 32 nibbles and conditions honest vectors on sum 240; impl/shrincs.py:944-958 reveals positions d_i and 990-997 advances from candidate d'_i. For fixed d, p(d)=prod((16-d_i)/16), and each honest sum-240 vector is uniform. To reproduce, DP the joint distribution of digit sum and work=-log2 p over 32 digits, condition on sum 240, and for N targets solve F_N(w)=(1-F(w))^N=1/2 for median easiest work. Rounding each coordinate both ways at 1/512-bit resolution gives N=1000: 2^33.414..33.463 and N=1000000: 2^31.592..31.643 (clean-room /work/scratch/audit_grv_002587_tail.py). GRV-002544:115 independently gives 2^33.4 at 1000; GRV-004465:181-205 gives the same DP and 2^31.58..31.63 at 2^20 targets. The claimed 2^29.1 is additionally below the absolute minimum 2^29.2812 for sixteen 7s and sixteen 8s.
