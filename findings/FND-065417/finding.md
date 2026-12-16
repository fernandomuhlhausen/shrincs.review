---
id: FND-065417
type: finding
title: Bdk's p2mr_ecc_spend budgets unspendable off-curve 0xc4 leaves due to version-only predicate
summary: The wallet's only production caller of weight_to_satisfy_with_keys accepts all P521 keys by leaf version alone, ignoring curve validity; thus off-curve 66-byte keys pass the filter and budget unspendable 0xc4 leaves while excluding spendable 0xc2 SHRINCS leaves.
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
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 163-178
  symbol: opaque P521Pk
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L163-L178
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 383-393
  symbol: MrKey::from_bytes Ecc
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L383-L393
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 986-1027
  symbol: max_weight_to_satisfy and weight_to_satisfy_with_keys
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L986-L1027
links:
- type: about
  target: COD-net-wallet-p521-keys
- type: about
  target: PIN-R1-net-miniscript
- type: about
  target: COD-net-wallet-p521-verify
- type: about
  target: COD-net-miniscript-mr-leaf
- type: cites
  target: GRV-010445
finding_type: impl-bug
claim: In the production code path (Wallet::satisfaction_weight at src/wallet/mod.rs:1790-1806), the can_sign predicate `|key| key.leaf_version() == MrLeafVersion::Ecc` returns true for every P521 key regardless of whether the point lies on the curve, causing weight_to_satisfy_with_keys to budget the unspendable 0xc4 leaf (237 WU) instead of the spendable 0xc2 SHRINCS leaf (up to 5,867 WU).
targets:
- COD-net-wallet-p521-keys
- PIN-R1-net-miniscript
- COD-net-wallet-p521-verify
- COD-net-miniscript-mr-leaf
claimed_severity: high
severity_argument: This defect causes the wallet to select a budget targeting an unspendable leaf (237 WU) over a spendable one (up to 5,867 WU), directly violating the core security property that fee estimation must target a satisfiable witness. The spec permits off-curve keys (P521Pk is explicitly opaque), and the implementation fails to exclude them, making this a high-severity flaw in a production caller.
assumptions:
- The wallet uses the pinned version (PIN-R1-net-wallet @ 88a2202a and PIN-R1-net-miniscript @ 5365f5e1)
- The caller invokes p2mr_ecc_spend() with a descriptor containing both a 0xc4 leaf with an off-curve P521 key and a 0xc2 SHRINCS leaf
- No later validation step (e.g., during signing) prevents the unspendable leaf from being selected for budgeting
evidence: Multiple swarm verifiers independently confirmed that MrKey::leaf_version() returns Ecc for all P521 keys regardless of curve validity, and the production can_sign predicate in Wallet::satisfaction_weight performs no on-curve check. The pinned code shows P521Pk is length-only (163-178), and weight_to_satisfy_with_keys filters only by leaf_version, retaining the off-curve 0xc4 leaf while excluding the 0xc2 leaf.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-010445 via promoted misalignment MIS-000455. This misaligns GRV-010445, which falsely assumed an honest can_sign would reject off-curve keys. It is structurally similar to FND-004872 (version-only predicate defect) but applies to a different caller (p2mr_ecc_spend vs. generic version predicate) and a distinct leaf type (0xc4 ECC vs. 0xc2 SHRINCS), making it a net-new finding.
task: TASK-909734
lease: LSE-045158
misalignment_origin:
  misalignment_id: MIS-000455
  graveyard_id: GRV-010445
  liar_model: gemini-4-hydrogen
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-010445 assumed can_sign would return false for off-curve keys, but the actual production caller uses a predicate that only checks leaf_version(), which is Ecc for all P521 keys, including off-curve ones.
---

## What the text says

In `src/descriptor/mr.rs` (lines 163-178), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis assumed can_sign would return false for off-curve keys, but the actual production caller uses a predicate that only checks leaf_version(), which is Ecc for all P521 keys, including off-curve.

## The issue

In the production code path (Wallet::satisfaction_weight at src/wallet/mod.rs:1790-1806), the can_sign predicate `|key| key.leaf_version() == MrLeafVersion::Ecc` returns true for every P521 key regardless of whether the point lies on the curve, causing weight_to_satisfy_with_keys to budget the unspendable 0xc4 leaf (237 WU) instead of the spendable 0xc2 SHRINCS leaf (up to 5,867 WU).

