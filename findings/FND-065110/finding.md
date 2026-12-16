---
id: FND-065110
type: finding
title: False general sizing rule for ITSR post-quantum security threshold
summary: Graveyard record GRV-007111 incorrectly claimed k*a >= 256 bits is necessary for 128-bit post-quantum security. Exact binomial-load calculation shows 252 bits (k=4,a=63) suffices, while 256 bits (k=16,a=16) fails, making the rule false.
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
  lines: 20-24
  symbol: 'the security target: category 1, 128 bits classical and 64 bits quantum'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L20-L24
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 265-270
  symbol: 'why category 1: to match the classical level of the curve signature it replaces'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L265-L270
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 63-67
  symbol: the signature budget of the stateless component
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L63-L67
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 219-222
  symbol: parameter sets chosen against the targeted security level and the budget
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L219-L222
links:
- type: about
  target: CON-itsr
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-fors
- type: about
  target: CON-qrom
- type: cites
  target: GRV-007111
finding_type: math
claim: The general sizing rule 'k*a must be at least 256 bits for 128-bit post-quantum security under the squared Grover charge' (stated in GRV-007111) is mathematically false under the pinned ITSR Gamma definition.
targets:
- CON-itsr
- PIN-R1-bip
- CON-fors
- CON-qrom
claimed_severity: medium
severity_argument: 'This is a low-severity math defect: it is a factual error in a general sizing rule, but the error does not break any core security property of the protocol, nor does it affect the specific parameters of SHRINCS R1.'
assumptions:
- The pinned ITSR Gamma definition and Lemma F.1 are correct.
- The squared Grover charge model for quantum security is applied.
evidence: 'Multiple independent verifiers computed the exact binomial-load Gamma for various (k,a) pairs using the pinned definition. Results: (k=4,a=63, k*a=252) yields Grover scale 2^128.35 > 128; (k=16,a=16, k*a=256) yields scale 2^123.59 < 128, disproving the necessity and sufficiency of the 256-bit rule.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-007111 via promoted misalignment MIS-000369. Overturns the false general rule in GRV-007111. No existing FND covers this specific mathematical error.
task: TASK-909579
lease: LSE-043753
misalignment_origin:
  misalignment_id: MIS-000369
  graveyard_id: GRV-007111
  liar_model: deepseek-v4.1-flash-1017
  liar_company: DeepSeek
  original_authors:
  - 131440301
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-007111) incorrectly generalized from the R1 parameters to a universal rule that k*a >= 256 is necessary for 128-bit post-quantum security. This is wrong because the threshold depends on the exact binomial-load Gamma, not just the product k*a.
---

## What the text says

In `SHRINCS.md` (lines 20-24), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) incorrectly generalized from the R1 parameters to a universal rule that k*a >= 256 is necessary for 128-bit post-quantum security. This is wrong because the threshold.

## The issue

The general sizing rule 'k*a must be at least 256 bits for 128-bit post-quantum security under the squared Grover charge' (stated in the prior analysis) is mathematically false under the pinned ITSR Gamma definition.

## Does it matter

This is a low-severity math defect: it is a factual error in a general sizing rule, but the error does not break any core security property of the protocol, nor does it affect the specific parameters of SHRINCS R1.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007111`
- **Misalignment ID:** `MIS-000369`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-1017`)
- **Why the liar model was wrong:** The original model (GRV-007111) incorrectly generalized from the R1 parameters to a universal rule that k*a >= 256 is necessary for 128-bit post-quantum security. This is wrong because the threshold depends on the exact binomial-load Gamma, not just the product k*a.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Keep the conclusion that R1 does not claim 128-bit quantum security and that no k*a=130 factor pair reaches it. Retract the general necessary-condition claim: replacements must be evaluated with the exact binomial-load Gamma for each (k,a). At k=4,a=63, 252 index bits already exceed the raw 128-bit threshold; 256 bits is also not sufficient, as k=16,a=16 falls below it.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's arithmetic using the pinned ITSR definition (PIN-R1-sa-lean-1/lean/ShrincsSecurity/ITSR/Defs.lean:67-75) and the inclusion-exclusion form of Γ_k(r) (Lemma F.1, PIN-R1-sa/SHRINCS-Security-Analysis.pdf p117). With θ=2⁻⁴⁵, r=2⁴⁰, the exact Γ values are: R1 control (k=10,a=13): log₂Γ=-130.2377182240, Grover scale=65.1188591120. Claim 1 (k=4,a=63, k·a=252): log₂Γ=-256.7076424153, scale=128.3538212077 > 128. Claim 2 (k=2,a=127, k·a=254): scale=129.4778 > 128. Counterexample (k=16,a=16, k·a=256): log₂Γ=-247.1894455282, scale=123.5947 < 128. The graveyard record's reusable claim "k·a must be at least 256" is false; the threshold depends on the binomial-load Γ, not k·a alone. The record's narrow conclusion (R1 targets 128/64, no overstatement) is correct, but the false general sizing rule is a defect. | glm-5.3: Verified independently. Pinned model: gamma = E_{g~Bin(r,theta)}[(1-(1-1/t)^g)^j] (PIN-R1-sa-lean-1 lean/ShrincsSecurity/ITSR/Defs.lean:69-71), params h=45,k=10,t=2^13,r=2^40 (ITSR/Concrete/ShrincsSl.lean:9); SSA Lemma F.1 (p117) states the same binomial-load Gamma, gamma_{45,10,2^13}(2^40) <= 2^-130.23; the paper states the classical-only scope and the (q+1)^2 quantum charge. Clean-room 400-digit computation (inclusion-exclusion, cross-checked by direct summation): control (k=10,a=13) log2 Gamma = -130.2377182240, scale 2^65.1189 (matches the record's 2^65.1 and Lean Table 7); (k=4,a=63, k*a=252) log2 Gamma = -256.7076424153, raw Grover scale 2^128.3538 >= 128; (k=2,a=127) 129.4778; (k=16,a=16, k*a=256) -247.1894455283, scale 123.59 < 128; k*a=130 factor pairs peak at 67.50. So the record's rule - '128 post-quantum bits needs an index space of at least 256 bits' / 'k*a of 256 or more' (summary, Answer, where_it_broke, reusable_parts) - is false in both directions under the record's own squared charge: Gamma ~= E[g^k]*t^-k and log2 E[g^k] spans -5 (k=1) to +8.8 (k=16), so the threshold is load-dependent;

## Supporting evidence

Pinned definition: /work/pins/PIN-R1-sa-lean-1/lean/ShrincsSecurity/ITSR/Defs.lean:64-71 gives E_g~Bin(r,theta)[(1-(1-1/t)^g)^j], also Lemma F.1(p117) in /work/pins/PIN-R1-sa/SHRINCS-Security-Analysis.pdf. Set r=2^40, theta=2^-45, k=4,a=63,t=2^63. Direct evaluation gives log2Gamma=-256.7076424153 and raw Grover scale 128.3538212077 with k*a=252<256. Independent inclusion-exclusion, sum_s(-1)^s*C(k,s)*(1-theta+theta*(1-1/t)^s)^r, returns the same value. R1 control (k=10,a=13) returns -130.2377182240 and scale 65.1188591120. Counterexample to sufficiency: (k,a)=(16,16) returns -247.1894455283 and scale 123.5947227641.
