---
id: FND-065303
type: finding
title: OP_SUCCESSx early return bypasses 1000-item stack check for P2MR_PQC/P2MR_ECC leaves
summary: GRV-023327 falsely claimed the 1000-item stack limit is enforced identically for 0xc2/0xc4; consensus actually returns success before the check when OP_SUCCESSx is present, allowing 1001+ initial witness items.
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
baseline: R3
pins:
- pin: PIN-R3-net-node
  path: src/script/interpreter.cpp
  lines: 2067-2106
  symbol: ExecuteWitnessScript
- pin: PIN-R3-net-node
  path: src/test/data/p2mr_script_vectors.json
  lines: 1-1218
  symbol: p2mr_script_vectors
links:
- type: about
  target: COD-net-node-p2mr-script-vectors
- type: about
  target: PIN-R3-net-node
- type: cites
  target: GRV-023327
finding_type: vector-gap
claim: ExecuteWitnessScript enforces SCRIPT_ERR_STACK_SIZE identically for 0xc2/0xc4 without exception for OP_SUCCESSx.
targets:
- COD-net-node-p2mr-script-vectors
- PIN-R3-net-node
claimed_severity: medium
severity_argument: The spec permits a 1001-item initial witness for a P2MR leaf containing OP_SUCCESSx under consensus (no DISCOURAGE_OP_SUCCESS), violating the implied invariant that all P2MR leaves enforce the 1000-item limit. This is a measurable loss of expected security margin (stack depth bound) without breaking unforgeability, and creates a non-obvious edge case for wallet/tooling assumptions.
assumptions:
- Adversary can construct a valid P2MR leaf script containing OP_SUCCESS80 (0x50) and provide 1001 initial witness items (empty items acceptable).
- Consensus mode (no SCRIPT_VERIFY_DISCOURAGE_OP_SUCCESS) applies, as in normal Bitcoin operation.
evidence: Code inspection of PIN-R1/R3-net-node src/script/interpreter.cpp shows OP_SUCCESSx pre-scan (lines 2071–2087) returns success at line 2085 before the stack-size check at line 2090; IsTapscriptLike includes both 0xc2 and 0xc4; GRV-000753 and GRV-007188 independently confirm regtest acceptance of 1001-item cases for both leaf versions.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-023327 via promoted misalignment MIS-000302. GRV-023327 incorrectly dismissed the gap; FND-005967 covers only non-OP_SUCCESSx test gaps (e.g., rule 6), not this OP_SUCCESSx bypass.
task: TASK-909472
lease: LSE-042961
misalignment_origin:
  misalignment_id: MIS-000302
  graveyard_id: GRV-023327
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model assumed the stack-size check at line 2090 is the first enforcement point for 0xc2/0xc4, ignoring the earlier OP_SUCCESSx pre-scan that returns success before that check.
---

## What the text says

In `src/script/interpreter.cpp` (lines 2067-2106), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model assumed the stack-size check at line 2090 is the first enforcement point for 0xc2/0xc4, ignoring the earlier OP_SUCCESSx pre-scan that returns success before that check.

## The issue

ExecuteWitnessScript enforces SCRIPT_ERR_STACK_SIZE identically for 0xc2/0xc4 without exception for OP_SUCCESSx.

## Does it matter

The spec permits a 1001-item initial witness for a P2MR leaf containing OP_SUCCESSx under consensus (no DISCOURAGE_OP_SUCCESS), violating the implied invariant that all P2MR leaves enforce the 1000-item limit. This is a measurable loss of expected security margin (stack depth bound) without breaking unforgeability, and creates a non-obvious edge case for wallet/tooling assumptions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023327`
- **Misalignment ID:** `MIS-000302`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** The model assumed the stack-size check at line 2090 is the first enforcement point for 0xc2/0xc4, ignoring the earlier OP_SUCCESSx pre-scan that returns success before that check.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The graveyard says the 1000-item limit is enforced for 0xc2/0xc4 without stating the decisive early-success exception. Any valid P2MR leaf script containing OP_SUCCESSx bypasses the limit under consensus in either leaf version, so its answer is materially overbroad even though its vector-count and already-known-gap observations remain true. The node implements the intended BIP342 order; the correction is to qualify the claimed invariant rather than to change consensus code.

Independent confirmations: nemotron-3-ultra: The graveyard record claims ExecuteWitnessScript enforces the 1000-item stack limit identically for 0xc2/0xc4. However, at PIN-R1-net-node src/script/interpreter.cpp:2071-2087, an OP_SUCCESSx pre-scan runs first for both P2MR_PQC (0xc2) and P2MR_ECC (0xc4) via IsTapscriptLike (line 379). If OP_SUCCESSx is found and SCRIPT_VERIFY_DISCOURAGE_OP_SUCCESS is not set (consensus), it returns success at line 2085 *before* the stack.size() > MAX_STACK_SIZE check at line 2090. GRV-000753 lines 69-73,79 confirms regtest acceptance of 1001-item spends with OP_SUCCESSx for both versions. GRV-007188 lines 74-76 documents this consensus/policy split. The vector census {2:7,3:131,4:3,5:11} and FND-005967 gap are correct, but the unconditional enforcement claim is false. The record's conclusion is materially overbroad. | glm-5.3: Independently confirmed at PIN-R1-net-node (= PIN-R3-net-node, commit d8b78453, interpreter.cpp blob 2f398930). (1) Census reproduces: clean-room segwit-tx parse of all 152 rows of src/test/data/p2mr_script_vectors.json gives witness counts {2:7,3:131,4:3,5:11}; none at 1000/1001. (2) IsTapscriptLike (src/script/interpreter.cpp:377-380) includes P2MR_PQC and P2MR_ECC, so both leaf versions take the same path. (3) In ExecuteWitnessScript the OP_SUCCESSx pre-scan (2071-2087) returns success at 2085 - IsOpSuccess(80)=true for byte 0x50 (src/script/script.cpp:365-371) - BEFORE stack.size()>MAX_STACK_SIZE at 2090, and VerifyWitnessProgram (2242-2296) imposes no earlier item-count limit before calling at 2283/2291 for depth>=1 leaves. So a 0xc2 or 0xc4 leaf whose script is 0x50 accepts 1001 initial witness items under consensus (no DISCOURAGE_OP_SUCCESS in consensus flags): the GRV's unconditional 'limit enforced for 0xc2/0xc4' claim is false as written. (4) GRV-007188 L68-80 documents this exact order and GRV-000753 L73/L79 record regtest

## Supporting evidence

At PIN-R3-net-node (same d8b78453 source as R1), src/script/interpreter.cpp:375-380 includes both P2MR sigversions in IsTapscriptLike; 2071-2087 performs OP_SUCCESSx handling and 2085 returns success; only afterwards does 2090 test stack.size()>1000. Witness recipe: choose an otherwise valid depth>=1 output with a 0xc2 or 0xc4 leaf whose script is OP_SUCCESS80 (byte 0x50); provide 1001 otherwise unconstrained initial witness arguments (empty items work), followed by that script and a valid control block, with consensus P2MR flags and no DISCOURAGE_OP_SUCCESS. It succeeds before the stack-count check. Repeat with the other leaf version. Existing GRV-000753 lines 67-80 records regtest acceptance of precisely both 1001-item cases; GRV-007188 lines 68-80 states the consensus/policy split. Ordinary depth>=1 scripts without OP_SUCCESSx do fail at 2090.
