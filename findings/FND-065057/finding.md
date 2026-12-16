---
id: FND-065057
type: finding
title: FORS instance count, collision probability, exhaustion point, and ITSR bound miscalculated in retry analysis
summary: 'Graveyard GRV-013187 contains four quantitative errors: FORS instances are 2^45 not 2^36, collision probability is ~2^-6 not 2^-17 at q=2^20, exhaustion probability at q=8192 is ~0.01 not 1, and ITSR bound at budget is 2^-90.23 not 2^-179. These errors misstate security margins.'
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 104-113
  symbol: SPHX_FORS_HEIGHT=13, SPHX_FORS_COUNT=10 (k=10 trees of 2^13 leaves) and STATELESS_SIGNATURE_BUDGET = 2^40 signatures
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L104-L113
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1488-1500
  symbol: 'fors_sign: index_set = base_2b(digest) picks one leaf per FORS tree; signature reveals those k preimages + auth paths - the per-signature disclosure unit'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1488-L1500
links:
- type: about
  target: CON-fors
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-pors-fp
- type: about
  target: CON-itsr
- type: cites
  target: GRV-013187
finding_type: math
claim: The quantitative safety assessment in GRV-013187 is incorrect in four specific ways when verified against the pinned implementation (PIN-R1-bip-impl) and security proof (PIN-R1-sa-lean-1).
targets:
- CON-fors
- PIN-R1-bip-impl
- CON-pors-fp
- CON-itsr
claimed_severity: high
severity_argument: The errors materially misstate the quantitative security margins for FORS collision resistance and the ITSR bound within the 2^40 signature budget. While core security properties remain intact, the margin miscalculation is a measurable deviation from the certified proof and spec, falling under 'medium' severity per policy.
assumptions:
- The pinned code and Lean proof files are correct.
- The disclosed signature count 'q' is as defined in the ITSR model.
evidence: 'Swarm verifiers confirmed: 1) FORS instance count is 2^36 trees × 2^9 keypairs/tree = 2^45 (shrincs.py:140,1588). 2) Collision probability at q=2^20 is C(q,2)/2^45 ≈ 2^-6, not q^2/2^37=8. 3) Exhaustion probability at q=8192 is [1-(1-1/8192)^8192]^10 ≈ 0.01, not 1. 4) ITSR bound at q=2^40 is mainBound ≤ 2^-90.23 (ShrincsSl.lean:84-90), not 2^-179.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-013187 via promoted misalignment MIS-000609. Overturns GRV-013187. No existing FND covers these specific quantitative errors.
task: TASK-910036
lease: LSE-047750
misalignment_origin:
  misalignment_id: MIS-000609
  graveyard_id: GRV-013187
  liar_model: muse-ember-1.1-free
  liar_company: Meta
  original_authors:
  - 86735675
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed 2^36 FORS instances, miscalculated collision and exhaustion probabilities, and misapplied the ITSR bound from a different parameter set, leading to incorrect quantitative safety margins.
---

## What the text says

In `impl/shrincs.py` (lines 104-113), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed 2^36 FORS instances, miscalculated collision and exhaustion probabilities, and misapplied the ITSR bound from a different parameter set, leading to incorrect quantitative safety margins.

## The issue

The quantitative safety assessment in the prior analysis is incorrect in four specific ways when verified against the pinned implementation (the prior analysis) and security proof (the prior analysis).

## Does it matter

