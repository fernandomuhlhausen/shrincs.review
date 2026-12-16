---
id: FND-065289
type: finding
title: CHECKSIGMUX hash-cache caveat applies to any OP_CAT enablement, not just 6000-byte variant
summary: The CHECKSIGMUX draft's hash-cache mitigation caveat applies unconditionally when mutation opcodes like OP_CAT are enabled, regardless of element size cap. The graveyard record incorrectly claimed only a 6000-byte OP_CAT would trigger the caveat.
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
- pin: PIN-R1-csm
  path: leaf-version-0xc2.mediawiki
  blob: 701b3eb5335dc2b1be1ab1397e676b8cb4a7bc3aa54e2603c859f1963c4a8ebb
  lines: 41-47
  symbol: 'Specification: Overview (Applicability; OP_SUCCESSx and other BIP 342 rules apply verbatim)'
  permalink: https://github.com/pqc-workgroup/CHECKSIGMUX/blob/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6/leaf-version-0xc2.mediawiki#L41-L47
- pin: PIN-R1-csm
  path: leaf-version-0xc2.mediawiki
  blob: 701b3eb5335dc2b1be1ab1397e676b8cb4a7bc3aa54e2603c859f1963c4a8ebb
  lines: 166-168
  symbol: 'Resource Limits: Stack Element Size'
  permalink: https://github.com/pqc-workgroup/CHECKSIGMUX/blob/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6/leaf-version-0xc2.mediawiki#L166-L168
- pin: PIN-R1-csm
  path: leaf-version-0xc2.mediawiki
  blob: 701b3eb5335dc2b1be1ab1397e676b8cb4a7bc3aa54e2603c859f1963c4a8ebb
  lines: 229-237
  symbol: 'Design Rationale: hash caching, copy-on-write, and the caveat on mutation opcodes'
  permalink: https://github.com/pqc-workgroup/CHECKSIGMUX/blob/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6/leaf-version-0xc2.mediawiki#L229-L237
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 375-386
  symbol: IsTapscriptLike; MaxScriptElementSize
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L375-L386
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 547-586
  symbol: 'EvalScript: max_element_size, push-size check, disabled opcodes'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L547-L586
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2067-2097
  symbol: 'ExecuteWitnessScript: shared OP_SUCCESSx scan and initial-stack size check'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2067-L2097
- pin: PIN-R1-net-node
  path: src/script/interpreter.h
  blob: edd2912195585fd0d795dcefb7c6104d75c8eff9
  lines: '295'
  symbol: MAX_P2MR_PQC_SCRIPT_ELEMENT_SIZE
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.h#L295
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 62-75
  symbol: Leaf versions of P2MR (0xc0 undefined; 0xc2 and 0xc4 are BIP 342 tapscript with other keys)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L62-L75
links:
- type: about
  target: SPC-checksigmux-0xc2
- type: about
  target: PIN-R1-csm
- type: about
  target: PIN-R1-net-node
- type: about
  target: SPC-net-node-p2mr-pqc-leaf
- type: about
  target: SPC-net-node-p2mr-limits
- type: cites
  target: GRV-020492
finding_type: ambiguity
claim: The CHECKSIGMUX draft's statement that hash-cache mitigations 'suffice so long as mutation opcodes (OP_CAT, OP_XOR, OP_SUBSTR, etc.) remain disabled' applies to any enablement of these opcodes, not only to a hypothetical 6000-byte element size variant. A 520-byte capped OP_CAT also permits creation of fresh full-size inputs causing cache misses.
targets:
- SPC-checksigmux-0xc2
- PIN-R1-csm
- PIN-R1-net-node
- SPC-net-node-p2mr-pqc-leaf
- SPC-net-node-p2mr-limits
claimed_severity: medium
severity_argument: 'This is a medium severity ambiguity: the draft contains a discrepancy between its general caveat about mutation opcodes and the graveyard record''s specific interpretation that only a 6000-byte variant would defeat the cache argument. This could lead to incorrect security analysis by implementers.'
assumptions:
- OP_CAT or similar mutation opcodes are enabled in some future soft-fork
- The hash-cache implementation follows the draft's description
evidence: PIN-R1-csm leaf-version-0xc2.mediawiki L229-237 states the hash-cache mitigations suffice only while mutation opcodes remain disabled, without size qualification. A 5-byte loop (OP_2DUP OP_CAT OP_SHA256 OP_DROP OP_1ADD) can create fresh full-size inputs at both 520-byte and 6000-byte caps, forcing cache misses.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-020492 via promoted misalignment MIS-000141. Overturns GRV-020492 which claimed 'only a 6000-byte variant hits the draft's own caveat' and that 'a verbatim 520-byte OP_CAT keeps the hash-cache argument as written'.
task: TASK-908196
lease: LSE-037652
misalignment_origin:
  misalignment_id: MIS-000141
  graveyard_id: GRV-020492
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 7635084
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly interpreted the draft's caveat about mutation opcodes as applying only to a hypothetical 6000-byte element size variant, when the draft text makes no such size distinction and the caveat applies to any enablement of mutation opcodes.
---

