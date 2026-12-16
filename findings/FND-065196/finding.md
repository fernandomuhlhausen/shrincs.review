---
id: FND-065196
type: finding
title: Spec.v keygen correctly rejects balanced depths >64 via UInt64 guard, contradicting graveyard claim
summary: GRV-029968 incorrectly claimed spec.v keygen accepts balanced depths 65-255 due to fuel limit. The spec.v code correctly rejects them via a UInt64 child-index guard in fxmss_node_at, aligning with BIP's BXMSS_MAX_DEPTH=64.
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
  path: proof/internal/ssprove/fxmss/shape.v
  blob: 4c310b3e9a6920a214f857eaab1e653c1b139c72
  lines: 23-24
  symbol: shrincs_fxmss_structure_legal b d := (0 < d) && (d <= if b then 64 else 255)
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/shape.v#L23-L24
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/fxmss/theorem.v
  blob: 081ee5e110f0844bff59a243c5ce9a1c3ad1a829
  lines: 69-105
  symbol: 'fxmss_keygen_total: legal premise (balanced 1<=d<=64, unbalanced 1<=d) -> exists seckey pubkey, shrincs_sf_keygen = Some'
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/theorem.v#L69-L105
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 511-539
  symbol: fxmss_node_at (leaf branch at node_depth == tree_depth, fuel) and fxmss_node (fuel = node_height.+1 at the root)
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L511-L539
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 720-754
  symbol: 'shrincs_keygen and shrincs_sf_keygen: the tree_shape in {0,1} gate, no tree_depth check'
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L720-L754
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 760-777
  symbol: 'shrincs_sf_leaf_select: tree_depth == 0 -> None (L765); balanced c < 2^tree_depth with no 64 bound (L773); unknown shape -> None (L776)'
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L760-L777
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 136-136
  symbol: 'FXMSS_HEIGHT : nat := 255 (the keygen root node_height, giving node_depth 0)'
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L136-L136
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 168-169
  symbol: FXMSS_SHAPE_UNBALANCED := uint U8 0; FXMSS_SHAPE_BALANCED := uint U8 1 (the two legal tag bytes)
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L168-L169
- pin: PIN-R4-libshrincs
  path: include/shrincs.h
  blob: 4bc913ecbd1736eea08ae8ceeab3914a96859f0d
  lines: 38-44
  symbol: 'common preconditions: tree_balanced and tree_depth describe the tree and enter the secret-key derivation only'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/include/shrincs.h#L38-L44
- pin: PIN-R4-libshrincs
  path: include/shrincs.h
  blob: 4bc913ecbd1736eea08ae8ceeab3914a96859f0d
  lines: 46-79
  symbol: 'the three-function C API: no sf_structure parameter, tree_balanced bool + tree_depth uint8_t'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/include/shrincs.h#L46-L79
- pin: PIN-R4-libshrincs
  path: src/wots.c
  blob: d0db3c28eadc26b2223f9b7ed020b97979503176
  lines: 95-111
  symbol: 'shrincs_wots_c_prf: word1 = (tree_balanced << 24) + (tree_depth << 16), packed into the ADRS'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/wots.c#L95-L111
- pin: PIN-R4-libshrincs
  path: src/wots.c
  blob: d0db3c28eadc26b2223f9b7ed020b97979503176
  lines: 185-200
  symbol: 'shrincs_wots_c_pubkey_gen: chains bounded by WOTS_C_CHAIN_COUNT, tree_depth only reaches shrincs_wots_c_prf'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/wots.c#L185-L200
- pin: PIN-R4-libshrincs
  path: src/wots.c
  blob: d0db3c28eadc26b2223f9b7ed020b97979503176
  lines: 202-226
  symbol: 'shrincs_wots_c_sign: the signing-side chain loop at L220, bounded by WOTS_C_CHAIN_COUNT, never by tree_depth'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/wots.c#L202-L226
- pin: PIN-R4-libshrincs
  path: src/thash.c
  blob: 6a8ec13a6345620d144a56056629e4587ce85068
  lines: 14-44
  symbol: 'shrincs_adrs_pack: fixed offsets addr[0]..addr[21] of the 22-byte ADRS'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/thash.c#L14-L44
- pin: PIN-R4-libshrincs
  path: src/thash.h
  blob: b283437f2e19e6bf00022a2787937e9209a2f132
  lines: 19-21
  symbol: SHRINCS_THASH_ADDR_BYTES 22 (fixed ADRS size)
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/thash.h#L19-L21
- pin: PIN-R4-bip
  path: bip-XXXX.md
  blob: 1269d9fabe800d835f1cec0a09066c6c3a4cb763
  lines: 3036-3056
  symbol: keygen returns Err(InvalidFxmssStructure()) for unknown shape, depth 0, or balanced depth above BXMSS_MAX_DEPTH
  permalink: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md#L3036-L3056
