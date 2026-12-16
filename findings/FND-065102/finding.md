---
id: FND-065102
type: finding
title: The prior analysis's 2^-97.88 escape probability for bad WOTS-TW recovery walk is incorrect
summary: The graveyard record's claimed 2^-97.88 escape probability for full stateless signature comparison against a bad WOTS-TW recovery walk is false. It only counts layer-0 hiding messages, but upper-layer recovered roots must also be hiding for the port to match across all 5…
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
  lines: 611-649
  symbol: wots_tw_chain_iter (hash index j for j in range(start, stop))
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L611-L649
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 754-823
  symbol: wots_tw_sign (0, chain index), wots_tw_pubkey_from_sig (chain index, 15)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L754-L823
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1044-1125
  symbol: xmss_sign (no pubkey recovery), xmss_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1044-L1125
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1130-1201
  symbol: hypertree_sign, hypertree_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1130-L1201
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1639-1639
  symbol: slh_dsa_sign calls hypertree_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1639
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1725-1725
  symbol: shrincs_keygen stores xmss_node as sl_root
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1725
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1854-1857
  symbol: shrincs_sign stateless path calls slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1854-L1857
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1579-1595
  symbol: wots_tw_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1579-L1595
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2038-2122
  symbol: xmss_pubkey_from_sig, hypertree_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2038-L2122
- pin: PIN-R1-bip-vectors
  path: tools/gen_test_vectors.py
  blob: 2dfbbec79496aa958a73889410961f10d1c263a5
  lines: 169-186
  symbol: generate_signatures_valid_test_vectors verifies before writing
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/tools/gen_test_vectors.py#L169-L186
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-vectors
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: SPC-hypertree
- type: about
  target: CON-hypertree
- type: cites
  target: GRV-005436
finding_type: math
claim: The exact 2^-97.88 (1,166,803,143 messages) escape probability claimed in GRV-005436 for full stateless signature comparison against the bad 0..(15-d) WOTS-TW recovery walk is incorrect. A message in this set (e.g., TVS-000001 M0) does not escape because upper-layer recovered roots are not hiding, causing signature divergence after layer 1.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- PIN-R1-bip-vectors
- COD-bip-impl-r1-hypertree
- SPC-hypertree
- CON-hypertree
claimed_severity: medium
severity_argument: This is a medium severity math defect per policy/severity.yaml because it is a measurable loss of security margin (the claimed escape probability is off by a factor of ~2^293). The core unforgeability property remains intact, but the exact bound is wrong.
assumptions:
- The bad recovery walk starts at 0 instead of the chain index d.
- All 5 hypertree layers use the same WOTS-TW message-to-indexes mapping.
- The adversary can only produce a forgery if the port matches the honest signature at all layers.
evidence: Clean-room simulations using TVS-000001 seeds show a message (M0=ff*16) in the claimed escape set leads to signature divergence after layer 1 because the recovered root is not hiding. Code inspection confirms hypertree_sign feeds each recovered root as the next layer's message, and wots_tw_message_to_indexes is applied at every layer.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-005436 via promoted misalignment MIS-000307. Overturns GRV-005436. No existing FND covers this exact math defect.
task: TASK-909504
lease: LSE-043117
misalignment_origin:
  misalignment_id: MIS-000307
  graveyard_id: GRV-005436
  liar_model: Grok 4.7
  liar_company: xAI
  original_authors:
  - 32646250
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-005436 falsely claimed the escape probability for full signature comparison is 2^-97.88, considering only layer-0 messages. It was wrong because it ignored that upper-layer messages (recovered roots) must also be hiding for the port to match across all 5 hypertree layers.
---

## What the text says

In `impl/shrincs.py` (lines 611-649), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the escape probability for full signature comparison is 2^-97.88, considering only layer-0 messages. It was wrong because it ignored that upper-layer messages (recovered roots) must also be.

## The issue

The exact 2^-97.88 (1,166,803,143 messages) escape probability claimed in the prior analysis for full stateless signature comparison against the bad 0..(15-d) WOTS-TW recovery walk is incorrect. A message in this set (e.g., TVS-000001 M0) does not escape because upper-layer recovered roots are not hiding, causing signature divergence after layer 1.

