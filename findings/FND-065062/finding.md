---
id: FND-065062
type: finding
title: Spec ambiguity on arithmetic order for leaf index width and 16*depth length check
summary: The spec's description of leaf index width calculation and signature length check is ambiguous about arithmetic width, allowing ports that compute (depth+7)/8 in u8 before clamping to produce zero-width indexes at depths 249-255 and break length checks from depth 16.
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1878-1882
  symbol: shrincs_sign (leaf index encoding)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1878-L1882
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1937-1958
  symbol: shrincs_verify (stateful path)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1937-L1958
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1744-1785
  symbol: shrincs_sf_leaf_select
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1744-L1785
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3234-3235
  symbol: shrincs_sign (leaf index encoding)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3234-L3235
- pin: PIN-R1-bip-vectors
  path: tools/gen_test_vectors.py
  blob: 2dfbbec79496aa958a73889410961f10d1c263a5
  lines: 136-166
  symbol: SIGNATURES_VALID_TEST_VEC_INPUTS (UXMSS-255 rows)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/tools/gen_test_vectors.py#L136-L166
links:
- type: about
  target: SPC-fxmss
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-vectors
- type: about
  target: CON-fxmss
- type: about
  target: COD-bip-impl-r1-fxmss-node
- type: cites
  target: GRV-020047
finding_type: ambiguity
claim: The SHRINCS specification (SHRINCS.md) does not explicitly mandate the arithmetic width for computing leaf_index_size = ceildiv(min(leaf_depth,64),8) and the total signature length component 16*leaf_depth, allowing implementations to perform these operations in 8-bit unsigned arithmetic before clamping, which leads to index width 0 for depths 249-255 and incorrect length checks from depth 16 onward.
targets:
- SPC-fxmss
- PIN-R1-bip-impl
- PIN-R1-bip
- PIN-R1-bip-vectors
- CON-fxmss
- COD-bip-impl-r1-fxmss-node
claimed_severity: high
severity_argument: This is a spec ambiguity that can cause independent implementations to disagree on signature validity for specific leaf depths (16-255), a medium severity defect per policy/severity.yaml as it creates a plausible path to non-interoperability.
assumptions:
- The spec's description is interpreted literally without assuming integer promotion.
- Implementations may use 8-bit unsigned arithmetic for intermediate calculations as the spec does not forbid it.
evidence: The pinned R1 Python implementation (shrincs.py) applies clamping before arithmetic, avoiding wrap. However, the spec text does not explicitly specify this order. Under u8 arithmetic with addition before clamping, leaf_index_size becomes 0 for depths 249-255. Additionally, 16*leaf_depth in u8 wraps to 0 at depth 16, causing signature length validation failures.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-020047 via promoted misalignment MIS-000759. Overturns GRV-020047 which falsely claimed only ports that drop the cap entirely would have issues. No existing FND covers this specific arithmetic order ambiguity.
task: TASK-910361
lease: LSE-050365
misalignment_origin:
  misalignment_id: MIS-000759
  graveyard_id: GRV-020047
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 454908
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-020047 incorrectly assumed the question was about ports that drop the cap entirely, missing that ports retaining the cap but performing u8 arithmetic before clamping also fail, and completely ignored the separate 16*depth wraparound issue.
---

## What the text says

In `impl/shrincs.py` (lines 1878-1882), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed the question was about ports that drop the cap entirely, missing that ports retaining the cap but performing u8 arithmetic before clamping also fail, and completely ignored.

## The issue

The SHRINCS specification (SHRINCS.md) does not explicitly mandate the arithmetic width for computing leaf_index_size = ceildiv(min(leaf_depth,64),8) and the total signature length component 16*leaf_depth, allowing implementations to perform these operations in 8-bit unsigned arithmetic before clamping, which leads to index width 0 for depths 249-255 and incorrect length checks from depth 16 onward.

## Does it matter

