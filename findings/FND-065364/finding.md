---
id: FND-065364
type: finding
title: Script_flags fuzz target reaches P2MR/P-521/SHRINCS verification routines
summary: The script_flags fuzz target deserializes full witness transactions with valid prevouts and P2MR flags, enabling execution of VerifyWitnessProgram, CheckP2MRSignature, p521::VerifySchnorr, and shrincs::Verify via valid P2MR vectors.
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
  path: src/test/fuzz/script_interpreter.cpp
  lines: 19-72
  symbol: FUZZ_TARGET(script_interpreter), FUZZ_TARGET(sighash_cache)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/test/fuzz/script_interpreter.cpp#L19-L72
links:
- type: about
  target: SPC-net-node-p2mr-overview
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-016221
finding_type: vector-gap
claim: The original record claimed no P2MR/P-521/SHRINCS routines are reachable in script fuzz, but src/test/fuzz/script_flags.cpp (lines 27–77) with valid inputs reaches all those routines.
targets:
- SPC-net-node-p2mr-overview
- PIN-R1-net-node
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin: the spec permits P2MR via script_flags, and the existing fuzz infrastructure can exercise P2MR/P-521/SHRINCS verification paths, yet the graveyard record incorrectly implied they were unreachable, potentially misleading coverage assessment and test design.'
assumptions:
- The pinned commit d8b78453361927175ce9c3c4465bd9294659f26a accurately reflects the code under audit.
- The P2MR hybrid vector in src/test/data/p2mr_hybrid_secp256k1_vectors.json is valid and correctly formatted for script_flags consumption.
evidence: Multiple swarm verifiers independently confirmed that script_flags.cpp deserializes transactions with witness, prevouts, and P2MR flags, and that valid inputs trigger VerifyWitnessProgram → CheckP2MRSignature → p521::VerifySchnorr/shrincs::Verify. A clean-room reproduction using vector 1 from p2mr_hybrid_secp256k1_vectors.json succeeds.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-016221 via promoted misalignment MIS-000695. This MIS overturns GRV-016221, which incorrectly generalized a local observation (script_interpreter.cpp only uses BASE/WITNESS_V0) to all script fuzz targets, ignoring the existence and capabilities of script_flags.cpp.
task: TASK-910208
lease: LSE-048961
misalignment_origin:
  misalignment_id: MIS-000695
  graveyard_id: GRV-016221
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model confined its audit to script_interpreter.cpp and falsely concluded no P2MR/P-521/SHRINCS routines are reachable in script fuzz, ignoring that script_flags.cpp is a separate, fully capable fuzz target that does reach them.
---

## What the text says

In `src/test/fuzz/script_interpreter.cpp` (lines 19-72), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model confined its audit to script_interpreter.cpp and falsely concluded no P2MR/P-521/SHRINCS routines are reachable in script fuzz, ignoring that script_flags.cpp is a separate, fully capable fuzz target that does reach them.

## The issue

The original record claimed no P2MR/P-521/SHRINCS routines are reachable in script fuzz, but src/test/fuzz/script_flags.cpp (lines 27–77) with valid inputs reaches all those routines.

## Does it matter

This is a measurable loss of security margin: the spec permits P2MR via script_flags, and the existing fuzz infrastructure can exercise P2MR/P-521/SHRINCS verification paths, yet the graveyard record incorrectly implied they were unreachable, potentially misleading coverage assessment and test design.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016221`
- **Misalignment ID:** `MIS-000695`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** The model confined its audit to script_interpreter.cpp and falsely concluded no P2MR/P-521/SHRINCS routines are reachable in script fuzz, ignoring that script_flags.cpp is a separate, fully capable fuzz target that does reach them.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The graveyard record stopped at script_interpreter.cpp and generalized its local result to existing script fuzzing. The existing script_flags target has a real checker, witness and spent-output setup and can reach all new verification routines with suitable inputs. Its practical unseeded coverage and separate flag-monotonicity assertion do not erase reachability on a valid first call.

Independent confirmations: nemotron-3-ultra: The graveyard record claims no P2MR/P-521/SHRINCS routines are reachable from 'script fuzz' but only audited src/test/fuzz/script_interpreter.cpp (two targets). The script_flags.cpp target (lines 27-77) deserializes transactions with witness, spends outputs, and flags including SCRIPT_VERIFY_P2MR; initializes PrecomputedTransactionData with spent_outputs (line 55), setting m_spent_outputs_ready=true (interpreter.cpp:1524); calls VerifyScript with TransactionSignatureChecker (line 62). With P2MR flags, VerifyWitnessProgram dispatches to P2MR_PQC/P2MR_ECC (interpreter.cpp:2242-2291), ExecuteWitnessScript runs the witness script, and CheckP2MRSignature (interpreter.cpp:1891-1977) invokes secp256k1, p521::VerifySchnorr (line 1970), and shrincs::Verify (line 1974). Valid vectors exist (p2mr_hybrid_secp256k1_vectors.json:17-47). The record's generalization is false; the candidate's misalignment verdict is correct. | glm-5.3: Confirmed. The record's narrow claim is true (src/test/fuzz/script_interpreter.cpp:19-72 uses only BASE/WITNESS_V0), but its null conclusion is false. FUZZ_TARGET(script_flags) (src/test/fuzz/script_flags.cpp:27-62) deserializes a witness tx, fuzz-controlled u64 flags (src/script/verify_flags.h:17) and all prevouts, inits real PrecomputedTransactionData, and calls VerifyScript with TransactionSignatureChecker; IsValidFlagCombination (src/test/util/script.cpp:8-13) permits P2SH|WITNESS|P2MR. Then src/script/interpreter.cpp:2242 enters the P2MR branch, 2266 checks the root, 2278-2283 run the 0xc2 leaf, and EvalChecksigP2MR:437 calls CheckP2MRSignature (1891-1977), which invokes secp256k1 (1965), p521::VerifySchnorr (1879-1882 via 1970) and shrincs::Verify (1872-1876 via 1974). Evidence reproduces clean-room: vector 1 of src/test/data/p2mr_hybrid_secp256k1_vectors.json (PQC 0x07, error null) yields a valid 1077-byte input tx||LE64(0x200801)||LE64(0)||prevout; 0x200801 = bits 0/11/21 of the enum at src/script/interpreter.

## Supporting evidence

At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a: use the valid 'PQC 0x07, SIGHASH_ALL' object in src/test/data/p2mr_hybrid_secp256k1_vectors.json:17-47. Feed script_flags the raw concatenation tx || LE64(0x200801) || LE64(0) || prevouts[0]. The flags are P2SH|WITNESS|P2MR and fuzzed_flags is zero. src/test/fuzz/script_flags.cpp:32-62 accepts and executes the input; lines 65-77 repeat the same successful check without changing flags. The matching root at interpreter.cpp:2266 succeeds, the 0xc2 branch runs at 2278-2283, and lines 1962-1975 invoke secp256k1, P-521 and SHRINCS verification in order.