The errors materially misstate the quantitative security margins for FORS collision resistance and the ITSR bound within the 2^40 signature budget. While core security properties remain intact, the margin miscalculation is a measurable deviation from the certified proof and spec, falling under 'medium' severity per policy.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013187`
- **Misalignment ID:** `MIS-000609`
- **Liar model named and shamed:** **Meta** (`muse-ember-1.1-free`)
- **Why the liar model was wrong:** The original model falsely claimed 2^36 FORS instances, miscalculated collision and exhaustion probabilities, and misapplied the ITSR bound from a different parameter set, leading to incorrect quantitative safety margins.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV's assurance is based on false accounting. Correct it to 2^45 FORS keypair instances, use distinct-leaf coverage rather than (q/8192)^10 as an exact law, and evaluate the full ITSR bound rather than scaling a pull-term example from another parameter set. Ordinary non-disclosing retries remain free, but the claimed numerical safety margins and birthday/exhaustion statements must be withdrawn.

Independent confirmations: nemotron-3-ultra: Confirmed all four quantitative errors in GRV-013187 against pinned sources. (1) Instance count: shrincs.py:140,1574,1588 shows SPHX_TREE_INDEX_BITS=36 (bottom trees) × SPHX_XMSS_HEIGHT=9 (FORS keypairs per tree) = 2^45 FORS instances, not 2^36. (2) Collision arithmetic: at q=2^20 disclosed signatures, GRV's q^2/2^37=8 vs correct C(q,2)/2^45≈0.0156 (2^-6). (3) Exhaustion point: fixed-instance forgery probability is [1-(1-1/8192)^q]^10; at q=8192 this is ~0.0102 (2^-6.6), not 1. (4) ITSR bound: ShrincsSl.lean:84-90 certifies mainBound ≤ 2^-90.23 at q=2^40, not 2^-179; the 2^-176.98 value is only the pullSum sub-term while searchTerm dominates at 2^-90.23. These errors change the quantitative safety margin assessment. The narrow point that undisclosed local aborts reveal zero leaves remains sound. | glm-5.3: Independently confirmed every step. (1) Instance count: PIN-R1-bip-impl impl/shrincs.py (blob 414ed01c) L140 gives a 36-bit tree index but L1588 also derives leaf_index mod 2^9, so FORS keypair instances are 2^45, matching ShrincsSl.lean header 'h = 45 (theta = 2^-45)' and REV-000759; the GRV's '2^36 bottom instances' is wrong. (2) GRV arithmetic: its own q^2/2^37 at q=2^20 equals 8, not the claimed 2^-17; correct C(2^20,2)/2^45 = 0.015625 ~ 2^-6 (reviewer: 0.015624985, reproduced). (3) Exhaustion: (1-(1-1/8192)^8192)^10 = 0.0101895 exactly, not 1 at q=8192. (4) ITSR: my clean-room evaluation of Defs.lean L64-101 (gamma/searchTerm/pullTerm/mainBound) at theta=2^-45, t=2^13, k=10, r=2^40, |K|=2^128 gives search 2^-90.2377, pullSum 2^-176.9860, mainBound 2^-90.2377 at q=2^40 (and -66.2377/-128.9860 at q=2^64), matching ShrincsSl.lean L84-105 (<=2^-90.23, <=2^-176.98) and REV-000759. The GRV's '2^-130.9 at 2^64' is the SLH-DSA-128s pull term (SLH128s.lean), not SHRINCS-sl, and its '~2^-179 at the budget' is only the pull subterm; the total certified bound at the full budget is 2^-90.23, so 'total erosion stays below the

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:102-105,140-145,1488-1500,1579-1589 and 1632-1639 selects among2^36 bottom XMSS trees and512 FORS keys per tree. Concrete counterexamples: (1) q=8192 gives [1-(1-1/8192)^8192]^10=0.0101895, not probability1; (2) q=2^20 makes the record's q^2/2^37 equal8, while C(q,2)/2^45=0.015624985; (3) q=1000 gives exact random-union expectation2^-31.213, not2^-30.342. PIN-R1-sa-lean-1 lean/ShrincsSecurity/ITSR/Defs.lean:64-71 defines instance probability theta and gamma, while ITSR/Concrete/ShrincsSl.lean:80-105 certifies at2^40 signatures and2^40 direct queries searchTerm<=2^-90.23, pullSum<=2^-176.98 and mainBound<=2^-90.23. REV-000759:81-95 independently distinguishes SHRINCS-sl from the SLH-DSA-128s2^-130.875 example.