links:
- type: about
  target: COD-libshrincs-full-fxmss-core
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: PIN-R4-libshrincs
- type: about
  target: PIN-R4-bip
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-029968
finding_type: discrepancy
claim: The spec.v implementation (proof/spec.v:511-534 at commit 8d3798fe) rejects balanced tree depths 65-255 via the UInt64 child-coordinate guard at line 523, not via fuel exhaustion, contradicting GRV-029968's claim that keygen returns Some for those depths.
targets:
- COD-libshrincs-full-fxmss-core
- PIN-R4-libshrincs-full
- PIN-R4-libshrincs
- PIN-R4-bip
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it corrects a false claim about spec.v behavior but does not affect security properties or create interoperability issues; the spec.v correctly enforces the BIP's depth limit.
assumptions:
- The pinned spec.v code at commit 8d3798fe is authoritative.
- The BIP's BXMSS_MAX_DEPTH=64 is the intended limit.
- The UInt64 guard's logic is correctly interpreted.
evidence: 'Multiple verifiers traced fxmss_node_at recursion: for balanced depth 65, the rightmost node at depth 64 has index 2^64-1, making lchild_index=2^65-2, which fails the guard (lchild_index+1 < 2^64) at line 523, causing None to propagate and keygen to return None.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-029968 via promoted misalignment MIS-000926. Overturns GRV-029968's false claim about balanced depths 65-255. Separate depth-0 and signing issues remain outside this correction.
task: TASK-910698
lease: LSE-055500
misalignment_origin:
  misalignment_id: MIS-000926
  graveyard_id: GRV-029968
  liar_model: glm-5.3
  liar_company: Zhipu AI
  original_authors:
  - 2414177
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed spec.v keygen accepts balanced depths 65-255 due to fuel exhaustion, but the spec.v code actually rejects them via the UInt64 child-index guard, making the claim false.
---

## What the text says

In `proof/internal/ssprove/fxmss/shape.v` (lines 23-24), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed spec.v keygen accepts balanced depths 65-255 due to fuel exhaustion, but the spec.v code actually rejects them via the UInt64 child-index guard, making the claim false.

## The issue

The spec.v implementation (proof/spec.v:511-534 at commit 8d3798fe) rejects balanced tree depths 65-255 via the UInt64 child-coordinate guard at line 523, not via fuel exhaustion, contradicting the prior analysis's claim that keygen returns Some for those depths.

## Does it matter

This is a low-severity discrepancy because it corrects a false claim about spec.v behavior but does not affect security properties or create interoperability issues; the spec.v correctly enforces the BIP's depth limit.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-029968`
- **Misalignment ID:** `MIS-000926`
- **Liar model named and shamed:** **Zhipu AI** (`glm-5.3`)
- **Why the liar model was wrong:** The original model claimed spec.v keygen accepts balanced depths 65-255 due to fuel exhaustion, but the spec.v code actually rejects them via the UInt64 child-index guard, making the claim false.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-029968 incorrectly extends the real depth-0 keygen discrepancy into a claim that balanced depths 65-255 also produce keys. In fact spec.v rejects those depths through its existing UInt64 child-coordinate guard. Correct the graveyard conclusion: do not allege a missing balanced-depth upper-bound check at keygen, and do not treat that range as already-established keygen behavior covered by FND-032487. The separate depth-0 and invalid-signing issues remain outside this correction.

Independent confirmations: nemotron-3-ultra: Independently confirmed the first reviewer's misalignment verdict. The graveyard record claims spec.v keygen accepts balanced depths 65-255 (title, summary, body). However, fxmss_node_at (proof/spec.v:511-534 at PIN-R4-libshrincs-full commit 8d3798fe) has a decisive UInt64 child-coordinate guard at line 523: Z.ltb (lchild_index + 1) (2^64). For balanced depth 65, the rightmost path reaches depth 64 with index 2^64-1; attempting to recurse to depth 65 requires lchild_index=2^65-2, making the guard (2^65-1 < 2^64) false, so line 532 returns None. This None propagates through the mutually required left/right results (lines 525-531) to the root. Both keygen callers (shrincs_keygen L730-734, shrincs_sf_keygen L749-753) therefore return None, not Some. Depth 64 is the maximum fuel- and index-feasible balanced depth. The BIP (PIN-R4-bip bip-XXXX.md L3036-3056) requires rejection of balanced depth > BXMSS_MAX_DEPTH (64), which spec.v satisfies via this guard. The record's explicit balanced-depth claim is false; the depth-0 gap and signing fallback remain correctly identified but do not rescue the balanced-depth error. | glm-5.3: Verified at PIN-R4-libshrincs-full commit 8d3798f (proof/spec.v blob 720ac3c1, matches pin). fxmss_node_at's recursion guard at proof/spec.v:523 requires (0 < height) && 2*node_index+1 < 2^64 before recursing, and both children must be Some (spec.v:525-531). For balanced d=65 the right spine reaches node_depth 64 with index 2^64-1 (height 191): leaf test at 517 fails (64 != 65), recursion test at 520-521 holds (64 < 65), but 2*(2^64-1)+1 = 2^65-1 >= 2^64, so line 523 fails and line 532 returns None, which propagates to the root; the keygen calls at spec.v:730-731 and 749-750 therefore return None. A clean-room simulation of the recursion (exhaustive at scaled word sizes 5/6/7 plus the exact closed form at W=64) confirm

## Supporting evidence

At PIN-R4-libshrincs-full commit 8d3798fe60f03e12ad71669e55e1e993d7737029, proof/spec.v:511-534 defines fxmss_node_at; the decisive guard is line 523. Set tree_balanced=true and tree_depth=65. Starting at node_height=255,node_index=0, follow the right child 64 times: depth=64,height=191,index=2^64-1. The leaf test at 517 is false, the recursion test at 520-521 is true, lchild_index=2^65-2, and (lchild_index+1)<2^64 is false, so line 532 returns None. Lines 525-531 propagate this None to the root. Calls at proof/spec.v:730734 (shrincs_keygen) and 749-753 (shrincs_sf_keygen) consequently return None. The same guard rejects every balanced depth above 64.
