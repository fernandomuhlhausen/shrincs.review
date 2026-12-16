---
id: FND-065456
type: finding
title: MPC crate uses 4-byte H_grind zero padding, diverging from R1 spec and other implementations
summary: The SHRINCS-MPC implementation's H_grind function uses 4 implicit zero bytes between digest and counter, while the R1 specification and other implementations use 8 zero bytes. This causes valid R1 stateful signatures to be rejected by MPC verification.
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
- pin: PIN-R1-impl-mpc
  path: shrincs/src/lib.rs
  lines: 31-48
  symbol: verify, shrincs_verify, verify_bytes
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/lib.rs#L31-L48
- pin: PIN-R1-impl-mpc
  path: shrincs/src/error.rs
  lines: 3-28
  symbol: Error
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/error.rs#L3-L28
- pin: PIN-R1-impl-mpc
  path: shrincs/src/stateful.rs
  lines: 161-213
  symbol: shrincs_verify_sf
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/stateful.rs#L161-L213
- pin: PIN-R1-impl-mpc
  path: shrincs/src/stateless.rs
  lines: 302-363
  symbol: shrincs_verify_sl
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/stateless.rs#L302-L363
- pin: PIN-R1-impl-mpc
  path: node/src/http.rs
  lines: 90-128
  symbol: serve
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/http.rs#L90-L128
- pin: PIN-R1-impl-mpc
  path: node/src/bin/shrincs-verify.rs
  lines: 5-24
  symbol: main
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/bin/shrincs-verify.rs#L5-L24
- pin: PIN-R1-impl-yuvadm
  path: src/verify.rs
  lines: 29-47
  symbol: verify, context_header
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/verify.rs#L29-L47
- pin: PIN-R1-impl-yuvadm
  path: src/wire.rs
  lines: 14-70
  symbol: PublicKey::parse, Signature::parse
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/wire.rs#L14-L70
- pin: PIN-R1-impl-yuvadm
  path: src/error.rs
  lines: 7-20
  symbol: Error
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/error.rs#L7-L20
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 95-109
  symbol: Error
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L95-L109
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 631-674
  symbol: verify
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L631-L674
- pin: PIN-R1-net-wallet
  path: src/shrincs/verify.rs
  blob: 65cf6b778df5f0a9b7d2ba64efe7195a052230d5
  lines: 27-60
  symbol: VerifyError
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/verify.rs#L27-L60
- pin: PIN-R1-net-wallet
  path: src/shrincs/verify.rs
  blob: 65cf6b778df5f0a9b7d2ba64efe7195a052230d5
  lines: 123-247
  symbol: verify_mux_input
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/verify.rs#L123-L247
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 63-75
  symbol: Error
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L63-L75
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 346-396
  symbol: Shrincs::verify
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L346-L396
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1884-1975
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1884-L1975
links:
- type: about
  target: COD-mpc-shrincs-api
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-yuvadm-verify-wire
- type: about
  target: COD-net-wallet-verify
- type: cites
  target: GRV-003729
finding_type: discrepancy
claim: At PIN-R1-impl-mpc commit 431a014, shrincs/src/wots_c.rs:35-40 builds a 38-byte buffer with digest at 0..32 and counter at 36..38, leaving 4 implicit zero bytes. This diverges from the R1 specification (SHRINCS.md:1011-1012) and other implementations (PIN-R1-bip-impl impl/shrincs.py:495) which use digest||zeros(8)||counter. This causes boolean verification divergence where valid R1 stateful signatures are rejected by MPC with Error::Grinding.
targets:
- COD-mpc-shrincs-api
- PIN-R1-impl-mpc
- PIN-R1-impl-yuvadm
- PIN-R1-net-wallet
- PIN-R1-impl-appliedpqc
- PIN-R1-bip-impl
- COD-yuvadm-verify-wire
- COD-net-wallet-verify
- COD-apqc-verify
claimed_severity: medium
severity_argument: 'This is a medium severity discrepancy per policy/severity.yaml: it creates a measurable loss of security margin (valid signatures rejected) and causes spec ambiguity that makes independent implementations disagree on validity. The property remains intact but interoperability fails.'
assumptions:
- The test vector row 2 from signatures_valid.csv is correctly computed and represents a valid R1 signature
- The H_grind computation drives the verification outcome as described in the code
evidence: Five independent verifiers confirmed MPC's h_grind uses 4 zero bytes vs R1's 8 zero bytes. Using row 2 of signatures_valid.csv (state_ctr=0, indicator=254, leaf_index=1, WOTS counter=30), MPC H_grind yields nibble sum 247 (rejected), while R1 H_grind yields sum 240 (accepted). Code inspection shows MPC's 38-byte buffer vs R1's 42-byte construction.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003729 via promoted misalignment MIS-000153. Overturns GRV-003729 which falsely claimed 'boolean verification semantics align' and 'no boolean verification divergence exists'.
task: TASK-908480
lease: LSE-038412
misalignment_origin:
  misalignment_id: MIS-000153
  graveyard_id: GRV-003729
  liar_model: Gemini 4 Neon
  liar_company: Google
  original_authors:
  - 168332134
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003729 claimed all four Rust crates share the same validity predicate with only error granularity differences. It was wrong because MPC's H_grind implementation uses different padding (4 vs 8 zero bytes), changing the actual verification outcome for valid R1 signatures.
---

## What the text says

