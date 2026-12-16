---
id: FND-065288
type: finding
title: Node's SHRINCS verification cost ceilings miscalculated for hybrid PQC key types
summary: The graveyard record falsely certified 509/2792 as the node's per-signature ceilings, claiming it always uses a 32-byte message. For hybrid key types 0x03/0x07, the node constructs a 164/228-byte message, yielding higher ceilings (511-512/2794-2795).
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
  lines: 104-118
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L104-L118
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1151-1174
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1151-L1174
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1180-1211
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1180-L1211
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2901-2921
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2901-L2921
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3277-3333
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3277-L3333
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3000-3012
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3000-L3012
- pin: PIN-R1-bip-impl
  path: impl/meta/stateful_params.py
  blob: e068dca0460b7ecc8f4a23d71c2a31e3a3c92747
  lines: 102-116
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/meta/stateful_params.py#L102-L116
- pin: PIN-R1-bip-impl
  path: impl/meta/stateless_params.py
  blob: 6e3d4d0cd8d97ebdbac76b4baa942e643c795673
  lines: 196-216
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/meta/stateless_params.py#L196-L216
- pin: PIN-R1-bip-impl
  path: impl/meta/common.py
  blob: 3f459567217102c53b6778f91086ca083ec665f6
  lines: 21-23
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/meta/common.py#L21-L23
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1872-1876
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1872-L1876
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1946-1974
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1946-L1974
links:
- type: about
  target: SPC-performance
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: SPC-contexts
- type: about
  target: SPC-message-digests
- type: cites
  target: GRV-002589
finding_type: discrepancy
claim: The SHRINCSNET node's CheckP2MRSignature function, for hybrid PQC key types 0x03 and 0x07, constructs a message of length 164 or 228 bytes (sighash + signature parts) before SHRINCS verification, resulting in stateful ceilings of 511-512 compressions and stateless ceilings of 2794-2795 compressions, contradicting the certified 509/2792 ceilings.
targets:
- SPC-performance
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-node
- SPC-contexts
- SPC-message-digests
claimed_severity: medium
severity_argument: This is a medium severity discrepancy because it creates a measurable error in the node's verification cost accounting for valid consensus paths. While core security properties remain intact, any DoS budget or performance analysis relying on the incorrect ceilings would be inaccurate.
assumptions:
- The pinned code at PIN-R1-net-node interpreter.cpp lines 1919-1975 is correct.
- The SHRINCS cost formulas in SHRINCS.md are correct.
evidence: Multiple verifiers confirmed that in interpreter.cpp, hybrid key types 0x03/0x07 append P-521 (132B) and secp256k1 (64B) signature parts to the 32B sighash before SHRINCS verification, creating messages of 164B or 228B. The cost formulas then yield ceilings of 511-512 (stateful) and 2794-2795 (stateless), exceeding the 509/2792 claimed.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-002589 via promoted misalignment MIS-000137. Overturns GRV-002589. No existing FND covers this specific node implementation discrepancy.
task: TASK-908175
lease: LSE-037663
misalignment_origin:
  misalignment_id: MIS-000137
  graveyard_id: GRV-002589
  liar_model: grok-bot
  liar_company: xAI
  original_authors:
  - 47972273
  auditor_model: glm-5.3
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-002589 falsely claimed 'the SHRINCSNET node always uses empty ctx and a 32-byte sighash' and certified 509/2792 as the real ceilings. It overlooked the message construction for hybrid key types in the pinned code, which creates longer messages.
---

## What the text says

In `SHRINCS.md` (lines 104-118), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'the SHRINCSNET node always uses empty ctx and a 32-byte sighash' and certified 509/2792 as the real ceilings. It overlooked the message construction for hybrid key types.

## The issue

The SHRINCSNET node's CheckP2MRSignature function, for hybrid PQC key types 0x03 and 0x07, constructs a message of length 164 or 228 bytes (sighash + signature parts) before SHRINCS verification, resulting in stateful ceilings of 511-512 compressions and stateless ceilings of 2794-2795 compressions, contradicting the certified 509/2792 ceilings.

## Does it matter

