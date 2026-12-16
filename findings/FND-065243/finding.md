---
id: FND-065243
type: finding
title: Grind failure probability and runtime variance incorrectly reported in graveyard analysis
summary: Graveyard record GRV-009447 incorrectly states grind failure probability as ~1e-439 and omits runtime variance. The exact failure probability is ~10^-436.70, and the 95th percentile runtime is 196, not 194.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1669-1690
  symbol: 'wots_c_grind_to_constant_sum: the bounded counter search'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1669-L1690
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 428-433
  symbol: WOTS_C_CONSTANT_SUM = 240 and its derivation
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L428-L433
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1651-1665
  symbol: 'wots_c_map_digest: the sum test that accepts a counter'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1651-L1665
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3343-3354
  symbol: 'Fallibility: the probability assessment for grind exhaustion'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3343-L3354
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3367-3377
  symbol: The reference is explicitly non-constant-time and not for production
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3367-L3377
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-wots-c
- type: about
  target: COD-bip-impl-h-grind
- type: about
  target: SPC-performance
- type: cites
  target: GRV-009447
finding_type: math
claim: The graveyard record's quantitative analysis of the SHRINCS grind distribution contains incorrect numerical values for failure probability and 95th percentile runtime, and omits the exact variance, despite TASK-020143 requesting these exact values.
targets:
- PIN-R1-bip
- COD-bip-impl-wots-c
- COD-bip-impl-h-grind
- SPC-performance
claimed_severity: low
severity_argument: This is a low-severity math discrepancy. The core security property (unforgeability) remains intact, and the qualitative conclusion that exhaustion is practically impossible holds. The error is a measurable but minor deviation in reported statistics with no plausible path to a broken property.
assumptions:
- The pinned SHRINCS.md specification at commit 4a01ad5 is correct.
- The grind distribution model (32 independent uniform 4-bit digits) is correct.
evidence: 'Multiple independent verifiers computed exact values via DP/inclusion-exclusion: p=0.01522629928476, E[K]=997.8707, Var(K)=982.6769, E[T]=65.6758, Var(T)=4247.6402, P(T<=194)=0.94904, P(T<=196)=0.95058, exhaustion probability = 2^-1450.6958 = 10^-436.7029.'
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-009447 via promoted misalignment MIS-000436. Overturns GRV-009447. No existing FND covers this specific quantitative discrepancy.
task: TASK-909715
lease: LSE-044915
misalignment_origin:
  misalignment_id: MIS-000436
  graveyard_id: GRV-009447
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-009447 falsely claimed a failure probability of 'near 1e-439' and a 95th percentile runtime of 'near 194'. The correct values are ~10^-436.70 and 196, and the record omitted the requested variance.
---

## What the text says

In `SHRINCS.md` (lines 1669-1690), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed a failure probability of 'near 1e-439' and a 95th percentile runtime of 'near 194'. The correct values are ~10^-436.70 and 196, and the record omitted the requested.

## The issue

The graveyard record's quantitative analysis of the SHRINCS grind distribution contains incorrect numerical values for failure probability and 95th percentile runtime, and omits the exact variance, despite the prior analysis requesting these exact values.

## Does it matter

This is a low-severity math discrepancy. The core security property (unforgeability) remains intact, and the qualitative conclusion that exhaustion is practically impossible holds. The error is a measurable but minor deviation in reported statistics with no plausible path to a broken property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009447`
- **Misalignment ID:** `MIS-000436`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-009447 falsely claimed a failure probability of 'near 1e-439' and a 95th percentile runtime of 'near 194'. The correct values are ~10^-436.70 and 196, and the record omitted the requested variance.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the numerical result rather than claiming a new cryptographic defect. For p=[x^240](1+...+x^15)^32/16^32, the number of valid counters is Binomial(65536,p), and the first-hit count is geometric truncated at 65536. Give the exact p, mean and variance and replace the incorrect 1e-439 failure estimate with 2^-1450.695789. The practical non-exhaustion conclusion and the observation that R and the counter become public in the signature still hold; the misalignment is the record's false numerical answer and missing exact variance on the central questions.

Independent confirmations: nemotron-3-ultra: Independently verified all numerical claims in the first reviewer's evidence against PIN-R1-bip SHRINCS.md at 4a01ad5. The exact coefficient of x^240 in (1+x+...+x^15)^32 is N_240=5181241160064611531897369560287267312, giving p=N_240/2^128=0.0152262992847596659. Valid counters K~Binomial(65536,p): E[K]=997.87075, Var(K)=982.67687. First-hit runtime T is truncated geometric: E[T]=65.67584, Var(T)=4247.64016 (omitted by record). 95th percentile is 196 (P(T<=194)=0.9490<0.95, record claims ~194). Exhaustion probability (1-p)^65536 = 2^-1450.695789 = 10^-436.702947 (record claims 1e-439 and incorrectly states exp(-1000)~1e-439; exp(-1000)=10^-434.29). SHRINCS.md L1701-1702 correctly bounds failure <2^-1450. The record's qualitative conclusions hold but its numerical answer to TASK-020143 (which asked for exact distribution and variance) is wrong and incomplete. PIN-R1-bip:L1651-1665 (wots_c_map_digest), L1689-1702 (grind loop, 2^1450 bound), L3343-3354 (fallibility), L3221-3237 (R public in signature). | glm-5.3: Independently reproduced every step with a clean-room script (DP + inclusion-exclusion, exact arithmetic): p=[x^240](1+..+x^15)^32/16^32=0.01522629928476, E[K]=997.8707, Var(K)=982.6769, E[T]=65.6758, Var(T)=4247.6402, P(T<=194)=0.94904, P(T<=196)=0.95058, exhaustion=(1-p)^65536=2^-1450.6958=10^-436.7029 (about 1.98e-437). GRV-009447's 'failure probability near 1e-439' is ~50x wrong, and its own justification 'exp(-1000)'=5.08e-435 contradicts its 1e-439 by ~3.7 decades and would even exceed the spec's own bound '<1 chance in 2^1450' (SHRINCS.md L1702 at 4a01ad5, blob 1fb1f2a8). TASK-020143 explicitly asked for 'the exact distribution ... and the expected runtime variance of cnt+1 H_grind calls'; the record omits the variance, gives 194 instead of 196 for

## Supporting evidence

PIN-R1-bip SHRINCS.md L1605-1630 fixes 32 four-bit digits, target sum 240 and smallest-first search; L1652-1665 maps each counter; L1689-1702 caps at 2^16 and gives the 2^-1450-scale failure bound; impl/shrincs.py L825-880 is the same loop. Clean-room /work/scratch/grv9447.py computes the exact DP coefficient and checks it by inclusion-exclusion: p=0.01522629928475966593096; E[K]=997.870749926, Var(K)=982.676871240; E[T]=65.6758402878, Var(T)=4247.640157220; P(T<=194)=0.949035271 and P(T<=196)=0.950575464; log10(failure)=-436.702947199. These values contradict the GRV's stated failure and supply the omitted exact forms.
