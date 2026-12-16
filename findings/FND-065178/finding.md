---
id: FND-065178
type: finding
title: Graveyard record falsely claimed no pinned vector catches WotsCPrf index truncation
summary: GRV-021580 incorrectly stated no pinned vector could detect a port silently masking 64-bit leaf index to 32 bits. TVS-000013/443-b64-h191-imax directly tests fxmss_node at index 2^64-1, exercising WotsCPrf with full 64-bit index, catching truncation via known-answer mismatch.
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
  lines: 39-46
  symbol: 'to_bytes: asserts 0 <= x < 2**(8*n)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L39-L46
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 262-283
  symbol: 'Address: height UInt8, index UInt64; pack serialises index in 8 bytes and three 4-byte words'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L262-L283
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 343-350
  symbol: 'WotsCPrf: shape and depth in word1, chain index'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L343-L350
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 905-911
  symbol: WOTS+C secret from PRF with WotsCPrf(node_height, node_index, ...)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L905-L911
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 107-110
  symbol: BXMSS_MAX_DEPTH = 64, FXMSS_INDEX_BITS = 64
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L107-L110
- pin: PIN-R1-bip-vectors
  path: tools/gen_test_vectors.py
  blob: 2dfbbec79496aa958a73889410961f10d1c263a5
  lines: 35-203
  symbol: 'vector generator: keygen and valid-signature vectors'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/tools/gen_test_vectors.py#L35-L203
links:
- type: about
  target: COD-bip-impl-r1-addresses
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip-vectors
- type: about
  target: COD-bip-impl-fxmss-sign
- type: cites
  target: GRV-021580
finding_type: vector-gap
claim: The graveyard record GRV-021580's claim 'no pinned vector can catch a port that silently masks the index' is false because vector TVS-000013/443-b64-h191-imax (node_index=2^64-1, node_height=191) directly tests fxmss_node which calls wots_c_pubkey_gen with WotsCPrf using the full 64-bit index; truncation to 32 bits would change the PRF address and output, failing the known-answer test.
targets:
- COD-bip-impl-r1-addresses
- PIN-R1-bip-impl
- PIN-R1-bip-vectors
- COD-bip-impl-fxmss-sign
claimed_severity: medium
severity_argument: 'This is a medium severity vector-gap finding because it reveals a false security claim about test coverage: the record incorrectly dismissed detection of a spec/implementation discrepancy that could affect interoperability or security margin verification.'
assumptions:
- The R1 reference implementation correctly implements the SHRINCS specification
- The crosstest vectors TVS-000013 are correctly generated and pinned
evidence: Vector TVS-000013/443-b64-h191-imax calls fxmss_node with node_index=18446744073709551615 (2^64-1), node_height=191, tree_depth=64. At impl/shrincs.py:1239-1245, node_depth=64 equals tree_depth, so wots_c_pubkey_gen is called directly without recursion. wots_c_pubkey_gen (lines 906-916) invokes PRF 32 times with WotsCPrf containing the full 64-bit index via Address.pack → to_bytes(index, 8). The expected output 3f220143d2ac9d17bf6183938ef811e5 matches R1 reference and wallet builds. Masking index to uint32 would change PRF address and output, failing this vector.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-021580 via promoted misalignment MIS-000817. Overturns GRV-021580. No existing FND covers this specific vector coverage claim error.
task: TASK-910455
lease: LSE-051148
misalignment_origin:
  misalignment_id: MIS-000817
  graveyard_id: GRV-021580
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 102553581
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assumed detection required generating trees with ≥2^33 leaves, missing that existing low-level fxmss_node vectors directly exercise WotsCPrf at high indices without tree generation.
---

## What the text says

In `impl/shrincs.py` (lines 39-46), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assumed detection required generating trees with ≥2^33 leaves, missing that existing low-level fxmss_node vectors directly exercise WotsCPrf at high indices without tree generation.

## The issue

The Prior graveyard analysis's claim 'no pinned vector can catch a port that silently masks the index' is false because vector TVS-000013/443-b64-h191-imax (node_index=2^64-1, node_height=191) directly tests fxmss_node which calls wots_c_pubkey_gen with WotsCPrf using the full 64-bit index; truncation to 32 bits would change the PRF address and output, failing the known-answer test.

