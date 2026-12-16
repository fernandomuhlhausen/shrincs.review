---
id: FND-065317
type: finding
title: P2MR sigversions incorrectly exempt from opcode-count enforcement
summary: P2MR_PQC and P2MR_ECC sigversions skip the 201-opcode limit entirely due to gated checks, allowing scripts with >201 non-push opcodes to validate, contrary to spec intent.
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
  lines: 539-566
  symbol: script-size gate to BASE/WITNESS_V0; push check against the per-sigversion element limit; legacy op-count increment
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L539-L566
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 369-386
  symbol: MaxScriptElementSize per sigversion; static asserts that hybrid signatures fit each cap
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L369-L386
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2093-2096
  symbol: witness-stack item check against the same per-sigversion limit
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2093-L2096
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-witness
- type: about
  target: COD-net-node-p2mr-script-tests
- type: cites
  target: GRV-007821
finding_type: discrepancy
claim: In Bitcoin Core at commit d8b7845, P2MR_PQC (0xc2) and P2MR_ECC (0xc4) script executions bypass the MAX_OPS_PER_SCRIPT (201) enforcement because the opcode-count increment (L564-569) and check (L1233-1235) are gated to BASE/WITNESS_V0 only, and OP_CHECKMULTISIG returns early (L1222) for IsTapscriptLike sigversions.
targets:
- PIN-R1-net-node
- COD-net-node-p2mr-witness
- COD-net-node-p2mr-script-tests
claimed_severity: medium
severity_argument: This is a spec/implementation discrepancy where a documented consensus limit (201 non-push ops) is not enforced for P2MR leaves, creating a divergence from expected behavior. While the validation-weight debit provides some cost bounding, the missing opcode limit could allow script constructions that bypass intended resource constraints.
assumptions:
- The pinned code at d8b78453361927175ce9c3c4465bd9294659f26a is correct.
- The spec intends opcode limits to apply uniformly across sigversions unless explicitly exempted.
evidence: Code inspection shows MAX_SCRIPT_SIZE check (L541-543) and opcode increment (L564-569) are gated to BASE/WITNESS_V0. For P2MR (IsTapscriptLike), OP_CHECKMULTISIG returns at L1222 before the nOpCount check at L1233-1235. A 0xc2 leaf with 202 OP_NOP + OP_1 would validate without SCRIPT_ERR_OP_COUNT.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-007821 via promoted misalignment MIS-000376. Overturns GRV-007821 which falsely claimed 'opcode count limit is enforced for tapscript-family sigversions including P2MR at the final CHECKSIG-free fallthrough'.
task: TASK-909641
lease: LSE-043878
misalignment_origin:
  misalignment_id: MIS-000376
  graveyard_id: GRV-007821
  liar_model: glm-5.3
  liar_company: Zhipu AI
  original_authors:
  - 86735675
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-007821 incorrectly stated P2MR enforces the 201-opcode limit at L1234, but code analysis shows the increment and check are gated to legacy sigversions only, and OP_CHECKMULTISIG returns early for tapscript-like versions.
---

## What the text says

In `src/script/interpreter.cpp` (lines 539-566), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly stated P2MR enforces the 201-opcode limit at L1234, but code analysis shows the increment and check are gated to legacy sigversions only, and OP_CHECKMULTISIG returns early for tapscript-like.

## The issue

In Bitcoin Core at commit d8b7845, P2MR_PQC (0xc2) and P2MR_ECC (0xc4) script executions bypass the MAX_OPS_PER_SCRIPT (201) enforcement because the opcode-count increment (L564-569) and check (L1233-1235) are gated to BASE/WITNESS_V0 only, and OP_CHECKMULTISIG returns early (L1222) for IsTapscriptLike sigversions.

## Does it matter

