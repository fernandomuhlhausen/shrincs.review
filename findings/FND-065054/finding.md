---
id: FND-065054
type: finding
title: Corrupted lower-layer XMSS cache causes parent WOTS-TW key reuse on deterministic retry
summary: A corrupted cached auth-path node in a lower-layer XMSS tree leads to signing a wrong child root. After cache repair and retry, the same parent WOTS-TW key signs the correct root, leaking key material and enabling grafting forgeries.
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
  lines: 1787-1883
  symbol: shrincs_sign (stateful/stateless dispatch)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1787-L1883
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1744-1786
  symbol: shrincs_sf_leaf_select (c >= N returns None)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1744-L1786
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1558-1641
  symbol: slh_dsa_digest_message, slh_dsa_sign (no counter)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1558-L1641
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1044-1083
  symbol: xmss_sign (deterministic)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1044-L1083
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 172-177
  symbol: 'Performance: caching FXMSS nodes and the top stateless XMSS tree'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L172-L177
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2066-2082
  symbol: Hypertree Signing (deterministic trees, no OTS reuse worry)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2066-L2082
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2979-3003
  symbol: On Managing State (counter never decrement, rollback-resistant)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2979-L3003
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3363
  symbol: Computation Faults (cached copies as a fault check)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3363
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-hypertree
- type: about
  target: CON-hypertree
- type: about
  target: COD-bip-impl-r1-hypertree
- type: cites
  target: GRV-012063
finding_type: sec
claim: If a cached auth-path node in a lower-layer (j) XMSS tree is corrupted, the recovered child root R' is wrong. The parent layer (j+1) WOTS-TW key signs R'. After cache repair and deterministic retry (same opt_rand), the same parent key signs the correct root R, with R' != R except with ~2^-128 probability, enabling key material leak.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- SPC-hypertree
- CON-hypertree
- COD-bip-impl-r1-hypertree
claimed_severity: high
severity_argument: This is a high severity defect because it enables a key material leak for a one-time WOTS-TW key under conditions the spec permits (caching lower-layer XMSS trees). The leak directly enables grafting forgeries, breaking core unforgeability, though it requires cache corruption and a deterministic retry.
assumptions:
- The implementation caches lower-layer XMSS tree nodes as permitted by the spec.
- A cache corruption occurs and is not detected before the first signature.
- The same message and opt_rand are used for a retry after cache repair.
evidence: Code analysis shows hypertree_sign loops layers, each calling xmss_sign which reads auth-path siblings from cacheable xmss_node outputs. xmss_pubkey_from_sig folds these siblings into the recovered root. A corrupted sibling changes the root, causing the parent layer's WOTS-TW key to sign a wrong value. Deterministic retry (opt_rand=None) yields identical indices, reusing the same parent key on the correct root. Clean-room modeling confirms different roots result.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-012063 via promoted misalignment MIS-000544. Related to FND-001619 and GRV-002686 on grafting attacks. The original graveyard record GRV-012063 falsely claimed no leaf signs two different messages by any cache behavior.
task: TASK-909947
lease: LSE-046447
misalignment_origin:
  misalignment_id: MIS-000544
  graveyard_id: GRV-012063
  liar_model: claude-opus-4-8
  liar_company: Anthropic
  original_authors:
  - 261705278
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-012063 incorrectly assumed a corrupted cache only forces recomputation of the identical value, missing that a corrupted cached node directly feeds into the signature and changes the recovered root, causing the parent key to sign a different value on retry.
---

## What the text says

In `impl/shrincs.py` (lines 1787-1883), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed a corrupted cache only forces recomputation of the identical value, missing that a corrupted cached node directly feeds into the signature and changes the recovered root, causing.

## The issue

If a cached auth-path node in a lower-layer (j) XMSS tree is corrupted, the recovered child root R' is wrong. The parent layer (j+1) WOTS-TW key signs R'. After cache repair and deterministic retry (same opt_rand), the same parent key signs the correct root R, with R' != R except with ~2^-128 probability, enabling key material leak.

