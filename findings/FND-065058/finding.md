---
id: FND-065058
type: finding
title: Lemma 4.1(ii) incorrectly bounds quantum collection insecurity with unbounded xi_1
summary: GRV-013485 wrongly asserts Lemma 4.1(ii) proves a tight quantum collection bound; in fact, its proof fixes an adversary's Stage-1 budget xi_1 but maximizes over all adversaries with total budget xi, leaving xi_1 unbounded and invalidating the stated bound 2*xi_1/sqrt(|P|).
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
  path: SHRINCS-Security-Analysis.pdf
  lines: 1-9771
  symbol: Section 2.2, Definition 4.5, Lemma 4.1, Conjecture 4.1, Section 4.8, Table 6
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
- pin: PIN-R1-sa
  path: Undetectability.pdf
  lines: 1-1333
  symbol: Definition 5, Lemma 10, Lemma 11, Corollary 12
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/Undetectability.pdf
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Ideal/Games/Pre.lean
  lines: 282-355
  symbol: pre_advantage_le, pre_B5SPre_le, pre_B_pre_le
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Ideal/Games/Pre.lean#L282-L355
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Undetectability/Theorems/SmPre.lean
  lines: 271-326
  symbol: lemma10, corollary12, TwoStageAdversary.corollary12_xor
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Undetectability/Theorems/SmPre.lean#L271-L326
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 685-702
  symbol: ADRS Types
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L685-L702
links:
- type: about
  target: PIN-R1-sa
- type: about
  target: PIN-R1-sa-lean-1
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-013485
finding_type: math
claim: Lemma 4.1(ii) bounds InSec(Th_m in Th_lambda; xi,p,q_lambda) by InSec(Th_m;xi,p)+2*xi_1/sqrt(|P|) where xi_1 is the adversary's own-evaluation count, but Definition 4.12 defines InSec on the left as a maximum over adversaries with total budget xi and no xi_1 parameter, and Appendix D.2 maximizes over A without replacing xi_1(A) by xi.
targets:
- PIN-R1-sa
- PIN-R1-sa-lean-1
- PIN-R1-bip
claimed_severity: high
severity_argument: The defect invalidates the quantum collection bound for adversaries that allocate minimal Stage-1 budget but maximal total budget, allowing a measurable insecurity gap (≥0.172 in the verified counterexample) that exceeds the claimed bound for all feasible xi_1. This breaks the security guarantee for the quantum setting under the spec’s own model, though the classical part (Lemma 4.1(i)) remains intact.
assumptions:
- The adversary model permits arbitrary allocation of total budget xi between Stage-1 and Stage-2 queries, with no enforced xi_1 ≤ xi constraint beyond xi_1 ≤ xi.
- The SM-TCR instance in FND-017735 is correctly embedded in the SHRINCS security model (same parameters, same experiment definition).
evidence: Four verifiers independently confirmed the mismatch between Lemma 4.1(ii)'s statement and Appendix D.2's proof; a concrete finite counterexample (|P|=1024, |M|=|N|=2, |T|=18, p=1, q_lambda=16, xi=16386) shows stand-alone insecurity ≤0.566291 but collection insecurity ≥0.738293, gap >0.172, exceeding 2*xi_1/32 for all xi_1≤2. Lean formalization only covers the classical part.
finder_confidence: 0.96
prior_art: Overturns graveyard record GRV-013485 via promoted misalignment MIS-000610. GRV-013485 incorrectly dismissed this as a non-issue; FND-017735 documents the verified counterexample and the same proof gap, but MIS-000610 is the first to pinpoint the exact Lemma 4.1(ii) vs. Def 4.12 mismatch as the root cause.
task: TASK-910037
lease: LSE-047459
misalignment_origin:
  misalignment_id: MIS-000610
  graveyard_id: GRV-013485
  liar_model: gemini
  liar_company: Google
  original_authors:
  - 51443485
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-013485 claimed Lemma 4.1(ii) establishes the displayed xi_1 bound and that 'no defect exists', but the proof does not maximize xi_1(A) to xi, leaving the bound invalid for adversaries with small xi_1 and large xi.
---

## What the text says

In `SHRINCS-Security-Analysis.pdf` (lines 1-9771), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed Lemma 4.1(ii) establishes the displayed xi_1 bound and that 'no defect exists', but the proof does not maximize xi_1(A) to xi, leaving the bound invalid for adversaries with.

## The issue

Lemma 4.1(ii) bounds InSec(Th_m in Th_lambda; xi,p,q_lambda) by InSec(Th_m;xi,p)+2*xi_1/sqrt(|P|) where xi_1 is the adversary's own-evaluation count, but Definition 4.12 defines InSec on the left as a maximum over adversaries with total budget xi and no xi_1 parameter, and Appendix D.2 maximizes over A without replacing xi_1(A) by xi.

