---
id: FND-065507
type: finding
title: Balanced depth-64 keys cannot resume stateful signing with any with_max_leaves limit
summary: The graveyard record falsely claimed that for all balanced trees with depth >= 17, callers can resume stateful signing via with_max_leaves. At the maximum allowed depth of 64, leaf_count() returns None, causing the pre-check to reject every max_leaves value, including u64::MAX.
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
  lines: 125-269
  symbol: ShrincsSigner::stateless, new, with_max_leaves, next_signature_sizes, sign_message
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L125-L269
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 80-83
  symbol: DEFAULT_MAX_LEAVES
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L80-L83
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 215-221
  symbol: Structure::leaf_count
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L215-L221
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 484-510
  symbol: check_tree_size, keygen, keygen_with_limit
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L484-L510
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 293-352
  symbol: FileStateStore::write, register, state, reserve, mark_exhausted
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L293-L352
links:
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: COD-net-wallet-file-state
- type: about
  target: COD-net-wallet-signer
- type: about
  target: COD-net-wallet-structure
- type: cites
  target: GRV-014746
finding_type: discrepancy
claim: For a Structure::balanced(64) secret key, ShrincsSigner::new(...).with_max_leaves(u64::MAX) will return TreeTooLarge before state.reserve for any counter, making stateful signing impossible regardless of the max_leaves limit.
targets:
- PIN-R1-net-wallet
- COD-net-wallet-file-state
- COD-net-wallet-signer
- COD-net-wallet-structure
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it contradicts a documented recovery path for a valid key structure, but the stateless signing fallback remains available, preventing bricking. It does not break core security properties.
assumptions:
- The code at PIN-R1-net-wallet commit 88a2202a is correct.
- BXMSS_MAX_DEPTH=64 is the maximum allowed depth.
evidence: At depth 64, Structure::leaf_count() returns None (lib.rs:218), causing sign_message's pre-check (signer.rs:246-253) to return TreeTooLarge for any max_leaves limit, including u64::MAX. check_tree_size (lib.rs:484-489) also rejects every limit. Independent swarm verifiers reproduced this.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-014746 via promoted misalignment MIS-000645. Overturns GRV-014746's universal claim. GRV-010285 independently documents the depth-64 behavior.
task: TASK-910080
lease: LSE-048048
misalignment_origin:
  misalignment_id: MIS-000645
  graveyard_id: GRV-014746
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61064299
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed 'callers can immediately resume stateful signing via with_max_leaves' for all balanced trees with depth >= 17. This is false at depth 64, where no max_leaves value permits stateful signing resumption.
---

## What the text says

In `src/shrincs/signer.rs` (lines 125-269), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed 'callers can immediately resume stateful signing via with_max_leaves' for all balanced trees with depth >= 17. This is false at depth 64, where no max_leaves value permits stateful.

## The issue

For a Structure::balanced(64) secret key, ShrincsSigner::new(...).with_max_leaves(u64::MAX) will return TreeTooLarge before state.reserve for any counter, making stateful signing impossible regardless of the max_leaves limit.

## Does it matter

This is a low-severity discrepancy because it contradicts a documented recovery path for a valid key structure, but the stateless signing fallback remains available, preventing bricking. It does not break core security properties.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014746`
- **Misalignment ID:** `MIS-000645`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model claimed 'callers can immediately resume stateful signing via with_max_leaves' for all balanced trees with depth >= 17. This is false at depth 64, where no max_leaves value permits stateful signing resumption.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Keep the correct balanced(16) verdict, but narrow the stateful-recovery statement to depths 17 through 63. At depth 64, no with_max_leaves value admits the tree; the available recovery is ShrincsSigner::stateless, an unknown/exhausted store, or mark_exhausted, not a raised stateful limit. The issue is the record's false universal recovery claim, not an allegation that TreeTooLarge itself is unintended.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a false universal claim in the graveyard record. At balanced depth 64 (allowed by BXMSS_MAX_DEPTH=64 at lib.rs:77), Structure::leaf_count() returns None (lib.rs:218) because depth >= FXMSS_INDEX_BITS (64). This causes check_tree_size() to reject every max_leaves value (lib.rs:485-488), and sign_message's pre-check (signer.rs:246-252) returns TreeTooLarge before reserve since leaf_count().is_none_or(...) is true and leaf_position() still returns Some for counter 100 (lib.rs:242). Thus with_max_leaves(u64::MAX) cannot resume stateful signing at depth 64, contradicting the record's blanket 'd >= 17' claim. The balanced(16) verdict (no error) and the no-bricking conclusion (stateless recovery works) are correct. | glm-5.3: Independently confirmed at PIN-R1-net-wallet 88a2202 (blob hashes match the record's pins: signer.rs bd2512d3, lib.rs c5267090, state.rs f9e0144a). DEFAULT_MAX_LEAVES = 1<<16 (crates/shrincs/src/lib.rs:82) and the precheck rejects only n > max_leaves (src/shrincs/signer.rs:246) with check_tree_size accepting n <= max_leaves (lib.rs:484-489), so the record's balanced(16)-no-error result is right. But its universal claim that with_max_leaves restores stateful signing for all d>=17 is false at d=64: Structure::balanced(64) is valid (BXMSS_MAX_DEPTH=64, lib.rs:77,157-165) and SecretKey::from_bytes accepts it (lib.rs:439-442); leaf_count() is None for balanced depth>=64 (lib.rs:218), so leaf_count().is_none_or(|n| n > max_leaves) is true for every u64 limit including u64::MAX; leaf_position gives every counter a leaf at depth>=64 (lib.rs:242), so usable_counter(Next(100))=Some(100) (state.rs:46-51) and sign_message returns TreeTooLarge before reserve (signer.rs:246-253). check_tree_size also rejects every limit (lib.rs:486). Clean-room reproduction (/work/scratch/repro_grv014746.py): only d=64 fails under u64::MAX. GRV-010285 (different author, same commit) independ

## Supporting evidence

At PIN-R1-net-wallet commit 88a2202a87c4cce92db474c5c0c4997ada2d4cab: import a secret key carrying Structure::balanced(64) (accepted by crates/shrincs/src/lib.rs:156-165,427-442), give its store KeyState::Next(100), and construct ShrincsSigner::new(...).with_max_leaves(u64::MAX). lib.rs:215-220 makes leaf_count None; lib.rs:226-245 still gives counter 100 a usable leaf position. Therefore src/shrincs/signer.rs:246-253 returns TreeTooLarge before state.reserve, for the same reason at every other max_leaves value. lib.rs:484-489 also rejects every limit. The stateless branch at lib.rs:579-595 remains available, which is why this misalignment is limited to the record's universal with_max_leaves recovery claim.
