---
id: FND-065357
type: finding
title: Graveyard record misstates pre-activation P2MR relay rejection mechanism
summary: GRV-001954 incorrectly claims ValidateInputsStandardness rejects pre-activation P2MR spends as WITNESS_UNKNOWN. Solver classifies them as WITNESS_V2_P2MR, so relay rejection occurs later via DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM.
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
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2295-2312
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2295-L2312
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 214-240
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L214-L240
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-339
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L339
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 214-220
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L214-L220
links:
- type: about
  target: SPC-net-node-p2mr-spending
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-output-policy
- type: about
  target: COD-net-node-p2mr-policy
- type: cites
  target: GRV-001954
finding_type: discrepancy
claim: The graveyard record's central claim about the relay rejection mechanism ('blocked at policy by the solver type') is false. The actual mechanism is that Solver returns WITNESS_V2_P2MR, ValidateInputsStandardness passes, and rejection occurs in PolicyScriptChecks via the SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM flag.
targets:
- SPC-net-node-p2mr-spending
- PIN-R1-net-node
- COD-net-node-p2mr-output-policy
- COD-net-node-p2mr-policy
claimed_severity: low
severity_argument: This is a low-severity discrepancy because it misdescribes an internal code path but does not affect the final security property (pre-activation spends are nonstandard to relay). The functional outcome is unchanged, and the spec correctly documents the intended behavior.
assumptions:
- The pinned code at blob 2fa9f5d7dc0cdf23cebe77a416159173ddc718ef is correct.
- The deployment state is pre-activation.
evidence: Solver.cpp lines 170-173 classify any 32-byte witness v2 program as WITNESS_V2_P2MR unconditionally. ValidateInputsStandardness only rejects NONSTANDARD and WITNESS_UNKNOWN, so it passes. PolicyScriptChecks uses STANDARD_SCRIPT_VERIFY_FLAGS (includes DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM) and lacks SCRIPT_VERIFY_P2MR pre-activation, causing the interpreter fallback to reject.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-001954 via promoted misalignment MIS-000116. Overturns GRV-001954. No existing FND covers this specific code-path discrepancy.
task: TASK-908124
lease: LSE-037731
misalignment_origin:
  misalignment_id: MIS-000116
  graveyard_id: GRV-001954
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 40500387
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-001954 falsely claimed ValidateInputsStandardness rejects pre-activation P2MR spends as WITNESS_UNKNOWN. It was wrong because Solver does not return WITNESS_UNKNOWN for these outputs; it returns WITNESS_V2_P2MR, making the described mechanism incorrect.
---

## What the text says

In `src/script/interpreter.cpp` (lines 2295-2312), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed ValidateInputsStandardness rejects pre-activation P2MR spends as WITNESS_UNKNOWN. It was wrong because Solver does not return WITNESS_UNKNOWN for these outputs; it returns WITNESS_V2_P2MR, making the described mechanism incorrect.

## The issue

The graveyard record's central claim about the relay rejection mechanism ('blocked at policy by the solver type') is false. The actual mechanism is that Solver returns WITNESS_V2_P2MR, ValidateInputsStandardness passes, and rejection occurs in PolicyScriptChecks via the SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM flag.

## Does it matter

This is a low-severity discrepancy because it misdescribes an internal code path but does not affect the final security property (pre-activation spends are nonstandard to relay). The functional outcome is unchanged, and the spec correctly documents the intended behavior.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-001954`
- **Misalignment ID:** `MIS-000116`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-001954 falsely claimed ValidateInputsStandardness rejects pre-activation P2MR spends as WITNESS_UNKNOWN. It was wrong because Solver does not return WITNESS_UNKNOWN for these outputs; it returns WITNESS_V2_P2MR, making the described mechanism incorrect.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the record's mechanism: Solver classification and ValidateInputsStandardness are deployment-independent. Pre-activation P2MR spends pass that input check and are rejected in PolicyScriptChecks through the generic discourage-upgradable-witness fallback. Preserve the intended block-valid/nonstandard-relay conclusion; no code-level policy bypass was found.

Independent confirmations: nemotron-3-ultra: First reviewer's misalignment verdict is correct. The graveyard record claims ValidateInputsStandardness rejects pre-activation P2MR spends as WITNESS_UNKNOWN (policy.cpp:234-240). But solver.cpp:170-172 returns WITNESS_V2_P2MR for any 32-byte witness v2 program unconditionally (no deployment check). Thus ValidateInputsStandardness passes (it only rejects NONSTANDARD and WITNESS_UNKNOWN). The actual relay gate is PolicyScriptChecks: validation.cpp:1140 builds flags = STANDARD_SCRIPT_VERIFY_FLAGS | (GetBlockScriptFlags & P2MR_SCRIPT_VERIFY_FLAGS). Before activation GetBlockScriptFlags omits SCRIPT_VERIFY_P2MR (validation.cpp:2308-2310), so flags = STANDARD_SCRIPT_VERIFY_FLAGS which includes SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM (policy.h:126). Interpreter.cpp:2242 requires SCRIPT_VERIFY_P2MR to enter P2MR branch; without it, the generic fallback at interpreter.cpp:2299-2304 rejects when DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM is set, else returns success. p2mr_tests.cpp:78-83 explicitly tests this: consensus allows, standard flags reject with SCRIPT_ERR_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM. doc/p2mr-pqc.md:219-220 documents the same. The record's mechanism is wrong; the | glm-5.3: Confirmed at PIN-R1-net-node (all four cited blobs verified; solver.cpp is 2fa9f5d7). Solver classifies any 32-byte witness v2 program as WITNESS_V2_P2MR unconditionally (src/script/solver.cpp:170-173; Solver takes no deployment/height input), so ValidateInputsStandardness never sees WITNESS_UNKNOWN for a P2MR prevout (src/policy/policy.cpp:226-240 rejects only NONSTANDARD/WITNESS_UNKNOWN). The record's central mechanism ('blocked at policy by the solver type', where_it_broke, reusable_parts) is false. The real relay gate reproduces: PolicyScriptChecks uses STANDARD_SCRIPT_VERIFY_FLAGS, which statically includes SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM (src/policy/policy.h:118-131), plus P2MR flags only where deployed (src/validation.cpp:1137-1143, comment

## Supporting evidence

PIN-R1-net-node src/script/solver.cpp:155-180, src/policy/policy.cpp:214-262, src/validation.cpp:1130-1154 and 2269-2312, src/script/interpreter.cpp:2242-2243 and 2299-2304, src/test/p2mr_tests.cpp:78-83. Counterexample: spend a pre-activation OP_2 PUSH32 prevout with empty scriptSig and witness [empty script, control byte 0xc3]. Solver returns WITNESS_V2_P2MR, so ValidateInputsStandardness does not emit bad-txns-nonstandard-inputs. Under STANDARD_SCRIPT_VERIFY_FLAGS without SCRIPT_VERIFY_P2MR the interpreter emits DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM; under consensus flags without that policy bit it returns true. The pinned baseline also includes solver.cpp at blob 2fa9f5d7dc0cdf23cebe77a416159173ddc718ef, contrary to the record's inventory caveat.