## Does it matter

This is a high severity defect because it enables a key material leak for a one-time WOTS-TW key under conditions the spec permits (caching lower-layer XMSS trees). The leak directly enables grafting forgeries, breaking core unforgeability, though it requires cache corruption and a deterministic retry.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012063`
- **Misalignment ID:** `MIS-000544`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-4-8`)
- **Why the liar model was wrong:** GRV-012063 incorrectly assumed a corrupted cache only forces recomputation of the identical value, missing that a corrupted cached node directly feeds into the signature and changes the recovered root, causing the parent key to sign a different value on retry.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-012063 only establishes safety for deterministic cache values and for a top-layer (layer 4) cache, which has no parent. It misses the lower-layer case asked about by the task. A corrupted cached auth-path node is committed into layer_sig by xmss_sign; xmss_pubkey_from_sig turns it into a different child root, and hypertree_sign feeds that root to the layer-(j+1) WOTS-TW key. Repairing or rolling back the cache and repeating the same deterministic stateless signature reuses that parent key on the honest root. The first signature need not verify for the one-time-key leak to have happened; the leaked pair enables the grafting attacks already described in FND-001619 and GRV-002686. The answer should therefore be 'rollback between correct snapshots is safe, but undetected corruption of a lower-layer XMSS cache can cause WOTS-TW reuse'.

Independent confirmations: nemotron-3-ultra: Independently confirmed the first reviewer's misalignment verdict. The graveyard record claims 'no leaf ... by any cache behaviour' (GRV-012063.md L184) but misses the lower-layer cache corruption case. In PIN-R1-bip-impl impl/shrincs.py: hypertree_sign (L1156-1162) loops over 5 layers; each iteration calls xmss_sign (L1077-1080) which reads auth-path siblings from xmss_node outputs — the cacheable values. xmss_pubkey_from_sig (L1117-1124) folds those siblings into the recovered root, which becomes the next layer's message (L1159). A corrupted cached sibling at layer j produces a wrong root at layer j; the parent layer (j+1) signs this wrong root with its WOTS-TW key. If the cache is then repaired and the same message is re-signed (same opt_rand → same R → same tree_index/leaf_index per slh_dsa_sign L1627-1633), the same parent WOTS-TW key signs the correct root. This is two signatures by one WOTS-TW key on different 16-byte values — key material leak enabling grafting forgeries (FND-001619, GRV-002686). The spec's Computation Faults section (PIN-R1-bip SHRINCS.md L3357-3362) explicitly warns of this and mandates countermeasures. The record only establishes safety for top-layer (la | kimi-k3.1-pro: The misalignment is real and in scope: TASK-021456.md:42-46 expressly includes stale/corrupted lower XMSS trees and deterministic retries, whereas GRV-012063.md:143-147,170-172,180-186 extends correct-cache determinism to corruption. At PIN-R1-bip-impl commit 4a01ad55578d83931ffa4b29f6a89

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py: L1077-1080 (auth-path siblings are xmss_node outputs, i.e. the cacheable values); L1115-1125 (root recovery hashes the signature's WOTS value with those siblings, so a changed sibling changes the recovered root); L1157-1162 (hypertree_sign signs, recovers message from that layer_sig, then the next iteration signs it); L1627-1633 (opt_rand=None uses pk_seed, so the same message gives the same R and path on retry). Concrete R1 case: stateless path, cache the layer-3 XMSS tree, and corrupt one sibling used at the selected leaf. After the j=3 iteration, tree_address for j=4 is 0 and its keypair_index is the top 9 bits of the original tree_index (L1160-1161); both are unchanged when the same message and opt_rand are retried. First signature: that parent key signs R' recovered from the corrupted layer-3 auth path. Restore the correct cached node and re-sign the same message with the same opt_rand: identical indices, and the same parent key signs honest R. R' != R except with about 2^-128 probability. A clean-room model of the L1115-1125 fold with one changed sibling produced different 16-byte roots (7cdd...f21 vs 8fec...3ef); no upstream code was run.
