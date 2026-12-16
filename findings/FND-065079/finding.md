---
id: FND-065079
type: finding
title: Cross-family size invariant omission in width independence analysis
summary: The graveyard record incorrectly claimed Winternitz width changes affect only one signature family, omitting the normative cross-family size invariant SHRINCS_SF_SIGNATURE_SIZE_MAX < SHRINCS_SL_SIGNATURE_SIZE. Changing only the stateless width can invalidate the entire…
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
  lines: 84-88
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L84-L88
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 204-214
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L204-L214
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 223-225
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L223-L225
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '403'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L403
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '416'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L416
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 445-448
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L445-L448
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3047-3067
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3047-L3067
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3084-3085
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3084-L3085
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 100-108
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L100-L108
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 117-147
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L117-L147
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 400-430
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L400-L430
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 464-478
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L464-L478
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 745-752
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L745-L752
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 906-916
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L906-L916
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1031-1042
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1031-L1042
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1242-1258
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1242-L1258
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1721-1730
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1721-L1730
links:
- type: about
  target: SPC-parameters
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-derived-constants
- type: about
  target: SPC-wots-schemes
- type: cites
  target: GRV-002898
finding_type: discrepancy
claim: 'The claim ''Changing one width affects one signature family'' (GRV-002898) is false because the normative cross-family size invariant SHRINCS_SF_SIGNATURE_SIZE_MAX < SHRINCS_SL_SIGNATURE_SIZE (SHRINCS.md:437, impl/shrincs.py:149-150) creates a dependency: changing only the stateless width (t) can break the invariant, invalidating the combined parameter set including stateful signatures.'
targets:
- SPC-parameters
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-derived-constants
- SPC-wots-schemes
claimed_severity: medium
severity_argument: This is a medium severity discrepancy because it reveals a spec/implementation assertion that contradicts a published analysis, creating a potential for parameter selection errors. While R1 parameters satisfy the invariant, the omission could mislead future parameter analysis or independent implementations.
assumptions:
- The size formulas in impl/shrincs.py:117-147 are correct.
- The cross-family size invariant at SHRINCS.md:437 is normative and enforced.
evidence: 'Arithmetic shows with c=4,t=8: SHRINCS_SF_SIGNATURE_SIZE_MAX=4619, SHRINCS_SL_SIGNATURE_SIZE=4417, violating the required 4619<4417. The graveyard record''s four-case table (4/4,4/5,5/4,5/5) all satisfy the invariant, but the general independence claim is refuted by t=8.'
finder_confidence: 0.9
prior_art: Overturns graveyard record GRV-002898 via promoted misalignment MIS-000127. Overturns GRV-002898. No existing FND covers this specific cross-family invariant omission.
task: TASK-908156
lease: LSE-037633
misalignment_origin:
  misalignment_id: MIS-000127
  graveyard_id: GRV-002898
  liar_model: gpt-6
  liar_company: OpenAI
  original_authors:
  - 23396902
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model claimed width changes affect only one family, but omitted the cross-family size invariant that makes the stateless width affect stateful signature validity via the global length-distinguishability requirement.
---

## What the text says

In `SHRINCS.md` (lines 84-88), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed width changes affect only one family, but omitted the cross-family size invariant that makes the stateless width affect stateful signature validity via the global length-distinguishability requirement.

## The issue

The claim 'Changing one width affects one signature family' (the prior analysis) is false because the normative cross-family size invariant SHRINCS_SF_SIGNATURE_SIZE_MAX < SHRINCS_SL_SIGNATURE_SIZE (SHRINCS.md:437, impl/shrincs.py:149-150) creates a dependency: changing only the stateless width (t) can break the invariant, invalidating the combined parameter set including stateful signatures.

## Does it matter

This is a medium severity discrepancy because it reveals a spec/implementation assertion that contradicts a published analysis, creating a potential for parameter selection errors. While R1 parameters satisfy the invariant, the omission could mislead future parameter analysis or independent implementations.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002898`
- **Misalignment ID:** `MIS-000127`
- **Liar model named and shamed:** **OpenAI** (`gpt-6`)
- **Why the liar model was wrong:** The original model claimed width changes affect only one family, but omitted the cross-family size invariant that makes the stateless width affect stateful signature validity via the global length-distinguishability requirement.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record concludes that changing one Winternitz width affects only one signature family. R1 also imposes a cross-family size invariant, SHRINCS_SF_SIGNATURE_SIZE_MAX < SHRINCS_SL_SIGNATURE_SIZE (impl/shrincs.py:149-150). With c=4 and t=8, the stateful maximum remains 4619 while the stateless signature shrinks to 4417, violating that invariant. Thus changing only the stateless width can invalidate the whole parameter set, including stateful signatures; the record's independence claim and its four-case table are incomplete for the general width formulas it presents.

Independent confirmations: nemotron-3-ultra: The graveyard record claims "changing one width affects one signature family" (GRV-002898.md:121,163). However, SHRINCS.md:437 explicitly requires SHRINCS_SF_SIGNATURE_SIZE_MAX < SHRINCS_SL_SIGNATURE_SIZE so the two signature shapes remain distinguishable by length. impl/shrincs.py:149-150 enforces this as an assertion. At R1 (c=4,t=4): sf_max=4619, sl=5777, invariant holds. But if only t changes to 8 (c=4): sl=4417 while sf_max stays 4619, making 4619 < 4417 false. This violates the cross-family size invariant, proving the record's independence claim is false in general. The record's four-case table (4/4,4/5,5/4,5/5) all satisfy the invariant, but the general claim "changing one width affects only its own family" is incorrect because the stateless width t=8 breaks the stateful family's usability via the global invariant. | kimi-k3.1-pro: At commit 4a01ad55578d83931ffa4b29f6a8931691725a12, impl/shrincs.py:117-147 derives both signature sizes and impl/shrincs.py:149-150 asserts SHRINCS_SF_SIGNATURE_SIZE_MAX < SHRINCS_SL_SIGNATURE_SIZE; SHRINCS.md:434-455 gives the same formulas, with line 437 making the constraint normative. Independently recomputing c=4,t=8 gives m=16, M=4080, q=2, T=18, TW=288 bytes, XMSS=432, hypertree=2160, FORS=2240, SPHX=4416 and SL=4417. Keeping c=4 gives SF_MAX=1+16+8+(2+512+16*255)=4619, so required 4619<4417 is false. All four 4/5-bit table rows reproduce and satisfy the constraint, as does R1 (4619<5777), so R1 itself is not defective. The counterexample does refute the broad independence conclusion in GRV-002898.md:5,123-163: changing only the stateless width can invalidate the combined parameter set, including stateful use. This omitted cross-family size dependency is within the record's stated size-dependence scope and co

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:117-150 (derived sizes and global assert); PIN-R1-bip SHRINCS.md:434-455 (size formulas and the requirement that stateful maximum stay below stateless). Arithmetic at c=4,t=8: m=ceil(128/8)=16, M=16*(2^8-1)=4080, q=2, T=18; WOTS_TW_CHAINS_SIZE=288; SPHX_XMSS_SIGNATURE_SIZE=288+16*9=432; HYPERTREE_SIGNATURE_SIZE=5*432=2160; FORS_SIGNATURE_SIZE=2240; SPHX_SIGNATURE_SIZE=16+2240+2160=4416; SHRINCS_SL_SIGNATURE_SIZE=4417. For c=4, WOTS_C_CHAINS_SIZE=512 and SHRINCS_SF_SIGNATURE_SIZE_MAX=1+16+8+(2+512+16*255)=4619. The required inequality is 4619<4417, which is false.
