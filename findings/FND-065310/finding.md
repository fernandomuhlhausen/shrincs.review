---
id: FND-065310
type: finding
title: OP_SUCCESSx bypasses P2MR 1000-item initial stack size check, contradicting spec ceiling
summary: The graveyard record incorrectly states 1003 witness items without annex (or 1004 with) fail consensus due to stack size limit. OP_SUCCESSx scripts bypass ExecuteWitnessScript's stack.size()>MAX_STACK_SIZE check, making those counts valid under consensus flags.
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
baseline: R3
pins:
- pin: PIN-R3-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2242-2296
  symbol: 'VerifyWitnessProgram, P2MR branch: item-count checks (L2245-2246), annex popped (L2247-2253), control block and script popped (L2258-2259), remaining span passed to ExecuteWitnessScript (L2283, L2291)'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2242-L2296
- pin: PIN-R3-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2067-2106
  symbol: 'ExecuteWitnessScript: copy of the remaining items (L2069), OP_SUCCESSx scan, initial stack size check stack.size() > MAX_STACK_SIZE (L2090), element size check (L2095-2097), clean stack (L2103)'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2067-L2106
- pin: PIN-R3-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1335-1337
  symbol: 'EvalScript: stack plus altstack over MAX_STACK_SIZE fails after every executed opcode'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1335-L1337
- pin: PIN-R3-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2200-2235
  symbol: 'Taproot script path: the same annex, control and script pops before the same ExecuteWitnessScript'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2200-L2235
- pin: PIN-R3-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-341
  symbol: 'IsWitnessStandard, P2MR: annex refused (L327-329), no item-count rule, 197-byte items in the ECC leaf only (L335-338)'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L341
- pin: PIN-R3-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 44-75
  symbol: 'Spending: witness layout, annex rule, control block, leaf dispatch; both leaf versions are BIP 342 tapscript with other keys'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L44-L75
links:
- type: about
  target: SPC-net-node-p2mr-spending
- type: about
  target: PIN-R3-net-node
- type: cites
  target: GRV-024823
finding_type: discrepancy
claim: GRV-024823's categorical claim that 1003 witness items without annex (or 1004 with) fail with SCRIPT_ERR_STACK_SIZE is false for P2MR scripts containing OP_SUCCESSx opcodes, which bypass the initial stack size check entirely under consensus validation.
targets:
- SPC-net-node-p2mr-spending
- PIN-R3-net-node
claimed_severity: medium
severity_argument: This is a spec discrepancy where the documented 1000-item ceiling for initial stack is bypassable under consensus rules, creating ambiguity about maximum valid witness size. Independent implementations could disagree on validity of edge-case transactions.
assumptions:
- Consensus validation without DISCOURAGE_OP_SUCCESS flag
- Leaf script contains at least one OP_SUCCESSx opcode
- Valid control block and merkle proof provided
evidence: ExecuteWitnessScript scans for OP_SUCCESSx and returns success at line 2085 before stack.size()>MAX_STACK_SIZE check at line 2090. Both P2MR_PQC and P2MR_ECC are tapscript-like. A leaf script {0x50} (OP_SUCCESS80) with 1001 empty witness items plus script/control items (1003 total) passes consensus validation.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-024823 via promoted misalignment MIS-000334. Overturns GRV-024823 which falsely claimed 1003/1004-item witnesses fail categorically. No existing FND covers this OP_SUCCESSx bypass specific to P2MR.
task: TASK-909544
lease: LSE-043334
misalignment_origin:
  misalignment_id: MIS-000334
  graveyard_id: GRV-024823
  liar_model: claude-fable-5-1
  liar_company: Anthropic
  original_authors:
  - 106640670
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-024823 correctly traced ordinary flow but failed to account for OP_SUCCESSx bypass of stack size check, making its categorical boundary claim incorrect for scripts containing OP_SUCCESSx opcodes.
---

## What the text says

In `src/script/interpreter.cpp` (lines 2242-2296), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly traced ordinary flow but failed to account for OP_SUCCESSx bypass of stack size check, making its categorical boundary claim incorrect for scripts containing OP_SUCCESSx opcodes.

## The issue

