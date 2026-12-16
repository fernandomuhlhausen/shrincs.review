---
id: FND-065292
type: finding
title: Proposed 32-bit base_2b length-check formula wraps for large inputs
summary: The division-based length check out_len <= 8*(len/b) + (8*(len%b))/b wraps in 32-bit arithmetic when b<8 and len >= b*2^29, causing false rejections.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 590-628
  symbol: base_2b
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L590-L628
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 63-96
  symbol: base_2b
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L63-L96
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 171-181
  symbol: Value types (exact integers, nothing wraps)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L171-L181
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 156-166
  symbol: Nibbles (base_2b for b = 4)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L156-L166
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 225-253
  symbol: fors_pubkey_from_sig (inline base_2b, b = 13)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L225-L253
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-bip-impl-r1-utilities
- type: about
  target: SPC-base-2b
- type: about
  target: COD-bip-impl-r1-value-types
- type: about
  target: IMP-net-node
- type: about
  target: IMP-libshrincs
- type: cites
  target: GRV-003537
finding_type: math
claim: The remediation claim in GRV-003537 that the expression out_len <= 8*(len/b) + (8*(len%b))/b 'needs no wider type' and 'nothing in it exceeds 8*len' is false when evaluated in 32-bit unsigned arithmetic, as 8*(len/b) can overflow for b<8 with len >= b*2^29.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-node
- COD-bip-impl-r1-utilities
- SPC-base-2b
- COD-bip-impl-r1-value-types
- IMP-net-node
- IMP-libshrincs
- IMP-impl-bench
- IMP-famb-c
- IMP-famb-cpp
claimed_severity: medium
severity_argument: This is a low severity math defect because it causes false rejections (fail-closed) for extremely large inputs, but no bypass or forgery route exists. The claimed exactness property is incorrect.
assumptions:
- 32-bit unsigned integer arithmetic with wrap-around semantics
- b < 8 (as in SHRINCS widths like 3, 4, 13)
evidence: Counterexample len=0x60000001, b=3, out_len=3 shows 8*(len/b) wraps to 0 in uint32, making the check 3 <= 2 (false) while exact arithmetic gives 3 <= 0x100000002 (true). The record's tests only covered len<60.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003537 via promoted misalignment MIS-000211. Overturns GRV-003537's false remediation claim. No existing FND covers this specific arithmetic wrap defect.
task: TASK-908920
lease: LSE-040652
misalignment_origin:
  misalignment_id: MIS-000211
  graveyard_id: GRV-003537
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 57799306
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed the division form 'needs no wider type' and 'nothing in it exceeds 8*len', but 8*(len/b) exceeds 32-bit range for large len, and 8*len itself wraps for len>2^29, making the claim vacuous.
---

## What the text says

In `SHRINCS.md` (lines 590-628), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed the division form 'needs no wider type' and 'nothing in it exceeds 8*len', but 8*(len/b) exceeds 32-bit range for large len, and 8*len itself wraps for len>2^29, making.

## The issue

The remediation claim in the prior analysis that the expression out_len <= 8*(len/b) + (8*(len%b))/b 'needs no wider type' and 'nothing in it exceeds 8*len' is false when evaluated in 32-bit unsigned arithmetic, as 8*(len/b) can overflow for b<8 with len >= b*2^29.

## Does it matter

This is a low severity math defect because it causes false rejections (fail-closed) for extremely large inputs, but no bypass or forgery route exists. The claimed exactness property is incorrect.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003537`
- **Misalignment ID:** `MIS-000211`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed the division form 'needs no wider type' and 'nothing in it exceeds 8*len', but 8*(len/b) exceeds 32-bit range for large len, and 8*len itself wraps for len>2^29, making the claim vacuous.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Keep the narrow observation that no pinned in-tree caller has an out_len*b length-check wrap, but reject the record's general remediation claim. Its expression out_len <= 8*(len/b) + (8*(len%b))/b is equivalent only in exact or sufficiently wide arithmetic; evaluated in the 32-bit arithmetic posited by the task, 8*(len/b) can wrap. The answer must require widened/checked intermediates or a formulation proven not to overflow.

Independent confirmations: nemotron-3-ultra: The first reviewer's counterexample is correct: for len=0x60000001, b=3, out_len=3, the record's proposed division check `out_len <= 8*(len/b) + (8*(len%b))/b` evaluates in 32-bit arithmetic as 3 <= (8*0x20000000 mod 2^32) + 2 = 3 <= 0+2 = false, while exact arithmetic gives floor(8*len/b)=0x100000002 so 3 <= 0x100000002 = true. The record's claim (GRV-003537.md:171-173) that this division form 'needs no wider type' and 'nothing in it exceeds 8*len' is false in 32-bit arithmetic. The narrow null result (no pinned base_2b computes out_len*b at runtime) at GRV-003537.md:91-96 is sound and confirmed by the pinned sources (impl/shrincs.py:63-96,171-181; shrincs.cpp:156-166,225-253; wots.c:132-141; shrincs_verify.cpp:125-142; wots_c.c:3-22; pors_fp.c:3-16). The 'misalignment' verdict correctly identifies that the record mixes a valid narrow observation with an invalid general remediation claim. | glm-5.3: Null-result core verified sound: ref base_2b has no length check, exact ints (impl/shrincs.py:63-96,171-181); node Nibbles asserts vs template const 32 (src/crypto/shrincs.cpp:156-166,49), FORS assert size==17 (:228); libshrincs src/wots.c:132-141 fixed arrays; bench keeps j<len (verifier/shrincs_verify.cpp:125-142). But record L171-173's remediation claim is false: its division form out_len<=8*(len/b)+(8*(len%b))/b 'needs no wider type' and 'is exact'. My clean-room uint32 script reproduces the counterexample: len=0x60000001, b=3, out_len=3 gives len/b=0x20000000, uint32(8*(len/b))=0, (8*1)/3=2, so 3<=2 rejects, while exact floor(8*len/b)=0x100000002 accepts. 8*(len/b) wraps for b<8 with len>=b*2^29 (b=4, a SHRINCS width, wraps at 2 GiB). The record's tests (exhaustive only to len<60) could not detect this, and 'nothing exceeds 8*len' is vacuous in 32-bit since 8*len wraps for len>2^29. In scope: TASK-010638 explicitly asks whether division prevents wraparound. Nuance: 2M samples plus case analy

## Supporting evidence

R1 requires exact mathematical integer semantics at /work/pins/PIN-R1-bip/impl/shrincs.py:171-181; base_2b itself is at :63-96. Evaluate the record's proposed expression with uint32 wrap after every multiplication: len=0x60000001 (1610612737), b=3, out_len=3. len/b=0x20000000, len%b=1; uint32(8*(len/b))=0 and (8*(len%b))/b=2, so the proposed test is 3<=2 (false). Exact arithmetic gives 8*len=0x300000008, out_len*b=9 and floor(8*len/b)=0x100000002, so the required length test is true. Also, the categorical API-inventory statement is too broad: Family-B publicly declares extract_bits with runtime bits_amount, implemented at /work/pins/PIN-R1-famB-cpp/src/pors_fp.cpp:4-17; that does not itself create an out_len*b caller in the pinned signing path.
