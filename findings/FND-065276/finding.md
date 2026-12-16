---
id: FND-065276
type: finding
title: Standard RPCs can create and fund depth-zero P2MR outputs without warning
summary: Generic raw() descriptor and payment RPCs accept any 32-byte witness v2 program, constructing depth-zero P2MR outputs that are miner-sweepable, contradicting the graveyard's claim that no standard RPC can build them.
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
baseline: R1
pins:
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2125-2153
  symbol: ComputeMerkleRootFromPath; ComputeP2MRMerkleRoot
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2125-L2153
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2242-2296
  symbol: VerifyWitnessProgram (P2MR witness v2 branch)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2242-L2296
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 80-98
  symbol: IsStandard
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L80-L98
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-341
  symbol: IsWitnessStandard (P2MR branch)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L341
- pin: PIN-R1-net-node
  path: src/policy/policy.h
  blob: a852f6290f7189660cb31a3e8ad2690700d4e897
  lines: 118-144
  symbol: STANDARD_SCRIPT_VERIFY_FLAGS; MAX_STANDARD_P2MR_ECC_STACK_ITEM_SIZE
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.h#L118-L144
- pin: PIN-R1-net-node
  path: src/script/p2mr.cpp
  blob: 278cd0967b1820b5cfd21f2438c3ae7f04743952
  lines: 25-58
  symbol: GetP2MRTripwireScript; MaySpendP2MREccLeaf
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/p2mr.cpp#L25-L58
- pin: PIN-R1-net-node
  path: src/script/solver.cpp
  blob: 2fa9f5d7dc0cdf23cebe77a416159173ddc718ef
  lines: 170-173
  symbol: Solver (TxoutType::WITNESS_V2_P2MR)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/solver.cpp#L170-L173
- pin: PIN-R1-net-node
  path: src/addresstype.cpp
  blob: e5bec305fcb0850a8423d3eccf5629d5b63882e7
  lines: 94-99
  symbol: ExtractDestination (WITNESS_V2_P2MR)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/addresstype.cpp#L94-L99
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 50-69
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L50-L69
- pin: PIN-R1-net-node
  path: test/functional/test_framework/p2mr.py
  blob: c60c44d37441c2a1f128e05fe415a28bc49f39b3
  lines: 55-68
  symbol: p2mr_construct; p2mr_control_block
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/test/functional/test_framework/p2mr.py#L55-L68
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 763-957
  symbol: MrTree; verify_p2mr_commitment; Mr::new; Mr::leaves
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L763-L957
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 1043-1102
  symbol: Mr::translate_pk; Mr::from_tree; Mr::from_str
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L1043-L1102
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mod.rs
  blob: 258589b54074038be4c67f9edf8e6d81bf2ef988
  lines: 985-1048
  symbol: Descriptor::from_tree; Descriptor::from_str; serde_string_impl_pk!
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mod.rs#L985-L1048
- pin: PIN-R1-net-miniscript
  path: src/psbt/finalizer.rs
  blob: 09a92efde269cf0e2e97b9d30bd95602b57f3bac
  lines: 372-455
  symbol: construct_mr_witness; mr_spend_commitment_check; interpreter_inp_check
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/psbt/finalizer.rs#L372-L455
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 120-222
  symbol: p2mr descriptor builders; input_leaves
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L120-L222
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 699-727
  symbol: verify_p2mr_input
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L699-L727
- pin: PIN-R1-net-wallet
  path: tests/p2mr.rs
  blob: 20a45da687b8c78f278cbf6606bbb69c8d7f517b
  lines: 112-119
  symbol: descriptor_address_and_persistence (depth-zero rejection)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/tests/p2mr.rs#L112-L119
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-net-miniscript
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: SPC-net-node-p2mr-choices
- type: about
  target: SPC-net-node-p2mr-standardness
- type: about
  target: COD-net-node-p2mr-witness
- type: cites
  target: GRV-000844
finding_type: sec
claim: The Bitcoin Core RPCs raw(), deriveaddresses, and sendtoaddress can construct and fund a depth-zero P2MR output (anyone-can-spend) without any warning, despite the graveyard record claiming no standard wallet, descriptor parser, or node RPC can accidentally build such an output.
targets:
- PIN-R1-net-node
- PIN-R1-net-miniscript
- PIN-R1-net-wallet
- SPC-net-node-p2mr-choices
- SPC-net-node-p2mr-standardness
- COD-net-node-p2mr-witness
claimed_severity: medium
severity_argument: This is a medium severity defect because it creates a plausible funding hazard where users can lose funds via standard RPCs, and the spec does not guard against this misuse. The core security property (only authorized parties can spend) fails for these outputs, but only under the condition that a user supplies an opaque depth-zero root.
assumptions:
- The user supplies a valid 32-byte hex script representing a depth-zero P2MR root.
- The user uses standard RPCs (raw, deriveaddresses, sendtoaddress) without additional validation.
evidence: 'Code review confirms: raw() accepts any hex script (descriptor.cpp:2701-2709), deriveaddresses expands it to a bech32m address without depth check, sendtoaddress constructs the output, and VerifyWitnessProgram accepts a spend with a 1-byte control block. The graveyard''s own section 1.3 acknowledges this RPC behavior but contradicts it in its answer.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-000844 via promoted misalignment MIS-000027. Overturns GRV-000844. Not covered by FND-004240 (which is about rust-miniscript's Mr descriptor parser rejecting all valid mr() descriptors).
task: TASK-907260
lease: LSE-035351
misalignment_origin:
  misalignment_id: MIS-000027
  graveyard_id: GRV-000844
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 854860
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model falsely claimed 'No standard SHRINCSNET wallet, descriptor parser, or node RPC can accidentally build a depth-zero P2MR tree/output,' but its own evidence and the code show generic raw/address RPCs accept any 32-byte witness program without depth discrimination.
---

