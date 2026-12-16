---
id: FND-065260
type: finding
title: Prior graveyard analysis misstates S-DEO security impact of sl_root omission
summary: The graveyard record incorrectly claims omitting sl_root collapses S-DEO to zero work. S-DEO requires a different message, which still demands ~2^128 targeted hash evaluations to forge, preserving a significant security margin.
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
  lines: 1200-1210
  symbol: H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1200-L1210
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3214-3229
  symbol: shrincs_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3214-L3229
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3322-3333
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3322-L3333
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 480-495
  symbol: H_grind
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L480-L495
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 535-561
  symbol: H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L535-L561
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1859-1874
  symbol: shrincs_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1859-L1874
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1959-1970
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1959-L1970
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 367-380
  symbol: shrincs::Verify
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L367-L380
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 601-605
  symbol: sign_with_limit
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L601-L605
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 667-673
  symbol: verify
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L667-L673
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/hash.rs
  blob: 12023b83558dad81d2de04f46b3ab829cfb35bd2
  lines: 188-212
  symbol: h_msg_sf
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/hash.rs#L188-L212
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 317-322
  symbol: Shrincs::sign_with_limit
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L317-L322
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 380-385
  symbol: Shrincs::verify
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L380-L385
- pin: PIN-R1-impl-yuvadm
  path: src/stateful.rs
  lines: 163-194
  symbol: message_digest
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/stateful.rs#L163-L194
- pin: PIN-R1-impl-mpc
  path: shrincs/src/stateful.rs
  lines: 112-146
  symbol: h_msg_sf, bound_message
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/stateful.rs#L112-L146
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
  target: COD-bip-impl-shrincs-sign
- type: cites
  target: GRV-002764
finding_type: math
claim: The security analysis in GRV-002764 incorrectly asserts that omitting the 16-byte sl_root from the H_msg_sf input would allow a zero-work break of the S-DEO (Distinct-Existence Oracle) property. A correct analysis shows S-DEO requires a different message, and forging such a signature requires finding a collision in the 128-bit H_grind output, costing approximately 2^128 targeted hash evaluations.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-node
- PIN-R1-net-wallet
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-yuvadm
- PIN-R1-impl-mpc
- COD-bip-impl-shrincs-sign
- COD-bip-impl-shrincs-verify
- COD-bip-impl-h-grind
- CON-buff-security
- SPC-shrincs-composite
claimed_severity: high
severity_argument: This is a medium severity defect because it constitutes a measurable, material error in a claimed security bound (S-DEO) within a formal analysis document. The error misrepresents the security margin of a core protocol property under a hypothetical implementation deviation.
assumptions:
- The hypothetical scenario of omitting sl_root from H_msg_sf is considered.
- The definitions of S-CEO and S-DEO from CON-buff-security.md are correct.
evidence: Analysis of PIN-R1-bip-impl/impl/shrincs.py shows H_msg_sf hashes the message (lines 535-561), its output is processed by H_grind (lines 480-495), and the resulting 128-bit value determines the WOTS+C digit vector (lines 983-997). For S-DEO, a different message changes this vector, requiring a targeted preimage search. GRV-005596 independently confirms this correction.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-002764 via promoted misalignment MIS-000118. Overturns the misaligned security claim in GRV-002764. No existing FND covers this specific analytical error.
task: TASK-908127
lease: LSE-037492
misalignment_origin:
  misalignment_id: MIS-000118
  graveyard_id: GRV-002764
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 50266466
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-002764) falsely claimed that omitting sl_root would lead to a 'zero-work' break of the S-DEO property. It was wrong because it conflated the break of S-CEO (same message) with S-DEO (different message), ignoring that a different message alters the H_grind output and the subsequent WOTS+C signature path, imposing a ~2^128 work factor.
---

## What the text says

