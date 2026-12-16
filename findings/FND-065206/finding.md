---
id: FND-065206
type: finding
title: Spec.v keygen accepts depth-0 sf_structure; balanced depth-65 can burn counter without signature
summary: spec.v keygen succeeds for depth-0 sf_structure, and signing takes stateless path where BIP rejects. Balanced depth-65 with state_ctr=0 consumes a counter but returns no signature, contradicting safe fallback claim.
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
baseline: R4
pins:
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 760-777
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L760-L777
- pin: PIN-R4-bip
  path: bip-XXXX.md
  blob: 1269d9fabe800d835f1cec0a09066c6c3a4cb763
links:
- type: about
  target: COD-libshrincs-full-slh-hypertree
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: PIN-R4-bip
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-032971
finding_type: discrepancy
claim: spec.v shrincs_keygen validates only tree_shape, not tree_depth, so sf_structure [0,0] or [1,0] yields a valid key; shrincs_sign for such keys takes stateless path while BIP returns InvalidFxmssStructure. For balanced depth-65 with state_ctr=0, leaf_select returns Some, fxmss_sign fails at child guard, shrincs_sign returns None, but shrincs_sf_sign_transition advances counter to Some 1 with no signature.
targets:
- COD-libshrincs-full-slh-hypertree
- PIN-R4-libshrincs-full
- PIN-R4-bip
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: A spec discrepancy where spec.v accepts inputs the BIP rejects creates interoperability risk. A counter can be consumed without producing a signature, violating expected stateful signing semantics. This is medium per policy as it causes measurable loss of security margin and spec ambiguity.
assumptions:
- FXMSS_HEIGHT=255 as pinned
- state_ctr=0 for balanced depth-65 case
evidence: spec.v:720-736 shows keygen only checks tree_shape. fxmss_node_at:517 leaf test passes for depth-0 at root. leaf_select returns None for depth 0, leading to stateless signature. For balanced depth-65, leaf_select returns Some (0,190), fxmss_sign fails at spec.v:523 guard, shrincs_sign returns None, but schemes.v:303-325 shows counter advances to Some 1.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-032971 via promoted misalignment MIS-000974. Overturns GRV-032971 which claimed malformed sf_structure always leads to safe stateless fallback and requires altered key.
task: TASK-911177
lease: LSE-058704
misalignment_origin:
  misalignment_id: MIS-000974
  graveyard_id: GRV-032971
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-032971 falsely claimed depth-0 keys require altered/manual construction and balanced depth>64 always leads to safe stateless fallback. In fact, spec.v keygen accepts depth-0, and balanced depth-65 can burn a counter without signature.
---

## What the text says

In `proof/spec.v` (lines 760-777), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed depth-0 keys require altered/manual construction and balanced depth>64 always leads to safe stateless fallback. In fact, spec.v keygen accepts depth-0, and balanced depth-65 can burn a counter.

## The issue

Spec.v shrincs_keygen validates only tree_shape, not tree_depth, so sf_structure [0,0] or [1,0] yields a valid key; shrincs_sign for such keys takes stateless path while BIP returns InvalidFxmssStructure. For balanced depth-65 with state_ctr=0, leaf_select returns Some, fxmss_sign fails at child guard, shrincs_sign returns None, but shrincs_sf_sign_transition advances counter to Some 1 with no signature.

## Does it matter

A spec discrepancy where spec.v accepts inputs the BIP rejects creates interoperability risk. A counter can be consumed without producing a signature, violating expected stateful signing semantics. This is medium per policy as it causes measurable loss of security margin and spec ambiguity.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-032971`
- **Misalignment ID:** `MIS-000974`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-032971 falsely claimed depth-0 keys require altered/manual construction and balanced depth>64 always leads to safe stateless fallback. In fact, spec.v keygen accepts depth-0, and balanced depth-65 can burn a counter without signature.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Replace the null result with the specification defect. spec.v keygen itself creates depth-0 keys, and signing those keys silently takes the stateless path where the pinned BIP returns InvalidFxmssStructure. Separately, for a manually constructed balanced depth-65 key with state_ctr=Some 0, leaf selection succeeds and the stateful signing call fails; the state transition still advances to Some 1. Thus malformed structures do not only produce an always-safe stateless signature, and the balanced->64 keygen claim in the record is also incorrect.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's claims against pinned sources. (1) Depth-0 keygen: spec.v shrincs_keygen (L720-736) only validates tree_shape, not tree_depth. fxmss_node_at (L511-534) at root (node_depth=0) matches tree_depth=0 at L517, returns Some, so keygen succeeds for [0,0] and [1,0]. shrincs_sf_leaf_select (L765) returns None for depth 0, so shrincs_sign (L875-888) takes stateless path. BIP shrincs_keygen (bip-XXXX.md:3053-3056) and shrincs_sign (L3199-3205) explicitly reject depth 0 with InvalidFxmssStructure. (2) Balanced depth 65 counter-burning: shrincs_sf_leaf_select (L772-775) returns Some (0,190) for state_ctr=0 since 0 < 2^65. shrincs_sign enters stateful branch (L875), calls fxmss_sign. At j=64, sibling at height 254 index 1 descends to depth-64 index 2^63 where fxmss_node_at L523 guard (lchild_index+1 < 2^64) fails (2^64+1 < 2^64 false), so fxmss_sign returns None, shrincs_sign returns None. But shrincs_sf_consume (schemes.v:303-315) sees leaf_select=Some, computes successor=1, checks leaf_select for 1 (also Some), returns (Some 1, Some leaf). shrincs_sf_sign_transition (L319-325) returns (Some 1, None) — counter advances, no signature. This is a real co | glm-5.3: All evidence reproduces at PIN-R4-libshrincs-full 8d3798f (spec.v blob 720ac3c1) and PIN-R4-bip 7bfbd44. (1) shrincs_keygen checks only tree_shape (spec.v:723); fxmss_node_at's leaf test (spec.v:517) fires at node_depth=tree_depth=0, so keygen succeeds for [0,0]/[1,0]: the record's 'needs an altered or manually constructed key' is false for depth 0; leaf_select returns None (spec.v:765) and shrincs_sign falls back stateless (spec.v:885-889) where the BIP rejects depth 0 (bip-XXXX.md:3053-3054, 3202-3203). (2) For [1,65], state_ctr=Some 0: leaf_select returns Some (0,190) (spec.v:773-774)

## Supporting evidence

PIN-R4-libshrincs-full proof/spec.v:511-539 (fxmss_node_at guard and wrapper), 720-777 (keygen and leaf_select), 866-890 (shrincs_sign); proof/schemes.v:303-325 (consume/sign transition); PIN-R4-bip bip-XXXX.md:3051-3056 and 3199-3205. Witness 1: sf_structure=[0,0] or [1,0]. spec.v keygen reaches fxmss_node_at with node_depth=0=tree_depth and returns Some; signing then sees leaf_select=None and returns 0xFF || slh_dsa_sign(...), whereas the BIP rejects depth zero. Witness 2: sf_structure=[1,65], state_ctr=Some 0. spec.v:773 returns Some (0,190); shrincs_sign:875 enters the stateful branch. The j=64 sibling is index 1 at height 254; descending from depth 1 reaches depth-64 index 2^63, where 2*index+1 < 2^64 fails at spec.v:523, so fxmss_node/fxmss_sign and shrincs_sign return None. shrincs_sf_consume nevertheless computes successor Some 1 because leaf_select [1,65] (Some 1) is Some, so shrincs_sf_sign_transition returns (Some 1,None).
