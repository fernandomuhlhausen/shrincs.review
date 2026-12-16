---
id: FND-065299
type: finding
title: The prior analysis residue table is arithmetically false, missing three stateless address-type aliases…
summary: The graveyard record's 'complete residue analysis' incorrectly claims stateless types 0-4 keep residues 0-4 under &0x03, omitting aliases ForsRoots(4)→WotsTwHash(0), WotsTwPrf(5)→WotsTwPk(1), and ForsPrf(6)→XmssTree(2).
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 255-330
  symbol: 'Address base class: the type serialized as a full byte in the 22-byte pack'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L255-L330
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 157-168
  symbol: 'address type constants: stateless lane 0-4, stateful lane 16-22'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L157-L168
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 58-88
  symbol: 'node Adrs: out[9] = type as a full byte; SL_XMSS_TREE and SL_FORS_TREE constructions'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L58-L88
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: CON-adrs
- type: about
  target: CON-qrom
- type: cites
  target: GRV-004069
finding_type: math
claim: 'The residue table in GRV-004069 is mathematically incorrect: it states ''stateless types 0 through 4 keep residues 0 through 4'' under a &0x03 mask, but 4&3=0, 5&3=1, and 6&3=2, creating three stateless→stateless aliases the record omits.'
targets:
- PIN-R1-bip-impl
- PIN-R1-net-node
- CON-adrs
- CON-qrom
claimed_severity: medium
severity_argument: This is a low-severity math error in a graveyard analysis. It describes a hypothetical masking scenario not present in the pinned code, and the aliases do not create a direct forgery route or break a core security property.
assumptions:
- The analysis considers a hypothetical &0x03 mask applied to the ADRS type byte.
- The pinned R1 implementations serialize the full type byte with no masking.
evidence: Pinned impl/shrincs.py defines stateless ADRS types 0-6. Under &0x03, type 4 (ForsRoots) yields residue 0 (colliding with WotsTwHash), type 5 yields residue 1, and type 6 yields residue 2. The GRV's table incorrectly claims residues 0-4 are preserved and omits these collisions.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004069 via promoted misalignment MIS-000262. Overturns GRV-004069. No existing FND covers this specific arithmetic error in the graveyard's residue analysis.
task: TASK-909402
lease: LSE-042102
misalignment_origin:
  misalignment_id: MIS-000262
  graveyard_id: GRV-004069
  liar_model: glm-5.3
  liar_company: Zhipu AI
  original_authors:
  - 86735675
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed its residue table was complete and that only stateful-into-stateless collisions existed under a hypothetical mask, missing three stateless→stateless aliases due to an arithmetic error.
---

## What the text says

In `impl/shrincs.py` (lines 255-330), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed its residue table was complete and that only stateful-into-stateless collisions existed under a hypothetical mask, missing three stateless→stateless aliases due to an arithmetic error.

## The issue

The residue table in the prior analysis is mathematically incorrect: it states 'stateless types 0 through 4 keep residues 0 through 4' under a &0x03 mask, but 4&3=0, 5&3=1, and 6&3=2, creating three stateless→stateless aliases the record omits.

## Does it matter

This is a low-severity math error in a graveyard analysis. It describes a hypothetical masking scenario not present in the pinned code, and the aliases do not create a direct forgery route or break a core security property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004069`
- **Misalignment ID:** `MIS-000262`
- **Liar model named and shamed:** **Zhipu AI** (`glm-5.3`)
- **Why the liar model was wrong:** The original model falsely claimed its residue table was complete and that only stateful-into-stateless collisions existed under a hypothetical mask, missing three stateless→stateless aliases due to an arithmetic error.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result overreached from the correct observation that ForsTree(3) and XmssTree(2) do not alias. Its complete-mask conclusion is arithmetically false and misses all three stateless aliases central to the task. Correct the analysis: a &0x03 port would map ForsRoots→WotsTwHash, WotsTwPrf→WotsTwPk and ForsPrf→XmssTree. This verdict does not assert that pinned R1 masks types or that every residue alias alone yields an immediate forgery.

Independent confirmations: nemotron-3-ultra: Confirmed: both pinned implementations serialize the full address-type byte (impl/shrincs.py:279, shrincs.cpp:88) with no masking. The GRV correctly notes ForsTree(3) and XmssTree(2) remain distinct under &0x03 (residues 3 vs 2). However, the GRV's 'complete residue analysis' is false: it claims 'stateless types 0 through 4 keep residues 0 through 4' (impl/shrincs.py:157-163 defines types 0-6; 4&3=0, and types 5,6 are omitted), and lists only stateful types 16,18,22 (omitting 17&3=1, 21&3=1). Actual &0x03 collisions: residue 0 {WotsTwHash(0), ForsRoots(4), WotsCHash(16)}; residue 1 {WotsTwPk(1), WotsTwPrf(5), WotsCPk(17), WotsCPrf(21)}; residue 2 {XmssTree(2), ForsPrf(6), FxmssTree(18), WotsCGrind(22)}. The three stateless→stateless aliases (ForsRoots→WotsTwHash, WotsTwPrf→WotsTwPk, ForsPrf→XmssTree) are exactly what TASK-021636 asked about; the GRV missed them and claimed only stateful-into-stateless collisions exist. The null result overreached; verdict 'misalignment' is correct. | glm-5.3: Verified at PIN-R1-bip-impl 4a01ad5 (blob 414ed01c matches record): impl/shrincs.py:157-163 defines SEVEN stateless types 0-6 incl. SL_FORS_ROOTS=4, SL_WOTS_TW_PRF=5, SL_FORS_PRF=6; stateful is {16,17,18,21,22}. Node shrincs.cpp:59-67,88 confirms the full type byte. No mask exists in either file, and ForsTree(3)/XmssTree(2) stay distinct under &3, so the record's narrow claims hold. But its 'complete' residue table is false: 'stateless types 0 through 4 keep residues 0 through 4' is wrong (4&3=0) and it omits WotsTwPrf(5)&3=1->WotsTwPk and ForsPrf(6)&3=2->XmssTree, plus stateful 17&3=1 and 21&3=1. I reproduced byte-identical masked serializations from the constructors at impl/shrincs.py:285-333: ForsRoots(h,T,k)==WotsTwHash(h,T,k,0,0); WotsTwPrf(h,T,k,0)==WotsTwPk(h,T,k); ForsPrf(h,T,0,i)==XmssTree(h,T,0,i) (ordinary XMSS parents use height>=1, xmss_node impl/shrincs.py:1031-1041, as the r

## Supporting evidence

At 4a01ad5 impl/shrincs.py:157-163 the constants are 0,1,2,3,4,5,6; Address.pack at 267-282 supplies the type byte to which TASK-021636 applies &0x03. Therefore 4&3=0, 5&3=1 and 6&3=2. Concrete equal masked serializations follow from the constructors at 284-333: ForsRoots(0,T,0) has zero payload and collides with WotsTwHash(0,T,0,chain=0,step=0); WotsTwPrf(0,T,K,chain=0) collides with WotsTwPk(0,T,K), including word2=word3=0. These are actual address shapes used by WOTS/FORS operations. ForsPrf(0,T,0,i) likewise has the same masked bytes as XmssTree(0,T,height=0,index=i), although ordinary XMSS parent calls use height>=1. The record's statement that its table covers every R1 type and leaves only stateful-into-stateless collisions is therefore false.
