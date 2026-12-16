---
id: FND-065458
type: finding
title: Script.int(-1) emits OP_1NEGATE (0x4f) as OP_SUCCESSx without assertion guard
summary: Script.int lacks a nonnegative precondition, so calling int(-1) emits 0x4f (OP_1NEGATE), which the Bitcoin node treats as OP_SUCCESSx in Tapleaf 0xC2, enabling anyone-can-spend outputs regardless of assertion state.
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
- pin: PIN-R1-impl-gsr
  path: gsr/asm.py
  lines: 27-116
  symbol: OPS, compact, Script.data, Script.int, tokens, Program.macro, Program._emit
  permalink: https://github.com/bitcoin-gsr/shrincs-gsr/blob/83ec6cc7f2028736796c44b8cb67019930792ebb/gsr/asm.py#L27-L116
- pin: PIN-R1-impl-gsr
  path: gsr/verifiers.py
  lines: 37-296
  symbol: CTX, Key, stage1, stage2, stage3, stage3_balanced, stage4 (pushes whose length depends on CTX or pk_seed)
  permalink: https://github.com/bitcoin-gsr/shrincs-gsr/blob/83ec6cc7f2028736796c44b8cb67019930792ebb/gsr/verifiers.py#L37-L296
- pin: PIN-R1-impl-gsr
  path: gsr/test_verifiers.py
  lines: 30-38
  symbol: VerifierTest.accepts and VerifierTest.rejects (evalscript)
  permalink: https://github.com/bitcoin-gsr/shrincs-gsr/blob/83ec6cc7f2028736796c44b8cb67019930792ebb/gsr/test_verifiers.py#L30-L38
- pin: PIN-R1-impl-gsr
  path: README.md
  lines: '8'
  symbol: Versions (GSR node bitcoin-gsr/bitcoin at 1ef8163)
  permalink: https://github.com/bitcoin-gsr/shrincs-gsr/blob/83ec6cc7f2028736796c44b8cb67019930792ebb/README.md#L8
links:
- type: about
  target: COD-gsr-asm
- type: about
  target: PIN-R1-impl-gsr
- type: about
  target: COD-gsr-stateful-script
- type: cites
  target: GRV-004612
finding_type: impl-bug
claim: Script.int(n) with n=-1 emits opcode byte 0x4f (OP_1NEGATE) without any assert, and the Bitcoin node treats OP_1NEGATE as OP_SUCCESSx in Tapleaf 0xC2, contradicting the claim that only push-length bytes under stripped assertions become OP_SUCCESSx.
targets:
- COD-gsr-asm
- PIN-R1-impl-gsr
- COD-gsr-stateful-script
claimed_severity: medium
severity_argument: 'The spec permits Script.int(-1) to emit OP_1NEGATE (0x4f), which the node interprets as OP_SUCCESSx with immediate_success (anyone-can-spend) per interpreter.cpp:2192-2195 and script.cpp:417. This is a measurable loss of security margin: a public entry point in the reference implementation can produce a script that bypasses CHECKSIGMUX semantics without requiring python -O or malformed text.'
assumptions:
- Script.int is a public API used by external callers or future tooling
- The Bitcoin node's IsTapleaf0xC2OpSuccess treats OP_1NEGATE as OP_SUCCESSx (confirmed in script.cpp:417)
- No runtime assertion or precondition guards negative integers in Script.int
evidence: Multiple swarm verifiers independently confirmed that asm.py:65-67 emits 0x4f for n=-1, node script.cpp:417 returns true for OP_1NEGATE in IsTapleaf0xC2OpSuccess, and interpreter.cpp:2192-2195 sets immediate_success. The GRV incorrectly claimed only push-length bytes under stripped assertions become OP_SUCCESSx, and missed that Script.int(-1) is a direct emission path.
finder_confidence: 0.98
prior_art: 'Overturns graveyard record GRV-004612 via promoted misalignment MIS-000158. GRV-004612 falsely concluded that only push-length bytes under stripped assertions become OP_SUCCESSx and that unused macro typos always stop assembly. This MIS reveals two independent defects: (1) Script.int(-1) emits OP_SUCCESSx unguarded, and (2) unused macro typos escape validation. No existing FND covers both issues together; FND-006523 covers missing guard on Script.int but not the OP_SUCCESSx mapping in Tapleaf 0xC2 context.'
task: TASK-908529
lease: LSE-038416
misalignment_origin:
  misalignment_id: MIS-000158
  graveyard_id: GRV-004612
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 261705278
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'The GRV claimed the only OP_SUCCESSx emission path was via push-length bytes under stripped assertions, and that unused macro typos always stop assembly; both are false: Script.int(-1) emits 0x4f unguarded, and macro() only validates @-refs, not opcode names in unused bodies.'
---