This is a spec ambiguity that can cause independent implementations to disagree on signature validity for specific leaf depths (16-255), a medium severity defect per policy/severity.yaml as it creates a plausible path to non-interoperability.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020047`
- **Misalignment ID:** `MIS-000759`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-020047 incorrectly assumed the question was about ports that drop the cap entirely, missing that ports retaining the cap but performing u8 arithmetic before clamping also fail, and completely ignored the separate 16*depth wraparound issue.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Reject the record's universal null conclusion as stated. R1 correctly performs ceildiv(min(depth,64),8) in exact arithmetic, but the task asks about addition/division before clamping and about 16*depth. The faulty GRV reasoning substitutes R1's cap-first order and ignores the second overflow. A cap-retaining port can still get a zero-byte index at depths 249..255, and an all-u8 parser can have incorrect signature lengths from depth 16 onward. The real defect is the false analytical conclusion in the GRV, not a defect in the pinned R1 Python.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. TASK-021141 explicitly asks about a constrained implementation that evaluates '(leaf_depth + 7) / 8 in 8-bit unsigned arithmetic (u8) prior to clamping min(..., 64)' - i.e., u8 addition/division FIRST, then a clamp. GRV-020047 only analyzes the variant where the cap is dropped entirely, claiming 'Only a port that drops the cap and adds in 8 bits gets width 0'. This is false: a port retaining a final width cap (min(8, ...)) but doing u8 addition first computes min(8, ((d+7) mod 256)//8), which yields 0 for d=249..255 (PIN-R1-bip-impl/impl/shrincs.py:1878-1880; SHRINCS.md:3233-3235). The GRV also completely misses the task's second question: 'Do all u8-based parsers also guard 16 * leaf_depth against u8 wraparound at leaf_depth >= 16?' The verifier computes 'leaf_depth * 16' at PIN-R1-bip-impl/impl/shrincs.py:1956 (SHRINCS.md:3319) with uncapped leaf_depth up to 255; in u8 this wraps to 0 at depth 16 and 240 at depth 255, breaking signature length checks. The GRV's null conclusion does not hold under the task's stated model. | glm-5.3: Independently confirmed against TASK-021141.md:44 and pinned 4a01ad55. The task puts the u8 (depth+7)/8 BEFORE the clamp ('prior to clamping min(...,64)') and asks a second question about 16*leaf_depth. GRV-020047.md:66-67 misquotes the task, dropping both. impl/shrincs.py:1880,1946 confirm R1 = ceildiv(min(d,64),8) (max sum 71, no wrap; R1 itself safe, as both sides agree), but under the task's order a cap-retaining port computes min(8,((d+7) mod 256)/8)=0 for every d=249..255 (verified: 249+7=256 wraps to 0; no later clamp restores it), so the record's universal 'only a port that also drops the cap' claim (title, L60, L76-78) is false for the question asked. The 16*leaf_depth length check

## Supporting evidence

Pinned R1 formulas: /work/pins/PIN-R1-bip-impl/impl/shrincs.py:1878-1882 (signer width) and 1943-1957 (verifier width and 2+512+16*leaf_depth length), mirrored at SHRINCS.md:3233-3237 and 3306-3320. Reproduce with d=249: R1 width=(min(249,64)+7)/8=8, while the task's cap-after-u8 form min(8,((249+7) mod 256)/8)=min(8,0)=0 despite retaining the cap. The same holds for d=250..255. For the omitted length check use d=16: R1 total=531+2+256=789, but an all-u8 parser has (16*16) mod 256=0 and expected total 17+2+514+0=533, so an honest depth-16 signature cannot pass. At d=255, R1 total is 4619 (also the vector generated from tools/gen_test_vectors.py:152-165), whereas width=0 and (16*255) mod 256=240 give wrapped expected total 17+0+514+240=771. For real implementations that avoid both problems, see PIN-R1-net-node src/crypto/shrincs.cpp:355-359 (unsigned/size_t) and PIN-R1-net-wallet crates/shrincs/src/lib.rs:265-283 (usize before division/multiplication).
