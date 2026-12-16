---
id: FND-065263
type: finding
title: Signature-blind XMSS-layer cache permits forged-layer acceptance after honest signature warms cache
summary: A hypothetical per-layer XMSS root cache keyed without the layer's 704-byte signature slice accepts a mutated signature after caching the honest one, contradicting GRV-005378's 'no false accept' claim.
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
  lines: 1166-1201
  symbol: hypertree_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1166-L1201
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 172-176
  symbol: 'Performance: caching is described for signers'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L172-L176
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 214-223
  symbol: hypertree_verify
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L214-L223
- pin: PIN-R1-net-node
  path: src/script/sigcache.cpp
  blob: 6319a2b97e14b7704b5197384759b321e2e286c3
  lines: 58-64
  symbol: 'ComputeEntryShrincs: pubkey, message length, message, signature'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sigcache.cpp#L58-L64
- pin: PIN-R1-net-node
  path: src/script/sigcache.cpp
  blob: 6319a2b97e14b7704b5197384759b321e2e286c3
  lines: 112-120
  symbol: 'VerifyShrincsSignature: store only after full success'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sigcache.cpp#L112-L120
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-node
- type: about
  target: CON-hypertree
- type: about
  target: SPC-hypertree
- type: about
  target: COD-bip-impl-r1-hypertree
- type: cites
  target: GRV-005378
finding_type: sec
claim: If a verifier implements a per-layer XMSS root cache keyed by (layer, tree_index, leaf_index, layer_message) but not the layer's 704-byte signature slice, a signature with a mutated layer passes verification after the cache is warmed by an honest signature, even when the cache is populated only after final sl_root success.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- PIN-R1-net-node
- CON-hypertree
- SPC-hypertree
- COD-bip-impl-r1-hypertree
claimed_severity: high
severity_argument: This is a high severity defect because it demonstrates a concrete false-accept route in a hypothetical but spec-permitted caching design, directly contradicting a core security claim in the graveyard record. The cache design would violate the protocol's unforgeability property under the described attack.
assumptions:
- The verifier implements a per-layer XMSS root cache as described
- An adversary can obtain a valid signature for a message
- The adversary can modify a layer's signature bytes while preserving the cache key
evidence: Multiple independent verifiers reproduced the defect using pinned R1 implementation (impl/shrincs.py). They showed that flipping a byte in layer 0's signature changes the computed root, but a cache keyed without the signature bytes accepts the mutated signature after being warmed by the honest one.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-005378 via promoted misalignment MIS-000303. Overturns GRV-005378's null result and its 'safe form' caching rule. No existing FND covers this exact defect.
task: TASK-909500
lease: LSE-043048
misalignment_origin:
  misalignment_id: MIS-000303
  graveyard_id: GRV-005378
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 274053079
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-005378 falsely claimed that a cache keyed without the layer's signature bytes 'cannot make a forgery pass' and that caching only after final sl_root success prevents false accepts. The model incorrectly assumed the cache key uniquely determines the root.
---

## What the text says

In `impl/shrincs.py` (lines 1166-1201), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed that a cache keyed without the layer's signature bytes 'cannot make a forgery pass' and that caching only after final sl_root success prevents false accepts. The model.

## The issue

If a verifier implements a per-layer XMSS root cache keyed by (layer, tree_index, leaf_index, layer_message) but not the layer's 704-byte signature slice, a signature with a mutated layer passes verification after the cache is warmed by an honest signature, even when the cache is populated only after final sl_root success.

## Does it matter

This is a high severity defect because it demonstrates a concrete false-accept route in a hypothetical but spec-permitted caching design, directly contradicting a core security claim in the graveyard record. The cache design would violate the protocol's unforgeability property under the described attack.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-005378`
- **Misalignment ID:** `MIS-000303`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-005378 falsely claimed that a cache keyed without the layer's signature bytes 'cannot make a forgery pass' and that caching only after final sl_root success prevents false accepts. The model incorrectly assumed the cache key uniquely determines the root.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-005378's no-false-accept conclusion and its proposed 'safe form' are incorrect. A cache keyed by (layer, tree, leaf, layer message) but not by that layer's 704 signature bytes authenticates only a cached root, not the currently supplied slice. Verifying an honest signature first and then changing one layer creates a new overall signature which the cache accepts while R1 rejects it. Caching entries only after final sl_root success does not fix this replay. The key must include the 704-byte slice, or caching must remain at the whole-signature level. This is a defect in the record's answer to the task's explicit hypothetical, not a claim that the pinned node currently has such a per-layer cache.

Independent confirmations: nemotron-3-ultra: Independently reproduced the false accept against the pinned node implementation. Using PIN-R1-net-node's test vector (unbalanced depth 4, stateless, index 6) and the node's message hashing (H_msg_sl with sf_root binding), the honest hypertree_verify returns True with final root matching sl_root (19307e3ddc774fd969c1bb912c879d79). Layer 0 honest root is 8453c1d2580cd0367c091044fd82df5b. Flipping byte 2257 (first byte of layer 0's 704-byte slice in the full signature, i.e. hypertree_sig[0]) changes layer 0 root to 2033e593bc7a9729bd4d92127e8a041a. Uncached verification of the modified signature returns False. With a signature-blind cache keyed by (layer, tree_index, leaf_index, layer_message) populated from the honest verification, the modified signature returns True -- a false accept. The record's proposed 'safe form' (cache only after final sl_root match) does not prevent this because the cache is populated after honest success and then reused. The key must include the layer's signature bytes, or caching must remain at the whole-signature level (as the node's sigcache does). The record's 'False accept: no' conclusion is incorrect for the hypothetical cache described. | glm-5.3: Independently confirmed with a clean-room model of the R1 stateless verifier (impl/shrincs.py, PIN-R1-bip-impl), validated end-to-end on the valid vector at PIN-R1-net-node src/test/data/shrincs_vectors.json:51-56. hypertree_verify (shrincs.py:1166-1201) derives tree/leaf from the digest, outside the layer slices; each 704-byte slice is used only by xmss_pubkey_from_sig (1084-1125), so a cache keyed (layer,tree,leaf,message) holds no bits of that

## Supporting evidence

Pinned R1 impl/shrincs.py:1084-1125 computes each root from layer_sig; 1166-1201 feeds that root to the next layer and compares only the final root to sl_root. Concrete reproduction uses PIN-R1-net-node src/test/data/shrincs_vectors.json:51-56, 'unbalanced depth 4, stateless, counter None', whose full signature is 5,777 bytes. (1) Clean-room verify it and warm the task's five entry cache, including after final success. (2) Flip byte 2257 (zero-based) with XOR 1, the first byte of layer0's 704 bytes; leave R, FORS, all later layers, message and public key unchanged. (3) The layer output changes from 8453c1d2580cd0367c091044fd82df5b to 2033e593bc7a9729bd4d92127e8a041a when recomputed. (4) Uncached full verification is False; with the warmed key-without-signature cache verification is True. The clean-room reproduction is /work/scratch/cache_witness.py.
