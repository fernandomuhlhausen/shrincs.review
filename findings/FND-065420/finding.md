---
id: FND-065420
type: finding
title: Generic PSBT signers enable off-chain BIP322 proof signing, consuming state counters
summary: The wallet's public PSBT signing functions accept caller-constructed virtual transactions, enabling off-chain BIP322 proof signing that consumes one state counter per distinct proof, contrary to the graveyard record's claim.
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
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 242-269
  symbol: ShrincsSigner::sign_message
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L242-L269
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 288-363
  symbol: ShrincsSigner::sign_psbt_input; the sign_message call at L347
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L288-L363
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 55-81
  symbol: StateStore::{state, reserve, mark_exhausted}
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L55-L81
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 326-346
  symbol: FileStateStore::reserve
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L326-L346
- pin: PIN-R1-net-wallet
  path: src/shrincs/mod.rs
  blob: 0eeab3a3b5d69661575eb517de06d19e8496aac3
  lines: 106-108
  symbol: TAPSCRIPT_CONTEXT
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/mod.rs#L106-L108
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 400-474
  symbol: sign_pqc; its sign_message call at L456
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L400-L474
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 78-83
  symbol: DEFAULT_MAX_LEAVES
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L78-L83
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 199-250
  symbol: Structure::{capacity, leaf_count, leaf_position}
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L199-L250
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 560-586
  symbol: sign_with_limit; the stateless branch taken whenever state_ctr is absent
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L560-L586
links:
- type: about
  target: SPC-budget
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: CON-ctx
- type: about
  target: CON-bitcoin-state-reuse
- type: about
  target: COD-net-wallet-signer
- type: cites
  target: GRV-011760
finding_type: sec
claim: At pinned commit 88a2202a, ShrincsSigner::sign_psbt_input and p2mr::sign_pqc accept any caller-built PSBT, including those representing BIP322 virtual transactions, and will consume one state counter per distinct proof via StateStore::reserve.
targets:
- SPC-budget
- PIN-R1-net-wallet
- CON-ctx
- CON-bitcoin-state-reuse
- COD-net-wallet-signer
claimed_severity: high
severity_argument: 'This is a medium severity defect per policy/severity.yaml because it reveals a misuse hazard the spec does not guard against: off-chain proof-of-reserves flows can exhaust UXMSS leaves/NV writes via public APIs, potentially degrading security margin for on-chain transactions.'
assumptions:
- Caller can construct a valid PSBT with witness_utxo pointing to the wallet's taproot leaf
- Caller has access to the wallet's public signing interface
evidence: Code inspection shows signer.rs:275-363 (sign_psbt_input) and p2mr/mod.rs:400-474 (sign_pqc) accept caller-built PSBTs; sighash.rs:86-105 computes sighash from witness_utxo without chain lookup; sign_message calls StateStore::reserve which advances the counter.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011760 via promoted misalignment MIS-000527. Overturns GRV-011760 which falsely claimed no off-chain message proof can spend a state counter.
task: TASK-909923
lease: LSE-046156
misalignment_origin:
  misalignment_id: MIS-000527
  graveyard_id: GRV-011760
  liar_model: GLM-5.3-Flash
  liar_company: Zhipu AI
  original_authors:
  - 46291310
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011760 incorrectly equated 'no dedicated BIP322 helper' with 'cannot sign BIP322 proofs', missing that generic PSBT signers provide the necessary signing surface for virtual transactions.
---

## What the text says

In `src/shrincs/signer.rs` (lines 242-269), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly equated 'no dedicated BIP322 helper' with 'cannot sign BIP322 proofs', missing that generic PSBT signers provide the necessary signing surface for virtual transactions.

## The issue

At pinned commit 88a2202a, ShrincsSigner::sign_psbt_input and p2mr::sign_pqc accept any caller-built PSBT, including those representing BIP322 virtual transactions, and will consume one state counter per distinct proof via StateStore::reserve.

## Does it matter

