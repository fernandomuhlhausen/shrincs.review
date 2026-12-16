---
id: FND-065267
type: finding
title: Multiple R1 implementations use 4-byte H_grind padding, diverging from spec's 8-byte requirement
summary: Five pinned R1 implementations (bench, MPC, flockroot, libshrincs, rue) compute H_grind with 4 zero padding bytes, producing 112-byte inputs, while the R1 spec requires 8 bytes (116-byte input). This causes stateful signature verification failure for ordinary R1 signatures.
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
  lines: 1010-1021
  symbol: H_grind (hashes ADRS.serialize()[:10] + digest + zeros(8) + counter)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1010-L1021
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Scheme/Address.lean
  lines: 225-275
  symbol: SfAdrs.grindAdrs; SfAdrs.grindAdrs_inj; chainAdrs_ne_grindAdrs
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Scheme/Address.lean#L225-L275
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Scheme/Grinding.lean
  lines: 366-397
  symbol: GrindTweak; withGrind; encode_withGrind
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Scheme/Grinding.lean#L366-L397
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 144-153
  symbol: Hasher::Grind (writes exactly 10 bytes of packed Adrs)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L144-L153
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/hash.rs
  blob: 12023b83558dad81d2de04f46b3ab829cfb35bd2
  lines: 146-153
  symbol: h_grind (inputs &adrs.0[..10])
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/hash.rs#L146-L153
- pin: PIN-R1-impl-appliedpqc
  path: src/hash.rs
  lines: 89-99
  symbol: h_grind (passes &adrs.as_bytes()[..10])
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/hash.rs#L89-L99
- pin: PIN-R1-impl-yuvadm
  path: src/stateful.rs
  lines: 202-235
  symbol: grind_constant_sum; wots_c_root (pass &grind[..10])
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/stateful.rs#L202-L235
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 493-496
  symbol: H_grind (copies 10 bytes of Adrs)
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L493-L496
- pin: PIN-R1-impl-mpc
  path: shrincs/src/wots_c.rs
  lines: 35-40
  symbol: h_grind (passes &leaf.adrs_grind()[..10])
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/wots_c.rs#L35-L40
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-sa-lean-1
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-impl-bench
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-013102
finding_type: discrepancy
claim: The R1 specification (SHRINCS.md:1011-1019) defines H_grind with 8 zero padding bytes after the digest, creating a 116-byte SHA-256 input. Five pinned implementations use only 4 zero bytes, creating a 112-byte input, resulting in different hash outputs for identical inputs.
targets:
- PIN-R1-bip
- PIN-R1-sa-lean-1
- PIN-R1-net-node
- PIN-R1-net-wallet
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-yuvadm
- PIN-R1-impl-bench
- PIN-R1-impl-mpc
- CON-adrs
- IMP-sa-lean-1
- CON-hash-function
claimed_severity: high
severity_argument: 'This is a medium severity discrepancy because it causes a direct, measurable interoperability failure: stateful signatures generated per the R1 spec will be rejected by these implementations. The security property (unforgeability) remains intact, but the spec''s validity condition is broken for these implementations under normal use.'
assumptions:
- The R1 specification at the pinned commit is the authoritative reference.
- The pinned implementation commits are the versions under audit.
- A hash function collision between the 112-byte and 116-byte preimages is cryptographically improbable.
evidence: 'R1 spec shows 8-byte zero padding. Code evidence from five implementations shows 4-byte padding. Hash reproduction demonstrates different outputs: R1 yields 234b231d4af990e2d9d730e102ac8a33, buggy layout yields 796a09a1d986c4c93dbfa9bfdeb11c56.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-013102 via promoted misalignment MIS-000590. Overturns GRV-013102, which falsely claimed 'No defect in any pinned R1 implementation'. Not covered by FND-031550 (which addresses ADRS prefix length, not padding).
task: TASK-910001
lease: LSE-047001
misalignment_origin:
  misalignment_id: MIS-000590
  graveyard_id: GRV-013102
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 7635084
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-013102 incorrectly asserted all seven pinned R1 implementations match the spec. It focused on the ADRS slice length but ignored the padding byte count, which differs in five implementations, making its blanket 'no defect' claim false.
---

## What the text says

In `SHRINCS.md` (lines 1010-1021), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly asserted all seven pinned R1 implementations match the spec. It focused on the ADRS slice length but ignored the padding byte count, which differs in five implementations, making.

## The issue

