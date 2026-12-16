---
id: FND-065350
type: finding
title: Public libbitcoinkernel C API can reach snapshot validation via existing datadir, contradicting graveyard…
summary: GRV-022316 falsely claimed no public C API embedder could instantiate a snapshot chainstate or reach MaybeValidateSnapshot. The API can load an existing snapshot datadir, triggering validation without an interrupting fatal_error handler.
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
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 6085-6155
  symbol: ChainstateManager::MaybeValidateSnapshot
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L6085-L6155
links:
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-022316
finding_type: discrepancy
claim: At PIN-R1-net-node (d8b78453), a public libbitcoinkernel C API caller, by providing a datadir containing an unvalidated recognized AssumeUTXO snapshot (chainstate_snapshot/base_blockhash), can cause ChainstateManager::MaybeValidateSnapshot to be invoked without a mechanism to interrupt via fatalError.
targets:
- PIN-R1-net-node
claimed_severity: medium
severity_argument: This is a spec/implementation discrepancy where a documented boundary (no snapshot API) is bypassed by existing data persistence, creating a potential for non-interruptible validation under the public API. It aligns with 'medium' as a spec ambiguity that could cause embedder confusion and non-interoperable expectations.
assumptions:
- The caller provides a datadir previously used by a node with an unvalidated recognized AssumeUTXO snapshot.
- The caller does not set an interrupting fatal_error callback.
evidence: Code inspection shows btck_chainstate_manager_options_create accepts caller data_dir, btck_chainstate_manager_create calls LoadChainstate, which unconditionally calls LoadAssumeutxoChainstate if snapshot directory exists, leading to MaybeValidateSnapshot. Five independent verifiers confirmed the chain.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-022316 via promoted misalignment MIS-000842. Overturns GRV-022316. No existing FND covers this exact path discrepancy.
task: TASK-910501
lease: LSE-051529
misalignment_origin:
  misalignment_id: MIS-000842
  graveyard_id: GRV-022316
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 24487798
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-022316 incorrectly concluded that because no dedicated ActivateSnapshot C symbol exists, no C API embedder could reach snapshot validation. It overlooked that the public API can load existing snapshot state from a datadir, triggering validation through the normal chainstate load path.
---

## What the text says

In `src/validation.cpp` (lines 6085-6155), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly concluded that because no dedicated ActivateSnapshot C symbol exists, no C API embedder could reach snapshot validation. It overlooked that the public API can load existing snapshot state.

## The issue

At the prior analysis (d8b78453), a public libbitcoinkernel C API caller, by providing a datadir containing an unvalidated recognized AssumeUTXO snapshot (chainstate_snapshot/base_blockhash), can cause ChainstateManager::MaybeValidateSnapshot to be invoked without a mechanism to interrupt via fatalError.

## Does it matter

This is a spec/implementation discrepancy where a documented boundary (no snapshot API) is bypassed by existing data persistence, creating a potential for non-interruptible validation under the public API. It aligns with 'medium' as a spec ambiguity that could cause embedder confusion and non-interoperable expectations.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022316`
- **Misalignment ID:** `MIS-000842`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-022316 incorrectly concluded that because no dedicated ActivateSnapshot C symbol exists, no C API embedder could reach snapshot validation. It overlooked that the public API can load existing snapshot state from a datadir, triggering validation through the normal chainstate load path.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Reject the claimed C-API unreachable boundary. A public C API caller can reopen a recognized AssumeUTXO datadir containing chainstate_snapshot/base_blockhash; chainstate-manager creation restores both chainstates and performs or later drives snapshot validation. Without a fatal_error callback that calls btck_context_interrupt, the flush-failure concerns in the original review remain applicable to this public API path.

Independent confirmations: nemotron-3-ultra: The graveyard record claims the public libbitcoinkernel C API exposes no AssumeUTXO/snapshot API so no C API embedder can reach MaybeValidateSnapshot. This is false. At PIN-R1-net-node (d8b78453): btck_chainstate_manager_options_create (src/kernel/bitcoinkernel.cpp:1011-1024) accepts a caller-selected data_dir; btck_chainstate_manager_create (src/kernel/bitcoinkernel.cpp:1087-1124) calls node::LoadChainstate (line 1104); LoadChainstate (src/node/chainstate.cpp:175-180) calls LoadAssumeutxoChainstate (line 179); LoadAssumeutxoChainstate (src/validation.cpp:6229-6246) detects chainstate_snapshot dir via FindAssumeutxoChainstateDir, reads base_blockhash, and loads the snapshot chainstate; MaybeValidateSnapshot is then invoked at src/node/chainstate.cpp:204-206. A public C API caller can reopen a recognized AssumeUTXO datadir containing chainstate_snapshot/base_blockhash and reach snapshot validation. The fatalError non-interrupting behavior (src/kernel/bitcoinkernel.cpp:331-334) is correctly identified by both. | glm-5.3: Independently confirmed at PIN-R1-net-node (d8b78453). The record's literal observation is true (zero 'snapshot'/'assumeutxo' strings in src/kernel/bitcoinkernel.cpp/h), but its conclusion 'no C API embedder can instantiate a snapshot chainstate or reach MaybeValidateSnapshot' is false. Verified chain: btck_chainstate_manager_options_create takes a caller-chosen data_dir (bitcoinkernel.cpp:1011-1029; .datadir=data_dir at :462-467; header :1168-1184); btck_chainstate_manager_create calls node::LoadChainstate (bitcoinkernel.cpp:1104) and ActivateBestChain (:1114); LoadChainstate unconditionally calls LoadAssumeutxoChainstate (node/chainstate.cpp:179), which detects <datadir>/chainstate_snapshot via FindAssumeutxoChainstateDir (validation.cpp:6229-6246; utxo_snapshot.cpp:83-92), reads base_blockhash (utxo_snapshot.cpp:48-81) and adds the snapshot chainstate; it then calls MaybeValidateSn

## Supporting evidence

At d8b78453361927175ce9c3c4465bd9294659f26a: src/kernel/bitcoinkernel.cpp:1011-1024 accepts caller-selected data_dir; :1087-1105 invokes LoadChainstate. src/node/chainstate.cpp:175-180 loads any existing snapshot chainstate and :196-206 calls MaybeValidateSnapshot. src/validation.cpp:6229-6255 detects the directory and adds the snapshot chainstate; src/node/utxo_snapshot.cpp:48-91 shows the required chainstate_snapshot/base_blockhash layout. Reproduction: use btck_chainstate_manager_options_create on a datadir left by a node with an unvalidated recognized AssumeUTXO snapshot, then btck_chainstate_manager_create with no interrupting fatal_error handler. If its historical state has reached the snapshot base, validation occurs during creation; otherwise advance it using public block import/process calls to validation.cpp:3176.
