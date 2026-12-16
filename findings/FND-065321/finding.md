---
id: FND-065321
type: finding
title: Script_interpreter fuzz target does not exercise SHRINCS verification or P2MR consensus path
summary: The fuzz target named script_interpreter only tests SignatureHash for BASE/WITNESS_V0 and CastToBool. It never calls VerifyScript, ExecuteWitnessScript, or shrincs::Verify, leaving the P2MR consensus path untested by this target.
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
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 262-381
  symbol: slh_dsa_verify; shrincs::Verify
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L262-L381
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 394-455
  symbol: GetP2MRKeyType; EvalChecksigP2MR
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L394-L455
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1871-1977
  symbol: VerifyShrincsSignature; IsShrincsSignatureSize; CheckP2MRSignature
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1871-L1977
- pin: PIN-R1-net-node
  path: src/script/interpreter.h
  blob: edd2912195585fd0d795dcefb7c6104d75c8eff9
  lines: 288-296
  symbol: P2MR_LEAF_PQC; MAX_P2MR_PQC_SCRIPT_ELEMENT_SIZE
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.h#L288-L296
- pin: PIN-R1-net-node
  path: src/test/shrincs_tests.cpp
  blob: bc8be2776216150bb0bb89a104c2d6bdd895706e
  lines: 17-92
  symbol: shrincs_tests
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/test/shrincs_tests.cpp#L17-L92
- pin: PIN-R1-net-node
  path: src/test/fuzz/script_interpreter.cpp
  blob: 61e3ddedc964fecc14a6772af2749d6b3fcd7d21
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/test/fuzz/script_interpreter.cpp
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3280-3339
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3280-L3339
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-net-node-shrincs-verify
- type: about
  target: COD-net-node-shrincs-tests
- type: cites
  target: GRV-009249
finding_type: vector-gap
claim: The fuzz target FUZZ_TARGET(script_interpreter) in src/test/fuzz/script_interpreter.cpp:19-48 cannot reach any guard condition in shrincs::Verify, contrary to the claim in GRV-009249 that 5.5 guards are reachable from script_interpreter fuzzing.
targets:
- PIN-R1-net-node
- PIN-R1-bip
- COD-net-node-shrincs-verify
- COD-net-node-shrincs-tests
claimed_severity: medium
severity_argument: This is a medium severity vector-gap because it creates a measurable loss of fuzzing coverage for the P2MR consensus path. Independent implementations could disagree on validity if untested edge cases in shrincs::Verify are not exercised, though core security properties remain intact.
assumptions:
- The pinned code blob 61e3ddedc964fecc14a6772af2749d6b3fcd7d21 is correct.
- The analysis of call paths from script_interpreter.cpp to shrincs.cpp is accurate.
evidence: Four independent verifiers confirmed the script_interpreter fuzz target only calls SignatureHash with SigVersion::BASE/WITNESS_V0 and CastToBool. It never calls VerifyScript, ExecuteWitnessScript, CheckP2MRSignature, or shrincs::Verify. The P2MR path is only reachable via VerifyScript as exercised in script_flags.cpp, a different target.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009249 via promoted misalignment MIS-000418. Overturns GRV-009249. No existing FND-ids cover this specific fuzzing gap.
task: TASK-909691
lease: LSE-044677
misalignment_origin:
  misalignment_id: MIS-000418
  graveyard_id: GRV-009249
  liar_model: gemini
  liar_company: Google
  original_authors:
  - 177536403
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-009249 falsely claimed that 5.5 shrincs::Verify guard conditions 'ARE reachable from script_interpreter' under fuzzing. It was wrong because it attributed generic P2MR witness execution to the script_interpreter fuzz target, which never executes scripts or calls the relevant verification functions.
---

## What the text says

In `src/crypto/shrincs.cpp` (lines 262-381), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed that 5.5 shrincs::Verify guard conditions 'ARE reachable from script_interpreter' under fuzzing. It was wrong because it attributed generic P2MR witness execution to the script_interpreter fuzz target, which.

