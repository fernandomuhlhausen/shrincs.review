---
id: FND-065287
type: finding
title: Mutation B admits byte-identical SHA-256 preimages between H_msg_sl inner and T_k tweakable hash
summary: GRV-002682 falsely claimed domain separation holds for mutated H_msg_sl forms. Mutation B's inner hash preimage can be byte-identical to T_k's input under specific zero-value inputs, contradicting the record's security-property conclusion.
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
  lines: 476-481
  symbol: Padding
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L476-L481
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1143-1232
  symbol: H_msg_sl; H_msg_sf; Implementation Notes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1143-L1232
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-561
  symbol: H_msg_sl; H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L561
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 97-117
  symbol: Hasher
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L97-L117
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 269-278
  symbol: slh_dsa_verify
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L269-L278
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 367-378
  symbol: Verify
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L367-L378
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/hash.rs
  blob: 12023b83558dad81d2de04f46b3ab829cfb35bd2
  lines: 163-212
  symbol: h_msg_sl; h_msg_sf
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/hash.rs#L163-L212
- pin: PIN-R1-impl-appliedpqc
  path: src/hash.rs
  lines: 145-167
  symbol: h_msg_sl; h_msg_sf
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/hash.rs#L145-L167
- pin: PIN-R1-impl-yuvadm
  path: src/stateless.rs
  lines: 46-69
  symbol: digest_with_header
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/stateless.rs#L46-L69
- pin: PIN-R1-impl-yuvadm
  path: src/stateful.rs
  lines: 163-194
  symbol: message_digest
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/stateful.rs#L163-L194
- pin: PIN-R1-impl-mpc
  path: shrincs/src/stateful.rs
  lines: 112-128
  symbol: h_msg_sf
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/stateful.rs#L112-L128
- pin: PIN-R1-impl-mpc
  path: shrincs/src/stateless.rs
  lines: 124-141
  symbol: slh_digest
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/stateless.rs#L124-L141
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: SPC-message-digests
- type: cites
  target: GRV-002682
finding_type: math
claim: Under Mutation B (midstate-routed H_msg_sl) with pk_seed=sl_root=sf_root=0^16, R=0^9||0x04||0^6, empty context, and a 116-byte zero user message, the SHA-256 preimage for H_msg_sl inner (pk_seed||0^48||R||pk_seed||sl_root||M) is byte-identical to the canonical T_k input (pk_seed||0^48||ADRS||M_k) with ForsRoots ADRS=R||0^6 and M_k=0^160.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-node
- PIN-R1-net-wallet
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-yuvadm
- PIN-R1-impl-mpc
- SPC-message-digests
- SPC-padding
- COD-bip-impl-r1-prfs-and-message-hashes
claimed_severity: medium
severity_argument: 'This is a medium severity math defect: it falsifies a claimed security property (domain separation) in the spec''s analysis, creating a measurable discrepancy in the security model. The core unforgeability property remains intact due to outer hash protection, but the error misrepresents the scheme''s formal guarantees.'
assumptions:
- The SHRINCS specification's definitions of H_msg_sl, T_k, and ADRS serialization are correct.
- The zero-value inputs used for the counterexample are syntactically valid per the spec.
evidence: Four independent verifiers reproduced the collision using pinned code (PIN-R1-bip-impl). They confirmed the 246-byte SHA-256 preimages are identical, producing hash c0b927f6d93f9a8b6487dc47a4766e125144d0f3bb6c35ece6470d82bcf36faa. The second error (Mutation A SL compression miscount) was also confirmed.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-002682 via promoted misalignment MIS-000126. Overturns GRV-002682, which falsely concluded 'neither mutated form can collide with the tweakable hashes/PRF'. No existing FND covers this specific domain-separation counterexample.
task: TASK-908155
lease: LSE-037504
misalignment_origin:
  misalignment_id: MIS-000126
  graveyard_id: GRV-002682
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 50266466
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-002682 incorrectly asserted that domain separation between mutated H_msg_sl forms and tweakable hashes is preserved. It missed a concrete counterexample where byte-identical preimages exist under zero inputs, violating the claimed property.
---

## What the text says

In `SHRINCS.md` (lines 476-481), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly asserted that domain separation between mutated H_msg_sl forms and tweakable hashes is preserved. It missed a concrete counterexample where byte-identical preimages exist under zero inputs, violating the claimed.

## The issue