This is a spec/implementation discrepancy where a documented consensus limit (201 non-push ops) is not enforced for P2MR leaves, creating a divergence from expected behavior. While the validation-weight debit provides some cost bounding, the missing opcode limit could allow script constructions that bypass intended resource constraints.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007821`
- **Misalignment ID:** `MIS-000376`
- **Liar model named and shamed:** **Zhipu AI** (`glm-5.3`)
- **Why the liar model was wrong:** GRV-007821 incorrectly stated P2MR enforces the 201-opcode limit at L1234, but code analysis shows the increment and check are gated to legacy sigversions only, and OP_CHECKMULTISIG returns early for tapscript-like versions.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the null result's limit map. P2MR_PQC (0xc2) and P2MR_ECC (0xc4) skip both the 10,000-byte script-size cap and all opcode-count enforcement, like tapscript. Keep the valid part: MaxScriptElementSize gives 6,000-byte pushes/witness items for 0xc2 and 520 bytes for 0xc4 at both enforcement sites. Do not describe L541 as a 6,000-byte cap or L1234 as P2MR enforcement.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. Two false claims in the graveyard record's limit map:

1. Script size: L541 checks `script.size() > MAX_SCRIPT_SIZE` (10,000 bytes, script.h:41), not 6,000. The 6,000 value is MAX_P2MR_PQC_SCRIPT_ELEMENT_SIZE (interpreter.h:295) — an element/push limit, not a script-size cap. The record mislabels the 10,000-byte BASE/WITNESS_V0-only script cap as "6000-byte".

2. Opcode count: The record claims enforcement "for tapscript-family sigversions including P2MR at the final CHECKSIG-free fallthrough" pointing to L1234. But L1222 returns SCRIPT_ERR_TAPSCRIPT_CHECKMULTISIG for all IsTapscriptLike versions (P2MR_PQC/P2MR_ECC included) before L1233-1235. The main-loop increment at L566 is also gated to BASE/WITNESS_V0 only (L564-569). Thus P2MR has NO opcode-count enforcement at all. A 0xc2 leaf with 202 OP_NOP + OP_1 would not hit SCRIPT_ERR_OP_COUNT.

The element-size portion (6,000B for 0xc2, 520B for 0xc4 at push site L561 and witness site L2095-2096) is correct. But the two errors above change the record's conclusion about which limits apply. | kimi-k3.1-pro: At d8b78453361927175ce9c3c4465bd9294659f26a, src/script/script.h:41 defines MAX_SCRIPT_SIZE as 10,000 bytes; the 6,000 value is MAX_P2MR_PQC_SCRIPT_ELEMENT_SIZE (src/script/interpreter.h:295). EvalScript compares script.size() with MAX_SCRIPT_SIZE only for BASE/WITNESS_V0 (src/script/interpreter.cpp:541-543), so the record's '6000-byte script cap' is wrong. Its opcode-count conclusion is also false: IsTapscriptLike includes both P2MR versions (interpreter.cpp:377-380), the per-op increment/check is gated to BASE/WITNESS_V0 (:564-569), and OP_CHECKMULTISIG returns TAPSCRIPT_CHECKMULTISIG at :1222 before the nOpCount update/check at :1233-1235. A depth>0 0xc2 leaf with 202 OP_NOPs followed by OP_1 has 202 non-push ops (>201, script.h:32); OP_NOP only breaks (interpreter.cpp:633-634), OP_1 pushes true (:603-623), and EvalScript returns OK (:1349-

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp: IsTapscriptLike includes TAPSCRIPT/P2MR_PQC/P2MR_ECC (L377-380); EvalScript gates MAX_SCRIPT_SIZE and the opcode increment to BASE/WITNESS_V0 (L541-543, L564-569); OP_CHECKMULTISIG returns at L1222 before nOpCount at L1233-1235. src/script/script.h L41 sets MAX_SCRIPT_SIZE=10,000 and L32 MAX_OPS_PER_SCRIPT=201; src/script/interpreter.h L295 sets MAX_P2MR_PQC_SCRIPT_ELEMENT_SIZE=6,000. Counterexample: a 0xc2 leaf script of 202 OP_NOP opcodes followed by OP_1, with an empty initial witness stack, passes the opcode loop and leaves true; a 0xc2/0xc4 OP_CHECKMULTISIG fails immediately at L1222 rather than L1234.
