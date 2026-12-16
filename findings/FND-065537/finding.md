---
id: FND-065537
type: finding
title: Only_witness_utxo flag breaks crate's own documented amount-check flow for local segwit-v0 inputs
summary: The crate's shipped example signing_checks.rs documents a check_prevouts flow that requires non_witness_utxo for non-P2TR inputs. The TxBuilder::only_witness_utxo() flag strips non_witness_utxo from all local segwit-v0 inputs, causing the documented flow to fail on the crate's…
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
  blob: 4f5bac55ad034d712456f06d1a67939639d6fc8d
  lines: 1963-1969
  symbol: 'complete_transaction: local Utxo passes params.only_witness_utxo to get_psbt_input'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/wallet/mod.rs#L1963-L1969
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/wallet/mod.rs
  blob: 4f5bac55ad034d712456f06d1a67939639d6fc8d
  lines: 2028-2046
  symbol: 'Wallet::get_psbt_input: witness_utxo set, non_witness_utxo only when !is_taproot && (!is_witness || !only_witness_utxo)'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/wallet/mod.rs#L2028-L2046
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/descriptor/mod.rs
  blob: c06a0a7c97daeae2a0b82cdb6bd23ea4d35bacd9
  lines: 402-418
  symbol: DescriptorMeta::is_witness (6 segwit v0 types); is_taproot (Tr | Mr)
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/descriptor/mod.rs#L402-L418
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/wallet/tx_builder.rs
  blob: 0441f3529ca2f8b6c01bc56676cd74a7c09ab854
  lines: 780-788
  symbol: 'TxBuilder::only_witness_utxo: documented whole-PSBT size/acceptance caveat'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/wallet/tx_builder.rs#L780-L788
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/wallet/mod.rs
  blob: 4f5bac55ad034d712456f06d1a67939639d6fc8d
  lines: 3064-3071
  symbol: 'create_psbt: mandate_full_tx_for_segwit_v0 = !params.only_witness_utxo'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/wallet/mod.rs#L3064-L3071
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/p2mr/mod.rs
  blob: c96086275f1d1e0e6af53d17aea50c12005951c6
  lines: 134-152
  symbol: 'psbt_prevouts: witness_utxo returned first, non_witness_utxo only as fallback'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/p2mr/mod.rs#L134-L152
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/psbt/mod.rs
  blob: 467b9eb79536f251bf9187753063dd82cff043e3
  lines: 54-68
  symbol: 'PsbtUtils::get_utxo_for: witness_utxo alone is enough'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/psbt/mod.rs#L54-L68
- pin: PIN-EXT-ext-bdk-hashcover-miniscript
  path: src/psbt/finalizer.rs
  blob: 03da40bd8f8f53e1800aa24c088d33eddb74cf58
  lines: 114-125
  symbol: 'finalizer::get_utxo: witness_utxo first, non_witness_utxo fallback'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/6db34cb14f8b40e9a9603f52b5036f554a472d39/src/psbt/finalizer.rs#L114-L125
- pin: PIN-EXT-ext-bdk-hashcover-miniscript
  path: src/psbt/mod.rs
  blob: f6ef8a3ee0c8d2f4f2f8cff948d0d48e801d9021
  lines: 854-862
  symbol: 'PsbtExt::sighash_msg: segwit v0 amount = finalizer::get_utxo(...).value'
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/6db34cb14f8b40e9a9603f52b5036f554a472d39/src/psbt/mod.rs#L854-L862
links:
- type: about
  target: COD-bdk-hashcover-wallet-integration
- type: about
  target: PIN-EXT-ext-bdk-hashcover
- type: about
  target: PIN-EXT-ext-bdk-hashcover-miniscript
- type: about
  target: IMP-bdk-hashcover
- type: cites
  target: GRV-034320
finding_type: discrepancy
claim: When TxBuilder::only_witness_utxo(true) is used, the crate's own documented signing example (examples/signing_checks.rs) will fail its check_prevouts() for local segwit-v0 inputs because non_witness_utxo is omitted, contradicting the graveyard record's claim that 'no signer the crate ships or documents checks amounts against the previous transaction'.
targets:
- COD-bdk-hashcover-wallet-integration
- PIN-EXT-ext-bdk-hashcover
- PIN-EXT-ext-bdk-hashcover-miniscript
- IMP-bdk-hashcover
claimed_severity: medium
severity_argument: This is a medium severity discrepancy because it creates a spec/implementation mismatch where the crate's documented security flow fails under its own builder's normal configuration. This could lead to interoperability issues between components and bypass of intended amount validation for users following the documented example.
assumptions:
- The examples/signing_checks.rs file is considered shipped documentation
- Users may follow the documented example expecting it to work with the crate's builder
evidence: src/wallet/mod.rs:2039-2044 shows only_witness_utxo strips non_witness_utxo from local segwit-v0 inputs. examples/signing_checks.rs:97-133 shows check_input_amount requires non_witness_utxo for non-P2TR inputs. The test at L198-234 confirms removal of non_witness_utxo causes 'missing non_witness_utxo' error.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-034320 via promoted misalignment MIS-000985. Overturns GRV-034320 which falsely claimed no shipped signer checks amounts against previous transactions
task: TASK-911210
lease: LSE-059323
misalignment_origin:
  misalignment_id: MIS-000985
  graveyard_id: GRV-034320
  liar_model: deepseek-v4.1-flash-1214
  liar_company: DeepSeek
  original_authors:
  - 131440301
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-034320 claimed 'no signer the crate ships or documents checks amounts against the previous transaction' but examples/signing_checks.rs is a shipped, tested example that does exactly that, and its documented flow breaks under only_witness_utxo configuration.
---

