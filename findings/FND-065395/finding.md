---
id: FND-065395
type: finding
title: Early finalization with invalid SHRINCS signature locks out needed BIP 340 signature
summary: Wallet finalization logic incorrectly accepts invalid/stale SHRINCS signatures to satisfy mux leaf threshold, creating unspendable witness and preventing addition of required BIP 340 signature.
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
- pin: PIN-R4-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 386-472
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L386-L472
- pin: PIN-R4-net-wallet
  path: src/wallet/mod.rs
  blob: 4c8fa002cf9702d5083f42ec304a3e9823705ce6
  lines: 1687-1784
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/mod.rs#L1687-L1784
- pin: PIN-R4-net-miniscript
  path: src/descriptor/mux.rs
  blob: 30c328b506f74a5de3cf6f6a0468747a2bf729ad
  lines: 386-422
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mux.rs#L386-L422
links:
- type: about
  target: COD-net-wallet-schnorr
- type: about
  target: PIN-R4-net-wallet
- type: about
  target: PIN-R4-net-miniscript
- type: cites
  target: GRV-023330
finding_type: impl-bug
claim: MuxLeaf::satisfy selects k smallest signatures without validation; an invalid/stale SHRINCS signature can complete the k-count, trigger finalization, clear signing fields, and cause sign_mux_schnorr to skip, permanently locking out a needed BIP 340 signature.
targets:
- COD-net-wallet-schnorr
- PIN-R4-net-wallet
- PIN-R4-net-miniscript
claimed_severity: high
severity_argument: This is high severity because it creates a permanent unspendable condition for funds under spec-permitted inputs. The wallet loses ability to sign a required component, violating the core property that a valid spend path must remain available.
assumptions:
- SHRINCS signatures in PSBT may be invalid or stale
- Wallet follows documented flow of sign then finalize
evidence: 'Code inspection shows MuxLeaf::satisfy counts entries without validation, Wallet::try_finalize_psbt_with finalizes on satisfy Ok, clears signing fields, and sign_mux_schnorr skips finalized inputs. Counterexample: multi_mux(2, valid S1, invalid S2) finalizes to unspendable witness.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-023330 via promoted misalignment MIS-000255. Overturns GRV-023330 which falsely claimed early finalization only costs fees and never locks out needed BIP 340 signatures.
task: TASK-909371
lease: LSE-041749
misalignment_origin:
  misalignment_id: MIS-000255
  graveyard_id: GRV-023330
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-023330 assumed finalization only occurs with valid signatures, but the code finalizes based on entry count/length without validation, allowing invalid entries to trigger destructive finalization.
---

## What the text says

In `src/shrincs/signer.rs` (lines 386-472), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis assumed finalization only occurs with valid signatures, but the code finalizes based on entry count/length without validation, allowing invalid entries to trigger destructive finalization.

## The issue

MuxLeaf::satisfy selects k smallest signatures without validation; an invalid/stale SHRINCS signature can complete the k-count, trigger finalization, clear signing fields, and cause sign_mux_schnorr to skip, permanently locking out a needed BIP 340 signature.

## Does it matter

This is high severity because it creates a permanent unspendable condition for funds under spec-permitted inputs. The wallet loses ability to sign a required component, violating the core property that a valid spend path must remain available.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023330`
- **Misalignment ID:** `MIS-000255`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-023330 assumed finalization only occurs with valid signatures, but the code finalizes based on entry count/length without validation, allowing invalid entries to trigger destructive finalization.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-023330 incorrectly concludes that early finalization can only increase fees and cannot lock out a needed BIP 340 signature. Satisfaction is based on entry presence and length, not validity. A malformed or stale SHRINCS entry can complete the k-entry count, be finalized into an unspendable witness, and trigger destructive metadata clearing plus the finalized-input signer skip. The conclusion should be limited to already-valid selected signatures; the malformed/stale case is a real, already-documented wallet defect, not merely a fee issue.

Independent confirmations: nemotron-3-ultra: First reviewer's verdict 'misalignment' is correct. The graveyard record claims early finalization 'can only cost fees' and 'no needed BIP 340 signature is ever locked out'. This is false. MuxLeaf::satisfy (PIN-R1-net-miniscript/src/descriptor/mux.rs:389-422) selects the k smallest signatures by length without validating them. PsbtInputSatisfier::lookup_shrincs_sig (PIN-R1-net-miniscript/src/psbt/mod.rs:272-281) returns proprietary SHRINCS bytes verbatim. Wallet::try_finalize_psbt_with (PIN-R1-net-wallet/src/wallet/mod.rs:1730-1762) finalizes on satisfy Ok, clearing tap_scripts/tap_script_sigs/propprietary. sign_mux_schnorr (PIN-R1-net-wallet/src/shrincs/signer.rs:409-410) then skips finalized inputs. verify_mux_input (PIN-R1-net-wallet/src/shrincs/verify.rs:165-170) rejects stack elements >6000 bytes. Concrete counterexample: multi_mux(2, S1, S2, A) with valid 549-byte S1 and 6001-byte S2. Early finalization sees k=2 satisfied, installs invalid witness (S2 too large), clears signing fields, sign_mux_schnorr skips. Had A (64 bytes) signed first, satisfy would keep A+S1 (two smallest), dropping S2, yielding valid witness. This locks out a needed BIP 340 signature, not merely a fee i | glm-5.3: Confirmed at 88a2202a and 5365f5e1 (blobs verified). All cited steps reproduce: lookup_shrincs_sig returns proprietary bytes verbatim (miniscript psbt/mod.rs:272-281); MuxLeaf::satisfy counts any Some(vec), checks no emptiness/size/validity, keeps the k smallest (mux.rs:389-422; upstream's own test mux.rs:849-857,883 finalizes placeholder bytes); try_finalize_psbt_with installs the witness on satisfy Ok with no verifier, strips SHRINCS/P2MR proprietary (wallet/mod.rs:1742-1745), drops tap_scripts/tap_script_sigs (L1753-1761); sign_mux_schnorr then skips (signer.rs:409-410); verify_mux_in

## Supporting evidence

At 88a2202a87c4cce92db474c5c0c4997ada2d4cab and 5365f5e14b8cd98ed564e226441faf93ed03565c, use a committed 0xc2 multi_mux(2, SHRINCS S1, SHRINCS S2, BIP340 A). Supply S1's current valid 549-byte proprietary signature and S2's 6001-byte proprietary value; leave tap_script_sigs empty. Call Wallet::finalize_psbt before sign_mux_schnorr. psbt/mod.rs:272-281 returns both values; mux.rs:403-414 sees two entries and keeps both; wallet/mod.rs:1730-1762 installs the witness and clears the signing fields. verify_mux_input rejects the 6001-byte item at shrincs/verify.rs:165-170, while sign_mux_schnorr skips at signer.rs:409-410. On an unfinalized copy, sign A first: mux.rs:411-414 keeps A (64 bytes) and S1 (549), drops S2 (6001), yielding two valid signatures. This directly refutes 'only cost fees'.
