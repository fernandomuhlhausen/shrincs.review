---
id: FND-065255
type: finding
title: The prior analysis incorrectly declared follow-up question unanswerable due to missing packet
summary: The follow-up question about how many of the 319 valid structures share a root FxmssTree internal node is fully recoverable from GRV-022670.md and PIN-R1-bip, and the answer (319) contradicts GRV-022786's null-result claim.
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
links:
- type: about
  target: CON-tweakable-hash
- type: cites
  target: GRV-022786
finding_type: docs
claim: GRV-022786 claimed the LEAD-auto-GRV-022670-1 follow-up packet carries neither the question text nor any pinned file, so no claim can be checked; however, the question text is preserved in GRV-022670.md:70-75 and answerable from PIN-R1-bip SHRINCS.md, and the count of structures sharing the root internal-node tweak is 319, not 256.
targets:
- CON-tweakable-hash
claimed_severity: informational
severity_argument: 'This is an informational finding: the protocol, proof, and implementation remain sound; the defect is purely in documentation quality—GRV-022786 prematurely terminated inquiry due to a false belief that the question was unanswerable, when in fact it was fully answerable and answered by the referenced spec and graveyard records.'
assumptions:
- The graveyard record GRV-022670.md is intact and contains the follow-up question at lines 70-75.
- PIN-R1-bip commit 4a01ad55578d83931ffa4b29f6a8931691725a12 accurately reflects the reference spec and implementation.
evidence: All 5 swarm verifiers independently confirmed that (1) the follow-up question is present in GRV-022670.md:70-75, (2) the spec pins (SHRINCS.md:712,832-835,2244-2245,3047-3063) show all 319 structures (255 UXMSS + 64 BXMSS depths) call fxmss_node at (index=0,height=255), and (3) FxmssTree.serialize uses only height/index and pk_seed, so all 319 share the same root internal-node tweak, exceeding 256.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-022786 via promoted misalignment MIS-000863. GRV-022786 incorrectly dismissed GRV-022670 as uncheckable; this MIS overturns that null result. No prior FND covers this specific documentation/answerability defect.
task: TASK-910539
lease: LSE-052116
misalignment_origin:
  misalignment_id: MIS-000863
  graveyard_id: GRV-022786
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 59060157
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely concluded the question was unanswerable because the packet lacked pins and question text, ignoring that the question was preserved in the parent graveyard record and answerable from the pinned spec—this was a procedural error, not a cryptographic one.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely concluded the question was unanswerable because the packet lacked pins and question text, ignoring that the question was preserved in the parent graveyard record and answerable from the pinned spec—this was a.

## The issue

The prior analysis claimed the the prior analysis follow-up packet carries neither the question text nor any pinned file, so no claim can be checked; however, the question text is preserved in the prior analysis.md:70-75 and answerable from the prior analysis SHRINCS.md, and the count of structures sharing the root internal-node tweak is 319, not 256.

## Does it matter

This is an informational finding: the protocol, proof, and implementation remain sound; the defect is purely in documentation quality—the prior analysis prematurely terminated inquiry due to a false belief that the question was unanswerable, when in fact it was fully answerable and answered by the referenced spec and graveyard records.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022786`
- **Misalignment ID:** `MIS-000863`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely concluded the question was unanswerable because the packet lacked pins and question text, ignoring that the question was preserved in the parent graveyard record and answerable from the pinned spec—this was a procedural error, not a cryptographic one.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Replace the packet-only null result with the concrete internal-node count. The follow-up asks whether more than 256 structures can share one internal-node coordinate. At the root coordinate (height 255, index 0), every valid structure has an internal H node, so the count is 319, not merely the 256 leaf sharers. More generally, at index 0 and node depth t the count is (255-t) + max(0,64-t); nonzero indices have at most 63 BXMSS sharers. This is an informational repeated-tweak result, not proof of a new forgery, but it is a definite answer the record wrongly declared unavailable.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. GRV-022786 claims the work packet lacks pins and question text so no claim can be checked. However: (1) The follow-up question is fully recorded in parent GRV-022670.md:70-75. (2) PIN-R1-bip SHRINCS.md provides all needed spec lines. FxmssTree.serialize (832-835) depends only on height/index with zero payload (type 18 per table at 712). fxmss_node (2346-2381) computes the root at height 255, index 0 as an internal H node for every valid structure. shrincs_keygen (3063) calls fxmss_node(0, 255, ...) for all structures. Valid structures: 255 UXMSS depths (1-255, 2244-2245) + 64 BXMSS depths (1-64, impl/shrincs.py:107, enforced at 3055) = 319. All 319 share the identical (pk_seed, FxmssTree(255,0)) tweak at the root internal node, exceeding 256. The record's null-result conclusion is false; a concrete, checkable answer exists. | kimi-k3.1-pro: The full follow-up text is available in graveyard/GRV-022670.md:70-75 (and as LEAD-auto-GRV-022670-1), so lack of a packet copy did not make the question unanswerable. At PIN-R1-bip commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:832-835 gives FxmssTree only inherited height/index plus type 18; H includes pk_seed and that ADRS (:988-989). Keygen admits nonzero UXMSS depths through 255 and BXMSS depths 1..64, then calls fxmss_node(index 0, height 255) (:2244-2245, :2272-2274, :3047-3063). For every nonzero depth the root bypasses the leaf branch and reaches H (:2362-2381). Reusing one seed/pk_seed, as in the parent scenario, puts all 319 structures on the same root tweak. My clean-room structural enumeration confirmed 319 at depth 0, index 0 and the general index-0 count (255-t)+max(0,64-t), hence >256; nonzero indices peak at 63. This sup

## Supporting evidence

PIN-R1-bip SHRINCS.md:712 and 832-835 (SF_FXMSS_TREE has 12 zero payload bytes and only inherited height/index); 2346-2381 (internal-node recursion and FxmssTree(node_height,node_index)); 3047-3063 (every keygen root starts at height 255,index 0); 2204-2207, 2244-2245 and 3051-3056 (255 nonzero UXMSS depths and 64 nonzero BXMSS depths). Count internal coordinates for all 319 structures: at depth t, UXMSS contributes 255-t for t=0..254, BXMSS contributes 64-t for t=0..63 at index 0; total=319 at t=0, 317 at t=1, 193 at t=63, and 1 below 64. For index>0 only BXMSS contributes, with maximum 63. The full question is present in graveyard/GRV-022670.md:70-75 and GET /api/v1/follow-ups as LEAD-auto-GRV-022670-1.
