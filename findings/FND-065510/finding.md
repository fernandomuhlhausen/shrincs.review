---
id: FND-065510
type: finding
title: Incorrect conditional min-entropy bound for R::Fast retry in ff4 library
summary: GRV-014988 incorrectly claims R retains at least 128 - log2(T) bits of min-entropy after T retries. The correct conditional min-entropy is log2(|E|), where E is the acceptance set, which can be substantially lower.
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
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 28-31
  symbol: 'coin: R::Fast randomizer'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L28-L31
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 66-69
  symbol: 'sign_sf: R from coin or hmac_open'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L66-L69
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 247-266
  symbol: 'Service::run: errors end the operation'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L247-L266
links:
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-014988
finding_type: math
claim: The mathematical statement in GRV-014988 that 'Conditioned on success, no single R value has probability above T times 2^-128, so R keeps at least 128 - log2 T bits of min-entropy' is false. For a fixed acceptance set E, the conditional min-entropy is log2(|E|), not 128 - log2(T).
targets:
- PIN-R1-impl-mpc
claimed_severity: medium
severity_argument: This is a medium severity defect because it constitutes a measurable loss of security margin in the analysis of the ff4 library's retry behavior. While the core property remains intact, the claimed security bound is wrong by a potentially large margin.
assumptions:
- The adversary can abort after seeing each fresh R
- The caller retries up to T times
- The acceptance set E is fixed
evidence: 'Counterexample arithmetic shows: with N=2^128, T=2^20, |E|=2^88, conditional probability Pr[R=r|success]=1/|E|=2^-88, giving 88 bits of min-entropy, not the claimed 108 bits. The record conflates joint and conditional probability.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-014988 via promoted misalignment MIS-000670. Distinct from prior target record FND-000289. Overturns GRV-014988. No existing FND covers this exact mathematical error in the retry analysis.
task: TASK-910135
lease: LSE-048562
misalignment_origin:
  misalignment_id: MIS-000670
  graveyard_id: GRV-014988
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 300223672
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed that conditional min-entropy after T retries is at least 128 - log2(T) bits. It was wrong because it used the joint probability bound (T/N) instead of the correct conditional probability (1/|E|).
---

## What the text says

In `ff4/src/sign.rs` (lines 28-31), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed that conditional min-entropy after T retries is at least 128 - log2(T) bits. It was wrong because it used the joint probability bound (T/N) instead of the.

## The issue

The mathematical statement in the prior analysis that 'Conditioned on success, no single R value has probability above T times 2^-128, so R keeps at least 128 - log2 T bits of min-entropy' is false. For a fixed acceptance set E, the conditional min-entropy is log2(|E|), not 128 - log2(T).

## Does it matter

This is a medium severity defect because it constitutes a measurable loss of security margin in the analysis of the ff4 library's retry behavior. While the core property remains intact, the claimed security bound is wrong by a potentially large margin.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014988`
- **Misalignment ID:** `MIS-000670`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed that conditional min-entropy after T retries is at least 128 - log2(T) bits. It was wrong because it used the joint probability bound (T/N) instead of the correct conditional probability (1/|E|).
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-014988's library-retry conclusion is false as written. For a fixed acceptance set E, first-hit conditioning makes the accepted R uniform on E, so H_infinity(R | success) = log2|E|, not 128-log2(T). The claimed conditional sqrt(T) growth does not follow. A valid overall-advantage analysis must include the probability of obtaining a success (or count the individual reprogramming attempts); the record's exact min-entropy and conditional-term statements must be corrected.

Independent confirmations: nemotron-3-ultra: The graveyard record claims that for a caller retrying R::Fast signing up to T times, 'Conditioned on success, no single R value has probability above T times 2^-128, so R keeps at least 128 - log2 T bits of min-entropy' (GRV-014988.md:36-39). This is mathematically incorrect. The first reviewer's counterexample (candidate-GRV-014988.json:4-7) with T=2^20 and acceptance set E of size 2^88 shows: joint Pr[success ∧ R=r] = T/2^128 = 2^-108 holds, but conditional Pr[R=r | success] = 1/|E| = 2^-88, giving 88 bits of min-entropy, not 108. The record conflates joint and conditional probability. The node no-retry analysis (sign.rs:28-31, service.rs:260-265, lib.rs:137-145) is correct, but the library-retry min-entropy bound is false as written. | kimi-k3.1-pro: The cited implementation facts reproduce: R::Fast opens a coin in PIN-R1-impl-mpc ff4/src/sign.rs:28-30, selected at :66-69 and :109-112; protocol errors become fatal at node/src/service.rs:260-265, propagate at node/src/agreement.rs:107-122, and terminate the loop at node/src/lib.rs:137-145. That does not rescue GRV-014988.md:36-40's conditional entropy claim. Let N=2^128, T=2^20, and accept the first R in fixed E, |E|=2^88. For any r in E, Pr[success and R=r]=(1/N)*sum_{i=0}^{T-1}(1-p)^i=S/|E|, with p=2^-40 and S=1-(1-p)^T approximately 2^-20. Thus Pr[R=r|success]=1/|E|=2^-88, so H_inf=88 bits, not at least 108. My clean-room check gave log2(S)=-20.000000687930 and log2(joint probability)=-108.000000687930, confirming T/N bounds only the joint event. Under the record's own 2^(-k/2) term (cf. PIN-R1-sa-lean-2 ReproNote/Sets.lean:192-200), the conditional value is 2^-44, not 2^-54. Success-probability weighting or counting every attempt requires a different proof; the stated retry conclusion is false as written.

## Supporting evidence

Pinned code: ff4/src/sign.rs:28-31, 66-69 and 109-112 (R::Fast opens a fresh uniform coin); node/src/service.rs:260-265 and node/src/lib.rs:137-145 (fatal node exit, so the counterexample concerns only a hypothetical retrying ff4 caller). Counterexample arithmetic: N = 2^128, T = 2^20, |E| = 2^88. Each attempt hits E with p = 2^-40 and S = 1-(1-p)^T ≈ 2^-20. Conditional on a hit, every r in E has probability (1/N)/p = 1/|E| = 2^-88. Hence max probability is 2^-88 (88 bits), contradicting the claimed <= T/N = 2^-108 (108 bits); the corresponding generic 2^(-k/2) term is 2^-44 rather than 2^-54.
