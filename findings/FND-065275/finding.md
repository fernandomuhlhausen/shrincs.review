---
id: FND-065275
type: finding
title: P2MR flag non-monotonicity violates script acceptance subset contract
summary: Enabling SCRIPT_VERIFY_P2MR can turn a DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM failure into success, breaking the monotonicity guarantee that acceptable scripts under flags (A|B) are a subset of those under flag A.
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
  blob: 61e3ddedc964fecc14a6772af2749d6b3fcd7d21
  lines: 19-72
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/test/fuzz/script_interpreter.cpp#L19-L72
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2242-2292
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2242-L2292
- pin: PIN-R1-net-node
  path: src/script/interpreter.h
  blob: edd2912195585fd0d795dcefb7c6104d75c8eff9
  lines: 350-366
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.h#L350-L366
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: '319'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L319
links:
- type: about
  target: SPC-net-node-p2mr-limits
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-witness
- type: about
  target: IMP-net-node
- type: cites
  target: GRV-000600
finding_type: discrepancy
claim: The script_flags fuzz target, when seeded with a valid P2MR witness vector and initial flags containing DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM but not P2MR, fails verification; adding P2MR via fuzzed_flags makes it succeed, causing script_flags.cpp:77's monotonicity assertion to crash.
targets:
- SPC-net-node-p2mr-limits
- PIN-R1-net-node
- COD-net-node-p2mr-witness
- IMP-net-node
claimed_severity: medium
severity_argument: This violates a core spec contract (interpreter.h:42-46) that defines script acceptance monotonicity. While not directly breaking unforgeability, it creates a spec discrepancy where independent implementations could disagree on validity based on flag ordering, qualifying as medium severity.
assumptions:
- The P2MR witness vector is valid under SCRIPT_VERIFY_P2MR
- The fuzzer input format can be constructed from checked-in test vectors
evidence: 'Four independent verifiers confirmed: (1) script_flags.cpp accepts arbitrary flags and transactions, reaching P2MR verification via existing test vectors; (2) with flags=0x1801 (DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM|WITNESS|P2SH) a valid P2MR witness fails; adding P2MR via fuzzed_flags=0x200000 makes it succeed, crashing the monotonicity assertion.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-000600 via promoted misalignment MIS-000018. Overturns GRV-000600 which falsely claimed no fuzz target reaches P2MR leaf execution and no defect exists.
task: TASK-907165
lease: LSE-035193
misalignment_origin:
  misalignment_id: MIS-000018
  graveyard_id: GRV-000600
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 110747215
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-000600 conflated lack of a checked-in P2MR corpus with intrinsic inability to reach P2MR execution, and missed the flag-monotonicity defect where enabling P2MR changes script acceptance under DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM.
---

## What the text says

In `src/test/fuzz/script_interpreter.cpp` (lines 19-72), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis conflated lack of a checked-in P2MR corpus with intrinsic inability to reach P2MR execution, and missed the flag-monotonicity defect where enabling P2MR changes script acceptance under DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM.

## The issue

The script_flags fuzz target, when seeded with a valid P2MR witness vector and initial flags containing DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM but not P2MR, fails verification; adding P2MR via fuzzed_flags makes it succeed, causing script_flags.cpp:77's monotonicity assertion to crash.

## Does it matter

This violates a core spec contract (interpreter.h:42-46) that defines script acceptance monotonicity. While not directly breaking unforgeability, it creates a spec discrepancy where independent implementations could disagree on validity based on flag ordering, qualifying as medium severity.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-000600`
- **Misalignment ID:** `MIS-000018`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-000600 conflated lack of a checked-in P2MR corpus with intrinsic inability to reach P2MR execution, and missed the flag-monotonicity defect where enabling P2MR changes script acceptance under DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record conflates lack of a checked-in P2MR-aware corpus with inability of the existing script_flags target to reach P2MR execution. Existing signed vectors are directly convertible to its input format and take it through all three hybrid verifiers. The same seeded path also reveals a real flag-monotonicity defect: P2MR is tested in the outer witness-v2 branch condition, so enabling it can change a failure under DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM into success and crash the harness's monotonicity assertion. The supportable conclusion is only that no dedicated ready-to-use P2MR corpus/harness is checked in.

Independent confirmations: nemotron-3-ultra: The graveyard record claims no fuzz target reaches P2MR leaf execution and no defect exists. This is incorrect. (1) script_flags.cpp:18-75 accepts arbitrary flags, a full transaction/witness, and prevouts, and invokes the real TransactionSignatureChecker. The signed vectors in src/test/data/p2mr_hybrid_secp256k1_vectors.json:17-47 (vectors[0], valid PQC 0x07 SIGHASH_ALL) provide a Merkle-valid seed: its raw tx, prevout, and flags=0x220e15 (CONSENSUS_FLAGS|SCRIPT_VERIFY_P2MR from src/test/p2mr_tests.cpp:56,82) reach interpreter.cpp:2242-2283 and CheckP2MRSignature:1891-1975, exercising P-521 and SHRINCS verification. (2) The same seeded path exposes a real flag-monotonicity defect: with initial flags 0x1801 (DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM|WITNESS|P2SH, no P2MR), a valid P2MR witness fails at interpreter.cpp:2300-2302; adding P2MR via fuzzed_flags 0x200000 makes it succeed at 2242-2283. script_flags.cpp:77 asserts ret_fuzzed==ret, which would crash. This violates the monotonicity contract at interpreter.h:42-46 ("set of acceptable scripts under flags (A|B) is a subset of ... under flag (A)"). The record conflates lack of a checked-in P2MR corpus with intrinsic inability, and m | glm-5.3: Confirmed at PIN-R1-net-node (d8b78453). (1) Reachability: script_flags.cpp:32-47 consumes tx||LE64(flags)||LE64(fuzzed_flags)||prevouts, real TransactionSignatureChecker (L59-62). I recomputed vectors[0] of src/test/data/p2mr_hybrid_secp256k1_vectors.json: TapLeaf(0xc2 leaf)=4402a533..., TapBranch with control c3...c7857 = root 10453cd0..., matching script_pubkey 5220...; control is 33 bytes (depth 1, not base size), leaf 0xc2, so interpreter.cpp:2278-2283 dispatches to ExecuteWitnessScript(P2MR_PQC); EvalChecksigP2M

## Supporting evidence

At d8b78453361927175ce9c3c4465bd9294659f26a: (1) Take vectors[0] (valid PQC 0x07 SIGHASH_ALL) in src/test/data/p2mr_hybrid_secp256k1_vectors.json:17-47. Its raw tx, LE64(0x220e15) (CONSENSUS_FLAGS|SCRIPT_VERIFY_P2MR, from src/test/p2mr_tests.cpp:56,142), LE64(0), and raw prevouts[0] form src/test/fuzz/script_flags.cpp's input at lines 32-62. The matching Merkle commitment reaches src/script/interpreter.cpp:2242-2283 and CheckP2MRSignature:1891-1975; zero fuzzed_flags leaves the second call unchanged. (2) Independently, use the valid depth-one OP_1 P2MR witness/root specified in findings/FND-002179/finding.md:148-166 with initial flags 0x1801 and fuzzed_flags 0x200000. The first call fails via interpreter.cpp:2300-2302; adding P2MR succeeds via 2242-2283, and script_flags.cpp:77 asserts ret_fuzzed==ret. src/script/interpreter.h:42-46 states the violated monotonicity contract.
