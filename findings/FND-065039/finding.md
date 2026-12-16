---
id: FND-065039
type: finding
title: 'Hidden-slice O2H bound error: state dependence invalidates Parseval averaging'
summary: The graveyard record's exact bound 2√(q/|P|) for a single hidden target across m queried pk_seed domains is incorrect. The pre-query quantum state depends on the hidden target via the free Sigma oracle, breaking the uniform averaging assumption. The correct quantum ZeroDist…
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
- pin: PIN-R1-sa-lean-2
  path: lean-reprogramming/ShrincsSecurity/ReproNote/O2H.lean
  lines: 92-126
  symbol: O2H.diffMass and oneWayProb (disjoint-domain mass additivity over W = P x D)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/3c915682f2332b92809ea1cadaa1004485d59e38/lean-reprogramming/ShrincsSecurity/ReproNote/O2H.lean#L92-L126
- pin: PIN-R1-sa-lean-2
  path: lean-reprogramming/ShrincsSecurity/ReproNote/O2H.lean
  lines: 470-493
  symbol: O2H.o2h (|p_0^e - p_1^e| <= sqrt(q*omega_0) + sqrt(q*omega_1))
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/3c915682f2332b92809ea1cadaa1004485d59e38/lean-reprogramming/ShrincsSecurity/ReproNote/O2H.lean#L470-L493
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Notions/Generic/HiddenSlice.lean
  lines: 28-47
  symbol: HiddenSlice.reduction and abs_game_sub_le (Lemma C.9 reprogramming of hidden session parameter P' in P)
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Notions/Generic/HiddenSlice.lean#L28-L47
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  blob: 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138
  symbol: Appendix C Lemmas C.8-C.9 and Remark C.7 (hidden-slice reprogramming over parameter space P, pp. 101-104)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
links:
- type: about
  target: PIN-R1-sa-lean-2
- type: about
  target: PIN-R1-sa-lean-1
- type: about
  target: PIN-R1-sa
- type: about
  target: CON-adaptive-reprogramming
- type: about
  target: CON-qrom
- type: about
  target: CON-security-analysis-map
- type: cites
  target: GRV-009147
finding_type: math
claim: In the HiddenSlice setting (Lemma C.9) with a single hidden target P' and adversary A1 having free Sigma oracle access, the claimed exact O2H bound 2√(q/|P|) is false because the state before query i depends on P' via Sigma serving Th(P',·), invalidating the step E_{P'}[diffMass_i] = 1/|P|. The correct bound from Lemma C.8 is 2q/√|P|.
targets:
- PIN-R1-sa-lean-2
- PIN-R1-sa-lean-1
- PIN-R1-sa
- CON-adaptive-reprogramming
- CON-qrom
- CON-security-analysis-map
claimed_severity: high
severity_argument: This is a high severity defect because it constitutes a mathematically incorrect security bound in a core proof lemma (Lemma C.9) that underpins the SHRINCS EU-CMA security reduction. The error overstates the security level by a large margin under realistic quantum adversary capabilities.
assumptions:
- The adversary A1 has free Sigma oracle access as defined in HiddenSlice.lean
- The hidden target P' is uniformly random over set P
- The quantum adversary can perform Grover-like iterations using the free Sigma interface
evidence: O2H.lean lines 81-86 and 117-125 show stateAt evolves with the selected oracle permutation P_b(t). HiddenSlice.lean lines 121-130 and 158-164 show A1 has Th and free Sigma, with Sigma serving Th(P',·). A counterexample with |P|=|N|=2¹²⁸, two free Sigma queries, and 2⁶⁴ Grover iterations achieves advantage ~0.827 vs the claimed bound ≤2⁻³⁰. ZeroDistAdaptive.lean 509-519 gives the correct bound 2q/√|P|.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009147 via promoted misalignment MIS-000423. Overturns GRV-009147 which claimed exact bound 2√(q/|P|) for Regime 1 (single hidden target). No existing FND covers this specific mathematical error in the HiddenSlice O2H bound derivation.
task: TASK-909700
lease: LSE-045135
misalignment_origin:
  misalignment_id: MIS-000423
  graveyard_id: GRV-009147
  liar_model: gemini-4-carbon-high
  liar_company: Google
  original_authors:
  - 131133531
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-009147 falsely claimed E_{P'}[diffMass_i] = 1/|P| by assuming pre-query states are independent of the hidden target P', but in the HiddenSlice game with free Sigma, the state evolves dependently on P' via the oracle interface.
---

## What the text says

In `lean-reprogramming/ShrincsSecurity/ReproNote/O2H.lean` (lines 92-126), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed E_{P'}[diffMass_i] = 1/|P| by assuming pre-query states are independent of the hidden target P', but in the HiddenSlice game with free Sigma, the state evolves dependently on.

## The issue

In the HiddenSlice setting (Lemma C.9) with a single hidden target P' and adversary A1 having free Sigma oracle access, the claimed exact O2H bound 2√(q/|P|) is false because the state before query i depends on P' via Sigma serving Th(P',·), invalidating the step E_{P'}[diffMass_i] = 1/|P|. The correct bound from Lemma C.8 is 2q/√|P|.

## Does it matter

This is a high severity defect because it constitutes a mathematically incorrect security bound in a core proof lemma (Lemma C.9) that underpins the SHRINCS EU-CMA security reduction. The error overstates the security level by a large margin under realistic quantum adversary capabilities.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009147`
- **Misalignment ID:** `MIS-000423`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-009147 falsely claimed E_{P'}[diffMass_i] = 1/|P| by assuming pre-query states are independent of the hidden target P', but in the HiddenSlice game with free Sigma, the state evolves dependently on P' via the oracle interface.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's exact Regime-1 bound 2*sqrt(q/|P|) does not hold in the HiddenSlice setting it cites. The state before query i is not independent of the hidden target, so E_{P'}[diffMass_i] is not 1/|P|. The free Sigma interface lets an adversary Grover-search the hidden slice and exceed the claimed bound; the correct quantum ZeroDist bound is linear, 2q/sqrt(|P|). The exact three-regime classification must be corrected (the separate known-domain disjoint-union m-scaling argument is not the part refuted here).

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record's Regime 1 claims an exact O2H bound of 2√(q/|P|) for a single hidden P' across m queried pk_seed domains, citing HiddenSlice (Lemma C.9) and Lemma C.8. However, O2H.oneWayProbAt computes diffMass using stateAt under P_b (O2H.lean:118-119), and stateAt evolves under the oracle permutation (O2H.lean:81-86). In the HiddenSlice game, Sigma serves Th(P',·) to A1 (HiddenSlice.lean:158-164), so the state before query i depends on the hidden P'. The record's 'universal Parseval averaging' E_{P'}[diffMass_i] = 1/|P| assumes P'-independent states, which is false. The counterexample (|P|=|N|=2¹²⁸, two free Sigma queries, 2⁶⁴ Grover iterations, q=2⁶⁶) achieves advantage ~0.827 in Game 0 vs ≤2⁻¹²⁸ in Game 1, violating the claimed 2⁻³⁰ bound. The correct quantum ZeroDist bound (Lemma C.8, ZeroDistAdaptive.lean:509-519) is 2q/√|P| = 8 (vacuous), not 2√(q/|P|). Regime 2 (known-domain disjoint slices) is unaffected as it relies on Parseval over fixed disjoint slices, not hidden-slice averaging. | kimi-k3.1-pro: At 3c915682, O2H.lean:81-86 evolves stateAt with the selected oracle, and O2H.lean:117-125 averages diffMass over those runs; target dependence cannot be discarded. In HiddenSlice.lean:121-130 A1 has free Sigma, while HiddenSlice.lean:158-164 makes Sigma serve Th(P',.); Game 1 instead uses independent g (HiddenSlice.lean:185-217). Thus the record's E_{P'}[diffMass_i]=1/|P| step is unjustified. Independent witness: with |P|=|N|=2^128, obtain two free slice outputs, run 2^64 Grover iterations using four Th calls each (q=2^66), then compare the measured candidate with revealed P'. Except for a <=2^-128 nonuniqueness event, Game 0 succeeds with sin^2((2^65+1) asin(2^-64))=0.8268218104; Game 1 equality probability is 2^-128 because its first stage is

## Supporting evidence

O2H.lean 81-86,117-125 (stateAt uses P_b(t)); HiddenSlice.lean 121-130 (A1 has Th and free Sigma), 158-164 (Sigma serves Th(P',.)), 185-213 (Game1 uses independent g); ZeroDistAdaptive.lean 509-519 (Lemma C.8 = 2q/sqrt(|P|)). Witness: |P|=|N|=2^128, two free Sigma queries at d1,d2, then 2^64 Grover iterations over P testing both Th(P,di)=Sigma(di), using 4 Th queries per iteration (q=2^66). Game0 success sin^2((2^64*2+1)arcsin(2^-64)) ~= sin^2(2) ~= 0.827; Game1 false-positive probability <=2^-128. Record's bound: 2*sqrt(2^66/2^128)=2^-30.
