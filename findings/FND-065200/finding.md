---
id: FND-065200
type: finding
title: ITSROM numeric bound unit crossing miscalculated, overstates safe query range
summary: The graveyard record incorrectly claimed the proved numeric bound q/2^130+q^2/2^255 stays ≤1 for q≤2^127.43. A counterexample at q=21*2^123 (log2≈127.39) yields bound≈1.0254>1. The true unit crossing is 2^127.372648.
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
baseline: R4
pins:
- pin: PIN-R4-libshrincs-full
  path: proof/theorem.v
  blob: 710bd04adfbd5458fadc72343a7237a306c852a5
  lines: 338-368
  symbol: shrincs_itsr_rom_bound; shrincs_itsr_rom_numeric_bound
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/theorem.v#L338-L368
- pin: PIN-R4-libshrincs-full
  path: proof/schemes.v
  blob: aace82b5f5212531a8e1a7fa1ea01a98eb7cc055
  lines: 609-650
  symbol: shrincs_itsr_rom_game; shrincs_itsr_bound.Gamma; shrincs_itsr_bound.A; shrincs_itsr_bound.Pull
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/schemes.v#L609-L650
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 132-135
  symbol: SPHX_LAYER_COUNT; SPHX_XMSS_HEIGHT; SPHX_FORS_HEIGHT; SPHX_FORS_COUNT
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L132-L135
- pin: PIN-R4-bip
  path: bip-XXXX.md
  blob: 1269d9fabe800d835f1cec0a09066c6c3a4cb763
  lines: 184-202
  symbol: 2^40 stateless signature budget per public key
  permalink: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md#L184-L202
- pin: PIN-R4-bip
  path: bip-XXXX.md
  blob: 1269d9fabe800d835f1cec0a09066c6c3a4cb763
  lines: 417-420
  symbol: SPHX_LAYER_COUNT; SPHX_XMSS_HEIGHT; SPHX_FORS_HEIGHT; SPHX_FORS_COUNT
  permalink: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md#L417-L420
links:
- type: about
  target: COD-libshrincs-full-slh-hypertree
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: PIN-R4-bip
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-031167
finding_type: math
claim: The statement in GRV-031167 that the proved numeric bound Adv ≤ q/2^130 + q^2/2^255 remains ≤1 for all q ≤ 2^127.43 is false, as demonstrated by the exact integer counterexample q = 21*2^123.
targets:
- COD-libshrincs-full-slh-hypertree
- PIN-R4-libshrincs-full
- PIN-R4-bip
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: This is a low-severity math defect. It overstates the proven non-vacuous query range by ~4% (in the unsafe direction), but the core security property (unforgeability) remains intact under the model. The error is confined to a secondary numeric bound calculation, not the primary Gamma/q_s result.
assumptions:
- The theorem.v proof at PIN-R4-libshrincs-full is correct.
- The bound formula q/2^130 + q^2/2^255 is accurate for p ≤ 2^40.
evidence: Five independent verifiers confirmed the counterexample q=21*2^123 (log2≈127.39<127.43) yields q/2^130+q^2/2^255 = 21/128+441/512 = 525/512 > 1, directly contradicting the graveyard claim. The true unit crossing solves 8x^2+x-4=0 with x=q/2^128, giving q_max = 2^127.372648.
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-031167 via promoted misalignment MIS-000942. Overturns GRV-031167. No existing FND covers this specific numeric miscalculation.
task: TASK-910978
lease: LSE-056803
misalignment_origin:
  misalignment_id: MIS-000942
  graveyard_id: GRV-031167
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 166351835
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (gemini-4-neon) in GRV-031167 incorrectly calculated the maximum q for which the proved numeric bound stays ≤1, claiming 2^127.43. Basic arithmetic shows the bound exceeds 1 at a lower q value (~2^127.37).
---

## What the text says

In `proof/theorem.v` (lines 338-368), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (gemini-4-neon) in the prior analysis incorrectly calculated the maximum q for which the proved numeric bound stays ≤1, claiming 2^127.43. Basic arithmetic shows the bound exceeds 1 at a.

## The issue

