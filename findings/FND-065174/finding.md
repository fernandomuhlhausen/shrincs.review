---
id: FND-065174
type: finding
title: Incorrect substitution of challenge count q1 for quantum query count xi in sm-ud bound
summary: GRV-020735 incorrectly substitutes classical challenge count q1 (<= L*lsf) for quantum query count xi in Theorem 9's sm-ud bound, introducing spurious L dependence. The correct term is 64(xi+V_sf)^2/2^128, independent of challenge count.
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
links:
- type: about
  target: SPC-sa-undetectability
- type: about
  target: SPC-sa-main
- type: about
  target: PIN-R1-sa
- type: cites
  target: GRV-020735
finding_type: math
claim: The final security bound in GRV-020735 incorrectly uses 64*q1^2/2^128 where q1 <= L*lsf, but Theorem 9 of Undetectability.pdf bounds Adv_sm-ud by 4*q^2/|M| where q counts quantum queries to Th (xi_tilde = xi+V_sf), independent of classical challenge count p. The correct term is 64(xi+V_sf)^2/2^128.
targets:
- SPC-sa-undetectability
- SPC-sa-main
- PIN-R1-sa
claimed_severity: medium
severity_argument: 'This is a medium severity math defect: it introduces a spurious factor of L (number of signatures) into a core security bound, incorrectly inflating the claimed security margin. While the qualitative conclusion (no per-target factor) remains, the quantitative bound is wrong by a measurable margin that depends on L.'
assumptions:
- Theorem 9 of Undetectability.pdf is correctly stated
- Claim 4.4's resource definitions in SHRINCS-Security-Analysis.pdf are correct
- The joint-hybrid argument structure in F.3->F.4 is sound
evidence: 'PIN-R1-sa documents show: Claim 4.4 defines q1 <= L*lsf as challenge count; Theorem 9 uses q for quantum Th queries; Section 6.3 Table 6 instantiates q := xi+V explicitly stating challenge counts q1...q8 do not affect numbers; GRV-000612 independently confirms correct term as 64(xi+V_sf)^2/2^128.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-020735 via promoted misalignment MIS-000788. Overturns GRV-020735; corroborated by GRV-000612 lines 83-85.
task: TASK-910406
lease: LSE-053102
misalignment_origin:
  misalignment_id: MIS-000788
  graveyard_id: GRV-020735
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 40500387
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-020735 falsely claimed the sm-ud term was 64*q1^2/2^128 with q1 <= L*lsf, misreading Theorem 9's q as the challenge count instead of the quantum query count xi_tilde, introducing incorrect L dependence.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the sm-ud term was 64*q1^2/2^128 with q1 <= L*lsf, misreading Theorem 9's q as the challenge count instead of the quantum query count xi_tilde, introducing incorrect L dependence.

## The issue

The final security bound in the prior analysis incorrectly uses 64*q1^2/2^128 where q1 <= L*lsf, but Theorem 9 of Undetectability.pdf bounds Adv_sm-ud by 4*q^2/|M| where q counts quantum queries to Th (xi_tilde = xi+V_sf), independent of classical challenge count p. The correct term is 64(xi+V_sf)^2/2^128.

## Does it matter

This is a medium severity math defect: it introduces a spurious factor of L (number of signatures) into a core security bound, incorrectly inflating the claimed security margin. While the qualitative conclusion (no per-target factor) remains, the quantitative bound is wrong by a measurable margin that depends on L.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020735`
- **Misalignment ID:** `MIS-000788`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-020735 falsely claimed the sm-ud term was 64*q1^2/2^128 with q1 <= L*lsf, misreading Theorem 9's q as the challenge count instead of the quantum query count xi_tilde, introducing incorrect L dependence.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record's joint-hybrid argument and w factor hold, but its final resource substitution does not. Claim 4.4's q1 <= L*lsf counts classical SM-UD challenge queries; Undetectability.pdf Theorem 9 uses q quantum queries to Th and is independent of challenge count. PIN-R1-sa Section 4.3 defines InSec resources as time xi, challenge p and collection q_lambda, and Section 6.3 instantiates Table 6 at q := xi, explicitly stating that q1,...,q8 do not affect the concrete numbers. Replace 64q1^2/2^128 with 64*xi_tilde^2/2^128, xi_tilde <= xi+V_sf. This removes the spurious L*lsf dependence while preserving the correct conclusion that revealed signature blocks add no per-target factor.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict of 'misalignment' is correct. The graveyard record claims the F.3→F.4 hybrid gives w·4·q1²/|M| with q1 ≤ L·lsf (Claim 4.4), but this misreads Theorem 9 of Undetectability.pdf. Theorem 9 (p. 12) bounds Adv_sm-ud ≤ 4q²/|M| where q counts quantum queries to Th, and the bound is independent of p (classical challenge queries). Claim 4.4 (SHRINCS-Security-Analysis.pdf, p. 56, Stream 55) states the advantage as w·InSec_sm-ud(F²_Thλ; ξ̃; q1; qλ,1) with ξ̃ = ξ + V_sf. Table 6 (Stream 84) and Section 6.3 (Stream 88) instantiate the quantum sm-ud row at q := ξ + V, explicitly noting challenge counts q1…q8 do not affect the numbers. The correct term is w·4·ξ̃²/|M| = 64(ξ+V_sf)²/2^128 for w=16, not 64·q1²/2^128. GRV-000612 (lines 83-85) independently confirms: 'Under Convention I… the term is w·4ξ̃²/2^128… 64(ξ+V_sf)²/2^128… 2^-104.09 at ξ = 0, at every depth.' The graveyard record's substitution of q1 for q is wrong. | kimi-k3.1-pro: The hybrid part reproduces at 1507370c: SHRINCS-Security-Analysis.pdf pp.54-56 uses one joint {phi_j,i} distribution, rebuilds revealed blocks/public keys from it, challenges exactly chains with a-1>gamma, and relaxes w-2 hops to w. The defect is graveyard/GRV-020735.md:60-68: q1 is not Theorem 9's q. Claim 4.4 (main PDF p.56) gives q1<=L*lsf and xi_tilde<=xi+Vsf. Section 4.3 pp.40-41 separates challenge p, collection q_lambda, and own-evaluation time xi; Undetectability.pdf Definition 4 pp.7-8 and Theorem 9 p.12 distinguish at most p classical challenges from q quantum Th queries and bound 4q^2/|M|. Table 6 p.77 repeats q=hash queries, p=challenges; Section 6.3 pp.77-78 excludes q1,...,q8 and

## Supporting evidence

PIN-R1-sa SHRINCS-Security-Analysis.pdf: Claim 4.4, printed p.56 (q1 <= L*lsf and xi_tilde <= xi+V_sf); Section 4.3, pp.40-41 (resource definitions); Table 6 p.77 and Section 6.3 pp.77-78 (q is the hash-query/time count; challenge counts do not affect the numbers). PIN-R1-sa Undetectability.pdf: Theorem 9 p.12 (q quantum queries to Th, at most p classical challenge queries, bound independent of p). Corroboration: graveyard/GRV-000612.md:83-85 gives the correct term 64(xi+V_sf)^2/2^128.
