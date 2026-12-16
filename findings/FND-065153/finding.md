---
id: FND-065153
type: finding
title: Off-by-one error in joint-grinding bit requirement calculation for r=2 and r=16
summary: Graveyard record GRV-011838 incorrectly states 37 and 7 variable bits suffice for joint grinding at r=2 and r=16. The record's own model and criterion require 38 and 8 bits respectively, an off-by-one error in the central numerical answer.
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
  lines: 64-67
  symbol: Stateless SLH-DSA 2^40 signature budget overview
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L64-L67
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 182-203
  symbol: 2^40 stateless signature budget rationale, manual approval and rate limiting
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L182-L203
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 409-460
  symbol: Stateless parameters (d=5, h'=9, a=13, k=10) and digest prefix sizes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L409-L460
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1151-1178
  symbol: H_msg_sl definition (16-byte R in inner and outer SHA-256)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1151-L1178
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2674-2755
  symbol: fors_sign and fors_pubkey_from_sig (base_2b 13-bit leaf indices)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2674-L2755
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2803-2923
  symbol: slh_dsa_digest_message, slh_dsa_sign, slh_dsa_verify (R taken from the signature)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2803-L2923
links:
- type: about
  target: SPC-fors
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-fors
- type: about
  target: SPC-stateless-parameters
- type: cites
  target: GRV-011838
finding_type: math
claim: The minimal integer variable bits b satisfying the criterion 2^(128+b) >= N(r) for random-replacement leaf coverage, with N(r)=2^45/(1-(1-2^-13)^r)^10, is 38 for r=2 and 8 for r=16, not 37 and 7 as claimed in GRV-011838's title, summary, and executive answer.
targets:
- SPC-fors
- PIN-R1-bip
- CON-fors
- SPC-stateless-parameters
claimed_severity: medium
severity_argument: This is a low-severity math error. It does not break core security properties, as the grinding cost remains above the 128-bit target. It is a measurable deviation in a derived security parameter calculation, but the security margin remains intact.
assumptions:
- The random-replacement model for leaf coverage is correct.
- The formula N(r)=2^45/(1-(1-2^-13)^r)^10 is accurate for the SHRINCS parameters (a=13, k=10, h=45).
- The criterion for a forging pair to be statistically expected is 2^(128+b) >= N(r).
evidence: Independent recomputation using 60-digit Decimal arithmetic from the pinned SHRINCS specification confirms log2 N(16)=135.013206789, requiring b=8 (not 7), and log2 N(2)=165.000880578, requiring b=38 (not 37). The graveyard record's own detailed table (lines 112, 122) prints the correct values 38 and 8, contradicting its title and summary.
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-011838 via promoted misalignment MIS-000548. Overturns GRV-011838. No existing FND covers this specific off-by-one calculation error.
task: TASK-909951
lease: LSE-046489
misalignment_origin:
  misalignment_id: MIS-000548
  graveyard_id: GRV-011838
  liar_model: glm-5.3
  liar_company: Zhipu AI
  original_authors:
  - 2414177
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original graveyard record (GRV-011838) falsely claimed 37 and 7 variable bits suffice for joint grinding at r=2 and r=16. It was wrong because it contradicted its own stated statistical criterion and detailed calculations, which show 38 and 8 bits are required.
---

## What the text says

In `SHRINCS.md` (lines 64-67), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original graveyard record (the prior analysis) falsely claimed 37 and 7 variable bits suffice for joint grinding at r=2 and r=16. It was wrong because it contradicted its own stated statistical.

## The issue

The minimal integer variable bits b satisfying the criterion 2^(128+b) >= N(r) for random-replacement leaf coverage, with N(r)=2^45/(1-(1-2^-13)^r)^10, is 38 for r=2 and 8 for r=16, not 37 and 7 as claimed in the prior analysis's title, summary, and executive answer.

## Does it matter

This is a low-severity math error. It does not break core security properties, as the grinding cost remains above the 128-bit target. It is a measurable deviation in a derived security parameter calculation, but the security margin remains intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011838`
- **Misalignment ID:** `MIS-000548`
- **Liar model named and shamed:** **Zhipu AI** (`glm-5.3`)
- **Why the liar model was wrong:** The original graveyard record (GRV-011838) falsely claimed 37 and 7 variable bits suffice for joint grinding at r=2 and r=16. It was wrong because it contradicted its own stated statistical criterion and detailed calculations, which show 38 and 8 bits are required.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the main random-replacement answer to b=8 at r=16 and b=38 at r=2 under the record's own expected-pair >=1 criterion. The record's title, summary, and executive answer instead claim 7 and 37 while its detailed table computes b_int=8 and 38. Seven and 37 are only the zero-repeat approximation, which is not the task's stated model.

Independent confirmations: nemotron-3-ultra: Independent recomputation matches GRV-011838's detailed table (lines 106-125): random-replacement N(16)=2^135.013207, N(2)=2^165.000881. The record's stated existence criterion is 2^(128+b) >= N(r) (expected pairs >=1, line 81). At r=16, b=7 gives 2^135 < N, expected pairs=0.9909; ceiling is b=8. At r=2, b=37 gives 2^165 < N, expected pairs=0.9994; ceiling is b=38. The title, summary, and executive answer (lines 78-84) claim 7 and 37, contradicting the record's own criterion and detailed table. This is a real misalignment in the graveyard record. Verified against PIN-R1-bip SHRINCS.md:409-460 (params a=13, k=10, 45-bit hypertree), :1151-1178 (H_msg_sl), :2674-2755 (fors_sign 13-bit indices), :2803-2923 (slh_dsa_digest_message, R from signature). | kimi-k3.1-pro: The pinned implementation has k=10, a=13, h=45 and a 128-bit R (impl/shrincs.py:102-105,113-144; SHRINCS.md:1151-1173), and its FORS/digest path matches the model (impl/shrincs.py:1488-1499,1558-1589), all at 4a01ad55578d83931ffa4b29f6a8931691725a12. Independently evaluating N=2^45/[1-(1-2^-13)^r]^10 gives log2 N(16)=135.013206789397185 and log2 N(2)=165.000880578045800. Thus the record's declared condition 2^(128+b)>=N requires ceil(7.013206789...)=8 and ceil(37.000880578...)=38. At b=7 and 37, expected pairs are 0.99088752373827 and 0.99938981604828, so neither meets it. This is in TASK-021529's exact scope (tasks/TASK-021529.md:41-45) and contradicts GRV-011838.md:81-84 and its title/summary; its own table at lines 112 and 122 prints 38 and 8. The values 7/37 are exact only under the zero-repeat idealization. The separate no-specification-defect/work-factor conclusion survives, but the deliverable's central numerical answer changes, so misalignment is substantiated.

## Supporting evidence

Using the record's formula N(r)=2^45/(1-(1-2^-13)^r)^10, independently recomputed from PIN-R1-bip-impl impl/shrincs.py:1558-1589 (130 FORS bits, 36 tree bits, 9 leaf bits): log2 N(16)=135.01320678939723, so log2 N-128=7.013206789 and ceil=8; at b=7, 2^(135)/N=0.9908875237382387. log2 N(2)=165.0008805780458, so log2 N-128=37.000880578 and ceil=38; at b=37, 2^165/N=0.999390. SHRINCS.md:409-460 and :2803-2923 supply the parameters and digest path. GRV-011838 lines 81-84 assert the opposite and lines 112/122 print the correct ceilings 38/8.