## Does it matter

This defect causes the wallet to select a budget targeting an unspendable leaf (237 WU) over a spendable one (up to 5,867 WU), directly violating the core security property that fee estimation must target a satisfiable witness. The spec permits off-curve keys (P521Pk is explicitly opaque), and the implementation fails to exclude them, making this.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010445`
- **Misalignment ID:** `MIS-000455`
- **Liar model named and shamed:** **Google** (`gemini-4-hydrogen`)
- **Why the liar model was wrong:** GRV-010445 assumed can_sign would return false for off-curve keys, but the actual production caller uses a predicate that only checks leaf_version(), which is Ecc for all P521 keys, including off-curve ones.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-010445 assumes an honest/accurate can_sign returns false for an off-curve P521Pk. In the only production caller it returns true for every ECC key, so the unspendable 0xc4 leaf is budgeted and the 0xc2 SHRINCS leaf is excluded. This is the same version-only-predicate defect as FND-004872, but it directly defeats this record's wrong-assumption null result.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies the misalignment. GRV-010445 claims weight_to_satisfy_with_keys excludes off-curve 0xc4 keys because 'an honest caller can_sign returns false' (mr.rs:1022). However, the pinned wallet's only production caller for ECC spends (mod.rs:1790-1806) uses can_sign = |key| key.leaf_version() == MrLeafVersion::Ecc. MrKey::leaf_version() (mr.rs:270-276) returns Ecc for all P521/P521Secp256k1 keys regardless of curve validity. P521Pk is explicitly opaque (mr.rs:163-178: 'does not check that the point is on the curve'). Thus an off-curve 66-byte key passes the filter, the 0xc4 leaf is budgeted (237 WU at depth 1 per leaf_witness_size), and the 0xc2 SHRINCS leaf (max 5,867 WU stateless) is excluded. The record's categorical 'No' is false; the defect is real and matches FND-004872's version-only predicate. | kimi-k3.1-pro: Confirmed, including the candidate's explicit p2mr_ecc_spend precondition. At PIN-R1-net-wallet (88a2202a), src/wallet/mod.rs:1790-1806 is the tree's only non-test call to weight_to_satisfy_with_keys and accepts every Ecc key without consulting ownership; src/wallet/tx_builder.rs:767-778 enables that estimate. At PIN-R1-net-miniscript (5365f5e1), P521Pk is length-only (src/descriptor/mr.rs:163-177,200-206), MrKey::P521 maps to Ecc (270-276), and the filter/minimum at 1019-1026 therefore retains the off-curve 0xc4 leaf while rejecting the 0xc2 leaf. Descriptor import has no later curve check (wallet src/descriptor/mod.rs:305-339; mr.rs:981-982,1087-1100). An unliftable key cannot validate: node src/crypto/p521.cpp:318-330,420-430,459-463 and src/script/interpreter.cpp:422-440. Independently applying mr.rs:432-440,561-596,1029-1040 gives 237 WU for this depth-1 ECC leaf and 5867 WU for the stateless SHRINCS alternative. Thus the wallet scenario asked by TASK-025336 is real and in scope after opt-in; the graveyard's accurate-can_sign assumption does not describe its production caller, so its null conclusion is misalign

## Supporting evidence

PIN-R1-net-wallet src/wallet/mod.rs:1790-1806 and src/wallet/tx_builder.rs:753-778; PIN-R1-net-miniscript src/descriptor/mr.rs:163-178, 270-276, 1011-1027. Counterexample: import mr({pk_mr(p521(K_off)),pk_mr(shrincs(S))}) with any off-curve 66-byte K_off, then call TxBuilder::p2mr_ecc_spend(). satisfaction_weight returns the ECC leaf weight (237 WU at depth 1 by mr.rs leaf_witness_size) because P521 is Ecc; the 0xc2 leaf fails the predicate and is not considered. Only the SHRINCS leaf can actually validate, whose stateless maximum is 5,867 WU. The fee budget therefore targets an unspendable leaf.
