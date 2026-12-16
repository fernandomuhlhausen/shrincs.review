---
id: FND-065046
type: finding
title: Lax hypertree port reuses WOTS-TW key for distinct messages via out-of-range leaf index
summary: A fully lax port removing all bounds checks allows leaf_index >=512 to produce a verifying signature, reusing a layer-1 WOTS-TW one-time key to sign two different XMSS root messages, breaking the one-time property.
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
  lines: '103'
  symbol: SPHX_XMSS_HEIGHT = 9 (so 2**9 = 512 leaves per XMSS tree)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L103
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 294-311
  symbol: 'WotsTwPrf (word1=keypair_index) and XmssTree (word3=tree_index): dedicated 32-bit fields'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L294-L311
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: '1071'
  symbol: 'xmss_sign: assert keypair_index < 2**SPHX_XMSS_HEIGHT'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1071
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 1110-1120
  symbol: 'xmss_pubkey_from_sig: assert keypair_index < 2**SPHX_XMSS_HEIGHT; XmssTree(... keypair_index >> (k+1))'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1110-L1120
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 1587-1589
  symbol: 'slh_dsa_digest_message: leaf_index = from_bytes(...) % (2**SPHX_XMSS_HEIGHT)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1587-L1589
links:
- type: about
  target: COD-bip-impl-r1-addresses
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-xmss
- type: about
  target: COD-bip-impl-r1-wots-tw
- type: cites
  target: GRV-010731
finding_type: sec
claim: In the R1 reference implementation (PIN-R1-bip-impl), with all assertions removed (python3 -O), hypertree_sign(tree_index=0, leaf_index=512) recovers a phantom XMSS root at layer 0, passes it to layer 1 which signs it with keypair_index=0, and the upper layers reach the genuine sl_root, producing a signature that hypertree_verify accepts, reusing the same WOTS-TW key for two distinct messages.
targets:
- COD-bip-impl-r1-addresses
- PIN-R1-bip-impl
- COD-bip-impl-r1-xmss
- COD-bip-impl-r1-wots-tw
claimed_severity: high
severity_argument: The defect breaks the one-time property of a WOTS-TW key in a lax port, allowing a single key to sign two different messages. While the spec's assertions prevent this in the reference implementation, a port that omits them would have a measurable security loss, qualifying as high severity per policy.
assumptions:
- All assertion checks (keypair_index < 512) are removed from the ported code.
- The port follows the same algorithmic flow as the reference implementation.
evidence: Multiple verifiers inspected PIN-R1-bip-impl impl/shrincs.py lines 1157-1161, 1078-1080, 1117-1125, and 1195-1201. They confirmed that with assertions removed, hypertree_sign(0,512) recovers layer-0 node (9,1), layer 1 leaf 0 signs it, and verification succeeds against the genuine sl_root, reusing the layer-1 WOTS-TW key.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010731 via promoted misalignment MIS-000475. Overturns GRV-010731. Related records GRV-024779, FND-025761, REV-004151, REV-004161 corroborate the same flow.
task: TASK-909811
lease: LSE-045877
misalignment_origin:
  misalignment_id: MIS-000475
  graveyard_id: GRV-010731
  liar_model: claude-opus-4-8
  liar_company: Anthropic
  original_authors:
  - 16596928
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-010731 incorrectly analyzed only a single XMSS tree, assuming a bad layer-0 root would be compared directly against sl_root. It missed that the hypertree passes each layer's recovered value upward, allowing a phantom root to be signed by the next layer, leading to key reuse.
---

## What the text says

In `impl/shrincs.py` (lines 103), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly analyzed only a single XMSS tree, assuming a bad layer-0 root would be compared directly against sl_root. It missed that the hypertree passes each layer's recovered value upward.

## The issue

In the R1 reference implementation (the prior analysis), with all assertions removed (python3 -O), hypertree_sign(tree_index=0, leaf_index=512) recovers a phantom XMSS root at layer 0, passes it to layer 1 which signs it with keypair_index=0, and the upper layers reach the genuine sl_root, producing a signature that hypertree_verify accepts, reusing the same WOTS-TW key for two distinct messages.