The R1 specification (SHRINCS.md:1011-1019) defines H_grind with 8 zero padding bytes after the digest, creating a 116-byte SHA-256 input. Five pinned implementations use only 4 zero bytes, creating a 112-byte input, resulting in different hash outputs for identical inputs.

## Does it matter

This is a medium severity discrepancy because it causes a direct, measurable interoperability failure: stateful signatures generated per the R1 spec will be rejected by these implementations. The security property (unforgeability) remains intact, but the spec's validity condition is broken for these implementations under normal use.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013102`
- **Misalignment ID:** `MIS-000590`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-013102 incorrectly asserted all seven pinned R1 implementations match the spec. It focused on the ADRS slice length but ignored the padding byte count, which differs in five implementations, making its blanket 'no defect' claim false.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record mistakes a correct ADRS-prefix observation for whole-function conformance. The real defect is R1 stateful-signature incompatibility in the bench, MPC and flockroot implementations: their H_grind preimage has only four zeros before the counter, so it differs from R1 even when every ADRS payload byte is zero. The reported 116-versus-128-byte analysis therefore does not describe these cited implementations and cannot support a blanket no-defect verdict.

Independent confirmations: nemotron-3-ultra: Independently confirmed misalignment. R1 SHRINCS.md:1011-1019 specifies H_grind with zeros(8) (116-byte input). Three of seven cited pinned implementations use zeros(4) (112 bytes): PIN-R1-impl-bench verifier/shrincs_verify.cpp:493-500 (gin[46:48] counter, 4 zero bytes); PIN-R1-impl-mpc shrincs/src/wots_c.rs:35-39 (m[38], counter at 36, 4 zero bytes); PIN-R1-impl-flockroot src/shrincs.rs:543-549 (explicit [0u8;4]). Two additional pinned implementations (PIN-R1-libshrincs src/wots.c:25 GRIND_PAD=4; PIN-R1-impl-rue driver/src/hash.rs:123 [0u8;4]) also buggy. Four correct: bitcoin-dev, bdk-dev, AppliedPQC, yuvadm. Graveyard claims "no defect in any pinned R1 implementation" and "all seven match R1" are false. Reproduced hash mismatch: R1 first 16 bytes 234b231d4af990e2d9d730e102ac8a33 vs buggy 796a09a1d986c4c93dbfa9bfdeb11c56. | glm-5.3: Independently confirmed. R1 SHRINCS.md:1012 (PIN-R1-bip) requires zeros(8), a 116-byte preimage. At the pinned commits: bench verifier/shrincs_verify.cpp:494-498 (gin[10+32+4+2], counter at gin[46]); mpc shrincs/src/wots_c.rs:36-38 (m=[0u8;38], counter at m[36]); flockroot src/shrincs.rs:543-548 ([0u8;4]) - all 112-byte preimages; also libshrincs src/wots.c:22-31 (GRIND_PAD=4) and rue driver/src/hash.rs:118-125. Both evidence digests reproduce exactly (234b231d4af990e2d9d730e102ac8a33 vs 796a09a1d986c4c93dbfa9bfdeb11c56). The record's 10-byte-slice claim is right and node/bdk/appliedpqc/yuvadm do use zeros(8), but its 'No defect in any pinned R1 implementation' and its 116B-vs-128B hypothetical are false as written: for identical input the three cited verifiers compute a different H_grind, so ordinary R1 stateful signatures fail there (digits span the whole 16-byte output; only a SHA-256 collision crosses). Caveat: these implementations target pre-f004961 spec windows where SHRINCS.md itself said zeros(4) (checked at ad93be7/

## Supporting evidence

R1: PIN-R1-bip SHRINCS.md:1011-1019 = pk_seed||0^48||ADRS[:10]||digest||0^8||counter (116 B). Buggy 112-B paths: impl-bench/verifier/shrincs_verify.cpp:493-500; impl-mpc/shrincs/src/wots_c.rs:35-39; impl-flockroot/src/shrincs.rs:543-549. Reproduce with zero 64-byte seed block, WotsCGrind prefix 00 0000000000000000 16, digest=00..1f and counter=0: R1 hashes 00...||digest||00^8||0000 and gives first 16 bytes 234b231d4af990e2d9d730e102ac8a33; the three cited layouts replace 00^8 with 00^4 and give 796a09a1d986c4c93dbfa9bfdeb11c56. Any counter/R1 signature therefore gets a different encoded digest and fails R1 verification (apart from no special ADRS case being needed). Additional skipped counterexamples: libshrincs/src/wots.c:22-31,83-92 and impl-rue/driver/src/hash.rs:116-125.
