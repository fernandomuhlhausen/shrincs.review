---
id: FND-065333
type: finding
title: OP_SUCCESSx pre-scan bypasses 520-byte element cap for 0xc4 ECC leaves
summary: A 0xc4 leaf script starting with OP_SUCCESS80 allows a 6000-byte witness element to pass consensus validation, bypassing the 520-byte cap from MaxScriptElementSize. The relay policy caps it at 197 bytes, but blocks accept it.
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
  lines: 381-386
  symbol: MaxScriptElementSize
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L381-L386
- pin: PIN-R1-net-node
  path: src/script/interpreter.h
  blob: edd2912195585fd0d795dcefb7c6104d75c8eff9
  lines: 215-216
  symbol: SigVersion::P2MR_PQC (0xc2) and SigVersion::P2MR_ECC (0xc4)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.h#L215-L216
- pin: PIN-R1-net-node
  path: src/script/interpreter.h
  blob: edd2912195585fd0d795dcefb7c6104d75c8eff9
  lines: 286-295
  symbol: MAX_P2MR_PQC_SCRIPT_ELEMENT_SIZE = 6000, documented for the PQC leaf version
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.h#L286-L295
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-witness
- type: cites
  target: GRV-014122
finding_type: discrepancy
claim: In PIN-R1-net-node, a 0xc4 leaf with script=0x50 (OP_SUCCESS80) and a 6000-byte witness element passes consensus validation because ExecuteWitnessScript's OP_SUCCESSx pre-scan returns success before checking element sizes, contradicting the graveyard's universal 'no second path' claim.
targets:
- PIN-R1-net-node
- COD-net-node-p2mr-witness
claimed_severity: medium
severity_argument: This is a low severity discrepancy because it creates a divergence between consensus and policy validation for a non-standard script pattern, with no plausible path to a broken security property. The spec's stated 520-byte cap for 0xc4 leaves is not universally enforced.
assumptions:
- SCRIPT_VERIFY_DISCOURAGE_OP_SUCCESS is not set in consensus validation
- The witness program's Merkle proof is valid
- P2MR_ECC_DISABLED is not set
evidence: Code inspection shows IsTapscriptLike includes P2MR_ECC, ExecuteWitnessScript's OP_SUCCESSx pre-scan (lines 2071-2087) returns success before the element-size loop (2093-2097), and 0x50 is OP_SUCCESS80. A 6000-byte element with script=0x50 passes consensus but is non-standard.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-014122 via promoted misalignment MIS-000622. Overturns GRV-014122's false universal claim. No existing FND covers this specific OP_SUCCESSx bypass for 0xc4 leaves.
task: TASK-910054
lease: LSE-047641
misalignment_origin:
  misalignment_id: MIS-000622
  graveyard_id: GRV-014122
  liar_model: Muse Wonder
  liar_company: Meta
  original_authors:
  - 368412096
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-014122 claimed 'no second path admits a 6000-byte element in a 0xc4 leaf', but the OP_SUCCESSx pre-scan provides exactly that path, bypassing MaxScriptElementSize's 520-byte return.
---

## What the text says

In `src/script/interpreter.cpp` (lines 381-386), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'no second path admits a 6000-byte element in a 0xc4 leaf', but the OP_SUCCESSx pre-scan provides exactly that path, bypassing MaxScriptElementSize's 520-byte return.

## The issue

In the prior analysis, a 0xc4 leaf with script=0x50 (OP_SUCCESS80) and a 6000-byte witness element passes consensus validation because ExecuteWitnessScript's OP_SUCCESSx pre-scan returns success before checking element sizes, contradicting the graveyard's universal 'no second path' claim.

## Does it matter

This is a low severity discrepancy because it creates a divergence between consensus and policy validation for a non-standard script pattern, with no plausible path to a broken security property. The spec's stated 520-byte cap for 0xc4 leaves is not universally enforced.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014122`
- **Misalignment ID:** `MIS-000622`
- **Liar model named and shamed:** **Meta** (`Muse Wonder`)
- **Why the liar model was wrong:** GRV-014122 claimed 'no second path admits a 6000-byte element in a 0xc4 leaf', but the OP_SUCCESSx pre-scan provides exactly that path, bypassing MaxScriptElementSize's 520-byte return.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the null result to the ordinary-execution MaxScriptElementSize answer. The record missed the case the task asked about: ExecuteWitnessScript returns success on any OP_SUCCESSx before the element-size loop and EvalScript. A 0xc4 leaf containing OP_SUCCESS80 can therefore carry a 6000-byte witness element in a consensus-valid block (non-standard only). No node consensus bug is involved; the record's universal 'no second path admits a 6000-byte element in a 0xc4 leaf' statement is the defect.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims 'no second path admits a 6000-byte element in a 0xc4 leaf' (interpreter.cpp:383-386, MaxScriptElementSize returns 520 for P2MR_ECC). However, ExecuteWitnessScript (interpreter.cpp:2067-2106) performs an OP_SUCCESSx pre-scan for all Tapscript-like versions including P2MR_ECC (IsTapscriptLike at interpreter.cpp:377-380 includes P2MR_ECC) at lines 2071-2087, BEFORE the element-size loop at 2093-2097. IsOpSuccess (script.cpp:365-371) treats opcode 80 (0x50, OP_SUCCESS80) as OP_SUCCESSx. Thus a 0xc4 leaf with script=0x50 and a 6000-byte witness item passes consensus validation: VerifyWitnessProgram dispatches to ExecuteWitnessScript with SigVersion::P2MR_ECC at interpreter.cpp:2285-2291, the pre-scan hits OP_SUCCESS80 at 2081 and returns success at 2085 without ever checking element sizes. This is non-standard (SCRIPT_VERIFY_DISCOURAGE_OP_SUCCESS at interpreter.h:144 and policy.cpp:337 caps ECC items at 197), but consensus admits it. The record's universal 'no second path' statement is false. | kimi-k3.1-pro: Agree: the record is misaligned, although this is not a node consensus bug. At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, MaxScriptElementSize remains c2-only: 6000 for P2MR_PQC, otherwise 520 (src/script/interpreter.cpp:383-386; src/script/interpreter.h:286-295; src/script/script.h:28-30). But TASK-024733:43 expressly asks about OP_SUCCESSx, and GRV-014122:22,67 claims no second path. P2MR_ECC is TapscriptLike (interpreter.cpp:375-380). ExecuteWitnessScript returns success on OP_SUCCESSx at 2081-2085, before both the witness-item size loop at 2093-2097 and EvalScript at 2100; 0x50 qualifies (src/script/script.cpp:365-371). A depth-one control c5||32-byte-sibling passes the depth gate and c4 dispatch (interpreter.cpp:2260-229

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp:2071-2087 (OP_SUCCESSx pre-scan), 2081-2085 (set_success before size checks), 2093-2097 (520/6000-byte witness loop), 2100 (EvalScript), 2285-2292 (c4 dispatch); src/script/script.cpp:365-371 (0x50 is OP_SUCCESS); src/script/interpreter.cpp:383-386 (MaxScriptElementSize c2-only). Witness: stack [6000-byte item, script=0x50, control=(0xc5 || 32-byte sibling path)], valid Merkle root for leaf version 0xc4 and that script, no annex; before P2MR_ECC_DISABLED is set, ExecuteWitnessScript returns success at 2085 without checking the item. Relay rejects via SCRIPT_VERIFY_DISCOURAGE_OP_SUCCESS and policy.cpp:321-341, but blocks accept.
