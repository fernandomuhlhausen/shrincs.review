---
id: FND-065150
type: finding
title: Last stateful leaf position does not prove exhaustion, enabling fingerprinting and fee-split rejection
summary: The public leaf position at signature N-1 does not reveal remaining capacity, allowing an observer to detect the mode switch to stateless at N. Coordinators using own-input fees or uniform weight templates can reject the larger witness, breaking fee splits.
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
  lines: 434-437
  symbol: FXMSS_SIGNATURE_SIZE_MIN/MAX, SHRINCS_SF_SIGNATURE_SIZE_MIN/MAX
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L434-L437
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3296-3310
  symbol: shrincs_verify indicator dispatch
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3296-L3310
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '214'
  symbol: privacy rationale for a single parameter set
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L214
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-fxmss
- type: about
  target: SPC-budget
- type: about
  target: SPC-stateless-parameters
- type: cites
  target: GRV-011785
finding_type: sec
claim: GRV-011785 falsely claimed the leaf position at N-1 reveals exhaustion and that the switch to stateless 'breaks no fee split'. The spec's leaf selection function maps distinct internal states to identical public positions, hiding remaining capacity. The witness size jump can be rejected by coordinators using own-input fee formulas or uniform weight templates, as no rule guarantees acceptance.
targets:
- PIN-R1-bip
- CON-fxmss
- SPC-budget
- SPC-stateless-parameters
claimed_severity: medium
severity_argument: The defect enables fingerprinting (observers detect mode switch) and can break fee splits in practical coordinator models, violating the spec's privacy and coordination assumptions. This is a measurable loss of security margin and interoperability hazard.
assumptions:
- Coordinator uses own-input witness fee calculation or uniform input-weight template
- Observer monitors a SHRINCS key across multiple signatures
evidence: SHRINCS.md leaf selection shows BXMSS-1 last leaf and UXMSS-d first leaf map to same public position (height=254,index=1) but have 0 vs d leaves remaining. Custom bijections are allowed. Witness size delta ranges 1158-5229 WU, not 4923-5229. TASK-021464 explicitly includes own-input-fee/uniform-weight coordinator models.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011785 via promoted misalignment MIS-000538. Overturns GRV-011785. Cites GRV-004789 (capacity ambiguity) and GRV-007022 (fee analysis).
task: TASK-909936
lease: LSE-046302
misalignment_origin:
  misalignment_id: MIS-000538
  graveyard_id: GRV-011785
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 209039571
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011785 falsely asserted leaf position reveals exhaustion and that fee splits cannot break. The public position is ambiguous, and practical coordinator models can reject the size jump.
---

## What the text says

In `SHRINCS.md` (lines 434-437), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely asserted leaf position reveals exhaustion and that fee splits cannot break. The public position is ambiguous, and practical coordinator models can reject the size jump.

## The issue

The prior analysis falsely claimed the leaf position at N-1 reveals exhaustion and that the switch to stateless 'breaks no fee split'. The spec's leaf selection function maps distinct internal states to identical public positions, hiding remaining capacity. The witness size jump can be rejected by coordinators using own-input fee formulas or uniform weight templates, as no rule guarantees acceptance.

## Does it matter

The defect enables fingerprinting (observers detect mode switch) and can break fee splits in practical coordinator models, violating the spec's privacy and coordination assumptions. This is a measurable loss of security margin and interoperability hazard.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011785`
- **Misalignment ID:** `MIS-000538`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-011785 falsely asserted leaf position reveals exhaustion and that fee splits cannot break. The public position is ambiguous, and practical coordinator models can reject the size jump.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-011785 turns the correct facts that witnesses are already variable and other signatures stay valid into an unsupported claim that the transition adds no fingerprinting information and breaks no fee split. The public position does not generally reveal remaining capacity, and a stateless marker does not prove exhaustion. Moreover, own-input fee formulas and uniform input-weight templates can reject or misallocate the larger witness; only a coordinator budgeting the 5,777-byte ceiling safely absorbs it. The fee-delta range copied from GRV-007022 is also inapplicable to all R1 stateful shapes.

Independent confirmations: nemotron-3-ultra: First reviewer's misalignment verdict is correct. Two answer-changing errors in GRV-011785: (1) N-1 does not generally reveal exhaustion. SHRINCS.md:3123-3131 shows BXMSS-1 last leaf (state_ctr=1) and UXMSS-d first leaf (state_ctr=0, d>1) both yield (height=254, index=1) — same public position, but 0 vs d leaves remaining. Custom shapes (2281-2305) add arbitrary bijections. Indicator 0xff proves stateless signing, not exhaustion (2993, 2998: None also used for lost state/recovery). (2) Fee delta range is wrong. S(d)=531+16d+ceil(min(d,64)/8) gives 548 (d=1) to 4619 (d=255); stateless=5777; delta=1158..5229 WU, not 4923..5229. GRV-011785 and GRV-007022 both use BXMSS-20 (854B) as minimum, ignoring UXMSS-255 deepest leaf. (3) 'Breaks no fee split' overstates: TASK-021464:43-45 explicitly includes own-input-fee/uniform-weight coordinators that can reject; R1 specifies no rule preventing this. GRV-007022:93-99 admits rebuild is a coordinator choice. Valid facts (witnesses already variable, other sigs stay valid) do not support the null result. | glm-5.3: Verified at PIN-R1-bip 4a01ad5 (blob 1fb1f2a8 recomputed). (1) The record's core step - 'the leaf position shown at N-1 had already revealed' exhaustion - is false. The pubkey is pk_seed+sl_root+sf_root (SHRINCS.md:3066), no shape/depth; shrincs_sf_leaf_select (3123-3131) maps BXMSS-1 c=1 (last leaf; next ctr falls to stateless) and UXMSS-d c=0 (first of d+1 leaves) to the same (height=254,index=1), both 548 B by the 3233-3237 layout; custom bijective selectors are legal (2300-2305) and the verifier is shape-agnostic. GRV-004789:89-120 shows the same ambiguity. Also 0xff does not prove exhaustion: state_ctr=None is a voluntary choice (3152-3154, 3207-3212). So the crossing does

## Supporting evidence

At PIN-R1-bip SHRINCS.md:3123-3131, compare BXMSS depth 1 at state_ctr=1 (last, height=254,index=1) with UXMSS depth d>1 at state_ctr=0 (first, same height/index). Both use S(1)=548 bytes by the layout at 3233-3237; yet one has zero and the other d stateful leaves remaining. SHRINCS.md:2300-2305 permits custom bijections, and 3152-3154 explicitly allows state_ctr=None merely to request stateless signing. For fees, the same layout yields S(d)=531+16d+ceil(min(d,64)/8), hence 548<=S(d)<=4619 and delta=5777-S(d) ranges 1158..5229 WU, not the stated minimum 4923. TASK-021464:43-45 expressly includes own-input witness fees and uniform weight templates; no pinned coordinator rule establishes universal acceptance. GRV-004789:89-120 independently demonstrates the capacity ambiguity.
