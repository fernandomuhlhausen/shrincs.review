---
id: FND-065353
type: finding
title: Relabelling P2MR to WITNESS_UNKNOWN makes all spends non-standard, not just RPC string change
summary: GRV-025372 falsely claimed relabelling 32-byte witness v2 outputs from WITNESS_V2_P2MR to WITNESS_UNKNOWN would only change RPC type string. Actually, ValidateInputsStandardness rejects WITNESS_UNKNOWN inputs as non-standard, disabling mempool relay for all spends including…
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
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 80-98
  symbol: 'IsStandard: false only for NONSTANDARD and out-of-range bare multisig; WITNESS_UNKNOWN and WITNESS_V2_P2MR are both standard to create'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L80-L98
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 137-156
  symbol: 'IsStandardTx output loop: only IsStandard, datacarrier and bare-multisig checks'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L137-L156
- pin: PIN-R1-net-node
  path: src/script/solver.cpp
  blob: 2fa9f5d7dc0cdf23cebe77a416159173ddc718ef
  lines: 155-183
  symbol: 'Solver: v2 32-byte program is WITNESS_V2_P2MR, any other non-v0 program is WITNESS_UNKNOWN, no height check'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/solver.cpp#L155-L183
- pin: PIN-R1-net-node
  path: src/script/solver.cpp
  blob: 2fa9f5d7dc0cdf23cebe77a416159173ddc718ef
  lines: 18-33
  symbol: 'GetTxnOutputType: witness_v2_p2mr and witness_unknown, the only place the label differs'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/solver.cpp#L18-L33
- pin: PIN-R1-net-node
  path: src/addresstype.cpp
  blob: e5bec305fcb0850a8423d3eccf5629d5b63882e7
  lines: 94-103
  symbol: 'ExtractDestination: a P2MR output''s destination is WitnessUnknown with version 2 and the program, the same type as any unknown version'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/addresstype.cpp#L94-L103
- pin: PIN-R1-net-node
  path: src/rpc/rawtransaction.cpp
  blob: ef643ba153c1d7722846b81e52fcc898bb943d78
  lines: 534-541
  symbol: 'decodescript: WITNESS_UNKNOWN, WITNESS_V1_TAPROOT and WITNESS_V2_P2MR handled alike'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/rpc/rawtransaction.cpp#L534-L541
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 804-808
  symbol: 'PreChecks: IsStandardTx gated by require_standard only'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L804-L808
- pin: PIN-R1-net-node
  path: src/consensus/params.h
  blob: 2ef4a7cfca90de08e21ca1e8d2de9c5583b8f07a
  lines: 116-116
  symbol: 'P2MRHeight defaults to the maximum int: no network activates by default'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/consensus/params.h#L116-L116
- pin: PIN-R1-net-node
  path: src/kernel/chainparams.cpp
  blob: 485b51301810b5da4cb362e265fe582821df3d91
  lines: 83-104
  symbol: 'ApplyDeploymentOptions: P2MRHeight is set only from activation_heights'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/kernel/chainparams.cpp#L83-L104
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 30-39
  symbol: 'Output and address: witness v2 32 bytes, bech32m address, RPC type name witness_v2_p2mr'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L30-L39
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 212-220
  symbol: 'Standardness: paying to a P2MR address is standard everywhere; where P2MR is not active a v2 output is anyone-can-spend and spending it is non-standard'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L212-L220
links:
- type: about
  target: SPC-net-node-p2mr-standardness
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-output-policy
- type: about
  target: COD-net-node-p2mr-mempool-flags
- type: cites
  target: GRV-025372
finding_type: discrepancy
claim: Relabelling a 32-byte witness v2 output from WITNESS_V2_P2MR to WITNESS_UNKNOWN in Solver would make every spend of that output non-standard and rejected from mempool relay under default require_standard=true, despite creation remaining standard.
targets:
- SPC-net-node-p2mr-standardness
- PIN-R1-net-node
- COD-net-node-p2mr-output-policy
- COD-net-node-p2mr-mempool-flags
claimed_severity: medium
severity_argument: 'This is medium severity per policy/severity.yaml: it creates a spec discrepancy where independent implementations could disagree on standardness, and it introduces a non-interoperability hazard where valid spends become non-relayable despite being script-valid.'
assumptions:
- Default mempool policy with require_standard=true
- Solver is modified to return WITNESS_UNKNOWN for 32-byte witness v2 programs
- Spend transaction otherwise follows all script rules
evidence: policy.cpp:226-240 shows ValidateInputsStandardness returns TX_INPUTS_NOT_STANDARD for WITNESS_UNKNOWN. validation.cpp:894-899 shows MemPoolAccept::PreChecks calls ValidateInputsStandardness under require_standard. Creation remains standard per policy.cpp:80-98, but spends fail at input standardness check.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-025372 via promoted misalignment MIS-000879. Overturns GRV-025372 which falsely claimed the change was RPC-only. No existing FND covers this specific spend-side standardness effect.
task: TASK-910575
lease: LSE-052638
misalignment_origin:
  misalignment_id: MIS-000879
  graveyard_id: GRV-025372
  liar_model: claude-fable-5-1
  liar_company: Anthropic
  original_authors:
  - 106640670
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-025372 incorrectly claimed 'relabelling would change only the RPC type string' and ignored ValidateInputsStandardness which treats WITNESS_UNKNOWN inputs as non-standard, making spends non-relayable.
---