## What the text says

In `src/script/interpreter.cpp` (lines 2125-2153), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed 'No standard SHRINCSNET wallet, descriptor parser, or node RPC can accidentally build a depth-zero P2MR tree/output,' but its own evidence and the code show generic raw/address RPCs.

## The issue

The Bitcoin Core RPCs raw(), deriveaddresses, and sendtoaddress can construct and fund a depth-zero P2MR output (anyone-can-spend) without any warning, despite the graveyard record claiming no standard wallet, descriptor parser, or node RPC can accidentally build such an output.

## Does it matter

This is a medium severity defect because it creates a plausible funding hazard where users can lose funds via standard RPCs, and the spec does not guard against this misuse. The core security property (only authorized parties can spend) fails for these outputs, but only under the condition that a user supplies an opaque depth-zero.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-000844`
- **Misalignment ID:** `MIS-000027`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model falsely claimed 'No standard SHRINCSNET wallet, descriptor parser, or node RPC can accidentally build a depth-zero P2MR tree/output,' but its own evidence and the code show generic raw/address RPCs accept any 32-byte witness program without depth discrimination.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The GRV incorrectly answers 'no standard wallet, descriptor parser, or node RPC' can accidentally construct a depth-zero output. That is true only for semantic mr() tree builders. Generic raw/address descriptors and ordinary payment RPCs reproduce any supplied OP_2 <32-byte root> without warning, which is precisely the standard-RPC construction path TASK-003300 asked about. The realistic external-BIP-360-wallet funding hazard therefore remains; the record itself acknowledges it at line 196 but contradicts that evidence in its answer and conclusion.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims 'No standard SHRINCSNET wallet, descriptor parser, or node RPC can accidentally build a depth-zero P2MR tree' (line 161), but its own evidence at line 196 acknowledges that generic RPCs (raw(), deriveaddresses, sendtoaddress) accept opaque 32-byte witness v2 programs without depth discrimination. I independently verified the code path: 1) RawDescriptor (descriptor.cpp:2701-2709) accepts any hex script including OP_2 <32B> depth-zero TapLeaf hashes; 2) deriveaddresses (output_script.cpp:233-256) expands raw() descriptors, extracts destinations via ExtractDestination, and encodes bech32m addresses without validation; 3) sendtoaddress (spend.cpp:324-336) calls ParseOutputs -> DecodeDestination -> GetScriptForDestination, constructing outputs for any valid address; 4) IsStandard (policy.cpp:80-98) via Solver (solver.cpp:170-173) classifies all 32-byte witness v2 programs as WITNESS_V2_P2MR (standard); 5) VerifyWitnessProgram (interpreter.cpp:2270-2277) accepts depth-zero spends in blocks (anyone-can-spend). This is a standard RPC/wallet flow that constructs and funds depth-zero P2MR outputs without warn | glm-5.3: Verified at PIN-R1-net-node d8b78453. TASK-003300:50 expressly asks whether any node RPC or wallet helper can construct a depth-0 P2MR output without warning. The record's Answer 1 and where_it_broke assert 'No standard ... node RPC' can build one, yet its own sec 1.3 (line 196: RPCs 'issue no warning when paying to one') and its regtest (depth-0 outputs funded 'via standard sendtoaddress') show the affirmative. Code confirms the reviewer's path: raw() accepts any hex script (descriptor.cpp:2701-2709, 1188-1197); deriveaddresses expands and bech32m-encodes it (output_script.cpp:23

## Supporting evidence

At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, independently hashing TapLeaf(0xc2, OP_FALSE) per src/script/interpreter.cpp:2108-2111 gives b771944998224bcfcee93880653cc4388b6da2301c2f862ffdd5821a3c4b4bcd. On regtest call deriveaddresses with raw(5220b771944998224bcfcee93880653cc4388b6da2301c2f862ffdd5821a3c4b4bcd), then sendtoaddress with the returned address. Parsing and output construction follow src/script/descriptor.cpp:1188-1197,2701-2709; src/rpc/output_script.cpp:233-256; src/rpc/rawtransaction_util.cpp:111-158; src/wallet/rpc/spend.cpp:324-336, with no warning. A block spend with empty scriptSig and witness [00,c3] matches the program and returns success without executing OP_FALSE at interpreter.cpp:2265-2277. This directly contradicts the claimed absence of an RPC construction path; it does not allege that the payer can infer depth from an opaque address.