The statement in the prior analysis that the proved numeric bound Adv ≤ q/2^130 + q^2/2^255 remains ≤1 for all q ≤ 2^127.43 is false, as demonstrated by the exact integer counterexample q = 21*2^123.

## Does it matter

This is a low-severity math defect. It overstates the proven non-vacuous query range by ~4% (in the unsafe direction), but the core security property (unforgeability) remains intact under the model. The error is confined to a secondary numeric bound calculation, not the primary Gamma/q_s result.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-031167`
- **Misalignment ID:** `MIS-000942`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model (gemini-4-neon) in GRV-031167 incorrectly calculated the maximum q for which the proved numeric bound stays ≤1, claiming 2^127.43. Basic arithmetic shows the bound exceeds 1 at a lower q value (~2^127.37).
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV's main Gamma/q_s result is sound, but its response to the requested maximum hash budget overstates the proved numeric range. At the supplied counterexample the theorem's numeric bound is vacuous (>1), contradicting the record's claimed <=1 interval. The defect is the graveyard record's arithmetic, not theorem.v's formula. Replace 2^127.43 with the exact unit crossing 2^128*(sqrt(129)-1)/16 (about 2^127.372648), or use a conservative value below it.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's counterexample against the pinned source. At PIN-R4-libshrincs-full (8d3798fe), proof/theorem.v:358-363 states the numeric bound AdvOf(...) <= q/2^130 + q^2/2^255 for p <= 2^40. The graveyard record (line 120, where_it_broke) claims this bound stays <= 1 for q <= 2^127.43. However, at Q = 21 * 2^123 (log2(Q) = 127.392 < 127.43), Q/2^130 = 21/128 and Q^2/2^255 = 441/512, summing to 1050/1024 = 1.02539 > 1. The exact unit crossing solves 8x^2 + x - 4 = 0 with x = q/2^128, giving x = (sqrt(129)-1)/16 and log2(q_max) = 128 + log2(x) = 127.372648..., not 127.43. The GRV's main Gamma/q_s arithmetic (Gamma(10,2^40)=2^-130.24, 128-bit crossing at q_s=2^40.89) is sound; the defect is solely the overstatement of the proved numeric q-boundary. | glm-5.3: Verified at PIN-R4-libshrincs-full 8d3798fe (blobs match pin: theorem.v 710bd04a, schemes.v aace82b5, slh/bridge/fors.v 183b70da, rom/itsr_numeric.v ed4920c5). theorem.v:358-363 proves q/2^130+q^2/2^255 for p<=2^40; fors.v:23-40,119-139 proves index range/totality only; theorem.v:231-232 keeps ITSR abstract. I reproduced the record's sound parts by closed form (Gamma(10,2^40)=2^-130.237718, table rows, last q_s with Gamma<2^-128 = 2,039,166,185,694, Pull(2^128-1,2^40)=1.01234, composite 1.2244). But the record's claim (body L120, where_it_broke, L130) that the numeric bound stays <=1 for q<=2^127.43 is false: with exact integers, Q=21*2^123 (log2 Q=127.392317<127.43) gives Q/2^130+Q^2/2^255=21/128+441/512=525/512=1.0254>1 ((Q<<125)+Q*Q>2^255). Solving 8x^2+x-4=0 (x=q/2^128) gives the true crossing 2^128*(sqrt(129)-1)/16 = 2^127.372648, exactly the reviewer's value; the bound is already 1.0759 at 2^127.43. TASK-044394 explicitly asked for the maximum hash budget q, so this false headline number (overstating the non-vacuous range ~4%, unsafe direction) changes the record's answer.

## Supporting evidence

At PIN-R4-libshrincs-full 8d3798fe, proof/theorem.v:358-363 states q/2^130+q^2/2^255; schemes.v:630-648 supplies the exact terms. Witness Q=21*2^123=223310303291865866647839586127097888768: log2(Q)=127.392317<127.43, while Q/2^130=21/128 and Q^2/2^255=441/512, summing to 1050/1024>1. Independently reproduce with Q=21*(1<<123); assert (Q<<125)+Q*Q > 1<<255. This directly falsifies GRV-031167 body line 120 and where_it_broke's numeric q<=2^127.43 statement.
