---
id: FND-065535
type: finding
title: ANYONECANPAY sighash with false witness_utxo on other input bypasses fee verification
summary: When a P2MR input uses ANYONECANPAY sighash, a false witness_utxo amount on another input yields a valid signature while fee_amount reports incorrect fee, contradicting claimed no-hidden-fee property.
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
  path: src/p2mr/mod.rs
  blob: c96086275f1d1e0e6af53d17aea50c12005951c6
  lines: 134-197
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/p2mr/mod.rs#L134-L197
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/p2mr/mod.rs
  blob: c96086275f1d1e0e6af53d17aea50c12005951c6
  lines: 263-300
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/p2mr/mod.rs#L263-L300
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/psbt/mod.rs
  blob: 467b9eb79536f251bf9187753063dd82cff043e3
  lines: 23-81
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/psbt/mod.rs#L23-L81
links:
- type: about
  target: COD-bdk-hashcover-p2mr-sign
- type: about
  target: PIN-EXT-ext-bdk-hashcover
- type: about
  target: IMP-bdk-hashcover
- type: cites
  target: GRV-032667
finding_type: sec
claim: In bdk-hashcover at PIN-EXT-ext-bdk-hashcover, psbt_prevouts returns witness_utxo without cross-check; psbt_sighash_type accepts ANYONECANPAY; sign_matching_keys passes Prevouts::All to p2mr_sighash regardless of sighash type. Under BIP341, ANYONECANPAY commits only to the current input's prevout, allowing a valid signature while fee_amount uses a false witness_utxo amount on another input.
targets:
- COD-bdk-hashcover-p2mr-sign
- PIN-EXT-ext-bdk-hashcover
- IMP-bdk-hashcover
claimed_severity: medium
severity_argument: This is a medium severity defect because it allows fee deception in a valid transaction under spec-permitted conditions, contradicting a claimed security property. The core unforgeability property remains intact, but the fee verification fails.
assumptions:
- BIP341 sighash semantics are correctly implemented in rust-bitcoin 0.32.8
- The attacker controls another input with a fabricated witness_utxo
- The signer uses AllPlusAnyoneCanPay sighash type
evidence: Code at src/p2mr/mod.rs shows psbt_prevouts returns witness_utxo unchecked; psbt_sighash_type accepts ANYONECANPAY; sign_matching_keys passes Prevouts::All. BIP341 commits only to signed input's prevout under ANYONECANPAY. Concrete PSBT example demonstrates fee_amount discrepancy with valid signature.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-032667 via promoted misalignment MIS-000954. Overturns GRV-032667 which claimed 'No fee deception leads to a valid transaction'. No existing FND covers this exact defect.
task: TASK-911114
lease: LSE-057805
misalignment_origin:
  misalignment_id: MIS-000954
  graveyard_id: GRV-032667
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 23396902
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-032667 falsely claimed a fabricated witness_utxo always yields an invalid signature, ignoring ANYONECANPAY sighash where only the signed input's prevout is committed, allowing valid signatures with false fee reporting on other inputs.
---

## What the text says

In `src/p2mr/mod.rs` (lines 134-197), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed a fabricated witness_utxo always yields an invalid signature, ignoring ANYONECANPAY sighash where only the signed input's prevout is committed, allowing valid signatures with false fee reporting on.

## The issue

In bdk-hashcover at the prior analysis, psbt_prevouts returns witness_utxo without cross-check; psbt_sighash_type accepts ANYONECANPAY; sign_matching_keys passes Prevouts::All to p2mr_sighash regardless of sighash type. Under BIP341, ANYONECANPAY commits only to the current input's prevout, allowing a valid signature while fee_amount uses a false witness_utxo amount on another input.

## Does it matter

This is a medium severity defect because it allows fee deception in a valid transaction under spec-permitted conditions, contradicting a claimed security property. The core unforgeability property remains intact, but the fee verification fails.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-032667`
- **Misalignment ID:** `MIS-000954`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-032667 falsely claimed a fabricated witness_utxo always yields an invalid signature, ignoring ANYONECANPAY sighash where only the signed input's prevout is committed, allowing valid signatures with false fee reporting on other inputs.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record must distinguish a false prevout on the signed input (which invalidates the signature) from a false prevout on another input under ANYONECANPAY (which is not signed). In the latter case the signature can be valid on chain while fee_amount reports a false figure from witness_utxo. The missing non_witness_utxo cross-check therefore does not always reduce to an invalid signature or merely wasted state; the claimed no-hidden-fee property is false.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims 'No fee deception leads to a valid transaction' but misses the ANYONECANPAY case. At bdk-hashcover 30a15c69: psbt_prevouts (src/p2mr/mod.rs:134-153) returns witness_utxo without cross-check; psbt_sighash_type (L155-166) accepts AllPlusAnyoneCanPay; sign_matching_keys (L289) passes Prevouts::All to p2mr_sighash regardless of sighash type. Under BIP341, ANYONECANPAY commits only the current input's amount/scriptPubKey. A PSBT with input 0 (victim, truthful witness_utxo 100000, sighash AllPlusAnyoneCanPay) and input 1 (attacker, fabricated witness_utxo 160000, real 200000, no non_witness_utxo) yields fee_amount=10000 (displayed) but real fee=50000. Victim's signature is valid on chain (commits only to input 0), attacker signs input 1 normally. get_utxo_for (src/psbt/mod.rs:59-66) returns the fabricated witness_utxo for input 1, so fee_amount uses the false amount. This is a valid transaction with fee deception, contradicting the record's conclusion. | glm-5.3: Verified at bdk-hashcover 30a15c69 (blobs match the pin). psbt_prevouts returns witness_utxo unchecked (src/p2mr/mod.rs:141-143); psbt_sighash_type accepts 0x81 AllPlusAnyoneCanPay via taproot_hash_ty (L155-166; rust-bitcoin 0.32.8 psbt/map/input.rs:200-206); sign_matching_keys passes Prevouts::All (src/p2mr/mod.rs:286-293). In rust-bitcoin 0.32.8 (Cargo.toml:25) taproot_encode_signing_data_to hashes all prevout amounts/scripts only when !anyone_can_pay (sighash.rs:618-627); under ACP it commits solely to the signed input's outpoint/amount/script/sequence (652-658), and Prevouts::check_all checks length only (206-213). get_utxo_for returns witness_utxo verbatim when alone (src/psbt/mod.rs:65) and fee_amount sums it (70-80). So the record's step 'witness_utxo-only fee wrong => signature invalid' (line 66) fails: fabricated witness

## Supporting evidence

Pinned code: src/p2mr/mod.rs:134-166 (unverified witness_utxo and acceptance of ANYONECANPAY), L278-294 (all prevouts passed to p2mr_sighash), src/psbt/mod.rs:59-80 (witness_utxo-only fee lookup). Concrete PSBT: input 0 is the signer's P2MR input with truthful witness_utxo 100000 and sighash type AllPlusAnyoneCanPay (0x81); input 1 has actual prevout 200000 but only a fabricated witness_utxo 160000; outputs total 250000. fee_amount reports 10000, while the actual fee is 50000. Under BIP341/rust-bitcoin 0.32.8 sighash.rs:647-658, input 0's signature commits only to its own outpoint, truthful amount/script and sequence; the false input-1 amount is omitted, so the signature remains valid with the real input-1 prevout on chain. Input 1 can then be signed normally by its owner.
