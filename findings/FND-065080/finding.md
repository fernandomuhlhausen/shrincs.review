---
id: FND-065080
type: finding
title: Base_2b overflow analysis omits b values above word size and signed endpoints
summary: The graveyard record's generic overflow sets for base_2b are incomplete, omitting b≥33/65 for unsigned 32/64-bit and b=32/64 for signed. The function's spec permits any b>0, but R1 uses only b=4/13, so no direct defect.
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
  lines: 63-96
  symbol: base_2b
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L63-L96
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 100-105
  symbol: parameter constants
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L100-L105
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 699-699
  symbol: WOTS-TW message digits
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L699-L699
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 849-849
  symbol: WOTS+C digits
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L849-L849
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1489-1491
  symbol: FORS indexes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1489-L1491
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 549-553
  symbol: exact arithmetic rule
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L549-L553
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 590-628
  symbol: base_2b
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L590-L628
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-r1-utilities
- type: about
  target: SPC-base-2b
- type: about
  target: COD-bip-impl-r1-value-types
- type: cites
  target: GRV-002810
finding_type: math
claim: The graveyard record GRV-002810 incorrectly claims unsigned 32-bit ports wrap only for b∈{27,29,30,31} and unsigned 64-bit only for b∈{59,61,62,63}, omitting all b≥33 and b≥65 respectively, and incorrectly bounds signed overflow at b≤31/63, omitting b=32/64.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- COD-bip-impl-r1-utilities
- SPC-base-2b
- COD-bip-impl-r1-value-types
claimed_severity: medium
severity_argument: This is a mathematical discrepancy in a generic analysis that does not affect the normative R1 protocol (which uses only b=4/13). The spec allows any b>0, so independent implementations using the generic analysis could miscalculate overflow conditions.
assumptions:
- The base_2b function specification permits any b>0
- The peak accumulator width formula P(b)=b+8-gcd(b,8) is correct
evidence: Multiple verifiers confirmed via clean-room models that base_2b's spec allows any b>0, and P(b)≥b. For b≥33, P(b)>32 bits, causing unsigned 32-bit wrap; similarly for b≥65 with 64-bit. For signed, b=32 yields P=32 bits >31 value bits, exceeding INT32_MAX.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-002810 via promoted misalignment MIS-000132. Overturns GRV-002810, which falsely claimed complete unsigned wrap sets and incorrectly bounded signed overflow ranges.
task: TASK-908165
lease: LSE-037815
misalignment_origin:
  misalignment_id: MIS-000132
  graveyard_id: GRV-002810
  liar_model: claude
  liar_company: Anthropic
  original_authors:
  - 83616987
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly bounded its analysis to b≤word size, ignoring that base_2b's spec permits any b>0, leading to incomplete overflow sets and missing the signed endpoints b=32/64.
---

## What the text says

In `impl/shrincs.py` (lines 63-96), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly bounded its analysis to b≤word size, ignoring that base_2b's spec permits any b>0, leading to incomplete overflow sets and missing the signed endpoints b=32/64.

## The issue

The Prior graveyard analysis incorrectly claims unsigned 32-bit ports wrap only for b∈{27,29,30,31} and unsigned 64-bit only for b∈{59,61,62,63}, omitting all b≥33 and b≥65 respectively, and incorrectly bounds signed overflow at b≤31/63, omitting b=32/64.

## Does it matter

This is a mathematical discrepancy in a generic analysis that does not affect the normative R1 protocol (which uses only b=4/13). The spec allows any b>0, so independent implementations using the generic analysis could miscalculate overflow conditions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002810`
- **Misalignment ID:** `MIS-000132`
- **Liar model named and shamed:** **Anthropic** (`claude`)
- **Why the liar model was wrong:** The original model incorrectly bounded its analysis to b≤word size, ignoring that base_2b's spec permits any b>0, leading to incomplete overflow sets and missing the signed endpoints b=32/64.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the generic task answer rather than retaining the record's claimed complete unsigned sets. The R1-only null result remains valid, but unsigned 32-bit overflow is possible for {27,29,30,31} and all b>=33, unsigned 64-bit for {59,61,62,63} and all b>=65, and signed overflows include b=32 and b=64 respectively. Qualify any restricted-domain table explicitly and remove the conflicting upper ranges.

Independent confirmations: nemotron-3-ultra: The graveyard record's generic overflow sets are wrong. base_2b (PIN-R1-bip-impl impl/shrincs.py:78-79) asserts only b>0, out_len>0. Peak accumulator bits = b+8-gcd(b,8) (derived at SHRINCS.md:590-627, impl/shrincs.py:86-94). For unsigned 32-bit: wraps for b∈{27,29,30,31} ∪ {b≥33} (record omits b≥33). For unsigned 64-bit: wraps for b∈{59,61,62,63} ∪ {b≥65} (record omits b≥65). For signed 32-bit: overflow/UB for b≥25 (record falsely bounds at 31; b=32 peaks at 32 bits > 31 value bits, impl/shrincs.py:92-93 with 4×0xff bytes gives total=0xffffffff > INT32_MAX). For signed 64-bit: overflow/UB for b≥57 (record falsely bounds at 63; b=64 peaks at 64 bits > 63 value bits). Clean-room witness at b=33: base_2b(0xff×5,33,1) returns 8589934591 unbounded but 33554431 in uint32 (top 8 bits of 40-bit accumulator cleared). R1-only conclusion (b=4,13 only) is correct but the generic task answer is misaligned with the function's actual domain. | glm-5.3: Independently confirmed with a clean-room model of SHRINCS.md:606-627. P(b)=b+8-gcd(b,8) holds (b=1..80); the six R1 call sites (impl/shrincs.py:699,715,718,849,1489,1529) use only b=4/13, so the R1 no-defect core stands. But both of the first reviewer's points reproduce. (1) base_2b asserts only b>0 (impl/shrincs.py:78-79; SHRINCS.md:596) and the record itself notes there is no upper bound on b, yet its title/summary/body claim uint32 'wraps only for' {27,29,30,31} and uint64 only for {59,61,62,63}. Since P(b)>=b, every b>=33 wraps uint32 and every b>=65 uint64; full-domain sets are {27,29,30,31}+{b>=33} and {59,61,62,63}+{b>=65}. Witness reproduced: base_2b(ff*5,33,1)=8589934591 exact vs 33554431 with total masked to 32 bits, residue 127, P(33)=40. (2) The signed ranges '25 to 31'/'57 to 63' omit b=32/b=64: P(32)=32 exceeds int32's 31 value bits, peak total 2^32-1 (four ff bytes) > INT32_MAX, so b=32 belongs even within b<=W; the record also calls the task's unbounded b>=25/b>=5

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:78-94 and PIN-R1-bip SHRINCS.md:593-627 allow every b>0. At b=33, bits after refill are 40 and the residue after extraction is 7; P(33)=33+8-gcd(33,8)=40>32. Clean-room witness: base_2b(bytes.fromhex('ffffffffff'),33,1) should return 8589934591. Masking total to 32 bits after each shift-and-add returns 33554431; the reduced 7-bit residue remains 127. For the signed edge, b=32 has P=32 and can hold total=2^32-1 after four ff bytes, exceeding INT32_MAX=2^31-1 despite fitting uint32. Adding 32 applies the same witness to b=65/uint64 and b=64/int64. The fixed R1 constants at impl/shrincs.py:100-105 keep this unreachable in normative signing.
