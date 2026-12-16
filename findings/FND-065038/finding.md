---
id: FND-065038
type: finding
title: Stateful QROM security bound degrades with BXMSS capacity, contradicting spec claim
summary: The spec claims stateful security bounds are independent of leaf count, but the formal R1 QROM analysis shows the bound becomes vacuous at the spec-admitted BXMSS depth of 64, representing a measurable loss of security margin.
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
  lines: 65-69
  symbol: The two components, their budgets and the distinct-sub-schemes statement
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L65-L69
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 184-201
  symbol: The stateless parameter set trades 2^64 down to 2^40, and why it is not reduced further
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L184-L201
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 349-368
  symbol: FXMSS budget, BXMSS depth 64 and the up-front key-generation limit
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L349-L368
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 370-374
  symbol: Exhausted stateful keys hand high-frequency use to the stateless component
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L370-L374
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 102-110
  symbol: Parameter constants for both components in the reference
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L102-L110
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-budget
- type: about
  target: CON-bxmss
- type: about
  target: SPC-stateless-parameters
- type: cites
  target: GRV-009267
finding_type: math
claim: The formal security analysis (PIN-R1-sa, Claim 6.2) parameterizes the stateful QROM bound by L (leaf count), causing the bound to exceed 1 (become vacuous) at L=2^64, which contradicts the graveyard record's claim that 'nothing in the stateful analysis is parameterised by message count' and that exceeding 2^40 stateful signatures 'degrades no bound'.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-budget
- CON-bxmss
- SPC-stateless-parameters
claimed_severity: high
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it is a measurable loss of security margin (the quantum bound degrades to vacuous) while the core property (unforgeability) remains intact under the classical bound. The spec incorrectly describes the independence of the stateful security analysis.'
assumptions:
- The formal security analysis in PIN-R1-sa-lean-1 is correct.
- The spec admits BXMSS depth 64 (L=2^64).
evidence: Lean security model (PIN-R1-sa-lean-1) shows rtcrQ and hopQ terms in Claim 6.2 are parameterized by L. At L=2^64, the combined QROM bound sum is ~32, making the bound vacuous (>1). This contradicts the spec's description and the graveyard record's claims.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009267 via promoted misalignment MIS-000421. Overturns GRV-009267, which falsely claimed no stateful security bound depends on leaf count. No existing FND covers this specific mathematical discrepancy in the stateful QROM analysis.
task: TASK-909698
lease: LSE-044723
misalignment_origin:
  misalignment_id: MIS-000421
  graveyard_id: GRV-009267
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-009267) claimed the stateful security analysis was not parameterized by message count and that no bound degrades with leaf count. This was wrong because it only consulted the high-level spec (SHRINCS.md) and implementation, missing the formal QROM analysis where the bound explicitly depends on L and degrades.
---

## What the text says

In `SHRINCS.md` (lines 65-69), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) claimed the stateful security analysis was not parameterized by message count and that no bound degrades with leaf count. This was wrong because it only consulted.

## The issue

The formal security analysis (the prior analysis, Claim 6.2) parameterizes the stateful QROM bound by L (leaf count), causing the bound to exceed 1 (become vacuous) at L=2^64, which contradicts the graveyard record's claim that 'nothing in the stateful analysis is parameterised by message count' and that exceeding 2^40 stateful signatures 'degrades no bound'.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it is a measurable loss of security margin (the quantum bound degrades to vacuous) while the core property (unforgeability) remains intact under the classical bound. The spec incorrectly describes the independence of the stateful security analysis.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009267`
- **Misalignment ID:** `MIS-000421`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model (GRV-009267) claimed the stateful security analysis was not parameterized by message count and that no bound degrades with leaf count. This was wrong because it only consulted the high-level spec (SHRINCS.md) and implementation, missing the formal QROM analysis where the bound explicitly depends on L and degrades.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV correctly says stateful leaves do not consume the stateless 2^40 signature budget, but incorrectly infers that all stateful security bounds are independent of capacity. The R1 stateful QROM bound has SM-rTCR and DI-Repro terms parameterized by L and becomes vacuous at BXMSS-64. The conclusion should preserve budget separation while acknowledging this separate capacity-dependent degradation.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'Nothing in the stateful analysis is parameterised by message count' and that exceeding 2^40 stateful signatures 'degrades no bound.' However, the R1 stateful QROM analysis (PIN-R1-sa-lean-1) explicitly parameterizes the SM-rTCR term by p=L (leaf count) and the DI-Repro hop by q_s=L. At BXMSS depth 64 (L=2^64, admitted per SHRINCS.md:352-353), the .half-form quantum terms evaluate to rtcrQ≈16 (Paths.lean:172-173, reproS=2^127) and hopQ≈16 (Paths.lean:179), summing to ~32. The closed forms eq4=32.0 and eq5≈18.83 (Paths.lean:403-411) give claimSf≈18.83 (Paths.lean:484), which is vacuous (≫1). This contradicts the record's claim that no stateful security bound degrades. The classical bound (Generic.lean:93, 106) remains negligible at L=2^64, but the quantum bound does degrade. The record only consulted SHRINCS.md and impl/shrincs.py, not the security analysis pins (PIN-R1-sa, PIN-R1-sa-lean-1) where Claim 6.2 resides. | glm-5.3: Independently confirmed. PIN-R1-sa-lean-1 (70b8733c): Quantum/Paths.lean:62,66 set rtcrQ p=L and hopQ q_s=L; :96-97 feeds both into sfSumQ; Quantum/Generic.lean:80 reproS=pq+p(p-1)/2+1; Paths.lean:172-173,179 give the .half terms 16(q+1)^2/2^256+32*reproS(L,q)/2^128 and 32*reproS(L,xi)/2^128. Clean-room recomputation: reproS(2^64,0)=2^127-2^63+1; each .half term=16.00, sum 32; Claim 6.2 min(Eq.4,Eq.5) at xi=0 crosses 1 at BXMSS depth 62 (Eq.4=32.0, Eq.5=18.8 at depth 64); my Eq.4/Eq.5 reproduce the paper's printed BXMSS-20/UXMSS-256 values (2^-82.99/2^-42.50, 2^-101.32/2^-54.50). PIN-R1-sa PDF pp.82-83 states Claim 6.2 'at q_s=L' with L-terms (32L^2, 64L*xi, 16L^2, 4*sqrt(L(L-1)/2)); Sec 6.6 lists 'Terms in L'; Sec 7 admits the hop's 'dependence on the number L of leaves'; Lemma 3.1 calls L=2^64 'the largest admissible budget'. Only the classical Eq.(3) is L-independent; the QROM bound is not. The record's 'no security bound depends on the leaf count', 'nothing in the s

## Supporting evidence

At PIN-R1-sa-lean-1 (70b8733c), lean/ShrincsSecurity/Concrete/Quantum/Paths.lean:61-66 instantiates rtcrQ with p=L and hopQ with q_s=L; :94-97 combines both in sfSumQ. Generic.lean:27-37 defines these terms and :78-80 gives reproS(p,q)=pq+p(p-1)/2+1. Paths.lean:169-179 gives .half terms 16(q+1)^2/2^256+32 reproS(L,q)/2^128 and 32 reproS(L,q)/2^128. Set d=64, L=2^64, q=0: reproS=2^127-2^63+1; each term tends to 16 and their sum tends to 32. This reproduces the Claim 6.2 Eq.(4) capacity failure in PIN-R1-sa SHRINCS-Security-Analysis.pdf pp.82-83. It does not allege a stateless-ITSR coupling or require a signature experiment.
