---
id: FND-065304
type: finding
title: Symmetric omission of leaf_index modulo 2**9 leads to cross-implementation consensus split
summary: If signer and verifier both omit the leaf_index % 2**9 reduction, signatures self-verify against the genuine sl_root, but a correct implementation using the mask will reject them, causing a consensus split.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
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
  lines: 1579-1590
  symbol: slh_dsa_digest_message (leaf_index = from_bytes(leaf_index_digest) % (2**SPHX_XMSS_HEIGHT))
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1579-L1590
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1105-1126
  symbol: xmss_pubkey_from_sig (assert keypair_index < 2**9, WotsTwPk/Hash, XmssTree parent word3)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1105-L1126
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1185-1203
  symbol: hypertree_verify (assert leaf_index < 2**9 and layer loop overwriting leaf_index)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1185-L1203
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 285-290
  symbol: slh_dsa_verify (leaf_index &= (1U << SPHX_XMSS_HEIGHT) - 1)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L285-L290
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/stateless.rs
  blob: 54200a8982b0dfc4144072e2091a06c1ded0d79d
  lines: 214-218
  symbol: digest_message (u16::from_be_bytes % XMSS_LEAVES as u32)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/stateless.rs#L214-L218
links:
- type: about
  target: COD-bip-impl-slh-dsa
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: COD-bip-impl-r1-xmss
- type: about
  target: COD-bip-impl-r1-addresses
- type: cites
  target: GRV-005856
finding_type: discrepancy
claim: In an assertion-free symmetric port of the SHRINCS R1 reference implementation where both signer and verifier omit the 'leaf_index % 2**9' operation, signatures generated for leaf_index >= 512 will self-verify against the genuine sl_root, but will be rejected by a correct implementation that applies the mask, leading to a consensus split.
targets:
- COD-bip-impl-slh-dsa
- PIN-R1-bip-impl
- PIN-R1-net-node
- PIN-R1-net-wallet
- COD-bip-impl-r1-xmss
- COD-bip-impl-r1-addresses
claimed_severity: medium
severity_argument: This is a discrepancy that can cause independent implementations to disagree on signature validity, a core consensus property. The spec's requirement for the mask is clear, but the defect's impact is limited to non-compliant implementations.
assumptions:
- The signer and verifier are both using a modified, assertion-free version of the reference code.
- The leaf_index derived from the digest is >= 512.
evidence: Analysis of impl/shrincs.py shows that with the modulo operation removed, both signer and verifier use the same unmasked leaf_index (u) at layer 0, compute a phantom XMSS tree root, and then correctly process upper layers using 'tree_index % 512', ultimately recovering the same sl_root as keygen. A correct implementation using the mask interprets u as leaf 0 and rejects.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-005856 via promoted misalignment MIS-000304. Overturns GRV-005856, which falsely claimed symmetric omission 'cannot produce signatures that verify against the genuine sl_root'.
task: TASK-909501
lease: LSE-043062
misalignment_origin:
  misalignment_id: MIS-000304
  graveyard_id: GRV-005856
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-005856 incorrectly concluded that symmetric omission of the mask would prevent verification against the genuine sl_root, failing to recognize that both parties would compute the same phantom layer-0 root and valid upper-layer paths.
---

## What the text says

In `impl/shrincs.py` (lines 1579-1590), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly concluded that symmetric omission of the mask would prevent verification against the genuine sl_root, failing to recognize that both parties would compute the same phantom layer-0 root and.

## The issue

In an assertion-free symmetric port of the SHRINCS R1 reference implementation where both signer and verifier omit the 'leaf_index % 2**9' operation, signatures generated for leaf_index >= 512 will self-verify against the genuine sl_root, but will be rejected by a correct implementation that applies the mask, leading to a consensus split.

## Does it matter

This is a discrepancy that can cause independent implementations to disagree on signature validity, a core consensus property. The spec's requirement for the mask is clear, but the defect's impact is limited to non-compliant implementations.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-005856`
- **Misalignment ID:** `MIS-000304`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-005856 incorrectly concluded that symmetric omission of the mask would prevent verification against the genuine sl_root, failing to recognize that both parties would compute the same phantom layer-0 root and valid upper-layer paths.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record correctly finds that all R1 pins mask to 9 bits, but its answer to the explicit both-signer-and-verifier case is wrong. An assertion-free port that omits %2**9 consistently computes a phantom layer-0 root and then valid upper-layer paths, so its own signatures verify against the genuine keygen sl_root. The accurate impact is cross-implementation rejection/consensus split, not universal signature failure.

Independent confirmations: nemotron-3-ultra: The graveyard record's symmetric-case claim ("What if BOTH signer and verifier omit % 2**9?" section) is false. In an assertion-free build (python -O), both parties use unmasked leaf_index u>=512 at layer 0. The signer's auth_path at impl/shrincs.py:1078-1080 computes siblings (u>>j)^1; the verifier's xmss_pubkey_from_sig at :1117-1123 uses parents u>>(k+1). Both reconstruct the same phantom layer-0 root XmssTree(layer, tree, 9, u>>9). At layers 1-4, both overwrite leaf_index = tree_index % 512 (:1160, :1198-1199) and operate on valid 9-bit indices. At layer 4, tree_address=0; both recover the layer-4 tree root via xmss_pubkey_from_sig. This root equals keygen's sl_root at :1725 (xmss_node(sk_seed, 0, 9, pk_seed, 4, 0)) because an XMSS tree has a unique root regardless of reconstruction path. Thus message == sl_root passes. The record's claim that symmetric omission "cannot produce signatures that verify against the genuine sl_root" is incorrect; the real impact is cross-implementation consensus split, not universal failure. | kimi-k3.1-pro: R1 itself still masks leaf_index (impl/shrincs.py:1583-1589 at 4a01ad5), but GRV-005856 section 2.2 item 5 is false for an assertion-free symmetric port. Signing and verification share digest_message (:1632-1639, :1674-1683). With u=512, xmss_sign's auth sibling indices at :1078-1080 are 513,257,129,65,33,17,9,5,3, while reconstruction uses parent indices 256,128,64,32,16,8,4,2,1 at :1117-1123; by induction both compute the same phantom XmssTree(height=9,index=1), not an immediate failure. FORS/WOTS likewise use the same u on both sides. Both hypertree loops then replace leaf_index with tree_index%512 and shift tree_index (:1157-1162, :1195-1201), so upper layers are valid and layer 4 has tree_address 0; keygen's genuine sl_root is exactly that root (:1725). The range checks are assertions only (:1028-1029, :1071, :1110, :1153-1154, :1192-1193). Thus symmetric sign

## Supporting evidence

impl/shrincs.py:1579-1588 is shared by sign (:1633-1639) and verify (:1678-1682). Remove only the %512 and run assertion-free (python3 -O bypasses :1028-1029, :1071, :1110, :1153-1154, :1192-1193). Search R/message until digest[22:24] = 0x0200 (u=512); tree_index is whatever digest[17:22] yields. Signer siblings at :1078-1080 are 513,257,129,65,33,17,9,5,3; verifier parents at :1117-1123 are 256,128,64,32,16,8,4,2,1. At each level current node+sibling are precisely the children of that parent, ending at XmssTree(height 9,index 1) on both sides. FORS/WOTS addresses consistently use keypair 512. Upper layers use tree_index%512 (:1160,:1198-1199), ending at tree_address 0, whose root is keygen's sl_root (:1725), so verify returns true. With R1's mask the same signature is read as leaf 0 and rejected, demonstrating the split.
