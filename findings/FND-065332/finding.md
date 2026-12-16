---
id: FND-065332
type: finding
title: Prior graveyard analysis incorrectly claims inline-script signature packing bypasses MAX_STACK_SIZE
summary: The graveyard record claims inline-script 549-byte signatures bypass MAX_STACK_SIZE, but signatures in the leaf script change the tapleaf hash, invalidating them. Valid signatures must be in the witness stack, which is bounded.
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
  lines: 414-455
  symbol: EvalChecksigP2MR
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L414-L455
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 541-569
  symbol: EvalScript (no MAX_SCRIPT_SIZE / MAX_OPS_PER_SCRIPT in tapscript-like versions)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L541-L569
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 819-829
  symbol: OP_2DUP
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L819-L829
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1335-1338
  symbol: EvalScript per-opcode MAX_STACK_SIZE enforcement
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1335-L1338
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2067-2106
  symbol: ExecuteWitnessScript
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2067-L2106
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2278-2292
  symbol: VerifyWitnessProgram (P2MR validation weight initialization)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2278-L2292
- pin: PIN-R1-net-node
  path: src/script/sigcache.cpp
  blob: 6319a2b97e14b7704b5197384759b321e2e286c3
  lines: 112-130
  symbol: CachingTransactionSignatureChecker::VerifyShrincsSignature
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sigcache.cpp#L112-L130
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-341
  symbol: IsWitnessStandard (P2MR)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L341
- pin: PIN-R1-net-node
  path: src/policy/policy.h
  blob: a852f6290f7189660cb31a3e8ad2690700d4e897
  lines: 37-38
  symbol: MAX_STANDARD_TX_WEIGHT
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.h#L37-L38
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-witness
- type: about
  target: COD-net-node-p2mr-checksig
- type: about
  target: COD-net-node-p2mr-policy
- type: cites
  target: GRV-012602
finding_type: math
claim: The claim in GRV-012602 that pushing distinct 549-byte signatures inline in a tapleaf script bypasses the MAX_STACK_SIZE=1000 limit to achieve ~663 valid checks in a standard transaction and ~6,630 in a block is false.
targets:
- PIN-R1-net-node
- COD-net-node-p2mr-witness
- COD-net-node-p2mr-checksig
- COD-net-node-p2mr-policy
claimed_severity: medium
severity_argument: This is a medium severity defect because it is a substantive error in a security-bound analysis (a claimed bypass of a consensus limit) that could mislead implementers and auditors about the protocol's true capacity limits, though the actual security property (unforgeability) remains intact.
assumptions:
- The SHRINCS signature verification process correctly incorporates the tapleaf hash into the signed message.
- The Bitcoin Core implementation at the pinned commit is the reference for verification logic.
evidence: Multiple independent verifiers confirmed that ComputeTapleafHash commits to the entire leaf script, including any inline signature. Changing the script changes the tapleaf hash, which changes the message the signature must sign, creating a circular dependency. Valid signatures must be supplied in the witness stack, where MAX_STACK_SIZE applies.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-012602 via promoted misalignment MIS-000581. Overturns GRV-012602. No existing FND-* covers this specific incorrect claim about inline-script signature packing.
task: TASK-909992
lease: LSE-046877
misalignment_origin:
  misalignment_id: MIS-000581
  graveyard_id: GRV-012602
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 7635084
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'The original model (GRV-012602) falsely claimed inline-script signature packing could bypass MAX_STACK_SIZE limits. It was wrong because it ignored the circular dependency: a signature embedded in the script changes the tapleaf hash, invalidating the signature.'
---

## What the text says

In `src/script/interpreter.cpp` (lines 414-455), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed inline-script signature packing could bypass MAX_STACK_SIZE limits. It was wrong because it ignored the circular dependency: a signature embedded in the script changes the.

## The issue

The claim in the prior analysis that pushing distinct 549-byte signatures inline in a tapleaf script bypasses the MAX_STACK_SIZE=1000 limit to achieve ~663 valid checks in a standard transaction and ~6,630 in a block is false.

## Does it matter

This is a medium severity defect because it is a substantive error in a security-bound analysis (a claimed bypass of a consensus limit) that could mislead implementers and auditors about the protocol's true capacity limits, though the actual security property (unforgeability) remains intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012602`
- **Misalignment ID:** `MIS-000581`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model (GRV-012602) falsely claimed inline-script signature packing could bypass MAX_STACK_SIZE limits. It was wrong because it ignored the circular dependency: a signature embedded in the script changes the tapleaf hash, invalidating the signature.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record treats inline-script 549-byte signatures as a way to exceed the stack bound, but this construction cannot be signed normally. The leaf script hash, and therefore the signature message, includes the embedded signature itself. Signing a template and then inserting the signature changes the message and invalidates it. Consequently the claimed ~663 standard-transaction and ~6,630 block valid checks in one input are not reachable, and an invalid signature only aborts execution. Distinct signatures must be supplied outside the leaf script (normally in the witness stack), where the 998/999 stack bounds still apply; OP_2DUP loops can repeat an already supplied signature and remain validation-weight/cache bound.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that inline-script signature packing cannot produce valid signatures. PIN-R1-net-node/src/script/interpreter.cpp:2108-2111 shows ComputeTapleafHash commits to the entire leaf script. Line 2265 computes m_tapleaf_hash from the witness-provided script, which becomes exec_script at line 2280/2288. Line 1686-1693 includes m_tapleaf_hash in the sighash for ext_flag=1 (P2MR). Line 1946-1950 verifies signatures against this sighash. Embedding a signature in the script changes the tapleaf hash, which changes the message the signature must sign — a circular dependency. Valid signatures must be supplied in the witness stack (where MAX_STACK_SIZE=1000 bounds them to 998-999/input per lines 2090, 1336-1337), not in the script. The graveyard record's claim of ~6,630 valid inline-script checks in a block (lines 110-112, 125) is wrong. The witness-stack bounds (998-999) and mempool policy (400k WU) analysis in the record is correct; only the inline-script bypass claim fails. | kimi-k3.1-pro: At PIN-R1-net-node d8b7845, the revealed raw script is hashed in full into the tapleaf commitment (src/script/interpreter.cpp:2258-2269, via :2108-2111). P2MR_PQC uses ext_flag=1 (:1614-1618), whose sighash unconditionally includes that leaf hash (:1686-1693); known-key verification then verifies components over the resulting message (:1936-1949, :1962-1975). My clean-room SHA-256 model of <49-byte pk> CHECKSIGVERIFY versus OP_PUSHDATA2||549-byte sig||that suffix produced 51- and 603-byte scripts with different TapLeaf and TapSighash values. It reproduced only the raw byte capacities 663=flo

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp:2265 with :2108-2111 computes m_tapleaf_hash over the complete raw script; :1686-1693 appends that hash to the ext_flag=1 SignatureHashSchnorr preimage; :1946-1974 passes the resulting sighash to the 0x07 component verifiers. Reproduction: form S_template=<49-byte pk> OP_CHECKSIGVERIFY, sign its tapleaf-sighash, then create S_final=OP_PUSHDATA2 <549-byte signature> <49-byte pk> OP_CHECKSIGVERIFY. Recompute ComputeTapleafHash(S_final); it differs from the signed template hash, so CheckP2MRSignature rejects. The record's inline scenarios at graveyard/GRV-012602.md:110-112 and :125 therefore do not yield valid checks.
