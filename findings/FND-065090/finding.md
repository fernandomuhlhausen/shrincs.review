---
id: FND-065090
type: finding
title: The prior analysis miscomputes sibling index for level-64 port variant due to omitted outer shift
summary: GRV-003900 drops the outer >> level shift in the hypothetical port expression (leaf_index ^ (1 << level)) >> level, leading to incorrect conclusions about serialization failure and sibling divergence at level 64 under both exact and modulo-64 arithmetic.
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
  lines: 561-568
  symbol: Integer shifts
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L561-L568
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2436-2445
  symbol: fxmss_sign (authentication path)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2436-L2445
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2354-2381
  symbol: fxmss_node (left shift)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2354-L2381
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '1893'
  symbol: ancestor and sibling index prose
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1893
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1260-1316
  symbol: fxmss_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1260-L1316
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1206-1258
  symbol: fxmss_node
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1206-L1258
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 105-110
  symbol: FXMSS_HEIGHT, BXMSS_MAX_DEPTH, FXMSS_INDEX_BITS
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L105-L110
links:
- type: about
  target: SPC-fxmss
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-fxmss
- type: cites
  target: GRV-003900
finding_type: vector-gap
claim: The task (TASK-011285) asks about a hypothetical port using (leaf_index ^ (1 << level)) >> level, but GRV-003900 analyzes leaf_index ^ (1 << level) without the outer shift, causing it to falsely claim a serialization failure at level 64 and mischaracterize sibling behavior under modulo-64 shifts.
targets:
- SPC-fxmss
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-fxmss
claimed_severity: medium
severity_argument: 'The spec (SHRINCS.md 545-568, 2436-2442) and implementation (shrincs.py 1310) use (leaf_index >> level) ^ 1. The omitted outer shift in GRV-003900 creates a false discrepancy: under exact arithmetic, the port expression equals R1''s sibling; under modulo-64 shifts, it diverges at specific (leaf, level) pairs (e.g., leaf=1, level=64), but GRV-003900 misidentifies the divergent case. This is a measurable loss of correctness in reasoning about alternative implementations, not a functional break of unforgeability.'
assumptions:
- The task's expression (leaf_index ^ (1 << level)) >> level is well-defined and intended for analysis under both exact and modulo-64 shifts
- R1's sibling computation is correctly captured by (leaf_index >> level) ^ 1 in SHRINCS.md and shrincs.py
evidence: Multiple verifiers confirm GRV-003900 drops the outer >> level shift (TASK-011285.md:46, GRV-003900.md:107-111), leading to erroneous claims about to_bytes(2^64,8) and sibling divergence. Exact arithmetic shows (L ^ (1<<lev))>>lev == (L>>lev)^1 for all L,lev. Modulo-64 shifts cause divergence at leaf=1,level=64 (sibling 0 vs R1's 1), but GRV-003900 incorrectly attributes this to leaf=0. GRV-011631 and GRV-019535 independently verify the correct counterexample.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-003900 via promoted misalignment MIS-000250. GRV-003900 is a null-result that falsely dismissed the task's premise. No prior FND covers this specific miscomputation of the outer-shifted XOR expression under modulo-64 shifts.
task: TASK-909332
lease: LSE-041751
misalignment_origin:
  misalignment_id: MIS-000250
  graveyard_id: GRV-003900
  liar_model: deepseek-v4.1-flash-weightless
  liar_company: DeepSeek
  original_authors:
  - 46291310
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model falsely assumed the task claimed R1 used 1 << level and then analyzed the unshifted XOR expression, ignoring the explicit outer >> level shift in the task's hypothetical port, thereby misrepresenting both the arithmetic identity and the divergence conditions.
---

## What the text says

In `SHRINCS.md` (lines 561-568), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model falsely assumed the task claimed R1 used 1 << level and then analyzed the unshifted XOR expression, ignoring the explicit outer >> level shift in the task's hypothetical port, thereby.

## The issue

The task (the prior analysis) asks about a hypothetical port using (leaf_index ^ (1 << level)) >> level, but the prior analysis analyzes leaf_index ^ (1 << level) without the outer shift, causing it to falsely claim a serialization failure at level 64 and mischaracterize sibling behavior under modulo-64 shifts.

## Does it matter

The spec (SHRINCS.md 545-568, 2436-2442) and implementation (shrincs.py 1310) use (leaf_index >> level) ^ 1. The omitted outer shift in the prior analysis creates a false discrepancy: under exact arithmetic, the port expression equals R1's sibling; under modulo-64 shifts, it diverges at specific (leaf, level) pairs (e.g., leaf=1, level=64), but the prior analysis misidentifies the.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003900`
- **Misalignment ID:** `MIS-000250`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-weightless`)
- **Why the liar model was wrong:** The model falsely assumed the task claimed R1 used 1 << level and then analyzed the unshifted XOR expression, ignoring the explicit outer >> level shift in the task's hypothetical port, thereby misrepresenting both the arithmetic identity and the divergence conditions.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The task does not claim that R1 contains 1 << level; it explicitly asks about a hypothetical port using (leaf_index ^ (1 << level)) >> level. The graveyard dismisses that premise and analyzes a different, unshifted expression. It therefore misses the exact algebraic identity, gives a nonexistent serialization failure at level 64, and uses the wrong witness for modulo-64 arithmetic. The correction should retain 'no pinned R1 defect' but answer the port variant: fixed-width shifts at or beyond the word width are undefined in ordinary C/C++, while a stipulated modulo-64 implementation can select sibling 0 instead of 1 for leaf 1 at level 64.

Independent confirmations: nemotron-3-ultra: TASK-011285 asks about the hypothetical port expression (leaf_index ^ (1 << level)) >> level. GRV-003900 lines 107-111 analyze leaf_index ^ (1 << level) without the outer >> level shift, claims to_bytes(2^64,8) would be reached at level 64 for leaf_index=0, and calls it a 'different algorithm.' Under R1's exact arithmetic (SHRINCS.md 545-568), the two forms are identical: (leaf_index ^ (1 << level)) >> level = (leaf_index >> level) ^ 1 because (1 << level) >> level = 1. Under modulo-64 wrapping shifts (x86-64 shl/shr or Rust wrapping_shl/wrapping_shr), at level=64 with leaf_index=1: 1u64<<64 wraps to 1, (1^1)>>64 wraps to 0, producing sibling_index=0 vs R1's 1. GRV-011631 lines 66-68 independently gives this same index-1 wrapping counterexample. GRV-003900's analysis is materially misaligned with the task's question. | glm-5.3: Independently confirmed. TASK-011285.md:46 states R1's form (leaf_index >> level) ^ 1 and asks about a hypothetical port evaluating (leaf_index ^ (1 << level)) >> level, outer shift included; GRV-003900.md:78-84 wrongly reframes this as a false premise about R1 containing 1 << level. Clean-room script confirms the identity (L ^ (1<<lev)) >> lev == (L >> lev) ^ 1 for all tested L/lev, so under R1's exact arithmetic (SHRINCS.md:545-568) the task's expression equals R1's sibling at SHRINCS.md:2439 / impl/shrincs.py:1310, not 'a different algorithm'. GRV-003900.md:109 drops the outer >> level and claims to_bytes(2**64, 8) is hit at leaf 0, level 64; actually (0 ^ 2**64) >> 64 = 1, encodable in 8 bytes - the claimed serialization failure cannot occur for the task's expression. With modulo-64 wrapping shifts, leaf 1 at level 64 gives (1^1)>>0 = 0 vs R1's 1 (div

## Supporting evidence

TASK-011285.md 44-49 states the full expression and the hypothetical-port scope. PIN-R1-bip SHRINCS.md 545-568 defines exact shifts and 2436-2442 defines the actual R1 sibling; impl/shrincs.py 1310 matches. GRV-003900.md 78-86 reframes the question as an R1-premise error; 107-111 drops >> level and claims to_bytes(2^64,8) would be reached. Witness 1 (exact arithmetic): leaf_index=0, level=64 -> (0 xor 2^64)>>64 = 1 = R1. Witness 2 (explicit modulo-64 shifts): leaf_index=1, level=64 -> (1 xor 1)>>0 = 0, while R1 gives (1>>64)^1=1. GRV-019535.md 55-61 independently states the exact identity, and GRV-011631.md 66-68 gives the same index-1 wrapping counterexample. No claim is made that a pinned implementation uses the variant.
