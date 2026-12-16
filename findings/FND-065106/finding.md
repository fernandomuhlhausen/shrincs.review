---
id: FND-065106
type: finding
title: The prior analysis undercounts child-tree fault cost by miscounting T_sl compressions
summary: The graveyard record incorrectly models T_sl as 1 SHA-256 compression, causing a 1.6% understatement of fault-injectable child-tree compressions relative to the spec's own cost model.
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
  lines: 155-174
  symbol: Signing cost table (Stateless 1,707,229 vs UXMSS-31 16,510 / UXMSS-255 133,326 compressions)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L155-L174
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2995-3002
  symbol: On Managing State (state loss forces permanent stateless-only signing)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2995-L3002
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3365
  symbol: Computation Faults (stateless WOTS-TW grafting faults pass verify; MUST double-compute or cache roots)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3365
links:
- type: about
  target: SPC-computation-faults
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-hypertree
- type: about
  target: SPC-stateless-parameters
- type: cites
  target: GRV-006168
finding_type: math
claim: GRV-006168's quantitative child-tree fault exposure figure (1,150,972 compressions, 67.4% of signing) is inconsistent with the pinned spec's parameter estimation, which counts T_sl as 10 compressions, yielding 1,169,404 compressions (68.5%).
targets:
- SPC-computation-faults
- PIN-R1-bip
- CON-hypertree
- SPC-stateless-parameters
claimed_severity: medium
severity_argument: 'This is a low-severity math discrepancy: it misstates a quantitative security metric by a small margin (1.6% relative error) but does not affect core security properties, spec interoperability, or implementation correctness.'
assumptions:
- The pinned impl/meta/stateless_params.py correctly implements the spec's cost model.
- The SHA-256 compression counting function sha256_compressions() is correctly defined.
evidence: Pinned code shows T_sl input is 582 bytes (22+560), requiring 10 compressions with cached prefix. The record's model uses 1 compression, leading to undercounted per-tree cost (287,743 vs 292,351) and total child-tree exposure.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-006168 via promoted misalignment MIS-000333. Overturns GRV-006168. No existing FND covers this specific compression counting error.
task: TASK-909543
lease: LSE-043322
misalignment_origin:
  misalignment_id: MIS-000333
  graveyard_id: GRV-006168
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed T_sl costs 1 compression, contradicting the spec's own parameter estimation code which defines it as 10 compressions, leading to an understated quantitative conclusion.
---

## What the text says

In `SHRINCS.md` (lines 155-174), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed T_sl costs 1 compression, contradicting the spec's own parameter estimation code which defines it as 10 compressions, leading to an understated quantitative conclusion.

## The issue

The prior analysis's quantitative child-tree fault exposure figure (1,150,972 compressions, 67.4% of signing) is inconsistent with the pinned spec's parameter estimation, which counts T_sl as 10 compressions, yielding 1,169,404 compressions (68.5%).

## Does it matter

This is a low-severity math discrepancy: it misstates a quantitative security metric by a small margin (1.6% relative error) but does not affect core security properties, spec interoperability, or implementation correctness.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006168`
- **Misalignment ID:** `MIS-000333`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model falsely claimed T_sl costs 1 compression, contradicting the spec's own parameter estimation code which defines it as 10 compressions, leading to an understated quantitative conclusion.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the four-child-tree figure to 1,169,404 SHA-256 compressions (68.50% of stateless signing), or relabel 1,150,972 as hash calls rather than compressions. Five full-tree equivalents are 1,461,755 (85.62%), not 1,438,715 (84.3%). The 0->5 WOTS-TW layers and four child-root grafting targets are unaffected.

Independent confirmations: nemotron-3-ultra: The graveyard record cites SHRINCS.md L160's total stateless signing cost (1,707,229 SHA-256 compressions) but computes the four-child-tree fault exposure as 1,150,972 compressions (67.4%) using a model where T_sl = 1 compression (512 leaves × (35×16 + 1) + 511 = 287,743 per tree). However, the pinned implementation's parameter estimation code (impl/meta/stateless_params.py:164, 167) — which generates the 1,707,229 total — defines combine = sha256_compressions(22+560) = 10 compressions for T_sl (assuming pk_seed+zeros(48) cached), yielding wots_keygen = 35×16+10 = 570 and per-tree keygen = 512×570+511 = 292,351. Four child trees = 1,169,404 compressions (68.50% of 1,707,229). The record's quantitative conclusion is inconsistent with the spec's own computational model. The qualitative claims (0→5 WOTS-TW sigs, 4 grafting targets, permanent stateless fallback per L2998, stealthy faults per L3359-3362) are correct. | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:884-902 and impl/shrincs.py:400-414 define T_sl as SHA256(pk_seed||zeros(48)||ADRS||M_l); ADRS is 22 bytes (impl/shrincs.py:267-304) and M_l is 560 bytes (SHRINCS.md:445-449). With the 64-byte pk_seed block cached, the remaining 582 bytes require 10 compressions under impl/meta/common.py:21-23. Thus impl/meta/stateless_params.py:163-178 gives wots_keygen=35*16+10=570, not 561. A height-9 tree costs 512*570+511=292,351; signing plus root recovery at each intermediate layer equals that full-tree cost, and lines 201-210 charge four such layers. Clean-room arithmetic gives 1,169,404 (68.4972%) for four and 1,461,755 (85.6215%) for five full-tree equivalents, against average signing total 1,707,228.8770953 (rounded at SHRINCS.md:158-160). I reproduced 1,150,972 only by counting T_sl as one hash call, confirming GRV-006168.md:67-72 mislabels hash calls as compressions and understates its headline quantitative answer. Five WOTS-TW signatures and four child-root targets remain supported by impl/shrincs.py:1156-1162. This

## Supporting evidence

PIN-R1-bip-impl impl/meta/common.py:21-23 defines compression counting; stateless_params.py:163-178 sets combine=sha256_compressions(22+560)=10 and wots_keygen=35*16+10=570, and lines 208-209 charge (d-1)*(xmss_sign_avg+xmss_verify_avg) = 4*292,351 = 1,169,404 for intermediate layers. PIN-R1-bip SHRINCS.md:884-902 and impl/shrincs.py:400-414 show T_sl input is pk_seed+zeros(48)+ADRS(22)+M_l(560). Reproduce: ceil((582+9)/64)=10; 512*570+511=292,351; 4*292,351=1,169,404; 1,169,404/1,707,228.877=68.497%.
