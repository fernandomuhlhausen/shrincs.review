---
id: FND-065307
type: finding
title: Bdk-dev fee bump underprices foreign P2MR inputs using old witness weight
summary: Wallet::build_fee_bump prices foreign P2MR inputs using the original witness weight, not the stateless maximum. If an external owner re-signs statelessly, the fee target remains based on the smaller old witness, causing underpayment.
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
baseline: R4
pins:
- pin: PIN-R4-net-node
  path: src/crypto/shrincs.h
  blob: 16941605aee7d1070b8108bc58901f2144aadc83
  lines: 25-31
  symbol: STATEFUL_SIGNATURE_SIZE_MIN 548, STATEFUL_SIGNATURE_SIZE_MAX 4619, STATELESS_SIGNATURE_SIZE 5777
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.h#L25-L31
- pin: PIN-R4-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 47-55
  symbol: FXMSS_HEIGHT 255, FXMSS_INDEX_BITS 64; static_assert deriving 4619
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L47-L55
- pin: PIN-R4-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1884-1888
  symbol: 'IsShrincsSignatureSize (the only use of the 4619 bound: a validity check)'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1884-L1888
- pin: PIN-R4-net-node
  path: src/script/sign.cpp
  blob: defaf4c9c3bc2d2e78ba837cfd02c62e4cea8685
  lines: 655-660
  symbol: 'SignStep: WITNESS_V2_P2MR returns false (signing not implemented)'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sign.cpp#L655-L660
- pin: PIN-R4-net-node
  path: src/script/descriptor.cpp
  blob: 211ccc956cbdcd119b8f505ec252b3ea9e0a23db
  lines: 1077-1084
  symbol: DescriptorImpl::MaxSatisfactionWeight default returns no value
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/descriptor.cpp#L1077-L1084
- pin: PIN-R4-net-node
  path: src/script/descriptor.cpp
  blob: 211ccc956cbdcd119b8f505ec252b3ea9e0a23db
  lines: 2946-2954
  symbol: 'InferScript fallback: addr() or raw() for scripts it cannot solve'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/descriptor.cpp#L2946-L2954
- pin: PIN-R4-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 306-308
  symbol: 'No signing in the node: wallet, descriptors, PSBT know nothing of P2MR'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L306-L308
- pin: PIN-R4-net-wallet
  path: src/wallet/tx_builder.rs
  blob: 6a1ab40796e481416528f9042deca892b236aa26
  lines: 718-751
  symbol: TxBuilder::shrincs_signature_size (default stateless 5778 bytes; larger signatures pay a lower fee rate)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/tx_builder.rs#L718-L751
- pin: PIN-R4-net-wallet
  path: src/wallet/mod.rs
  blob: 4c8fa002cf9702d5083f42ec304a3e9823705ce6
  lines: 1786-1812
  symbol: 'Wallet::satisfaction_weight (None: largest possible signature)'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/mod.rs#L1786-L1812
- pin: PIN-R4-net-wallet
  path: src/wallet/mod.rs
  blob: 4c8fa002cf9702d5083f42ec304a3e9823705ce6
  lines: 1558-1568
  symbol: 'Wallet::build_fee_bump: satisfaction_weight(keychain, None, false) for original inputs'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/mod.rs#L1558-L1568
- pin: PIN-R4-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 201-234
  symbol: ShrincsSigner::next_signature_sizes, max_next_signature_size
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L201-L234
- pin: PIN-R4-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 64-90
  symbol: STATELESS_SIGNATURE_SIZE, STATEFUL_SIGNATURE_SIZE_MIN/MAX, MAX_SIGNATURE_SIZE, FXMSS_HEIGHT 255
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L64-L90
- pin: PIN-R4-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 251-284
  symbol: 'Structure::signature_size, signature_len_from_indicator (no usable counter: stateless)'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L251-L284
- pin: PIN-R4-net-wallet
  path: examples/p2mr_signet.rs
  blob: 31dd1b092a5ea646e38bfa31f990ca9b59903115
  lines: 273-284
  symbol: 'example: shrincs_signature_size(max_next_signature_size(inputs)) before finish and sign_pqc'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L273-L284
- pin: PIN-R4-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 984-988
  symbol: 'Mr::max_weight_to_satisfy: every SHRINCS signature assumed stateless'
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L984-L988
- pin: PIN-R4-net-miniscript
  path: src/descriptor/mux.rs
  blob: 30c328b506f74a5de3cf6f6a0468747a2bf729ad
  lines: '57'
  symbol: SHRINCS_MAX_SIGNATURE_SIZE = 5777
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mux.rs#L57
links:
- type: about
  target: IMP-net-node
- type: about
  target: PIN-R4-net-node
- type: about
  target: PIN-R4-net-wallet
- type: about
  target: PIN-R4-net-miniscript
- type: about
  target: COD-net-node-shrincs-api
- type: about
  target: IMP-net-wallet
- type: about
  target: COD-net-wallet-signer
- type: cites
  target: GRV-024386