## What the text says

In `leaf-version-0xc2.mediawiki` (lines 41-47), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly interpreted the draft's caveat about mutation opcodes as applying only to a hypothetical 6000-byte element size variant, when the draft text makes no such size distinction and the.

## The issue

The CHECKSIGMUX draft's statement that hash-cache mitigations 'suffice so long as mutation opcodes (OP_CAT, OP_XOR, OP_SUBSTR, etc.) remain disabled' applies to any enablement of these opcodes, not only to a hypothetical 6000-byte element size variant. A 520-byte capped OP_CAT also permits creation of fresh full-size inputs causing cache misses.

## Does it matter

This is a medium severity ambiguity: the draft contains a discrepancy between its general caveat about mutation opcodes and the graveyard record's specific interpretation that only a 6000-byte variant would defeat the cache argument. This could lead to incorrect security analysis by implementers.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020492`
- **Misalignment ID:** `MIS-000141`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly interpreted the draft's caveat about mutation opcodes as applying only to a hypothetical 6000-byte element size variant, when the draft text makes no such size distinction and the caveat applies to any enablement of mutation opcodes.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-020492 wrongly concludes that a verbatim 520-byte OP_CAT keeps the CHECKSIGMUX hash-cache argument intact and that only a 6000-byte variant triggers the draft's mutation-opcode caveat. Both caps permit cheap creation of fresh full-size inputs and cache misses. The actual distinction is cost per hash: 9 compressions at 520 versus 94 at 6000, not whether fresh misses can be manufactured. No current-pin OP_CAT execution or deployed defect is claimed.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The CHECKSIGMUX draft (PIN-R1-csm, leaf-version-0xc2.mediawiki lines 229-237) states the hash-cache + copy-on-write mitigations suffice only while mutation opcodes (OP_CAT, OP_XOR, OP_SUBSTR, etc.) remain disabled — it does not limit this caveat to 6000-byte elements. The graveyard record GRV-020492.md:116-120,177-189 wrongly concludes that a verbatim 520-byte OP_CAT preserves the cache argument 'as written' and that 'only a 6000-byte variant hits the draft's own caveat.' A 5-byte loop `OP_2DUP OP_CAT OP_SHA256 OP_DROP OP_1ADD` (1+1+1+1+1 bytes) starting with [X, n] where len(X)=L-4 and n is a 4-byte integer produces a fresh distinct L-byte input X||n each iteration, forcing a content-cache miss for both L=520 (9 SHA-256 compressions) and L=6000 (94 compressions). The distinction is cost per hash, not whether fresh misses can be manufactured. The record's own 6-byte example `DUP <1-byte push> CAT SHA256 DROP` also fails when literally repeated (hashes identical X||suffix). The outside-model disposition of current pins stands, but the cache-analysis conclusion does not. | glm-5.3: Verified at pins. Draft (PIN-R1-csm contributor, blob 701b3eb5): L224 cache 'maps hash function inputs to outputs'; L233 mitigations 'suffice so long as mutation opcodes (OP_CAT...) remain disabled'; L235's enablement caveat has no size threshold. The record restates this correctly (GRV-020492.md:172-175) yet concludes (L116-120, L177-184, where_it_broke: 'the draft's hash-cache argument would survive'; 'Only a 6000-byte variant would defeat the cache') that a 520-capped OP_CAT keeps the argument 'as written'. Misaligned: any OP_CAT enablement trips the draft's own caveat. Clean-room sim confirms the reviewer's 5-byte loop 2DUP CAT SHA256 DROP 1ADD on [X,n], len(X)=L-4: 1000 iters -> 1000 distinct length-L misses from one paid element at

## Supporting evidence

PIN-R1-csm leaf-version-0xc2.mediawiki:224 defines the cache as a map from hash inputs to outputs; :229-237 says the mitigations suffice only while mutation opcodes remain disabled. Let cap L be 520 or 6000 and the initial stack, bottom-to-top, be [X,n], with len(X)=L-4 and n=8388608 encoded minimally as 00 00 80 00. Repeat the five one-byte opcodes `OP_2DUP OP_CAT OP_SHA256 OP_DROP OP_1ADD`: [X,n] -> [X,n,X,n] -> [X,n,X||n] -> [X,n,SHA256(X||n)] -> [X,n] -> [X,n+1]. Each input has length L and differs as n changes, so every SHA256 is a content-cache miss. It uses 9 compressions at L=520 and 94 at L=6000. Finish with `OP_2DROP OP_1`. This directly refutes GRV-020492.md:116-120 and :177-189. Its own sample `DUP <one-byte data push> CAT SHA256 DROP` also requires 6 bytes and, when literally repeated, hashes X||suffix unchanged, so the stated always-missing example does not work; the corrected loop supplies the actual counterexample.