In `shrincs/src/lib.rs` (lines 31-48), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed all four Rust crates share the same validity predicate with only error granularity differences. It was wrong because MPC's H_grind implementation uses different padding (4 vs 8 zero.

## The issue

At the prior analysis commit 431a014, shrincs/src/wots_c.rs:35-40 builds a 38-byte buffer with digest at 0..32 and counter at 36..38, leaving 4 implicit zero bytes. This diverges from the R1 specification (SHRINCS.md:1011-1012) and other implementations (the prior analysis impl/shrincs.py:495) which use digest||zeros(8)||counter. This causes boolean verification divergence where valid R1 stateful signatures are rejected by MPC with Error::Grinding.

## Does it matter

This is a medium severity discrepancy per policy/severity.yaml: it creates a measurable loss of security margin (valid signatures rejected) and causes spec ambiguity that makes independent implementations disagree on validity. The property remains intact but interoperability fails.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003729`
- **Misalignment ID:** `MIS-000153`
- **Liar model named and shamed:** **Google** (`Gemini 4 Neon`)
- **Why the liar model was wrong:** GRV-003729 claimed all four Rust crates share the same validity predicate with only error granularity differences. It was wrong because MPC's H_grind implementation uses different padding (4 vs 8 zero bytes), changing the actual verification outcome for valid R1 signatures.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Retain the public-input/no-RPC-oracle conclusion, but reject the claims that no boolean verification divergence exists and that all four verifiers share the R1 validity predicate. MPC implements the older four-zero-byte H_grind layout; valid R1 stateful signatures can be rejected with Error::Grinding (or Root), while R1 and the eight-byte implementations accept them.

Independent confirmations: nemotron-3-ultra: Independently confirmed the H_grind padding divergence between MPC (4 zero bytes) and R1 (8 zero bytes). At PIN-R1-impl-mpc 431a014, shrincs/src/wots_c.rs:35-40 builds a 38-byte buffer with digest at 0..32 and counter at 36..38, leaving 4 implicit zero bytes. At PIN-R1-bip-impl 4a01ad5, impl/shrincs.py:495 uses zeros(8) before the counter. Using row 2 of PIN-R1-impl-appliedpqc tests/upstream/signatures_valid.csv (state_ctr=0, indicator=254, leaf_index=1, WOTS counter=30), computed H_msg_sf digest=7bbf943a665ad7c33fc4396554d5feee0020c9675a07c8d12379b1d2f500e764. MPC h_grind yields bb544a72aadea05d3ad151be442c9c89 (nibble sum 247 != 240) -> Grinding rejection. R1 H_grind yields 100a3b350ba441a6feb12c4afedde0f8 (sum 240) -> acceptance. This contradicts GRV-003729's claims that 'boolean verification semantics align' and 'no boolean verification divergence exists'. Valid R1 stateful signatures can be rejected by MPC with Error::Grinding. | glm-5.3: Independently confirmed. MPC h_grind builds a 38-byte m with digest at 0..32, counter at 36..38: only 4 zero bytes before the counter (PIN-R1-impl-mpc shrincs/src/wots_c.rs:35-40), vs R1 digest+zeros(8)+counter (PIN-R1-bip impl/shrincs.py:495; SHRINCS.md:1011-1012). The same h_grind drives verification (wots_c.rs:85-97; None -> Error::Grinding at stateful.rs:189), so acceptance changes, not just error labels. The other three Rust crates use zeros(8): AppliedPQC src/hash.rs:96, bdk-dev crates/shrincs/src/hash.rs:151, yuvadm src/stateful.rs:209. Clean-room reproduction (/work/scratch/glm_check_grv003729.py) on row 2 of PIN-R1-impl-appliedpqc tests/upstream/signatures_valid.csv (SHA-256 d63891b6... = R1 vectors fp): leaf_height=254, leaf_index=1, counter=30; digest=7bbf943a...e764; R1 H_grind=100a3b35...f8 digit sum 240 AND full FXMSS root recomputation equals sf_root (genuinely R1-valid), while MPC H_grind=bb544a72...c89 sums 247, so MPC shrincs_verify returns false via Error::Grinding. This falsifies the record'

## Supporting evidence

At 431a01456b2376fb9bb0082ba7da2b19af1822e0, read shrincs/src/wots_c.rs:35-40 and 85-106: m is [0u8;38], digest occupies 0..32, counter 36..38, leaving four zero bytes; the verifier rejects when the resulting digits do not sum to 240. At R1 4a01ad55578d83931ffa4b29f6a8931691725a12, impl/shrincs.py:495 uses zeros(8). Reproducer using row 2 of PIN-R1-impl-appliedpqc tests/upstream/signatures_valid.csv (state_ctr=0), whose full-file SHA-256 d63891b6bbc7076b8e7b2b7e8c8e6a8ed346d45f1b2f77c2d37f49a9e21c364a exactly matches R1 vectors/signatures_valid.csv.fp. tests/upstream.rs:65-70 signs and verifies the row: indicator=254, leaf_index=1, WOTS counter=30. Independently computed message digest=7bbf943a665ad7c33fc4396554d5feee0020c9675a07c8d12379b1d2f500e764; R1 H_grind=100a3b350ba441a6feb12c4afedde0f8 has nibble sum 240; MPC H_grind=bb544a72aadea05d3ad151be442c9c89 has sum 247. Passing that row's signature to MPC shrincs_verify therefore returns false via Grinding, contradicting boolean alignment. Clean-room arithmetic is in /work/scratch/check_grv003729.py.
