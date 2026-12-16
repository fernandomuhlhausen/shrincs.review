---
id: FND-065416
type: finding
title: SighashCache per-signature rehashing ignores PSBT sibling prevout script size, enabling 6GB SHA-256 input
summary: The wallet's per-signature fresh SighashCache hashes full PSBT prevout scripts, not bounded by transaction weight. A standard-weight transaction with large sibling scripts can cause ~6GB SHA-256 input vs. claimed 83MB ceiling.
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
baseline: R3
pins:
- pin: PIN-R3-net-wallet
  path: src/shrincs/sighash.rs
  blob: 7ae0056f1f21b005f37f6477382342f3b8c001c3
  lines: 49-83
  symbol: mux_sighash
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/sighash.rs#L49-L83
- pin: PIN-R3-net-wallet
  path: src/shrincs/sighash.rs
  blob: 7ae0056f1f21b005f37f6477382342f3b8c001c3
  lines: 85-105
  symbol: psbt_prevouts
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/sighash.rs#L85-L105
- pin: PIN-R3-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 175-191
  symbol: p2mr_sighash
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L175-L191
- pin: PIN-R3-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 498-537
  symbol: 'check_signature: size checks before the signature message'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L498-L537
- pin: PIN-R3-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 699-797
  symbol: verify_p2mr_input
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L699-L797
- pin: PIN-R3-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 800-818
  symbol: verify_finalized_psbt_input
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L800-L818
links:
- type: about
  target: COD-net-wallet-sighash
- type: about
  target: PIN-R3-net-wallet
- type: about
  target: COD-net-wallet-p2mr-check
- type: cites
  target: GRV-023189
finding_type: impl-bug
claim: The bdk-dev wallet's mux_sighash creates a fresh SighashCache per signature, hashing all PSBT prevout scripts fully. A 399,994 WU transaction with 497 P2MR inputs and 1,215 other inputs with 10,000-byte prevout scripts yields ~12.25MB per signature call and ~6.09GB total SHA-256 input, invalidating GRV-023189's 83MB ceiling.
targets:
- COD-net-wallet-sighash
- PIN-R3-net-wallet
- COD-net-wallet-p2mr-check
claimed_severity: high
severity_argument: This is a medium severity implementation defect because it creates a resource-exhaustion vector where adversarial PSBT data can cause excessive SHA-256 hashing far beyond spec expectations. While core security properties remain intact, the discrepancy between claimed bounds and actual behavior is substantial.
assumptions:
- PSBT prevout scripts can be arbitrarily large
- Sibling inputs are not validated as P2MR
- Transaction weight calculation excludes prevout script size
evidence: Code inspection shows mux_sighash creates fresh SighashCache per call, psbt_prevouts clones all PSBT prevouts unchanged, and verify_p2mr_input only checks current input. Arithmetic demonstrates 399,994 WU transaction yields 6.09GB SHA-256 input vs. claimed 83MB.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-023189 via promoted misalignment MIS-000444. Overturns GRV-023189 which claimed 'for any transaction within the standard weight the repeated hashing is at most 83 MB'. No existing FND covers this exact defect.
task: TASK-909723
lease: LSE-045038
misalignment_origin:
  misalignment_id: MIS-000444
  graveyard_id: GRV-023189
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 81634424
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-023189 incorrectly assumed prevout scripts are bounded at 34 bytes and that transaction weight bounds all SHA-256 input. It failed to recognize PSBT sibling prevout scripts are hashed in full but not charged in spending transaction weight.
---

## What the text says

In `src/shrincs/sighash.rs` (lines 49-83), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed prevout scripts are bounded at 34 bytes and that transaction weight bounds all SHA-256 input. It failed to recognize PSBT sibling prevout scripts are hashed in full.

## The issue

The bdk-dev wallet's mux_sighash creates a fresh SighashCache per signature, hashing all PSBT prevout scripts fully. A 399,994 WU transaction with 497 P2MR inputs and 1,215 other inputs with 10,000-byte prevout scripts yields ~12.25MB per signature call and ~6.09GB total SHA-256 input, invalidating the prior analysis's 83MB ceiling.