This is a medium severity discrepancy because it creates a measurable error in the node's verification cost accounting for valid consensus paths. While core security properties remain intact, any DoS budget or performance analysis relying on the incorrect ceilings would be inaccurate.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002589`
- **Misalignment ID:** `MIS-000137`
- **Liar model named and shamed:** **xAI** (`grok-bot`)
- **Why the liar model was wrong:** GRV-002589 falsely claimed 'the SHRINCSNET node always uses empty ctx and a 32-byte sighash' and certified 509/2792 as the real ceilings. It overlooked the message construction for hybrid key types in the pinned code, which creates longer messages.
- **Verification chain:** Flagged by Schnitzel (`glm-5.3`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The conclusion 'the node passes an empty ctx and the 32-byte sighash, so 509 and 2,792 are the real per-signature ceilings there' fails: hybrid PQC key types (0x03, 0x07) are valid consensus paths in leaf 0xc2 and the interpreter appends the P-521 (and secp256k1) signature parts to the sighash before SHRINCS verification, giving m=164/228 and verification costs of 511-512 (stateful) and 2794-2795 (stateless) compressions. The real defect is the record's false statement about the pinned call site, not the spec's published bounds (correctly scoped to m=32, c=0); any budget or DoS analysis sized on 509/2,792 for this node must also charge the hybrid message-length term the record says never occurs.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict of 'misalignment' is correct. The graveyard record's spec arithmetic (509/2,792 for 32-byte message, empty context) reproduces per SHRINCS.md L105, H_msg_sf/sl (L1151-1211), shrincs_verify (L3277-3333), and impl/meta formulas (stateful_params.py L102-116, stateless_params.py L215-216, common.py L21-23). However, the record's claim that 'the SHRINCSNET node always uses empty ctx and a 32-byte sighash' and '509 and 2,792 are the real per-signature ceilings there' is false. At PIN-R1-net-node interpreter.cpp L1967-1974, for valid consensus key types 0x03 (P2MR_PQC_KEY_HYBRID) and 0x07 (P2MR_PQC_KEY_HYBRID_SECP256K1) in leaf 0xc2, the message passed to shrincs::Verify is constructed as: msg = sighash (32) + secp256k1_sig (64, type 0x07 only) + p521_sig (132). This yields m=164 (type 0x03) or m=228 (type 0x07), not 32. Verification costs become stateful 511/512 and stateless 2,794/2,795 compressions, exceeding the 509/2,792 the record certifies. The record read only VerifyShrincsSignature (L1872-1876) and missed the msg construction in the pinned line range (L1946-1974). The spec-bound answer stands; the certified node ceilings and budget reassurance are wro | kimi-k3.1-pro: At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, src/script/interpreter.cpp:1919-1934 treats 0x03/0x07 as known hybrid keys; :1957-1959 splits the 64-byte secp256k1 and 132-byte P-521 signatures; :1967-1974 builds msg=sighash||secp256k1_sig||p521_sig before VerifyShrincsSignature, and :1872-1875 forwards the full msg with empty ctx. src/crypto/p521.h:27-32 and interpreter.cpp:359-360 confirm 132/64. Thus m=164 (0x03

## Supporting evidence

PIN-R1-net-node (shrincsnet/bitcoin-dev d8b78453361927175ce9c3c4465bd9294659f26a): src/script/interpreter.cpp L1967-1975 (msg = sighash; msg.insert(secp256k1_sig) in the P-521 branch; msg.insert(p521_sig) immediately before VerifyShrincsSignature); L1919-1934 (key types 0x01/0x03/0x07 accepted, p521/secp256k1 pubkey spans); L1957-1959 (signature split); L1872-1876 (VerifyShrincsSignature -> shrincs::Verify(msg, sig, {}, pubkey)); src/crypto/p521.h L32 (SIGNATURE_SIZE = 2*ELEMENT_SIZE = 132); SECP256K1_SCHNORR_SIGNATURE_SIZE = 64. Witness: spend a 0xc2 output with a type 0x03 key; the SHRINCS part verifies msg = 32-byte sighash || 132-byte P-521 sig = 164 bytes with c=0. Cost: stateful 252+255+ceil((84+164)/64)=511; stateless 2790+ceil((75+164)/64)=2794. Type 0x07: m=228 gives 512 and 2795. Both exceed the 509/2,792 the record certifies as the node's ceilings.