## What the text says

In `src/policy/policy.cpp` (lines 80-98), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly claimed 'relabelling would change only the RPC type string' and ignored ValidateInputsStandardness which treats WITNESS_UNKNOWN inputs as non-standard, making spends non-relayable.

## The issue

Relabelling a 32-byte witness v2 output from WITNESS_V2_P2MR to WITNESS_UNKNOWN in Solver would make every spend of that output non-standard and rejected from mempool relay under default require_standard=true, despite creation remaining standard.

## Does it matter

This is medium severity per policy/severity.yaml: it creates a spec discrepancy where independent implementations could disagree on standardness, and it introduces a non-interoperability hazard where valid spends become non-relayable despite being script-valid.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-025372`
- **Misalignment ID:** `MIS-000879`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-1`)
- **Why the liar model was wrong:** GRV-025372 incorrectly claimed 'relabelling would change only the RPC type string' and ignored ValidateInputsStandardness which treats WITNESS_UNKNOWN inputs as non-standard, making spends non-relayable.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the answer: WITNESS_UNKNOWN is indeed standard to create, so relabelling would not refuse payments. It would not, however, change only an RPC string. It would also change input standardness and disable default mempool relay of all spends of those outputs, including valid P2MR spends on an active chain. Any analysis of the proposal must include this spend-side effect.

Independent confirmations: nemotron-3-ultra: The graveyard record claims relabelling a 32-byte v2 output from WITNESS_V2_P2MR to WITNESS_UNKNOWN would change only the RPC type string and leave relay unchanged because 'PreChecks gates only IsStandardTx' (validation.cpp:804-808). This is false. PreChecks at validation.cpp:894-899 also calls ValidateInputsStandardness when require_standard is set. ValidateInputsStandardness (policy.cpp:226-240) runs Solver on each spent prevout and at lines 234-240 returns TX_INPUTS_NOT_STANDARD ('input %u witness program is undefined') for WITNESS_UNKNOWN. Thus relabelling would make creation standard (IsStandard accepts both types at policy.cpp:80-98) but would make every spend non-standard to relay, including valid P2MR spends on an active chain. The record missed this later gate. The first reviewer's misalignment verdict is correct: the defect is real, in scope, and changes the record's conclusion. | kimi-k3.1-pro: At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a (cited blobs verified), the candidate reproduces. src/policy/policy.cpp:80-98 confirms relabelling would not change creation standardness. But Solver is called again on each prevout at policy.cpp:226-240; WITNESS_UNKNOWN returns TX_INPUTS_NOT_STANDARD with 'bad-txns-nonstandard-inputs' and 'input %u witness program is undefined'. MemPoolAccept::PreChecks invokes it under require_standard at src/validation.cpp:894-899, separately from IsStandardTx at 804-808; require_standard defaults true (src/kernel/mempool_options.h:26-27,53-55; src/node/mempool_args.cpp:101). Therefore GRV-025372.md:124-129,138-147 is wrong that the change is RPC-only and relay-invariant. Under the candidate's global Solver relabel (solver.cpp:170-180), even an otherwise valid active-chain P2MR spend stops here before relay; script execution remains independently shape/flag driven (src/script/interpreter.cpp:2242-2245; validation.cpp:2307-2310). On an already-inactive chain spends were nonstandard anyway, but rej

## Supporting evidence

Pinned src/policy/policy.cpp:226-240 calls Solver on each spent prevout and returns TX_INPUTS_NOT_STANDARD when whichType == WITNESS_UNKNOWN; src/validation.cpp:894-899 calls ValidateInputsStandardness from MemPoolAccept::PreChecks under require_standard. Counterexample steps: (1) keep the current OP_2 <32-byte> output but alter Solver's result for it to the generic WITNESS_UNKNOWN branch (solver.cpp:177-181); (2) create a spend accepted by script rules; (3) submit to a default require_standard mempool. PreChecks rejects it at validation.cpp:895 with 'bad-txns-nonstandard-inputs' / 'input 0 witness program is undefined', before relay. Creation remains standard under policy.cpp:80-98, contrary to the claim that nothing else changes.