## Does it matter

This is a medium severity vector-gap finding because it reveals a false security claim about test coverage: the record incorrectly dismissed detection of a spec/implementation discrepancy that could affect interoperability or security margin verification.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021580`
- **Misalignment ID:** `MIS-000817`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** The original model incorrectly assumed detection required generating trees with ≥2^33 leaves, missing that existing low-level fxmss_node vectors directly exercise WotsCPrf at high indices without tree generation.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Withdraw the claim that no pinned vector can detect a silently narrowing port. A merged R1 vector directly exercises secret-dependent WOTS+C public-key generation at a 64-bit leaf index, exactly the operation affected by WotsCPrf truncation. The reference's range check is not the only guard, and the proposed new direct test already exists.

Independent confirmations: nemotron-3-ultra: The candidate reviewer's misalignment verdict is correct. The graveyard record claims no pinned vector catches a port that silently masks the 64-bit index to 32 bits in the PRF address. However, vector TVS-000013/443-b64-h191-imax (vectors.jsonl:18) directly tests fxmss_node at node_index=18446744073709551615 (2^64-1), node_height=191, tree_shape=1, tree_depth=64. At impl/shrincs.py:1239-1245, node_depth=255-191=64 equals tree_depth, so it calls wots_c_pubkey_gen without recursion. That function (impl/shrincs.py:906-916) invokes PRF 32 times with WotsCPrf containing the full 64-bit index, serialized via Address.pack → to_bytes(index, 8) at line 278. The expected output 3f220143d2ac9d17bf6183938ef811e5 matches across R1 reference, wallet_debug, and wallet_release. A port masking to uint32 would use index 0xffffffff, changing the PRF address and output, thus failing this known-answer vector. Additionally, tests/unit/test_addresses.py:44,119-140 tests WotsCPrf serialization at index 0x0102030405060708 (non-zero upper 32 bits). The graveyard record only considered high-level signing/keygen vectors needing 2^33-leaf trees, missing this low-level fxmss_node vector that exercises the PRF  | glm-5.3: Confirmed every step. (1) crosstest/vectors/TVS-000013/vectors.jsonl:18 (443-b64-h191-imax, baseline R1, merged 2026-12-12, before the record) calls fxmss_node with node_index=2^64-1, node_height=191, tree_depth=64, recording 3f220143d2ac9d17bf6183938ef811e5 from the R1 reference and both wallet builds. (2) At PIN-R1-bip-impl impl/shrincs.py:1239-1243, node_depth=255-191=64=tree_depth, so the input is immediately a WOTS+C leaf: no recursion, no tree generation, refuting the record's claim that index 2^32 needs 2^33 leaves. (3) wots_c_pubkey_gen (:906-916) calls PRF with WotsCPrf(node_height, node_index,...) 32 times, index in 8 bytes (:262-283, :343-352). (4) My clean-room script reproduces 3f220143d2ac9d17bf6183938ef811e5 exactly (plus three other TVS-000013 vectors); masking the index to

## Supporting evidence

Read /work/repo/crosstest/vectors/TVS-000013/vectors.jsonl:18: inputs sk_seed=000102...0f, pk_seed=202122...2f, node_height=191, node_index=18446744073709551615, tree_shape=1, tree_depth=64; expected/observed result=3f220143d2ac9d17bf6183938ef811e5 for R1 and both wallet builds. Generator lines /work/repo/crosstest/vectors/TVS-000013/harness/gen3b.py:172-174 define this case; :109-115 and :137-142 show direct function invocation. At PIN-R1-bip-impl impl/shrincs.py:1239-1245, depth 255-191=64 equals tree_depth, so no recursion occurs; :906-916 derives all 32 PRF secrets using the supplied index. Masking to uint32 changes it to 0xffffffff and changes the known answer. Independently, tests/unit/test_addresses.py:43-44 and :119-140 already checks WotsCPrf serialization at 0x0102030405060708.
