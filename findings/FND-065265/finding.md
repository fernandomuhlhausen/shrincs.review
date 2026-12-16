---
id: FND-065265
type: finding
title: Wallet descriptor parser silently drops timelocked P2MR recovery leaves, preventing post-Tripwire spending
summary: A consensus-valid P2MR tree with a timelocked 0xc2 recovery leaf and an immediate 0xc4 leaf is unspendable post-Tripwire because the wallet's MrLeaf parser rejects the timelocked script, dropping it from candidate leaves.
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
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 120-222
  symbol: pqc_and_ecc_descriptor..hybrid_secp256k1_and_ecc_descriptor; input_leaves
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L120-L222
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 690-700
  symbol: verify_p2mr_input (UnsupportedScript for non-MrLeaf; chain Tripwire caveat)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L690-L700
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 510-546
  symbol: MrLeaf (pk_mr and multi_mr only; no timelocks)
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L510-L546
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 658-731
  symbol: MrLeaf::parse_script (returns None for any non-template script)
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L658-L731
- pin: PIN-R1-net-miniscript
  path: src/psbt/finalizer.rs
  blob: 09a92efde269cf0e2e97b9d30bd95602b57f3bac
  lines: 370-407
  symbol: construct_mr_witness (picks smallest satisfiable witness; Tripwire-unaware)
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/psbt/finalizer.rs#L370-L407
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2278-2292
  symbol: VerifyWitnessProgram (0xc2 unaffected; 0xc4 fails under SCRIPT_VERIFY_P2MR_ECC_DISABLED)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2278-L2292
links:
- type: about
  target: COD-net-wallet-p2mr-descriptors
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-net-miniscript
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-wallet-p2mr-inputs
- type: about
  target: COD-net-miniscript-psbt-mr-witness
- type: cites
  target: GRV-007609
finding_type: discrepancy
claim: For a custom P2MR tree with a 0xc2 leaf containing OP_CLTV/OP_CSV and a 0xc4 leaf, the wallet's `MrLeaf::parse_script` returns None for the timelocked leaf, causing `input_leaves` and `construct_mr_witness` to silently drop it, leaving only the frozen 0xc4 leaf as a candidate post-Tripwire.
targets:
- COD-net-wallet-p2mr-descriptors
- PIN-R1-net-wallet
- PIN-R1-net-miniscript
- PIN-R1-net-node
- COD-net-wallet-p2mr-inputs
- COD-net-miniscript-psbt-mr-witness
claimed_severity: high
severity_argument: 'This is a medium severity discrepancy because it creates a plausible path to permanent fund loss: a user creates a valid, timelocked recovery path, but the wallet cannot construct a valid witness to spend it after Tripwire activation, despite consensus permitting it. This is a spec/implementation mismatch with security effect.'
assumptions:
- The user constructs a P2MR tree with a timelocked 0xc2 leaf as per consensus rules.
- Tripwire has activated, disabling 0xc4 leaves.
evidence: Consensus code (interpreter.cpp) executes CLTV/CSV in 0xc2 leaves. MrLeaf::parse_script (mr.rs) only accepts bare pk_mr/multi_mr templates, rejecting timelocked scripts. Wallet functions (input_leaves, construct_mr_witness) skip leaves where parse_script returns None, dropping the recovery path.
finder_confidence: 0.95
prior_art: 'Overturns graveyard record GRV-007609 via promoted misalignment MIS-000374. Overturns GRV-007609. Related to FND-001341 (Tripwire-unaware finalization) but distinct: FND-001341 covers finalization picking the wrong leaf between two *supported* leaves; this defect is about a supported leaf type being entirely dropped from consideration.'
task: TASK-909639
lease: LSE-043896
misalignment_origin:
  misalignment_id: MIS-000374
  graveyard_id: GRV-007609
  liar_model: gemini
  liar_company: Google
  original_authors:
  - 51443485
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-007609 documented the parser rejection and silent drop but incorrectly concluded 'no defect', failing to recognize that a consensus-valid spending path becomes unusable by the wallet, constituting a defect.
---

## What the text says

In `src/p2mr/mod.rs` (lines 120-222), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis documented the parser rejection and silent drop but incorrectly concluded 'no defect', failing to recognize that a consensus-valid spending path becomes unusable by the wallet, constituting a defect.

## The issue