This is a medium severity defect per policy/severity.yaml because it reveals a misuse hazard the spec does not guard against: off-chain proof-of-reserves flows can exhaust UXMSS leaves/NV writes via public APIs, potentially degrading security margin for on-chain transactions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011760`
- **Misalignment ID:** `MIS-000527`
- **Liar model named and shamed:** **Zhipu AI** (`GLM-5.3-Flash`)
- **Why the liar model was wrong:** GRV-011760 incorrectly equated 'no dedicated BIP322 helper' with 'cannot sign BIP322 proofs', missing that generic PSBT signers provide the necessary signing surface for virtual transactions.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record confuses 'no BIP322 parser/helper' with 'cannot sign a BIP322 proof'. A BIP322 proof is a transaction-input signature over the virtual to_sign transaction. ShrincsSigner::sign_psbt/sign_psbt_input and p2mr::sign_pqc sign such caller-constructed PSBTs as soon as the supplied prevout commits to a leaf containing the signer's key, consuming one state counter per distinct proof. Separately, the public bdk_shrincs::sign/sign_with_limit API signs arbitrary messages under caller-supplied contexts and counters, so the claimed absence of any off-chain signing surface is also false at the library layer. Off-chain proof-of-reserves flows can exhaust UXMSS leaves/NV writes using the pinned code; the supposed future message-signing path already exists.

Independent confirmations: nemotron-3-ultra: First reviewer's 'misalignment' verdict is correct. The graveyard record claims 'no off-chain message-signing entry point' and 'no message proof spends a counter'. Three independent code paths contradict this at pinned commit 88a2202a: (1) ShrincsSigner::sign_psbt/sign_psbt_input (signer.rs:275-363) are public and accept any caller-built PSBT; psbt_prevouts (sighash.rs:86-105) uses witness_utxo without chain lookup; input_mux_leaves verifies control-block commitment (signer.rs:46); sign_message reserves a counter via StateStore::reserve (signer.rs:254-256). A BIP322 to_spend output paying the wallet's 0xc2 leaf can be supplied as witness_utxo, each distinct proof advances the counter. (2) p2mr::sign_pqc (p2mr/mod.rs:400-474) does the same for P2MR proprietary leaf-script entries (input_leaves at 197-222 verifies commitment). (3) bdk_shrincs::sign/sign_with_limit (crates/shrincs/src/lib.rs:535-595, 560-625) are public APIs signing arbitrary message+ctx+counter, contrary to the record's public-function inventory which omitted them. The record confuses 'no BIP322 helper' with 'cannot sign a BIP322 proof'; the generic PSBT signers already provide the signing surface. Evidence reproduce | kimi-k3.1-pro: At bdk-dev 88a2202a, BIP-322 full signing needs only a caller-built virtual to_sign input, not a dedicated message API. psbt_prevouts accepts witness_utxo without a chain/txid check (src/shrincs/sighash.rs:85-105); public sign_psbt/sign_psbt_input checks the supplied taproot commitment, computes that transaction/leaf sighash, and signs it (src/shrincs/signer.rs:29-55,275-3

## Supporting evidence

At bdk-dev 88a2202a: signer.rs:242-269 (reserve then sign), 275-363 (public sign_psbt/sign_psbt_input), 29-62 (control-block filter); sighash.rs:55-105 (virtual-transaction sighash and caller-supplied prevouts); p2mr/mod.rs:197-222,400-474 (P2MR leaf filtering and sign_pqc); crates/shrincs/src/lib.rs:535-595 (public arbitrary-message sign/sign_with_limit); verify.rs:120-230 and p2mr/mod.rs:699-800 (verification of the resulting spend). Counterexample: (1) build BIP322 to_spend whose output scriptPubKey is the wallet's P2TR 0xc2 address, and to_sign spending to_spend:0 to OP_RETURN; (2) make a PSBT for to_sign, set input witness_utxo to that to_spend output and add the valid tap_scripts leaf/control block; (3) call sign_psbt. It passes the commitment filter, computes mux_sighash over the virtual transaction, reserves Next(c), and inserts a signature. For a P2MR output, instead add the proprietary p2mr leaf-script entry (prefix 'p2mr', subtype 0, key=control block, value=leaf script; psbt_leaf_script_key in miniscript mr.rs:883-888) and call sign_pqc. Assemble <signature, script, control block>; verify_p2mr_input(to_sign,0,[to_spend.output[0]]) accepts it. Fresh BIP322 messages repeat with successive counters until stateless fallback.