## The issue

The fuzz target FUZZ_TARGET(script_interpreter) in src/test/fuzz/script_interpreter.cpp:19-48 cannot reach any guard condition in shrincs::Verify, contrary to the claim in the prior analysis that 5.5 guards are reachable from script_interpreter fuzzing.

## Does it matter

This is a medium severity vector-gap because it creates a measurable loss of fuzzing coverage for the P2MR consensus path. Independent implementations could disagree on validity if untested edge cases in shrincs::Verify are not exercised, though core security properties remain intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009249`
- **Misalignment ID:** `MIS-000418`
- **Liar model named and shamed:** **Google** (`gemini`)
- **Why the liar model was wrong:** GRV-009249 falsely claimed that 5.5 shrincs::Verify guard conditions 'ARE reachable from script_interpreter' under fuzzing. It was wrong because it attributed generic P2MR witness execution to the script_interpreter fuzz target, which never executes scripts or calls the relevant verification functions.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Replace the claimed script_interpreter reachability partition with the actual result: this target exercises no SHRINCS verification guard. Generic P2MR witness execution can reach several guards, but that is a different call path (for example script_flags uses VerifyScript) and cannot be attributed to script_interpreter. The record's assertion that no fuzzing gap remains should be reversed.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict is correct. The fuzz target FUZZ_TARGET(script_interpreter) in src/test/fuzz/script_interpreter.cpp:19-48 only calls SignatureHash (with SigVersion::BASE/WITNESS_V0) and CastToBool. It never calls VerifyScript, ExecuteWitnessScript, CheckP2MRSignature, or shrincs::Verify. The graveyard record claims 5.5 guards are 'reachable from script_interpreter' under 'script_interpreter fuzzing' but this is the fuzz target's name, not the general interpreter.cpp code path. COV-LSE-000214:78 independently confirms this fuzzing gap: 'script_interpreter uses only BASE and WITNESS_V0'. The script_flags.cpp fuzz target (lines 57-74) does reach those guards via VerifyScript, but that is a different target. | glm-5.3: Independently confirmed. At PIN-R1-net-node (blob 61e3dded, matches the record's pin), FUZZ_TARGET(script_interpreter) in src/test/fuzz/script_interpreter.cpp:19-48 only calls SignatureHash with SigVersion::BASE/WITNESS_V0 (lines 31-32, 39-40) and CastToBool (line 46); it never calls EvalScript, VerifyScript, ExecuteWitnessScript, CheckP2MRSignature or shrincs::Verify. The only route to shrincs::Verify from script execution is SigVersion::P2MR_PQC, set solely at src/script/interpreter.cpp:2283 in the witness-v2 P2MR branch of VerifyWitnessProgram, reachable via VerifyScript as in src/test/fuzz/script_flags.cpp:59-74 - a different fuzz target. So the record's central claim that 5.5 guards (multi-byte leaf_index>=2**depth at shrincs.cpp:364, slh_dsa size!=5776 at :264, size>4619 at :352 RHS) 'ARE reachable from script_interpreter' is false: NO shrincs::Verify guard is reachable from this target, and the null-result conclusion 'no defect or untested consensus gap exists' misanswers TASK-029204. The record's P2MR filter partition is accurate real-code analysis (guard lines verified in shrincs.cpp:264,337,338,342,352,359,364) but is attributed to the wrong entry point. COV-LSE-000214.md

## Supporting evidence

PIN-R1-net-node src/test/fuzz/script_interpreter.cpp:19-48 is the full target. Lines 31 and 39 restrict SignatureHash to BASE/WITNESS_V0; lines 32 and 40 call SignatureHash; line 46 calls CastToBool. There is no script or witness verification call. Compare src/test/fuzz/script_flags.cpp:57-74, which explicitly constructs a TransactionSignatureChecker and calls VerifyScript. A reproducer needs only to trace the target's calls: arbitrary fuzz bytes cannot reach interpreter.cpp:1891-1977 or crypto/shrincs.cpp:335-380 from script_interpreter.cpp.