## What the text says

In `src/wallet/mod.rs` (lines 1963-1969), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'no signer the crate ships or documents checks amounts against the previous transaction' but examples/signing_checks.rs is a shipped, tested example that does exactly that, and its documented flow.

## The issue

When TxBuilder::only_witness_utxo(true) is used, the crate's own documented signing example (examples/signing_checks.rs) will fail its check_prevouts() for local segwit-v0 inputs because non_witness_utxo is omitted, contradicting the graveyard record's claim that 'no signer the crate ships or documents checks amounts against the previous transaction'.

## Does it matter

This is a medium severity discrepancy because it creates a spec/implementation mismatch where the crate's documented security flow fails under its own builder's normal configuration. This could lead to interoperability issues between components and bypass of intended amount validation for users following the documented example.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-034320`
- **Misalignment ID:** `MIS-000985`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-1214`)
- **Why the liar model was wrong:** GRV-034320 claimed 'no signer the crate ships or documents checks amounts against the previous transaction' but examples/signing_checks.rs is a shipped, tested example that does exactly that, and its documented flow breaks under only_witness_utxo configuration.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-034320 concludes that no shipped or documented signer checks amounts against the previous transaction. That is wrong: examples/signing_checks.rs is a shipped, tested signing example (Cargo.toml:76-77) whose check_prevouts (L51-73) authenticates witness_utxo against non_witness_utxo or a wallet-held P2TR parent. Its check_input_amount (L97-133) requires non_witness_utxo for non-P2TR inputs, and the test at L198-234 explicitly removes non_witness_utxo from a segwit-v0 input and expects 'missing non_witness_utxo'. The real limitation is that the whole-builder only_witness_utxo workaround also disables the crate's own documented amount-check flow for every local wpkh/wsh input, not merely hypothetical third-party signers.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'no signer the crate ships or documents checks amounts against the previous transaction' (GRV-034320.md:104-110). This is false. examples/signing_checks.rs is a shipped example (Cargo.toml:76-77, test=true) whose documented main() flow runs check_prevouts before psbt.sign (L36). check_prevouts (L56-73) calls check_input_amount (L97-133) which requires non_witness_utxo for non-P2TR inputs (L105-119 fallback only allows wallet-held P2TR parent). The test test_check_prevouts_mixed_taproot_and_segwit_v0 (L198-234) explicitly removes non_witness_utxo from a segwit-v0 input and asserts 'missing non_witness_utxo'. With only_witness_utxo=true, get_psbt_input strips non_witness_utxo from all local segwit-v0 descriptors (src/wallet/mod.rs:2039-2044, is_witness covers Wpkh/ShWpkh/Wsh/ShWsh/ShWshSortedMulti/WshSortedMulti per src/descriptor/mod.rs:402-412). Thus the crate's own tested example documents a signing flow that breaks under the workaround. The record's conclusion that the consequence is 'limited to third-party signers' (L111-114) is incorrect. | glm-5.3: Independently confirmed at SatoshiPortal/bdk-hashcover 30a15c6995f0. (1) Global strip reproduces: get_psbt_input sets non_witness_utxo only when !is_taproot && (!is_witness || !only_witness_utxo) (src/wallet/mod.rs:2042-2044); is_witness covers Wpkh/ShWpkh/Wsh/ShWsh/ShWshSortedMulti/WshSortedMulti (src/descriptor/mod.rs:402-412). (2) The record's key negative claim is false. examples/signing_checks.rs exists (git blob 4cef70854cd52e0c0ebc14e4aa390dd9dbd9ca3c, verified), is registered in Cargo.toml:75-77 ([[example]] si

## Supporting evidence

Pinned commit 30a15c6995f0318682f0fbda78baf60ad2d5305c. src/wallet/mod.rs:2039-2043 sets witness_utxo for is_witness descriptors but omits non_witness_utxo when only_witness_utxo is true; descriptor/mod.rs:402-412 includes Wpkh/ShWpkh/Wsh/ShWsh/etc. examples/signing_checks.rs (git blob 4cef70854cd52e0c0ebc14e4aa390dd9dbd9ca3c): L51-73 check_prevouts, L97-133 check_input_amount, L114-120 fallback accepts only a wallet-held parent whose prevout script is_p2tr(), L198-234 test for mixed P2TR/segwit-v0 that asserts a segwit-v0 input without non_witness_utxo errors. Reproduce statically: build a wpkh PSBT with TxBuilder::only_witness_utxo(); psbt.inputs[i].non_witness_utxo is None; run the documented check_prevouts: !all_amounts_committed is true, check_input_amount finds no non_witness_utxo, the P2TR-only wallet-parent filter fails, and it returns 'input i: missing non_witness_utxo'.