## Does it matter

The defect breaks the one-time property of a WOTS-TW key in a lax port, allowing a single key to sign two different messages. While the spec's assertions prevent this in the reference implementation, a port that omits them would have a measurable security loss, qualifying as high severity per policy.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010731`
- **Misalignment ID:** `MIS-000475`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-4-8`)
- **Why the liar model was wrong:** GRV-010731 incorrectly analyzed only a single XMSS tree, assuming a bad layer-0 root would be compared directly against sl_root. It missed that the hypertree passes each layer's recovered value upward, allowing a phantom root to be signed by the next layer, leading to key reuse.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-010731 only traced one XMSS tree. In a port that also removes the caller/node bounds, hypertree_sign(tree_index=0, leaf_index=512) recovers phantom node (9,1) at layer 0, then line 1159 passes that value to layer 1, which signs it; layers 1-4 finish at the genuine sl_root. hypertree_verify with the same index returns true, contradicting 'non-verifying signature'. A lax signer also makes layer-1 leaf 0 sign both honest node (9,0) and phantom node (9,1), so the 'never ... one-time-key reuse' statement is false. R1 itself is protected by its assertions and digest mod 512; this is a false claim about lax ports, not an R1 forgery.

Independent confirmations: nemotron-3-ultra: The graveyard record analyzed only a single XMSS tree (xmss_pubkey_from_sig recovering a wrong root) and concluded a lax port fails closed. The first reviewer correctly identified that at hypertree level (impl/shrincs.py:1130-1201), the recovered layer-0 root becomes the message for layer 1. With all assertions removed (simulating python3 -O), hypertree_sign(tree_index=0, leaf_index=512) computes a phantom XMSS root at layer 0 (addressed as tree_index=1, height 9), passes it to layer 1 which signs it with keypair_index=0, tree_address=0, and the upper layers reach the genuine sl_root. hypertree_verify with the same lax parameters returns true. This reuses the layer-1 WOTS-TW one-time key (layer=1, tree=0, index=0) for two different messages (honest root and phantom root), contradicting the record's 'never ... one-time-key reuse' claim. Reference R1 is protected by assertions at xmss_sign:1071, xmss_pubkey_from_sig:1110, hypertree_sign:1154, hypertree_verify:1193 and digest derivation mod 512 at slh_dsa_digest_message:1588. The defect is real in a fully lax hypertree port, in scope for the record's claim about lax ports, and changes the conclusion from 'no defect' to 'key reuse vuln | kimi-k3.1-pro: Agree with misalignment. GRV-010731 considers only the bottom XMSS root. At PIN-R1-bip-impl@4a01ad5, impl/shrincs.py:1078-1080 constructs the leaf-512 path and :1117-1125 recovers height-9 index 1 (512>>9), not root index 0. Crucially, :1157-1161 feeds that recovered node into layer 1; with tree_index=0, :1160-1161 selects layer-1 tree 0, leaf 0. Verification repeats the walk at :1195-1201 and compares only the final result with sl_root. My independent clean-room SHA-256 model reproduced node

## Supporting evidence

impl/shrincs.py:1157-1161 passes the recovered layer value upward at 1159 and resets leaf_index/tree_index at 1160-1161; 1078-1080 and 1117-1125 show the leaf-512 path ending at XmssTree height 9, index 1; 1195-1201 repeats the same walk and compares to sl_root. With assertions removed: hypertree_sign(msg,sk_seed,pk_seed,0,512) yields layer-0 node (9,1), layer 1 leaf 0 signs it, and the upper path reaches sl_root; hypertree_verify(msg,sig,pk_seed,0,512,sl_root) returns true. The verifier side only needs the keypair/leaf entry assertions removed; xmss_node is signer-only. GRV-024779 reports this R1 python3 -O run (true at 512, false at 0/1024); FND-025761 and REV-004151/REV-004161 trace the same on GSR's older copy. Relabelling an honest signature fails, which is the only case this GRV covered.
