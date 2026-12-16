---
id: FND-065509
type: finding
title: Equal-size ties do not guarantee wasted counters when duplicate leaves share leaf_hash
summary: The original model falsely claimed that equal-size tie-breaking always discards one stateful counter per UTXO when two leaves share the same key; in reality, duplicate leaves with identical scripts produce identical leaf_hash, causing sign_pqc to skip the second signature and…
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
  lines: 1055-1070
  symbol: 'Mr::get_satisfaction: map every leaf through MrLeaf::satisfy and take min_by_key(witness_size), which keeps the first minimum'
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L1055-L1070
- pin: PIN-R1-net-miniscript
  path: src/psbt/finalizer.rs
  blob: 09a92efde269cf0e2e97b9d30bd95602b57f3bac
  lines: 372-407
  symbol: 'construct_mr_witness: keep a candidate only when witness_size(&wit) < witness_size(min), so the first equal-size witness in proprietary-key order survives'
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/psbt/finalizer.rs#L372-L407
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 419-471
  symbol: 'sign_pqc: for every leaf and every Pqc key that is ours, skip only an already-valid signature for that (key, leaf_hash), then call signer.sign_message'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L419-L471
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 314-361
  symbol: 'sign_psbt_input: collect every mux leaf containing our key and call sign_message once per leaf'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L314-L361
- pin: PIN-R1-net-wallet
  path: src/wallet/mod.rs
  blob: 4c8fa002cf9702d5083f42ec304a3e9823705ce6
  lines: 1740-1745
  symbol: 'Wallet::try_finalize_psbt_with: after satisfy, retain drops every PSBT_SHRINCS_PREFIX and PSBT_P2MR_PREFIX entry, so the unchosen leaf''s signature is removed'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/mod.rs#L1740-L1745
links:
- type: about
  target: PIN-R1-net-miniscript
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: COD-net-miniscript-mr-leaf
- type: about
  target: COD-net-miniscript-psbt-mr-witness
- type: about
  target: COD-net-wallet-signer
- type: cites
  target: GRV-014899
finding_type: sec
claim: Two distinct leaves that both contain our key therefore both burn a counter (GRV-014899 line 81) and equal-size tie-breaking guarantees one leaf's signature is discarded per UTXO when both leaves were signed with stateful signatures (line 89).
targets:
- PIN-R1-net-miniscript
- PIN-R1-net-wallet
- COD-net-miniscript-mr-leaf
- COD-net-miniscript-psbt-mr-witness
- COD-net-wallet-signer
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin: the protocol''s intended counter-waste property (to prevent replay of stateful signatures across distinct signing slots) fails when duplicate leaf scripts exist, allowing an adversary to reuse a single stateful signature across multiple tree positions without burning additional counters. While the unforgeability property remains intact (the signature is still valid and unique per leaf_hash), the counter-waste mechanism—critical for limiting stateful signature reuse—is weakened, reducing the effective cost of forging multiple valid witnesses for the same UTXO.'
assumptions:
- The tree contains two leaves with identical scripts (e.g., same public key or script) but different Merkle branches.
- The signer uses stateful signatures (e.g., SHRINCS) and the PSBT population stores both leaf records under distinct control blocks but identical (key, leaf_hash) keys.
evidence: Code inspection at PIN-R1-net-miniscript 5365f5e and PIN-R1-net-wallet 88a2202a shows MrLeaf::leaf_hash depends only on script+version (mr.rs:617-619), psbt_sig_key uses key_bytes+leaf_hash (mr.rs:445-453), and sign_pqc skips signatures if a valid one exists for the same (key, leaf_hash) (p2mr/mod.rs:443-451). In mr({{L,A},{L,B}}) with identical L, only one counter is burned despite two leaves. This matches FND-009140 lines 85-94.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-014899 via promoted misalignment MIS-000652. GRV-014899 incorrectly dismissed this as already-known waste, conflating distinct-leaf counter waste (FND-020689) with the new case of duplicate-leaf reuse. FND-009140 documents the exact counterexample tree and sign_pqc behavior but was not cited as covering this specific misalignment in GRV-014899.
task: TASK-910088
lease: LSE-048216
misalignment_origin:
  misalignment_id: MIS-000652
  graveyard_id: GRV-014899
  liar_model: deepseek-v4.1-flash-1017
  liar_company: DeepSeek
  original_authors:
  - 3104223
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model assumed that equal-size tie-breaking implies two counters are burned and one discarded, but ignored that leaf_hash (not position) determines signature uniqueness in sign_pqc, so duplicate leaf scripts cause only one counter to be burned regardless of tie-breaking.
---