Under Mutation B (midstate-routed H_msg_sl) with pk_seed=sl_root=sf_root=0^16, R=0^9||0x04||0^6, empty context, and a 116-byte zero user message, the SHA-256 preimage for H_msg_sl inner (pk_seed||0^48||R||pk_seed||sl_root||M) is byte-identical to the canonical T_k input (pk_seed||0^48||ADRS||M_k) with ForsRoots ADRS=R||0^6 and M_k=0^160.

## Does it matter

This is a medium severity math defect: it falsifies a claimed security property (domain separation) in the spec's analysis, creating a measurable discrepancy in the security model. The core unforgeability property remains intact due to outer hash protection, but the error misrepresents the scheme's formal guarantees.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002682`
- **Misalignment ID:** `MIS-000126`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-002682 incorrectly asserted that domain separation between mutated H_msg_sl forms and tweakable hashes is preserved. It missed a concrete counterexample where byte-identical preimages exist under zero inputs, violating the claimed property.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's six-implementation padding audit and interoperability conclusion can stand, but its answer that padding/cached-midstate routing preserves domain separation is false. Mutation B admits byte-identical H_msg_sl-inner and T_k SHA-256 preimages, and Mutation A SL costs five rather than six compressions. This is a false security-property conclusion in the record, not a claim of a practical forgery or a defect in the six implementations.

Independent confirmations: nemotron-3-ultra: First reviewer's verdict of 'misalignment' is correct. Two independent errors in GRV-002682's security analysis: (1) Mutation B (midstate-routed) admits byte-identical SHA-256 preimages between H_msg_sl inner hash and T_k. Verified clean-room: with pk_seed=sl_root=0^16, R=0^9||04||0^6, M=0^134, Mutation B inner = pk_seed||0^48||R||pk_seed||sl_root||M (246 B) equals T_k input = pk_seed||0^48||ADRS||M_k with ForsRoots ADRS=R||0^6 and M_k=0^160 (246 B); both hash to c0b927f6d93f9a8b6487dc47a4766e125144d0f3bb6c35ece6470d82bcf36faa (PIN-R1-bip/impl/shrincs.py:432-446 T_k, :515-533 H_msg_sl, :161 SL_FORS_ROOTS=4). This falsifies GRV-002682:121,148-149 claim that 'neither mutated form can collide with tweakable hashes/PRF'. (2) Mutation A SL compression count: record claims 6 (3 inner + 3 outer) but outer is 116 B → 2 SHA-256 blocks, not 3; actual total is 5 (3+2), extra cost +1 vs canonical 4, not +2 (GRV-002682:137-140). Implementation audit (6 pins use fresh states) stands; the defect is in the security-property conclusion, not the compatibility finding. | glm-5.3: Independently reproduced both pillars (PIN-R1-bip-impl contributor). (1) Counterexample: per the record's own Mutation-B def (L140), inner = pk_seed||0^48||R||pk_seed||sl_root||M. With pk_seed=sl_root=sf_root=0^16, R=0^9||04||0^6, empty ctx, 116-byte zero msg, M=0^134 (caller-compatible: 00||len(ctx)||ctx||sf_root||msg, impl/shrincs.py:1627,:1857), this 246-B preimage is byte-identical to canonical T_k's pk_seed||0^48||ADRS||M_k (shrincs.py:446) with valid ForsRoots ADRS=R||0^6 (height=0,index=0,type=4 per :161; serialization :277-282,:323-326) and M_k=0^160 (:105,:432); clean-room SHA-256 check confirms equality. Falsifies the record's categorical claims (L5, L103, L121 'Neither mutated form can collide with the tweakable hashes') and matches its own concession at L149 ('134 bytes in SL reaches 246 B (T_k)'). Outer has

## Supporting evidence

PIN-R1-bip-impl, impl/shrincs.py:432-446 defines T_k as SHA256(pk_seed||0^48||ADRS||M_k)[:16], :515-533 defines H_msg_sl's inner hash, and :156-168 assigns SL_FORS_ROOTS type 4. Caller framing is at :1627-1633 and :1854-1857. Choose pk_seed=sl_root=sf_root=0^16, R=0^9||04||0^6, empty context, a 116-byte zero user message, hence bound M=0^134. Mutation B inner is pk_seed||0^48||R||pk_seed||sl_root||M. For canonical T_k choose ForsRoots ADRS=R||0^6 and M_k=0^160. The two 246-byte SHA-256 inputs are exactly equal; independently concatenating them and hashing confirms equality. For the costing correction, Mutation A SL outer input R||pk_seed||0^48||inner32||0^4 is 116 bytes, requiring ceil((116+9)/64)=2 compressions; the 146-byte inner requires 3, totaling 5, contradicting GRV-002682:137-140.
