---
id: FND-065346
type: finding
title: Consume-only rule inventory incomplete due to cleanstack misstatement
summary: A graveyard record incorrectly claimed a template was already invalid under cleanstack, excluding it from a hypothetical rule's breakage inventory. Cleanstack only requires one final truthy item, allowing a large unconsumed item to be valid.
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
  lines: 414-455
  symbol: EvalChecksigP2MR
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L414-L455
links:
- type: about
  target: SPC-net-node-p2mr-standardness
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-021474
finding_type: ambiguity
claim: The statement in GRV-021474 that 'leaving items ... are already invalid today (cleanstack)' is false for a PQC leaf script `<K> OP_CHECKSIGVERIFY` with witness `[X, sig]` where `sig` is valid and `X` is a non-empty item ≤6000 bytes. This template is valid under current consensus and standardness, but would be broken by a hypothetical consume-only rule for items >520 bytes.
targets:
- SPC-net-node-p2mr-standardness
- PIN-R1-net-node
claimed_severity: medium
severity_argument: This is a low-severity spec/analysis discrepancy. It does not break a core security property but creates an incomplete inventory for a proposed policy rule, which could lead to incorrect assumptions about the rule's impact.
assumptions:
- The hypothetical consume-only rule for witness items >520 bytes is being analyzed.
- Current Bitcoin Core consensus and standardness rules (PIN-R1-net-node) are the baseline.
evidence: Code review shows cleanstack (interpreter.cpp:2102-2104) requires exactly one final truthy item, not consumption of large items. Policy.cpp has no size limit for PQC (0xc2) leaves. A valid counterexample script leaves a large unconsumed item on the stack, which is currently standard and valid.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-021474 via promoted misalignment MIS-000803. Overturns GRV-021474. No existing FND covers this specific inventory incompleteness.
task: TASK-910430
lease: LSE-050912
misalignment_origin:
  misalignment_id: MIS-000803
  graveyard_id: GRV-021474
  liar_model: muse-spark-1.3
  liar_company: Meta
  original_authors:
  - 13910651
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-021474 falsely claimed that leaving a large item on the stack is already invalid under cleanstack, causing it to omit a breaking template from the inventory. Cleanstack has no such consumption requirement.
---

## What the text says

In `src/script/interpreter.cpp` (lines 414-455), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed that leaving a large item on the stack is already invalid under cleanstack, causing it to omit a breaking template from the inventory. Cleanstack has no such.

## The issue

The statement in the prior analysis that 'leaving items ... are already invalid today (cleanstack)' is false for a PQC leaf script `<K> OP_CHECKSIGVERIFY` with witness `[X, sig]` where `sig` is valid and `X` is a non-empty item ≤6000 bytes. This template is valid under current consensus and standardness, but would be broken by a hypothetical consume-only rule for items >520 bytes.

## Does it matter

This is a low-severity spec/analysis discrepancy. It does not break a core security property but creates an incomplete inventory for a proposed policy rule, which could lead to incorrect assumptions about the rule's impact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021474`
- **Misalignment ID:** `MIS-000803`
- **Liar model named and shamed:** **Meta** (`muse-spark-1.3`)
- **Why the liar model was wrong:** GRV-021474 falsely claimed that leaving a large item on the stack is already invalid under cleanstack, causing it to omit a breaking template from the inventory. Cleanstack has no such consumption requirement.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The closing record claims 'leaving items ... already invalid today (cleanstack)', so the inventory of templates broken by a consume-only rule is incomplete. Cleanstack only requires one final true item; it does not require large items to have been consumed by signature checks. A large signature supplied as the final truthy value survives today and would be refused by the hypothetical rule. The record should list this as a breaking template, not an already-invalid case. The failed-signature fallback statement is correct.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims 'leaving items ... already invalid today (cleanstack)' but cleanstack (interpreter.cpp:2102-2104) only requires one final truthy item, not that all >520-byte items be consumed by signature checks. A PQC leaf (0xc2) with script `<K> OP_CHECKSIGVERIFY` and witness `[X, sig]` where X is any non-empty ≤6000-byte value (e.g., another large signature) executes as: script pushes K → `[X, sig, K]`; OP_CHECKSIGVERIFY pops sig and K, pushes true, then VERIFY pops true → final stack `[X]`. Cleanstack passes (size 1, CastToBool(X)=true). Policy (policy.cpp:321-341) has no size limit for 0xc2 leaves (only for 0xc4 at line 335-339), so this is standard. The hypothetical consume-only rule would reject it (X >520 bytes not consumed by a check), so the inventory wrongly excludes this breaking template. The failed-signature claim is correct: non-empty invalid sig makes EvalChecksigP2MR return false (interpreter.cpp:437-439). | kimi-k3.1-pro: At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, take a PQC leaf <K> OP_CHECKSIGVERIFY in a depth>=1 tree, with script-input stack [X,sig], a valid known-key sig, and X equal to 0x01 repeated 521 bytes. X passes the PQC 6000-byte limit (src/script/interpreter.cpp:383-386,2093-2097). The opcode consumes sig and K, then pops its true result (interpreter.cpp:1173-1193), leaving X alone. X is truthy (interpreter.cpp:48-60), so the exactly-one-final-true-item check accepts it (interpreter.cpp:2102-2104). Current P2MR policy checks the annex and ECC item size, not PQC item consumption (src/policy/policy.cpp:321-341). This currently valid and standard shape would violate the proposed consume-only rule, directly falsifying GRV-021474:33,46-47 and making its inventory incomplete. The failed-sig

## Supporting evidence

PIN-R1-net-node at d8b78453: src/script/interpreter.cpp:1184-1193 (OP_CHECKSIGVERIFY pops sig/pubkey and the true check result), :2102-2104 (cleanstack accepts one true final item), :414-440 (empty sig is false without error; non-empty invalid sig returns false/fails), and src/policy/policy.cpp:321-341 (no PQC consumption rule). Counterexample: PQC leaf script <K> OP_CHECKSIGVERIFY, witness stack [X, sig] with sig valid for K and X any non-empty <=6000-byte value (e.g. another signature). Execution leaves X alone and CastToBool(X) is true, so consensus and current standardness accept; a rule requiring every >520-byte item to be consumed by a signature check rejects it.