## Does it matter

This is a medium severity implementation defect because it creates a resource-exhaustion vector where adversarial PSBT data can cause excessive SHA-256 hashing far beyond spec expectations. While core security properties remain intact, the discrepancy between claimed bounds and actual behavior is substantial.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023189`
- **Misalignment ID:** `MIS-000444`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** GRV-023189 incorrectly assumed prevout scripts are bounded at 34 bytes and that transaction weight bounds all SHA-256 input. It failed to recognize PSBT sibling prevout scripts are hashed in full but not charged in spending transaction weight.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The conclusion not to file rests on an invalid weight-based bound. The extra hashing is not bounded by 83I for general PSBTs: every signature also re-hashes arbitrary-length sibling prevout scripts, which transaction weight does not charge. A sub-400,000-WU transaction can therefore cause about 6.09 GB of SHA-256 input, making the same fresh-SighashCache performance defect materially larger than the record states.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims 'For a transaction within the standard weight the repeated hashing is at most about 83 MB in total' based on 83 bytes per input (36 prevout + 4 sequence + 8 amount + 35 scriptPubKey for 34-byte scripts). However, bitcoin crate 0.32.8's taproot_cache (bitcoin/src/crypto/sighash.rs:1082-1095) hashes the full serialized scriptPubKey for each prevout including compactsize length. The wallet's mux_sighash (src/shrincs/sighash.rs:61) creates a fresh SighashCache per signature, and psbt_prevouts (src/shrincs/sighash.rs:86-105) clones all PSBT prevouts unchanged. verify_p2mr_input (src/p2mr/mod.rs:711-712) only checks the current input's prevout is P2MR, not sibling prevouts. A 399,994 WU transaction with 497 P2MR inputs and 1,215 other inputs carrying 10,000-byte prevout scripts yields ~12.25 MB per signature call and ~6.09 GB total, far exceeding 83 MB. The weight-based bound is invalid; the conclusion not to file rests on a false premise. | glm-5.3: Confirmed at bdk-dev 88a2202a (blob hashes match the pin) and rust-bitcoin 0.32.8 (4668580, named in Cargo.toml:27). (1) mux_sighash makes a fresh SighashCache::new(tx) per call (src/shrincs/sighash.rs:61). (2) psbt_prevouts clones every input's witness_utxo TxOut with no script-size bound (sighash.rs:86-105); PSBT decode imposes none. (3) verify_p2mr_input checks only the current prevout is P2MR (src/p2mr/mod.rs:704-713) and passes Prevouts::All(prevouts) to each per-element sighash (mod.rs:744,749-764); no I/O bounds in 699-818. (4) For Default/non-ACP sighash, rust-bitcoin computes common_cache (outpoints 36B + sequences 4B per input, all outputs) and taproot_cache (prevout amounts 8B + scriptPubKeys CompactSize+bytes) per fresh cache (bitcoin/src/crypto/sighash.rs:618-627,1048-1064,1082-1094). (5) Arithmetic reproduces exactly: 497x401 + 1215x165 + 222 = 399,994 WU <= 400,000; p

## Supporting evidence

At bdk-dev 88a2202a, use one 34-byte output, 497 P2MR ECC inputs each with one valid default 132-byte P-521 signature (68-byte pk_mr script, 33-byte control block, 237-byte witness, 401 WU/input), and 1,215 other inputs with empty scriptSig/witness (165 WU/input) whose PSBT prevouts have 10,000-byte scriptPubKeys. Fixed tx fields plus marker/flag add 222 WU: 497*401 + 1215*165 + 222 = 399,994 WU. For each of 497 signatures, SHA input is 497*83 + 1215*(36+4+8+3+10000) + 43 + 212 = 12,253,471 bytes (CompactSize is 3 bytes at script length 10,000). Total = 497*12,253,471 = 6,089,975,087 bytes. rust-bitcoin 0.32.8 bitcoin/src/crypto/sighash.rs:1048-1064 and 1082-1094 perform these loops; bdk-dev discards the cache after each call.