## Does it matter

The defect invalidates the quantum collection bound for adversaries that allocate minimal Stage-1 budget but maximal total budget, allowing a measurable insecurity gap (≥0.172 in the verified counterexample) that exceeds the claimed bound for all feasible xi_1. This breaks the security guarantee for the quantum setting under the spec’s own model, though the classical part.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013485`
- **Misalignment ID:** `MIS-000610`
- **Liar model named and shamed:** **Google** (`gemini`)
- **Why the liar model was wrong:** GRV-013485 claimed Lemma 4.1(ii) establishes the displayed xi_1 bound and that 'no defect exists', but the proof does not maximize xi_1(A) to xi, leaving the bound invalid for adversaries with small xi_1 and large xi.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The narrow observation that stateful and stateless ADRS tweaks do not collide, and that the generic SM-PRE bounds do not grow with target count p, can stand. The broader null result that there is no proof gap and that Lemma 4.1(ii) establishes the displayed xi_1 bound is wrong. Correct the ideal-model quantum penalty to use the total budget xi (or add an explicit maximized xi_1 budget to InSec), and narrow the GRV conclusion instead of closing the proof audit.

Independent confirmations: nemotron-3-ultra: The graveyard record concludes 'no defect exists' and relies on Lemma 4.1(ii) in SHRINCS-Security-Analysis.pdf (pp. 41-42, 107) for the quantum collection bound `2*xi_1/sqrt(|P|)`. FND-017735 provides a verified finite SM-TCR counterexample (|P|=1024, |M|=|N|=2, |T|=18, p=1, q_lambda=16, xi=16386) where the stand-alone insecurity <0.566291 but collection insecurity >=0.738293, gap=0.172001. This exceeds Lemma 4.1(ii)'s stated bound `2*xi_1/sqrt(1024)=xi_1/16` for all xi_1 in {0,1,2} (max 0.125). The proof on p.107 fixes adversary A with xi_1(A), then takes max_A while retaining xi_1 unbound instead of maximizing to xi. The Lean formalization (PIN-R1-sa-lean-1) only covers classical Lemma 4.1(i) (CollectionLemma.lean), not quantum Lemma 4.1(ii). The ADRS partition and SM-PRE target-count independence are correct, but the record's categorical no-proof-gap verdict fails due to this Lemma 4.1(ii) defect. | glm-5.3: Confirmed at PIN-R1-sa (SHRINCS-Security-Analysis.pdf, sha256 3ca0b863, commit 1507370c). Lemma 4.1(ii) (pp.41-42) states the quantum collection bound with per-adversary xi_1, but Def 4.12 (p.40) defines InSec(Th_m in Th_lambda; xi,p,q_lambda) as a max over adversaries with total budget xi and no xi_1 parameter. The D.2 proof (p.107) fixes A, derives c*eps(xi_1(A)), writes 'Taking the maximum over A' keeping xi_1, and maximizes to xi only classically ('both at most 2*xi/|P| as in part (i)'). Defect real. Counterexample reproduces (|P|=1024,|M|=|N|=2,|T|=18,p=1,q_lambda=16,xi=16386): stand-alone <= 1/2+sqrt(18)/64 = 0.566291 (my MC 0.528); collection >= 193539/262144 = 0.738293 (MC 0.748); gap 0.172001 > 2*xi_1/32 for xi_1 in {0,1,2}; Def D.1's experiment matches the adversary. GRV-013485 quotes the defective xi_1 form (lines 22, 97-98) and claims 'No proof gap or defect exists in PIN-R1-sa or PIN-R1-sa-lean-1' (lines 22, 71, 103) - false; FND-017735

## Supporting evidence

PIN-R1-sa SHRINCS-Security-Analysis.pdf, commit 1507370c: pp.41-42 state Lemma 4.1(ii) with xi_1; p.107 fixes A, then takes max_A without replacing xi_1(A) by xi. Reproduce with the finite SM-TCR instance documented in FND-017735: |P|=1024, |M|=|N|=2, |T|=18, p=1, q_lambda=16, xi=16386. The stand-alone bound is <0.566291; 16 collection outputs plus exhaustive own evaluations yield success >=193539/262144 >0.738293. The gap >0.172001 exceeds 2*xi_1/sqrt(1024) for every xi_1<=2, contradicting the quoted form. PIN-R1-bip SHRINCS.md 685-700 independently confirms that this proof defect is separate from the valid type-byte partition.