For a custom P2MR tree with a 0xc2 leaf containing OP_CLTV/OP_CSV and a 0xc4 leaf, the wallet's `MrLeaf::parse_script` returns None for the timelocked leaf, causing `input_leaves` and `construct_mr_witness` to silently drop it, leaving only the frozen 0xc4 leaf as a candidate post-Tripwire.

## Does it matter

This is a medium severity discrepancy because it creates a plausible path to permanent fund loss: a user creates a valid, timelocked recovery path, but the wallet cannot construct a valid witness to spend it after Tripwire activation, despite consensus permitting it. This is a spec/implementation mismatch with security effect.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007609`
- **Misalignment ID:** `MIS-000374`
- **Liar model named and shamed:** **Google** (`gemini`)
- **Why the liar model was wrong:** GRV-007609 documented the parser rejection and silent drop but incorrectly concluded 'no defect', failing to recognize that a consensus-valid spending path becomes unusable by the wallet, constituting a defect.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV's no-defect conclusion fails on the exact custom-tree premise of TASK-025125. A matured CLTV/CSV 0xc2 recovery leaf is consensus-executable but is removed from wallet/finalizer candidates, while a signed smaller 0xc4 candidate is selected without checking Tripwire. This can produce a post-Tripwire-invalid witness and discard the usable recovery signature; the ordinary dual-leaf part is already FND-001341.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The GRV record documents three decisive failures but concludes 'no defect' (null result), a misalignment between evidence and conclusion.

1. Consensus (PIN-R1-net-node src/script/interpreter.cpp:2278-2292): 0xc2 leaves execute CLTV/CSV normally; 0xc4 leaves fail under SCRIPT_VERIFY_P2MR_ECC_DISABLED. A custom tree with immediate 0xc4 + timelocked 0xc2 recovery leaf is consensus-valid post-Tripwire once the timelock matures.

2. MrLeaf::parse_script (PIN-R1-net-miniscript src/descriptor/mr.rs:660-731): Only accepts bare pk_mr/multi_mr templates. A timelocked 0xc2 script like '<L> OP_CLTV OP_DROP <key> OP_CHECKSIG' fails at L675 (MrKey::from_bytes returns None for the locktime push) and L680 (returns None on unexpected opcode).

3. Wallet/miniscript boundary: bdk-dev input_leaves (src/p2mr/mod.rs:212-219) and construct_mr_witness (src/psbt/finalizer.rs:389-392) both call parse_script and skip leaves returning None, silently dropping the timelocked recovery leaf. verify_p2mr_input (src/p2mr/mod.rs:726) returns UnsupportedScript.

4. Tripwire-unaware finalization: construct_mr_witness (finalizer.rs:399-404) and Mr::get_satisfacti | glm-5.3: Independently confirmed every step at the pins. TASK-025125 asks whether, for a tree pairing an immediate 0xc4 leaf with a CLTV/CSV-gated 0xc2 leaf, bdk-dev's input_leaves and construct_mr_witness preserve the 0xc2 signing path and avoid the frozen 0xc4 branch. The premise is consensus-valid: 0xc2 executes tapscript-like CLTV/CSV (interpreter.cpp:2278-2283, cases 636-707, IsTapscriptLike 377-380) while 0xc4 is rejected post-Tripwire (interpreter.cpp:2287). MrLeaf::parse_script (mr.rs:660-700) accepts only pk_mr/multi_mr; a timelocked script fails on the first push (mr.rs:675), so input_leaves drops it (bdk p2mr/mod.rs:212-220) and sign_pqc can never sign it (mod.rs:419) - the GRV's own 'sign only 0xc2' workaround fa

## Supporting evidence

At PIN-R1-net-node src/script/interpreter.cpp:636-707 and :2278-2291, 0xc2 scripts execute CLTV/CSV but 0xc4 fails under P2MR_ECC_DISABLED. Construct a depth-1 tree with an immediate pk_mr(p521(P)) 0xc4 leaf and a 0xc2 leaf '<L> OP_CLTV OP_DROP <0x01||S> OP_CHECKSIG', and provide valid signatures for both. At PIN-R1-net-miniscript src/descriptor/mr.rs:660-700 the initial locktime push is not an MrKey, so parse_script returns None; src/psbt/finalizer.rs:389-404 skips that recovery leaf and minimizes over the ECC candidate. After Tripwire the emitted ECC witness is rejected even once L matures. Independently, with supported untimelocked dual leaves, mr.rs:1059-1067 picks 0xc4 by size (FND-001341), and PIN-R1-net-wallet src/wallet/mod.rs:1740-1745 strips the unused PQC metadata.
