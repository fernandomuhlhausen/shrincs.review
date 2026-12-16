---
id: FND-065444
type: finding
title: P2mr_ecc_spend fee estimation underprices mixed ECC+SHRINCS leaf when wallet lacks ECC key
summary: When p2mr_ecc_spend is set, fee estimation for mixed ECC+SHRINCS leaves assumes 1-byte SHRINCS slot if any ECC key exists, but final witness can contain full SHRINCS signature, causing transaction to fall below relay minimum fee.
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
baseline: R4
pins:
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/wallet/mod.rs
  lines: 1785-1812
  symbol: 'Wallet::satisfaction_weight: index-0 ECC probe, else max_weight_to_satisfy(_with_shrincs_sig_size)'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/wallet/mod.rs#L1785-L1812
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/wallet/tx_builder.rs
  lines: 753-778
  symbol: 'TxBuilder::p2mr_ecc_spend: cheapest ECC leaf; another leaf is valid but underpays (documented)'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/wallet/tx_builder.rs#L753-L778
- pin: PIN-EXT-ext-bdk-hashcover-miniscript
  path: src/descriptor/mr.rs
  lines: 1051-1102
  symbol: max_weight_to_satisfy (stateless 5778 + sighash byte), _with_shrincs_sig_size (max over leaves), weight_to_satisfy_with_keys (min over ECC-satisfiable leaves)
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/6db34cb14f8b40e9a9603f52b5036f554a472d39/src/descriptor/mr.rs#L1051-L1102
- pin: PIN-EXT-ext-bdk-hashcover-miniscript
  path: src/descriptor/mr.rs
  lines: 219-258
  symbol: 'MrKey::encoded_len and max_sig_size: fixed per key kind'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/6db34cb14f8b40e9a9603f52b5036f554a472d39/src/descriptor/mr.rs#L219-L258
- pin: PIN-EXT-ext-bdk-hashcover-miniscript
  path: src/descriptor/mr.rs
  lines: 309-318
  symbol: 'leaf_witness_size_parts: depth, script length, elements, satisfaction size'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/6db34cb14f8b40e9a9603f52b5036f554a472d39/src/descriptor/mr.rs#L309-L318
- pin: PIN-EXT-ext-bdk-hashcover-miniscript
  path: src/descriptor/mr.rs
  lines: 1124-1153
  symbol: 'get_satisfaction: smallest witness among satisfied leaves'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/6db34cb14f8b40e9a9603f52b5036f554a472d39/src/descriptor/mr.rs#L1124-L1153
links:
- type: about
  target: PIN-EXT-ext-bdk-hashcover
- type: about
  target: PIN-EXT-ext-bdk-hashcover-miniscript
- type: about
  target: COD-bdk-hashcover-wallet-integration
- type: about
  target: IMP-bdk-hashcover
- type: about
  target: COD-bdk-hashcover-miniscript-mr
- type: cites
  target: GRV-032719
finding_type: impl-bug
claim: For a multi_mr(1, co-signer-ECC, wallet-SHRINCS) leaf with p2mr_ecc_spend enabled, Wallet::satisfaction_weight estimates 156 WU witness but final witness can be 5870 WU with stateless SHRINCS signature, creating 5714 WU underpayment.
targets:
- PIN-EXT-ext-bdk-hashcover
- PIN-EXT-ext-bdk-hashcover-miniscript
- COD-bdk-hashcover-wallet-integration
- IMP-bdk-hashcover
- COD-bdk-hashcover-miniscript-mr
claimed_severity: high
severity_argument: 'This is medium severity per policy: it creates a measurable loss of security margin (fee safety) that keeps core cryptographic properties intact. The defect allows transactions to be created with fees below the 0.1 sat/vB relay floor, risking transaction stalling.'
assumptions:
- Wallet does not hold the co-signer ECC private key
- Wallet signs with its SHRINCS key
- Default 1 sat/vB fee target is used
evidence: Wallet::satisfaction_weight calls weight_to_satisfy_with_keys(0, |key| key.secp256k1().is_some()) which returns true for any ECC key regardless of ownership. Mixed leaf is admitted and SHRINCS slot priced at 1 byte. Final witness contains full SHRINCS signature (5777 bytes stateless).
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-032719 via promoted misalignment MIS-000972. GRV-032719 claimed index-0 probing was sound; MIS-000972 overturns this. FND-047646 computes the arithmetic but covers different scenario.
task: TASK-911175
lease: LSE-058640
misalignment_origin:
  misalignment_id: MIS-000972
  graveyard_id: GRV-032719
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 274053079
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-032719 claimed witness size depends only on tree shape and fixed key sizes, but missed that the ECC probe's can_sign predicate doesn't verify wallet ownership, allowing mixed leaf admission with underpriced SHRINCS slot.
---