finding_type: impl-bug
claim: In bdk-dev commit 88a2202a, Wallet::build_fee_bump's foreign-input branch (for inputs absent from txout_index) sets satisfaction_weight from the serialized old scriptSig+witness, not the stateless maximum. shrincs_signature_size only updates Utxo::Local entries. A stateless re-signature of a foreign P2MR input can grow the witness by ~5,229 WU while the fee target remains at the old weight.
targets:
- IMP-net-node
- PIN-R4-net-node
- PIN-R4-net-wallet
- PIN-R4-net-miniscript
- COD-net-node-shrincs-api
- IMP-net-wallet
- COD-net-wallet-signer
claimed_severity: medium
severity_argument: This is a measurable loss of security margin where fee targets become inaccurate, potentially causing transaction replacement failures or delays. The spec permits stateless re-signing, and the implementation fails to account for this growth for foreign inputs.
assumptions:
- External signer provides a stateless signature
- Foreign P2MR input uses a compact stateful signature initially
- bdk-dev's build_fee_bump is used for fee bumping
evidence: Code inspection shows build_fee_bump's foreign branch uses old witness weight (src/wallet/mod.rs:1586-1589). shrincs_signature_size only updates local inputs (tx_builder.rs:742). Arithmetic shows growth from ~639 WU to ~5,868 WU per input.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-024386 via promoted misalignment MIS-000329. Overturns GRV-024386 which claimed only smaller caller hints or node psbtbumpfee could underpay. Distinct from FND-039468 and FND-039926 which address different aspects of fee bumping.
task: TASK-909539
lease: LSE-043311
misalignment_origin:
  misalignment_id: MIS-000329
  graveyard_id: GRV-024386
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 2301075
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-024386 falsely claimed build_fee_bump gives each original input the stateless maximum size, missing the foreign-input branch that uses old witness weight. Its conclusion that only two paths could underpay was incomplete.
---

## What the text says

In `src/crypto/shrincs.h` (lines 25-31), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed build_fee_bump gives each original input the stateless maximum size, missing the foreign-input branch that uses old witness weight. Its conclusion that only two paths could underpay was.

## The issue

In bdk-dev commit 88a2202a, Wallet::build_fee_bump's foreign-input branch (for inputs absent from txout_index) sets satisfaction_weight from the serialized old scriptSig+witness, not the stateless maximum. shrincs_signature_size only updates Utxo::Local entries. A stateless re-signature of a foreign P2MR input can grow the witness by ~5,229 WU while the fee target remains at the old weight.

## Does it matter

This is a measurable loss of security margin where fee targets become inaccurate, potentially causing transaction replacement failures or delays. The spec permits stateless re-signing, and the implementation fails to account for this growth for foreign inputs.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-024386`
- **Misalignment ID:** `MIS-000329`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-024386 falsely claimed build_fee_bump gives each original input the stateless maximum size, missing the foreign-input branch that uses old witness weight. Its conclusion that only two paths could underpay was incomplete.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

GRV-024386 incorrectly rules out every bdk path except smaller caller hints. Its build_fee_bump foreign-input branch prices the previous witness and is not repaired by shrincs_signature_size, which updates only local inputs. A stateful-to-stateless external re-signature can therefore grow the replacement by 5,229 WU per pure SHRINCS input while its fee target remains based on the old witness. The concrete defect is missing variable-size P2MR headroom for foreign inputs in bdk-dev, analogous to but distinct from the already filed node psbtbumpfee issue.

Independent confirmations: nemotron-3-ultra: The graveyard record claims only two paths can cause a stateless fallback to underpay: (1) a smaller caller hint to bdk-dev, or (2) the node's psbtbumpfee reusing an old witness. It misses a third: bdk-dev's build_fee_bump for foreign P2MR inputs. At PIN-R1-net-wallet src/wallet/mod.rs:1547-1600, build_fee_bump classifies inputs not in the descriptor index as Utxo::Foreign and sets satisfaction_weight from the serialized old scriptSig+witness (lines 1586-1589). At src/wallet/tx_builder.rs:735-749, shrincs_signature_size only updates Utxo::Local entries (line 742). Thus a collaborative fee bump of a transaction with a foreign P2MR input prices the replacement using the old witness (e.g., 549-byte depth-1 stateful signature = ~640 WU), but if the external owner re-signs statelessly (5,778 bytes = ~5,868 WU), the fee target stays at the old weight, underpaying by ~5,229 WU per input. This is distinct from FND-029897 (node psbtbumpfee) and FND-014289 (stale local hints). The graveyard record's 'no defect here' conclusion is wrong; the defect is real, in scope, and changes the record's conclusion. | glm-5.3: Confirmed at bdk-dev 88a2202a (pins/PIN-R1-net-wallet). (1) build_fee_bump's foreign branch prices an original input absent from txout_index at the OLD witness length (src/wallet/mod.rs:1575-1599); line 1564's stateless max applies only to Utxo::Local. The record's 'build_fee_bump gives each original input ... the largest size' and the summary's 'Only a smaller caller hint, or the node's psbtbumpfee, can underpay' are false. (2) shrincs_signature_size reweights only Utxo::Local (tx_builder.rs:741-748), so no hint fixes a foreign input. (3) The fee comes from these weights (coin_selection.rs:341,352), so a stateless re-sign after a compact stateful original underpays

## Supporting evidence

Pinned wallet src/wallet/mod.rs:1547-1600 (old-witness Foreign weight), :2003-2020 (foreign PSBT completion), and src/wallet/tx_builder.rs:735-749 (Local-only reweighting). Reproduce from source: register the foreign output/full parent as required by mod.rs:1447-1461; bump an unconfirmed collaborative transaction whose foreign P2MR input uses a 51-byte <49-byte-key> OP_CHECKSIG script, 33-byte control block and 549-byte depth-1 SHRINCS signature; enable only_witness_utxo if no full parent is supplied; merge the external owner's leaf records and re-sign statelessly. Serialized old witness = 1+(3+549)+(1+51)+(1+33)=639 WU; new = 1+(3+5778)+52+34=5868 WU. The 5229-WU growth is absent from the estimate. The empty scriptSig term cancels.
