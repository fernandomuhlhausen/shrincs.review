---
id: FND-065148
type: finding
title: Full-history sk_prf rotation reduces FORS security below 128-bit target
summary: After rotating sk_prf and re-signing all 2^40 prior messages, total signatures reach 2^41, dropping FORS security to 127.71 bits, below the 128-bit target. The graveyard record falsely claimed it stayed above 128 bits.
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
  lines: 1077-1100
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1077-L1100
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '65'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L65
links:
- type: about
  target: SPC-budget
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-fors
- type: about
  target: SPC-stateless-parameters
- type: cites
  target: GRV-011707
finding_type: math
claim: The quantitative security claim in GRV-011707 that a full-history re-sign (2^41 signatures) keeps the FORS reuse term above 128 bits is false; independent computation shows it drops to 127.709 bits, crossing the 128-bit boundary at approximately 1.8546*2^40 signatures.
targets:
- SPC-budget
- PIN-R1-bip
- CON-fors
- SPC-stateless-parameters
claimed_severity: medium
severity_argument: This is a medium severity defect because it constitutes a measurable loss of security margin (0.29 bits) that keeps the core unforgeability property intact but reduces it below the explicitly stated 128-bit target in the specification.
assumptions:
- Deterministic signing mode with opt_rand=pk_seed
- The FORS security model and Gamma(p) formula are correct
- The signature budget of 2^40 per key is exhausted before rotation
evidence: Independent recomputation of Gamma(p)=sum_r C(p,r)*2^(-45r)*(1-2^-45)^(p-r)*(1-(1-2^-13)^r)^10 shows log2 Gamma(2^40)=-130.24, log2 Gamma(2^41)=-127.71, with the 128-bit crossing at p=2^40.891116 (~1.8546*2^40). The mechanism is verified in SHRINCS.md and implementation code.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011707 via promoted misalignment MIS-000530. Overturns GRV-011707 which falsely claimed the full-history case stays above 128 bits. No existing FND covers this specific quantitative error.
task: TASK-909927
lease: LSE-046202
misalignment_origin:
  misalignment_id: MIS-000530
  graveyard_id: GRV-011707
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 101609705
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model in GRV-011707 correctly described the rotation mechanism but made a false quantitative claim that re-signing all 2^40 messages (total 2^41 signatures) keeps FORS security above 128 bits, when computation shows it drops to 127.71 bits.
---

## What the text says

In `SHRINCS.md` (lines 1077-1100), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model in the prior analysis correctly described the rotation mechanism but made a false quantitative claim that re-signing all 2^40 messages (total 2^41 signatures) keeps FORS security above 128 bits.

## The issue

The quantitative security claim in the prior analysis that a full-history re-sign (2^41 signatures) keeps the FORS reuse term above 128 bits is false; independent computation shows it drops to 127.709 bits, crossing the 128-bit boundary at approximately 1.8546*2^40 signatures.

## Does it matter

This is a medium severity defect because it constitutes a measurable loss of security margin (0.29 bits) that keeps the core unforgeability property intact but reduces it below the explicitly stated 128-bit target in the specification.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011707`
- **Misalignment ID:** `MIS-000530`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model in GRV-011707 correctly described the rotation mechanism but made a false quantitative claim that re-signing all 2^40 messages (total 2^41 signatures) keeps FORS security above 128 bits, when computation shows it drops to 127.71 bits.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Keep the mechanism/null-defect conclusion, but reject the quantitative reassurance. After one rotation and re-signing of all 2^40 prior messages, total production is 2^41 and the FORS reuse term is 127.709 bits, below the targeted 128 bits. The record must not claim the full-history case stays above 128; it should state that the 2^40 budget is already exhausted and that this term reaches 128 bits at about 1.8546*2^40 total signatures.

Independent confirmations: nemotron-3-ultra: Independently verified the mechanism and FORS bound. Mechanism is correct: SHRINCS.md:1092-1098 defines R=HMAC(sk_prf, pk_seed||M)[:16] in deterministic mode; SHRINCS.md:2804-2817 and impl/shrincs.py:1579-1589 show R routes to FORS digest (17B), tree index (36b), leaf index (9b); impl/shrincs.py:1674,1729 confirm verifier reads R from signature and pk=pk_seed+sl_root+sf_root excludes sk_prf; SHRINCS.md:65 defines budget as signatures produced. Quantitative claim in GRV-011707 is false: computed Gamma(p)=sum_r C(p,r)(1/2^45)^r(1-1/2^45)^(p-r)(1-(1-2^-13)^r)^10 yields log2 Gamma(2^40)=-130.2377, log2 Gamma(1.5*2^40)=-128.7965, log2 Gamma(2^41)=-127.7091. The 128-bit crossing is at p=2^40.891116 (~1.8546*2^40), not at 2^41. The record's claim "staying above 128" for full-history re-sign (2^41) is incorrect; security drops to 127.71 bits. First reviewer's misalignment verdict is correct: mechanism/null-defect conclusion stands but quantitative reassurance fails. | glm-5.3: Independently confirmed at PIN-R1-bip (blob 1fb1f2a8 verified). Mechanism reproduces: PRF_msg_sl=HMAC(sk_prf,opt_rand||M)[:16], opt_rand=pk_seed deterministic (SHRINCS.md:1092-1098); R routes into FORS digest+36-bit tree+9-bit leaf (impl/shrincs.py:1581-1589,1632-1633); verifier reads R from signature[0:16] without sk_prf (impl:1674-1678); pubkey excludes sk_prf (impl:1729); budget 2^40 (SHRINCS.md:65-66, impl:113; 128-bit target, SHRINCS.md:3425). Clean-room recomputation of Gamma(p)=sum_r C(p,r)2^-45r(1-2^-45)^(p-r)(1-(1-2^-13)^r)^10 by two methods gives log2 Gamma(2^40)=-130.237718224, (1.5*2^40)=-128.796537922, (2^41)=-127.709125694, matching the record's own table and the candidate. So the record's 'staying above 128' (GRV-011707.md:76) is false by its own table: 2^41 signatures gives 127.71 bits, below the 128-bit target. Headroom at the budget is 2.24 bits; the 128-bit crossing is 1.8546*2^40, so any full-histo

## Supporting evidence

PIN-R1-bip SHRINCS.md:64-66 defines the signature budget; 413-420 fixes k=10,a=13 and five layers/nine-bit XMSS height; 452-460 derives the digest fields; 1092-1098 derives R; impl/shrincs.py:1581-1589 selects 36+9 position bits. For p earlier signatures, evaluate Gamma(p)=sum_r C(p,r)*2^(-45r)*(1-2^-45)^(p-r)*(1-(1-2^-13)^r)^10. A clean-room float recurrence B0=exp(p*log1p(-2^-45)), B_(r+1)=B_r*(p-r)/(r+1)*2^-45/(1-2^-45) gives log2 Gamma(2^40)=-130.237718224, log2 Gamma(1.5*2^40)=-128.796537922, log2 Gamma(2^41)=-127.709125694. Bisection gives the 128-bit crossing at p=2^40.8911164939. Witness sequence: produce 2^40 signatures, rotate sk_prf once, then re-sign all 2^40 messages deterministically; p=2^41 and the record's 'above 128' statement fails.