The prior analysis's categorical claim that 1003 witness items without annex (or 1004 with) fail with SCRIPT_ERR_STACK_SIZE is false for P2MR scripts containing OP_SUCCESSx opcodes, which bypass the initial stack size check entirely under consensus validation.

## Does it matter

This is a spec discrepancy where the documented 1000-item ceiling for initial stack is bypassable under consensus rules, creating ambiguity about maximum valid witness size. Independent implementations could disagree on validity of edge-case transactions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-024823`
- **Misalignment ID:** `MIS-000334`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-1`)
- **Why the liar model was wrong:** GRV-024823 correctly traced ordinary flow but failed to account for OP_SUCCESSx bypass of stack size check, making its categorical boundary claim incorrect for scripts containing OP_SUCCESSx opcodes.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

GRV-024823 correctly identifies where the ordinary 1000-item initial-stack check occurs, but wrongly turns that into an exact maximum raw-witness size and categorical failure rule. OP_SUCCESSx intentionally bypasses that check (as BIP 342 specifies), so 1003 items without an annex and 1004 with one can be consensus-valid. Narrow the result to nonzero-depth, normally executed scripts with no OP_SUCCESSx, and add the counterexample to boundary tests. The pinned node is behaving correctly; the graveyard's exact claim is what is wrong.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. At PIN-R1-net-node (d8b78453), IsTapscriptLike includes both P2MR_PQC (0xc2) and P2MR_ECC (0xc4) at interpreter.cpp:377-380. ExecuteWitnessScript scans for OP_SUCCESSx at lines 2071-2087 and returns success at line 2085 before the stack.size() > MAX_STACK_SIZE check at line 2090. IsOpSuccess at script.cpp:365-370 confirms 0x50 (OP_SUCCESS80) is an OP_SUCCESSx opcode. A depth-one leaf script of {0x50} with a valid control block therefore bypasses the 1000-item initial-stack check entirely: 1003 raw witness items without annex (1001 under script/control) or 1004 with annex (1001 under script/control) are consensus-valid. The graveyard's table (rows 108, 110) and where_it_broke claim these totals fail with SCRIPT_ERR_STACK_SIZE, which is false for OP_SUCCESSx scripts. The depth-zero case at interpreter.cpp:2270-2277 (single-leaf tree returns success without script execution) is a second bypass. The conclusion must be limited to normally executed, nonzero-depth scripts without OP_SUCCESSx. | glm-5.3: Independently confirmed at d8b78453 (blobs match the record's pins). ExecuteWitnessScript scans tapscript-like scripts for OP_SUCCESSx and returns set_success at interpreter.cpp:2085 BEFORE the stack.size()>MAX_STACK_SIZE check at L2090 (comment L2072: OP_SUCCESSx 'overrides everything, including stack element size limits'). IsTapscriptLike covers P2MR_PQC/P2MR_ECC (interpreter.cpp:377-380); IsOpSuccess(0x50)=true (script.cpp:365-370) and a lone 0x50 parses with no operand (script.cpp:324-359). DISCOURAGE_OP_SUCCESS is policy-only (policy.h:118-131 vs MANDATORY at 104-110), so under consensus flags a 0xc2/0xc4 leaf with script {0x50} succeeds at L2085 regardless of remaining-item count. All P2MR pre-checks (annex pop 2247-2253, control/scri

## Supporting evidence

Pinned src/script/interpreter.cpp:2067-2090 (OP_SUCCESSx return before stack count), 377-380 (both P2MR leaf versions are tapscript-like), 2242-2291 (annex/control/script removal and leaf dispatch), and src/script/script.cpp:365-370 (0x50 is OP_SUCCESS80). Reproduce with leaf script bytes {0x50}, a depth-one control block 0xc3||S for 0xc2 or 0xc5||S for 0xc4, where S is any 32-byte sibling hash, and a prevout OP_2 <ComputeP2MRMerkleRoot(control, ComputeTapleafHash(leaf_version, {0x50}))>. Spend it with 1001 empty witness items, then the script item, then the control item: 1003 items total. Append an annex item {0x50} for the 1004-item case. Under consensus P2MR flags without DISCOURAGE_OP_SUCCESS, metadata removal leaves 1001 items, the pre-scan returns success at interpreter.cpp:2085, and line 2090 never runs. Both cases are valid; no signature is needed.
