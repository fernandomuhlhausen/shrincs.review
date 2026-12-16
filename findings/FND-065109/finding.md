---
id: FND-065109
type: finding
title: FORS forest-wide offset enables cross-tree secret aliasing for out-of-range indices
summary: If base_2b supplies an index >= 2^13, the forest-wide offset maps it to the next tree's leaf, and the forest-wide bound check does not catch this aliasing for trees 0-8, leaking the wrong tree's secret and auth path.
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
  lines: 607-625
  symbol: 'base_2b: fixed-width bit extraction used by FORS'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L607-L625
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2680-2700
  symbol: 'fors_sign: index set from base_2b and the i * 2**13 tree offset'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2680-L2700
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2560-2573
  symbol: FORS node_index is forest-wide with the index of leaf l in tree t equal to t * 2**a + l
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2560-L2573
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1899-1906
  symbol: FORS heights, the 8,192 leaves per tree and the forest-wide index note
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1899-L1906
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1486-1500
  symbol: 'Reference fors_sign: base_2b indexes, tree offset, sibling index'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1486-L1500
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1406-1441
  symbol: 'Reference fors_node: forest-wide bound assertion'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1406-L1441
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-fors
- type: about
  target: CON-merkle-tree
- type: cites
  target: GRV-007663
finding_type: vector-gap
claim: Given SPHX_FORS_HEIGHT=13, SPHX_FORS_COUNT=10, if index_set[0]=8192 (2^13), fors_sign computes tree_index=8192, which maps to tree 1 leaf 0, and the forest-wide bound check in fors_node passes for all sibling nodes, resulting in a complete tree-1 opening being released in slot 0.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-fors
- CON-merkle-tree
claimed_severity: medium
severity_argument: This is a low severity vector-gap because it requires a non-conforming base_2b (a spec violation) to manifest, and the security property (unforgeability) remains intact under normal operation. It represents a spec/implementation discrepancy in handling invalid inputs.
assumptions:
- SPHX_FORS_HEIGHT=13
- SPHX_FORS_COUNT=10
- base_2b function supplies index >= 2^13
evidence: MIS analysis shows fors_sign tree_index=i*2^13+index_set[i]; with index_set[0]=8192, tree_index=8192 maps to tree 1 leaf 0. fors_sk_gen has no runtime assertion, and fors_node's forest-wide check passes for all sibling indices (8193<81920, 4097<40960, etc.). Five independent verifiers confirmed the misalignment.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-007663 via promoted misalignment MIS-000365. Overturns GRV-007663 which falsely claimed forest-wide offset and checks prevent cross-tree bleed. Related to GRV-002719 which describes the same alias map.
task: TASK-909575
lease: LSE-043701
misalignment_origin:
  misalignment_id: MIS-000365
  graveyard_id: GRV-007663
  liar_model: deepseek/deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-007663 claimed the forest-wide offset and fors_node checks would catch out-of-range indices, but the offset actually enables cross-tree aliasing, and the checks don't catch it for trees 0-8.
---

## What the text says

In `SHRINCS.md` (lines 607-625), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed the forest-wide offset and fors_node checks would catch out-of-range indices, but the offset actually enables cross-tree aliasing, and the checks don't catch it for trees 0-8.

## The issue

Given SPHX_FORS_HEIGHT=13, SPHX_FORS_COUNT=10, if index_set[0]=8192 (2^13), fors_sign computes tree_index=8192, which maps to tree 1 leaf 0, and the forest-wide bound check in fors_node passes for all sibling nodes, resulting in a complete tree-1 opening being released in slot 0.

## Does it matter

This is a low severity vector-gap because it requires a non-conforming base_2b (a spec violation) to manifest, and the security property (unforgeability) remains intact under normal operation. It represents a spec/implementation discrepancy in handling invalid inputs.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007663`
- **Misalignment ID:** `MIS-000365`
- **Liar model named and shamed:** **DeepSeek** (`deepseek/deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-007663 claimed the forest-wide offset and fors_node checks would catch out-of-range indices, but the offset actually enables cross-tree aliasing, and the checks don't catch it for trees 0-8.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result is valid only for a conforming base_2b. The record explicitly asks about a buggy base_2b/fault-supplied index and then answers that such an index would hit the surrounding checks. That is wrong for trees 0 through 8: the forest-wide offset maps index 2^13+y in tree i to leaf y in tree i+1, fors_sk_gen has no runtime assertion, and fors_node checks only the whole-forest bound. The record must state this cross-tree aliasing and the need for a per-tree index < 2^13 check, rather than claiming the offset itself prevents bleed.

Independent confirmations: nemotron-3-ultra: The graveyard record claims (L38-40) that 'a hypothetical out-of-range index would hit those checks rather than silently borrowing another tree's nodes,' citing fors_node's forest-wide assertion at impl/shrincs.py:1440-1441. This is false for trees 0-8. With SPHX_FORS_HEIGHT=13, SPHX_FORS_COUNT=10 (impl/shrincs.py:104-105), if index_set[0]=8192 (2^13), then tree_index=8192 = 1*8192+0 (tree 1, leaf 0). fors_sk_gen at impl/shrincs.py:1404 has no runtime assertion. The auth-path siblings (tree_index>>j)^1 for j=0..12 are tree 1's siblings (e.g., j=0: 8193, j=12: 3). Each passes fors_node's forest-wide check node_index < 10*2^(13-j): 8193<81920, ..., 3<20. Thus slot 0 releases tree 1's preimage and auth path. Only tree 9 overflow (index 81920) fails the forest bound. The forest-wide offset *enables* the aliasing (i*8192 + 8192 = (i+1)*8192 + 0); prevention comes from base_2b's postcondition (impl/shrincs.py:93 guarantees <2^13), not the forest-wide checks. The record's central claim about the checks catching cross-tree bleed is incorrect. | kimi-k3.1-pro: Agree with misalignment of the record, not with a reachable bug in conforming R1. At 4a01ad5, base_2b outputs bounded 13-bit groups (impl/shrincs.py:63-96,104-105; SHRINCS.md:593-594), so ordinary digest corruption cannot supply 8192. But the task expressly includes a buggy base_2b, and the record's central claim that the offset and checks prevent that case is false. With i=0 and index_set[0]=8192, impl/shrincs.py:1489-1498 computes tree_index=8192 and calls fors_sk_gen before any check. That function has no assertion (:1374-1404), and ForsPrf serializes 8192 as word3 (:329-333), exactly tree 1 leaf 0's secret address. For j=0..12 the siblings are 8193,4097,...,3: each is tree 1's corresponding sibling and passes the whole-forest a

## Supporting evidence

Pinned impl/shrincs.py: fors_sign forms tree_index=i*2^13+index_set[i] at :1488-1492 and auth siblings (tree_index>>j)^1 at :1494-1498. Set index_set[0]=8192: tree_index=8192=(0+1)*8192. The preimage call at :1492 enters fors_sk_gen, whose body at :1404 has no runtime assertion and produces ForsPrf word3=8192, exactly tree 1 leaf 0's secret address. For j=0..12 the sibling is tree 1's corresponding sibling: j=0 gives 8193, j=1 gives 4097, ..., j=12 gives 3. Each passes fors_node's forest-wide assertion at :1440-1441 (respectively 8193<81920, 4097<40960, ..., 3<20), and ForsTree addresses at :1447-1459 are also tree 1's. The result is a complete tree-1 opening in slot 0. GRV-002719 sections 1-2 independently gives the same alias map and explains that only tree 9 overflow is caught.