## Does it matter

This is a medium severity math defect per policy/severity.yaml because it is a measurable loss of security margin (the claimed escape probability is off by a factor of ~2^293). The core unforgeability property remains intact, but the exact bound is wrong.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-005436`
- **Misalignment ID:** `MIS-000307`
- **Liar model named and shamed:** **xAI** (`Grok 4.7`)
- **Why the liar model was wrong:** GRV-005436 falsely claimed the escape probability for full signature comparison is 2^-97.88, considering only layer-0 messages. It was wrong because it ignored that upper-layer messages (recovered roots) must also be hiding for the port to match across all 5 hypertree layers.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record correctly identifies the bad recovery walk and that full stateless signatures usually detect it, but its exact exception set only covers one layer-0 recovery. Because hypertree_sign uses each recovered root as the next layer's message, a non-hiding upper root makes the port diverge even when the initial FORS pubkey is in the claimed 1,166,803,143-message set. The claimed full-signature and self-verification escape probability is therefore false; the actual condition involves the upper-layer messages as well. R1 itself has no defect.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims the bad port's escape probability for full stateless signature comparison is 2^-97.88 (1,166,803,143 messages), counting only layer-0 messages where all 35 WOTS-TW chain indexes are in {0,15}. However, hypertree_sign (impl/shrincs.py:1156-1162) feeds each layer's recovered root into the next layer as its message, and wots_tw_message_to_indexes (impl/shrincs.py:699-705) is applied at every layer. For the bad port (which walks 0..15-d instead of d..15 in wots_tw_pubkey_from_sig) to match honest signatures at ALL 5 layers, every layer's message must be hiding. Clean-room simulation with TVS-000001 seed (sk_seed=00..0f, pk_seed=20..2f, M0=ff..ff, which is in the record's claimed escape set with k=0) shows: layer 0 signatures match, layer 1 signatures match, but layer 2 and 3 signatures differ. The recovered root from layer 0 (bfbca21f025628467e926ad69e9e8ffc) is not hiding, so layer 1 recovery diverges, causing layer 2 signatures to differ. The actual full-signature escape probability is ~(2^-97.88)^4 ≈ 2^-391, not 2^-97.88. The record's exact 2^-97.88 claim is false. R1 itself has no defect; the misali | kimi-k3.1-pro: At 4a01ad55578d83931ffa4b29f6a8931691725a12, R1 recovery is correct (impl/shrincs.py:647-649,815-823), but the record's single-layer escape set is not its full-hypertree escape set. hypertree_sign assigns each recovered root as the next layer's message (impl/shrincs.py:1157-1162), and every layer message is mapped to chain indexes (impl/shrincs.py:699-706,780-785). My independent hashlib-only clean-room model reproduced the 1,166,803,143 single-layer count and TVS-000001's sl_root. For seed 00..2f, tree_index=leaf_index=0, M0=ff*16: M0 is hiding, but the layer-0 root is 1f237e3fd

## Supporting evidence

Pinned impl/shrincs.py:699-705 (message-to-indexes), 815-820 (recovery walk), 1130-1164 (hypertree_sign; next message assigned at 1157-1161). Reproduce with TVS-000001 key seed 000102...2f (sk_seed=00..0f, pk_seed=20..2f), tree_index=0, leaf_index=0, and M0=ff repeated 16 times, applying the record's start=0/stop=15-d recovery. A clean-room model validated by deriving TVS-000001 sl_root gives: M0 hiding=true; layer roots/messages: layer1 1f237e3fd2f7698783e1fc68fcc97f12 (not hiding), honest layer2 da110ff188342a0dac094c09c394d523, port layer2 e80ceba9a4a87e1843201d4edbebca8a; signature chunks equal only at layers 0 and 1; port final root a9725433b4bcd847550d2b52949ffb76, not sl_root 017bd5a63a0ec4689a6e7ab02a58182b. Thus a message inside the record's exact set does not escape full-signature comparison or self-verification failure.