## What the text says

In `src/wallet/mod.rs` (lines 1785-1812), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed witness size depends only on tree shape and fixed key sizes, but missed that the ECC probe's can_sign predicate doesn't verify wallet ownership, allowing mixed leaf admission with.

## The issue

For a multi_mr(1, co-signer-ECC, wallet-SHRINCS) leaf with p2mr_ecc_spend enabled, Wallet::satisfaction_weight estimates 156 WU witness but final witness can be 5870 WU with stateless SHRINCS signature, creating 5714 WU underpayment.

## Does it matter

This is medium severity per policy: it creates a measurable loss of security margin (fee safety) that keeps core cryptographic properties intact. The defect allows transactions to be created with fees below the 0.1 sat/vB relay floor, risking transaction stalling.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-032719`
- **Misalignment ID:** `MIS-000972`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-032719 claimed witness size depends only on tree shape and fixed key sizes, but missed that the ECC probe's can_sign predicate doesn't verify wallet ownership, allowing mixed leaf admission with underpriced SHRINCS slot.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result misses a same-leaf underpayment, not merely the documented spend through a different leaf. A mixed ECC+SHRINCS leaf is considered ECC-satisfiable even when the wallet does not hold the ECC key, and its SHRINCS slot is priced as empty. When only the SHRINCS key signs, the final witness can exceed the estimate by 5,714 WU for a stateless signature, with no fee/weight check, so the transaction can fall below the relay floor at the default target.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's argument. wallet/mod.rs:1801 calls weight_to_satisfy_with_keys(0, |key| key.secp256k1().is_some()) with shrincs_sig_size=0. For a multi_mr(1, co-signer-ECC, shrincs(wallet)) leaf, the co-signer's ECC key satisfies can_sign, so the leaf is admitted. mr.rs:256 returns 0 for SHRINCS max_sig_size(0), and leaf_max_satisfaction_size (mr.rs:302-307) adds only 1 byte (empty item) for the SHRINCS slot. sign_shrincs (p2mr/mod.rs:398-412) signs all leaves with the wallet's SHRINCS key, ignoring p2mr_ecc_spend. get_satisfaction (mr.rs:1150) picks the smallest satisfied witness, which can be this same leaf with a 5778-byte stateless SHRINCS signature. verify_p2mr_input (p2mr/mod.rs:600-704) checks sigops budget and signature validity but never compares witness size to the fee estimate. This is a same-leaf underpayment distinct from the documented different-leaf case (tx_builder.rs:761-762). | glm-5.3: Confirmed at 30a15c6 (wallet) and 6db34cb (miniscript), blobs matching the EXT pins. satisfaction_weight calls weight_to_satisfy_with_keys(0, |key| key.secp256k1().is_some()) (wallet/mod.rs:1798-1805): can_sign is true for ANY ECC key and shrincs_sig_size=0. weight_to_satisfy_with_keys (mr.rs:1094-1101) admits any leaf with >=k ECC keys, pricing SHRINCS slots at varint(0)+0 = 1 byte (mr.rs:253-258,302-307); mixed leaves are first-class (mr.rs:24). For multi_mr(1, cosigner-ECC, wallet-SHRINCS) at depth 0 I reproduce 67-byte satisfaction/156 WU. MrLeaf::satisfy uses any k available sigs (mr.rs:432-464), so the wallet's SHRINCS key alone satisfies the SAME leaf: sign_shrincs never reads p2mr_ecc_spend (p2mr/mod.rs:264-325,398-412); the finalizer (wallet/mod.rs:1731 -> mr.rs:1127-1153) picks the smallest satisfied witness; verify (p2mr/mod.rs:600-728) checks consensus only. Clean-room arithmetic: 5781-byte satisfaction/5870 WU (stateless 5777, no

## Supporting evidence

Use an mr() descriptor containing multi_mr(1, <co-signer ECC key>, shrincs(<wallet key>)) at depth 0 and set TxBuilder::p2mr_ecc_spend. wallet/mod.rs:1789-1806 calls weight_to_satisfy_with_keys(0, |key| key.secp256k1().is_some()); mr.rs:1082-1102 accepts the leaf and prices satisfaction at 67 bytes (65-byte ECC signature plus one empty item), giving a 156 WU witness. If only the wallet's SHRINCS key signs, MrLeaf::satisfy produces <empty ECC item><SHRINCS signature> (mr.rs:432-464,1127-1153), a 5781-byte satisfaction and 5870 WU witness with a 5777-byte stateless signature. sign_shrincs (p2mr/mod.rs:398-412), finalize_psbt and verify_p2mr_input (600-728) perform no fee/weight check. FND-047646 computes the resulting 134 vB-budgeted transaction at 1563 vB and 0.086 sat/vB at the default 1 sat/vB target.