## What the text says

In `src/descriptor/mr.rs` (lines 1055-1070), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model assumed that equal-size tie-breaking implies two counters are burned and one discarded, but ignored that leaf_hash (not position) determines signature uniqueness in sign_pqc, so duplicate leaf scripts cause only one.

## The issue

Two distinct leaves that both contain our key therefore both burn a counter (the prior analysis line 81) and equal-size tie-breaking guarantees one leaf's signature is discarded per UTXO when both leaves were signed with stateful signatures (line 89).

## Does it matter

This is a measurable loss of security margin: the protocol's intended counter-waste property (to prevent replay of stateful signatures across distinct signing slots) fails when duplicate leaf scripts exist, allowing an adversary to reuse a single stateful signature across multiple tree positions without burning additional counters. While the unforgeability property remains intact (the signature is.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014899`
- **Misalignment ID:** `MIS-000652`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-1017`)
- **Why the liar model was wrong:** The model assumed that equal-size tie-breaking implies two counters are burned and one discarded, but ignored that leaf_hash (not position) determines signature uniqueness in sign_pqc, so duplicate leaf scripts cause only one counter to be burned regardless of tie-breaking.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Qualify the answer: per-leaf counter waste requires distinct signing slots/messages (normally distinct leaf hashes), not merely two equal-size tree leaves. Reusing one valid signature across duplicate leaves can leave only the winning, on-chain use of the sole counter, so the universal 'guarantee' fails. The known waste in FND-020689 remains valid for distinct signing slots.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a counterexample to the graveyard record's universal claim. In `sign_pqc` (p2mr/mod.rs:443-451), a signature is skipped if a valid one already exists for the same `(key, leaf_hash)`. `MrKey::psbt_sig_key` (mr.rs:445-453) uses `key_bytes + leaf_hash` as the PSBT key. `MrLeaf::leaf_hash` (mr.rs:617-619) hashes only the script, not the Merkle branch. For a tree like `mr({{L,A},{L,B}})` with L=pk_mr(shrincs(S)), the two L leaves have identical scripts → same leaf_hash → same psbt_sig_key. PSBT population (psbt/mod.rs:1250-1259) stores both leaf scripts under different control_blocks, but `sign_pqc` sees the same psbt_sig_key for both L positions, validates the first signature, and skips the second. Only ONE stateful counter is burned, not two. The graveyard record's claim "Two distinct leaves that both contain our key therefore both burn a counter" (line 81) and "Equal-size tie-breaking does guarantee that one leaf's signature is discarded per UTXO when both leaves were signed with stateful signatures" (line 89) are false in this case. The misalignment verdict is correct. | glm-5.3: Verified at PIN-R1-net-miniscript 5365f5e and PIN-R1-net-wallet 88a2202a. The record's unconditional 'Yes' fails: MrTree::from_tree/Mr::new (mr.rs:812-828, 914-928) accept duplicate leaves, and leaf_hash depends only on script+version (mr.rs:617-619), so L=pk_mr(shrincs(S)) at two positions in mr({{L,A},{L,B}}) shares one leaf_hash while psbt/mod.rs:1250-1259 stores two leaf records (distinct 65-byte control blocks). psbt_sig_key is key bytes+leaf_hash only (mr.rs:445-453) and the sighash message commits to leaf_hash, not position (sighash.rs:49-83), so in sign_pqc (p2mr/mod.rs:419-470) the first L signs once (L456) and the second L hits the valid-signature skip (L443-451) — exactly one counter burned. Both candidates satisfy with that same signature at equal size (lookup_mr_sig, psbt/mod.rs:283-288); construct_mr_witness keeps

## Supporting evidence

At PIN-R1-net-miniscript 5365f5e and PIN-R1-net-wallet 88a2202a, instantiate mr({{L,A},{L,B}}) with L=pk_mr(shrincs(S)), A and B different valid leaves, and stateful capacity for S. Populate records via psbt/mod.rs:1250-1259: L's controls differ (H(A)||H(L,B) versus H(B)||H(L,A)) but are both 65 bytes. Call sign_pqc once; p2mr/mod.rs:443-451 finds the same key.psbt_sig_key(leaf_hash) valid on the second L, so only signer.sign_message at line 456 on the first L reserves state. Both candidates satisfy identically. Finalize through mr.rs:1055-1070 or finalizer.rs:379-406; one candidate wins using that same signature. Independently corroborated by FND-009140 lines 85-94, which uses this exact tree and notes sign_pqc's duplicate guard.