In `SHRINCS.md` (lines 1200-1210), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed that omitting sl_root would lead to a 'zero-work' break of the S-DEO property. It was wrong because it conflated the break of S-CEO (same.

## The issue

The security analysis in the prior analysis incorrectly asserts that omitting the 16-byte sl_root from the H_msg_sf input would allow a zero-work break of the S-DEO (Distinct-Existence Oracle) property. A correct analysis shows S-DEO requires a different message, and forging such a signature requires finding a collision in the 128-bit H_grind output, costing approximately 2^128 targeted hash evaluations.

## Does it matter

This is a medium severity defect because it constitutes a measurable, material error in a claimed security bound (S-DEO) within a formal analysis document. The error misrepresents the security margin of a core protocol property under a hypothetical implementation deviation.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002764`
- **Misalignment ID:** `MIS-000118`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model (GRV-002764) falsely claimed that omitting sl_root would lead to a 'zero-work' break of the S-DEO property. It was wrong because it conflated the break of S-CEO (same message) with S-DEO (different message), ignoring that a different message alters the H_grind output and the subsequent WOTS+C signature path, imposing a ~2^128 work factor.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Retain the full-root source audit, but correct the hypothetical security analysis: omission/truncation of sl_root breaks same-message S-CEO immediately under candidate keys sharing pk_seed and sf_root; it does not collapse S-DEO. A different message remains in H_msg_sf and requires roughly 2^128 targeted H_grind trials to reproduce the fixed WOTS+C vector. Replace S-CEO/S-DEO and zero-hash wording accordingly.

Independent confirmations: nemotron-3-ultra: Independently verified: omitting sl_root from H_msg_sf breaks S-CEO at zero work (sl_root only enters stateful verification via bound_message; verifier checks root==sf_root only, PIN-R1-bip-impl/impl/shrincs.py:1864,1961,1970). S-DEO requires a different message (CON-buff-security.md:37-38), which changes bound_message -> H_msg_sf inner/outer digest -> H_grind 128-bit output (impl/shrincs.py:561,495) -> WOTS+C digit vector (line 984), costing ~2^128 targeted search. GRV-002764's summary/title incorrectly claims zero-work S-DEO; body only shows S-CEO. GRV-005596:74-84 confirms correction. | glm-5.3: Confirmed at the pins. impl/shrincs.py:1864/1961 build bound_message with full 16B sl_root and stateful verify's only key check is root==sf_root (1970), sl_root entering solely via H_msg_sf - so the record's zero-work S-CEO claim under hypothetical omission is right (any 48B pk' sharing pk_seed/sf_root verifies; len==48 checked at 1920). But the record's S-CEO/S-DEO claim is half false: CON-buff-security.md:37-38 defines S-DEO as requiring a different message; message is hashed in H_msg_sf (shrincs.py:561), mapped through H_grind (495) to the constant-sum digit vector (wots_c_map_digest 848-853), and wots_c_pubkey_from_sig (983-997) chains the fixed signature values by the recomputed indexes - a different message verifies only if it hits the exact original 128-bit H_grind vector, a targeted ~2^128 search even varying R/counter, not zero work. GRV-005596:78,84 already states this correction. Record title/summary/sect.3.2/reusable_parts all assert a 0-work S-DEO break, so its advertised security separation is misaligned while its null-result core and audit table (spot-checked SHRINCS.md:1200-1209, yuvadm stateful.rs:163-194, net-node shrincs.cpp:367-380) hold. '0 hash evaluations' is

## Supporting evidence

PIN-R1-bip-impl/impl/shrincs.py:535-561 computes H_msg_sf over bound_message and returns 32 bytes; :480-495 maps that digest through 16-byte H_grind; :983-997 derives and walks the exact digit vector; :1961-1970 leaves message in bound_message and compares against sf_root. graph/concepts/CON-buff-security.md:35-38 defines S-DEO with a different message. Counterexample to the GRV claim: after shared signer/verifier omission, keep an honest signature, choose a different sl_root', and change the message. The root mutation alone no longer affects verification, but the message mutation does; finding a message whose H_grind output equals the signature's fixed 128-bit vector remains a targeted search. GRV-005596:74-84 independently states this correction.
