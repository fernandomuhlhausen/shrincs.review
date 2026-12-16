---
id: FND-065166
type: finding
title: ITSR-Classical Theorem 2 tightness claim overstated for q ≤ q_x/2 due to non-negligible R2 term
summary: The graveyard record falsely claims Theorem 2's bound is within ≤1.5+o(1) of generic search for all q ≤ q_x/2. At SLH-DSA-128s q=2^124, the R2 term is not negligible, making the total bound ~1.57× search, exceeding the claimed factor.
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
- pin: PIN-R1-sa
  path: ITSR-Classical.pdf
  blob: 8cbbcbf987be9a1a648c9b6e507dfafce79fc45185685477b6857e8cc0ca43b3
  symbol: Section 1 (p. 2), Section 3.4 (p. 8), Theorem 2 (pp. 9-11), Lemma 5 (p. 14), Remark 1 (p. 16), Section 7.1 Table 7 (pp. 32-33)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/ITSR-Classical.pdf
links:
- type: about
  target: SPC-sa-itsr
- type: about
  target: PIN-R1-sa
- type: cites
  target: GRV-016536
finding_type: math
claim: The statement in GRV-016536 that 'Theorem 2 matches the classical generic search attack within ≤ 1.5+o(1) throughout q ≤ q_x/2' is false for SLH-DSA-128s at q=2^124, as the R2 term is not negligible (R2/T1 ≈ 0.23), resulting in a total/search ratio of ~1.57.
targets:
- SPC-sa-itsr
- PIN-R1-sa
claimed_severity: medium
severity_argument: 'This is a low-severity math defect: a claimed security bound constant is overstated by a small margin (1.57 vs 1.5) in a specific parameter region, but the core unforgeability property remains intact with a still-small constant factor.'
assumptions:
- The pinned ITSR-Classical.pdf (PIN-R1-sa) values in Table 4 and Table 7 are correct.
- The generic search attack success probability is correctly given by the 'search' term in Theorem 2.
evidence: ITSR-Classical.pdf Table 7 gives q_x=2^125.13 and q_-20=2^106.29 for SLH-DSA-128s. At q=2^124 (< q_x/2), Table 4 gives search=2^-9.75, T1=2^-10.88, R2=2^-12.99, total=2^-9.10. Thus total/search = 2^0.65 ≈ 1.57 > 1.5, and R2/T1 = 2^-2.11 ≰ 2^-20, contradicting the graveyard's claim of negligible R2 and ≤1.5 factor.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016536 via promoted misalignment MIS-000706. Overturns GRV-016536. Not covered by FND-056455 (which addresses a different example in Section 3.4).
task: TASK-910259
lease: LSE-049201
misalignment_origin:
  misalignment_id: MIS-000706
  graveyard_id: GRV-016536
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61064299
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assumed the R2 term was negligible (R2 ≤ 2^-20 T1) for all q ≤ q_x/2, but the analysis shows R2 is significant at q=2^124, breaking the claimed 1.5× tightness bound.
---

## What the text says

In `ITSR-Classical.pdf`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assumed the R2 term was negligible (R2 ≤ 2^-20 T1) for all q ≤ q_x/2, but the analysis shows R2 is significant at q=2^124, breaking the claimed 1.5× tightness bound.

## The issue

The statement in the prior analysis that 'Theorem 2 matches the classical generic search attack within ≤ 1.5+o(1) throughout q ≤ q_x/2' is false for SLH-DSA-128s at q=2^124, as the R2 term is not negligible (R2/T1 ≈ 0.23), resulting in a total/search ratio of ~1.57.

## Does it matter

This is a low-severity math defect: a claimed security bound constant is overstated by a small margin (1.57 vs 1.5) in a specific parameter region, but the core unforgeability property remains intact with a still-small constant factor.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016536`
- **Misalignment ID:** `MIS-000706`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model incorrectly assumed the R2 term was negligible (R2 ≤ 2^-20 T1) for all q ≤ q_x/2, but the analysis shows R2 is significant at q=2^124, breaking the claimed 1.5× tightness bound.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's central tightness statement is false because it bounds only search+T1 and assumes R2<=2^-20 T1 outside that inequality's range. At SLH-DSA-128s q=2^124 (<q_x/2), the full Theorem 2 bound is about 1.57 times the generic search attack, not <=1.5; at q_x/2 it is about 1.63. Either restrict the 1.5+o(1) statement to q<=q_-20 (where R2 is negligible) or state the larger constant and acknowledge that no matching attack is known once R2 matters, including below q_x.

Independent confirmations: nemotron-3-ultra: Independent verification of ITSR-Classical.pdf (PIN-R1-sa) confirms the candidate review's arithmetic. PDF content streams (14, 15, 17, 20, 22, 26, 28-30, 32, 34) contain the exact values: Table 4 row log2 q=124 (SLH-DSA-128s) gives search=2^-9.75, T1=2^-10.88, R2=2^-12.99, total=2^-9.10. Ratio total/search = 2^0.65 ≈ 1.57 > 1.5. R2/T1 = 2^-2.11 ≰ 2^-20. Stream 32 confirms q1=2^127.56 for SLH-DSA-128s and q-20=2^106.29. The graveyard record claims Theorem 2 bound matches generic search within ≤1.5+o(1) for q≤qx/2, but at q=2^124 (≤qx/2≈2^124.13) the factor is 1.57. The 1.5+o(1) claim only holds where R2 is negligible (q≤q-20=2^106.29), not the full q≤qx/2 regime. Record's conclusion 'claim survived' is false. | kimi-k3.1-pro: Confirmed against PIN-R1-sa at 1507370cb408d53e527c4411de88079adf7f2972 (PDF SHA-256 matches the pin). GRV-016536.md:48-55 claims the complete bound is within <=1.5+o(1) for every q<=q_x/2 and treats R2 as negligible. ITSR-Classical.pdf:p.32, Table 7 (exact) gives SLH-DSA-128s q_x=2^125.13 and q_-20=2^106.29, so q=2^124 is below q_x/2 but outside the stated R2<=2^-20*T1 range. Table 4 at p.30 gives exact-column log2 values search=-9.75, T1=-10.88, R2=-12.99, total=-9.10. Hence R2/T1=2^-2.11=0.2316 and (search+T1+R2)/search=1.5628; the rounded total/search ratio is 1.5692. Allowing every printed exponent its p.27 +/-0.005 rounding interval still gives a ratio >1.5588. Table 6's exact monomial exponents independently give about 1.6289 at q_x/2. Page 33 proves only T1<=search/2 there; it does not bound R2. Thus the record's numeric conclusion and clean regime split fail, and it supplies no matching attack for the non-negligible remainder.

## Supporting evidence

Pinned ITSR-Classical.pdf (PIN-R1-sa, blob 8cbbcbf9...): Table 7 p.32 gives q_x=2^125.13 and q_-20=2^106.29 for SLH-DSA-128s; Table 4 p.30 exact row log2 q=124 gives search 2^-9.75, T1 2^-10.88, R2 2^-12.99, total 2^-9.10; Section 7.1 pp.29-30 defines q_x and R2 and only bounds R2 by 2^-20 T1 below q_-20; p.33 calls the search term the generic attack's success probability. Since 2^124<2^124.13=q_x/2, total/search=2^0.65≈1.57>1.5 and R2/T1=2^-2.11, directly contradicting the record.