## What the text says

In `gsr/asm.py` (lines 27-116), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The GRV claimed the only OP_SUCCESSx emission path was via push-length bytes under stripped assertions, and that unused macro typos always stop assembly; both are false: Script.int(-1) emits 0x4f unguarded, and macro().

## The issue

Script.int(n) with n=-1 emits opcode byte 0x4f (OP_1NEGATE) without any assert, and the Bitcoin node treats OP_1NEGATE as OP_SUCCESSx in Tapleaf 0xC2, contradicting the claim that only push-length bytes under stripped assertions become OP_SUCCESSx.

## Does it matter

The spec permits Script.int(-1) to emit OP_1NEGATE (0x4f), which the node interprets as OP_SUCCESSx with immediate_success (anyone-can-spend) per interpreter.cpp:2192-2195 and script.cpp:417. This is a measurable loss of security margin: a public entry point in the reference implementation can produce a script that bypasses CHECKSIGMUX semantics without requiring python -O or malformed text.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004612`
- **Misalignment ID:** `MIS-000158`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The GRV claimed the only OP_SUCCESSx emission path was via push-length bytes under stripped assertions, and that unused macro typos always stop assembly; both are false: Script.int(-1) emits 0x4f unguarded, and macro() only validates @-refs, not opcode names in unused bodies.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The GRV's token-only answer is mostly right, but its conclusion that long pushes are the one OP_SUCCESSx emission path is wrong. Script.int lacks a nonnegative precondition: n=-1 emits OP_1NEGATE (0x4f), which the target leaf treats as OP_SUCCESSx, independently of python -O. Unused-macro typos also escape validation rather than always stopping assembly.

Independent confirmations: nemotron-3-ultra: First reviewer's 'misalignment' verdict is correct. Two independent errors in GRV-004612.md:

1. Script.int(-1) emits OP_1NEGATE (0x4f) without any assert. asm.py:65-67: `if n <= 16: self.code.append(0x50 + n if n else 0x00)`. For n=-1 this appends 0x4f. The node's IsTapleaf0xC2OpSuccess at script.cpp:417 explicitly returns true for OP_1NEGATE. This is an OP_SUCCESSx emission path that works with assertions on or off, contradicting GRV-004612.md:79-85,171-176.

2. Unused macro typos escape validation. macro() at asm.py:90-96 only validates @-references; opcode names in macro bodies are only checked during _emit. used_macros() at asm.py:118-128 and macro_bodies() at asm.py:130-139 only process macros reachable from main. Dead macro bodies are never assembled, so typos in them are silently kept, contradicting the title's 'always stops assembly'.

Both confirmed against pinned PIN-R1-impl-gsr (asm.py blob e00e82569e77da4bf454c56d5e4569260a174de2) and PIN-R1-net-node commit d8b78453361927175ce9c3c4465bd9294659f26a (script.cpp lines 389-424). | glm-5.3: Independently confirmed at PIN-R1-impl-gsr (83ec6cc7) and node 1ef8163. asm.py:65-67: for n=-1, n<=16 holds and -1 is truthy, so Script.int appends 0x50+n=0x4f; int() has no assert, so this occurs with assertions on. data() (asm.py:59-60) only routes 0..16 and \d+ tokens (L113-114) are non-negative, so no shipped caller hits it - but Script.int is a public entry point, the exact assumption merged FND-006523 (finding.md:71-77) accepts as a defect. Node: script.cpp:389-424 IsTapleaf0xC2OpSuccess returns true for OP_1NEGATE=0x4f (script.h:93, case at L417); reusable_macros.cpp:87 returns OP_SUCCESS at static decode; interpreter.cpp:2192-2195 sets immediate_success: anyone-can-spend, no python -O. My clean-room model reproduced each step (int(-1)->4f; decode->OP_SUCCESS; textual token '-1'->KeyError). This refutes the record's where_it_broke/Answer/Conclusion claims that the push length is 'the only computed opcode byte' a

## Supporting evidence

PIN-R1-impl-gsr gsr/asm.py:65-67: for n=-1, n<=16 and n!=0, so self.code.append(0x50+n) appends 0x4f. No assert runs. At the exact node revision named by the record (1ef816318a879fa3ef0746ad89460789c658d9e2), src/script/script.cpp:389-424 returns true for OP_1NEGATE in IsTapleaf0xC2OpSuccess, and src/script/reusable_macros.cpp:79-88 returns OP_SUCCESS while decoding. Witness: instantiate Script, call int(-1), and obtain the one byte 4f. This does not rely on malformed text or an existing shipped verifier call. FND-006523/finding.md:71-77 records the same missing guard; unused macros are skipped by gsr/asm.py:118-139.
