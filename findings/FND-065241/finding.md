---
id: FND-065241
type: finding
title: Incorrect equality condition for sqrt(2) improvement in GHHM bound comparison
summary: The graveyard record falsely claims the merged bound equals the sharp bound times sqrt(2) when S0=S1. Equality requires the stricter condition S0=S1=C, where C uses per-index maxima. A counterexample shows the ratio exceeds sqrt(2) despite equal sums.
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
- pin: PIN-R1-sa-lean-2
  path: lean-reprogramming/ShrincsSecurity/ReproNote/Ghhm.lean
  lines: 1284-1363
  symbol: thm_ghhm_fidelity; thm_ghhm; thm_ghhm_sharp
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/3c915682f2332b92809ea1cadaa1004485d59e38/lean-reprogramming/ShrincsSecurity/ReproNote/Ghhm.lean#L1284-L1363
- pin: PIN-R1-sa-lean-2
  path: lean-reprogramming/DEVIATIONS.md
  lines: 157-187
  symbol: 8.3 Section 4, thm:ghhm, cor:ghhm-pointwise
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/3c915682f2332b92809ea1cadaa1004485d59e38/lean-reprogramming/DEVIATIONS.md#L157-L187
links:
- type: about
  target: SPC-sa-reprogramming
- type: about
  target: PIN-R1-sa-lean-2
- type: cites
  target: GRV-018499
finding_type: math
claim: The claim 'the ratio 2 sqrt(C) / sqrt(2 sqrt(S0 S1)) equals sqrt(2) iff S0 = S1' in GRV-018499 is false. Equality requires the stricter condition S0 = S1 = C, where C = sum_j qhat_j * max(pMax0_j, pMax1_j). A counterexample with S0=S1=3 and C=29/9 yields a ratio > sqrt(2).
targets:
- SPC-sa-reprogramming
- PIN-R1-sa-lean-2
claimed_severity: low
severity_argument: This is a low-severity math discrepancy. It is a measurable error in a claimed mathematical condition within a security proof, but it does not affect the core security property (unforgeability) or the validity of the Lean theorems. It is a clarification of a bound's tightness.
assumptions:
- The definitions of S0, S1, and C from Ghhm.lean are correct.
- The counterexample construction is realizable within the GHHM adversary model.
evidence: Algebraic analysis shows the ratio equals sqrt(2) * sqrt(C) / (S0*S1)^(1/4). Equality to sqrt(2) requires C = sqrt(S0*S1). Since C >= max(S0,S1) >= sqrt(S0*S1), this forces C = S0 = S1. A concrete counterexample with S0=S1=3 and C=29/9 demonstrates the ratio > sqrt(2). The graveyard record's title, summary, and body lines 59-60 contain the false claim.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-018499 via promoted misalignment MIS-000429. Overturns GRV-018499. No existing FND covers this specific mathematical condition error.
task: TASK-909708
lease: LSE-044821
misalignment_origin:
  misalignment_id: MIS-000429
  graveyard_id: GRV-018499
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 23396902
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model (GRV-018499) incorrectly claimed the bound ratio equals sqrt(2) if and only if S0 = S1. It failed to account for the per-index maxima term C, which can be larger than S0 and S1 even when their sums are equal.
---

## What the text says

In `lean-reprogramming/ShrincsSecurity/ReproNote/Ghhm.lean` (lines 1284-1363), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) incorrectly claimed the bound ratio equals sqrt(2) if and only if S0 = S1. It failed to account for the per-index maxima term C, which can.

## The issue

The claim 'the ratio 2 sqrt(C) / sqrt(2 sqrt(S0 S1)) equals sqrt(2) iff S0 = S1' in the prior analysis is false. Equality requires the stricter condition S0 = S1 = C, where C = sum_j qhat_j * max(pMax0_j, pMax1_j). A counterexample with S0=S1=3 and C=29/9 yields a ratio > sqrt(2).

## Does it matter

This is a low-severity math discrepancy. It is a measurable error in a claimed mathematical condition within a security proof, but it does not affect the core security property (unforgeability) or the validity of the Lean theorems. It is a clarification of a bound's tightness.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-018499`
- **Misalignment ID:** `MIS-000429`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model (GRV-018499) incorrectly claimed the bound ratio equals sqrt(2) if and only if S0 = S1. It failed to account for the per-index maxima term C, which can be larger than S0 and S1 even when their sums are equal.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record conflates comparison with the two-game-sum bound P and comparison with the note's merged bound 2 sqrt(C). P/sharp has equality iff S0=S1. The merged-bound ratio is at least sqrt(2), but equals sqrt(2) only when S0=S1=C (per-index maxima agree wherever qhat_j>0); equal aggregate sums alone are insufficient. Correct the title, summary, and comparison section. No Lean theorem is defective.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. Ghhm.lean:1317-1325 defines the note's merged bound as 2√C where C = ∑ⱼ q̂ⱼ max(pMax₀ⱼ, pMax₁ⱼ). Ghhm.lean:1352-1357 gives the sharp bound √(2√Σ₀√Σ₁). The ratio 2√C / √(2√Σ₀√Σ₁) = √2 · √C / (Σ₀Σ₁)^(1/4). For this to equal √2 requires C = (Σ₀Σ₁)^(1/2). Since C ≥ max(Σ₀, Σ₁) and (Σ₀Σ₁)^(1/2) ≤ max(Σ₀, Σ₁), equality forces C = Σ₀ = Σ₁ (per-index maxima agree). The graveyard record's title, summary, and body line 59-60 claim equality iff Σ₀ = Σ₁, which is false; the counterexample at candidate lines 11-13 (Σ₀=Σ₁=3, C=29/9) confirms the ratio exceeds √2 despite equal sums. The symmetric-case claim survives only when C=Σ₀=Σ₁. | kimi-k3.1-pro: At commit 3c915682f2332b92809ea1cadaa1004485d59e38, lean-reprogramming/ShrincsSecurity/ReproNote/Ghhm.lean:109-116 defines game-specific pMax/sigma; lines 1314-1325 use C=sum qhat_j max(pMax0_j,pMax1_j), and lines 1350-1357 give sharp B=sqrt(2 sqrt(S0) sqrt(S1)). For positive sums, (2 sqrt(C)/B)^2=2C/sqrt(S0*S1). Since C>=max(S0,S1)>=sqrt(S0*S1), equality to sqrt(2) requires C=S0=S1 (per-index agreement at positive weights), not just S0=S1. I independently enumerated the candidate's Adv construction: retaining the first query's y makes the repeated query answer 0 in game 0 and 1 with probability 1/6 in game 1. It gives pMax0=(1/3,1/3,1), pMax1=(1/3,4/9,8/9), S0=S1=3, C=29/9, hence merged/sharp ratio squared 58/27>2. This refutes GRV-018499's title/summary/body equality claim; its own where_it_broke states the correct triple condition. lean-reprogramming/DEVIATIONS.md:184-186 says 'up to sqrt(2)' only against sqrt(S0)+sqrt(S1), not the merged bound. The correction changes the record's answer on exactly when the factor is sqrt(2); no Lean theorem defect is alleged.

## Supporting evidence

Pinned Ghhm.lean:96-116 defines sigma/pMax, 1317-1325 proves P <= 2 sqrt(C), and 1352-1357 proves sharp. Counterexample with N=3, X=Fin 3, Y=ZMod 2, X'=Unit, one workspace bit, fixed x; messages u=uniform on X and p=point mass at x; q=(1,1,0) plus a final no-query stage, so qhat=(1,2,2). Stage 0 queries x once and sends u. Stage 1 queries x again, copies the answer bit to the workspace, sends u on 0 and p on 1. Stage 2 sends p if the saved bit is 0 and u if it is 1. Game 0 gives pMax=(1/3,1/3,1); game 1 gives (1/3,4/9,8/9). Hence S0=S1=3 but C=1/3+2*(4/9)+2=29/9>3. The merged/sharp ratio squared is 2C/S0=58/27>2, so the ratio exceeds sqrt(2) despite equal sums. This is realizable in Ghhm.Adv's stage/message model.
