---
id: FND-065129
type: finding
title: H_msg_sl byte layout error and weakened collision resistance bound
summary: GRV-010543 incorrectly orders H_msg_sl inner input and misses adversarial leaf alignment, weakening claimed 2^256 collision barrier to 2^200 in outer-sf/inner-sl case.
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
baseline: R1
pins:
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-562
  symbol: H_msg_sl; H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L562
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1669-1683
  symbol: slh_dsa_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1669-L1683
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1855-1871
  symbol: shrincs_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1855-L1871
links:
- type: about
  target: SPC-fxmss
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-hypertree
- type: cites
  target: GRV-010543
finding_type: math
claim: The graveyard record's analysis of cross-domain SHA-256 collisions is flawed due to an incorrect H_msg_sl inner byte layout and by treating the leaf/idx as fixed. This leads to an overstatement of the security bound from 2^256 to 2^200 for the outer-sf vs inner-sl case.
targets:
- SPC-fxmss
- PIN-R1-bip-impl
- SPC-hypertree
claimed_severity: medium
severity_argument: The defect is a medium-severity math error because it constitutes a measurable loss of claimed security margin (56 bits) in a collision-resistance argument, though the core unforgeability property remains intact under normal conditions.
assumptions:
- The adversary can choose context and message lengths
- The adversary can influence the leaf value via the stateful root
evidence: Multiple verifiers confirmed the H_msg_sl inner input is R||pk_seed||sl_root||0x00||len(ctx)||ctx||sf_root||msg, not the record's order. A witness construction shows byte-for-byte equality of inner inputs when roots are equal. For the outer-sf/inner-sl case, only 200 bits are fixed, not 256.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010543 via promoted misalignment MIS-000462. Overturns GRV-010543. Related to FND-017743 but distinct as it addresses a different layout error and bound miscalculation.
task: TASK-909741
lease: LSE-045203
misalignment_origin:
  misalignment_id: MIS-000462
  graveyard_id: GRV-010543
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 18007747
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-010543 falsely claimed bytes [48:66] always block equality and asserted a 2^256 work requirement for outer-sf/inner-sl alignment, but the actual byte layout allows equality and the constraint is only 200 bits.
---

## What the text says

In `impl/shrincs.py` (lines 515-562), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed bytes [48:66] always block equality and asserted a 2^256 work requirement for outer-sf/inner-sl alignment, but the actual byte layout allows equality and the constraint is only 200.

## The issue

The graveyard record's analysis of cross-domain SHA-256 collisions is flawed due to an incorrect H_msg_sl inner byte layout and by treating the leaf/idx as fixed. This leads to an overstatement of the security bound from 2^256 to 2^200 for the outer-sf vs inner-sl case.

## Does it matter

The defect is a medium-severity math error because it constitutes a measurable loss of claimed security margin (56 bits) in a collision-resistance argument, though the core unforgeability property remains intact under normal conditions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010543`
- **Misalignment ID:** `MIS-000462`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** GRV-010543 falsely claimed bytes [48:66] always block equality and asserted a 2^256 work requirement for outer-sf/inner-sl alignment, but the actual byte layout allows equality and the constraint is only 200 bits.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record's 'No' rests on a wrong sl_in byte order and on treating leaf/idx as fixed. With equal roots, chosen ctx/message lengths and contents make the two inner SHA-256 inputs identical, contradicting the claim that bytes [48:66] always block it. In the outer-sf/inner-sl case, the adversary-chosen 9-byte leaf supplies sf_root[7:16] at c=7, reducing the h_in condition from 256 bits to 200 bits (the already-reviewed FND-017743 issue). The correct result is a domain-separation/proof-bound gap, not an unconditional 2^256 barrier; no direct forgery is asserted.

Independent confirmations: nemotron-3-ultra: The graveyard record's sl_in byte layout (L64) is wrong: it claims R||pk||sl_root||sf_root||0x00||len(ctx)||ctx||msg but impl/shrincs.py:533 and SHRINCS.md:1172 show H_msg_sl inner input is R||pk||sl_root||M where M=0x00||len(ctx)||ctx||sf_root||msg (from slh_dsa_verify at L1669/L1935 and shrincs_sign at L1864/L3219). This ordering error invalidates the record's collision analysis. First reviewer's witness for exact 75-byte inner-input equality when sf_root=sl_root=X is correct: stateful leaf=00 09 00 01 02 03 04 05 06, ctx_sf=msg_sf=empty gives sf_in[32:75]=X||00 09 00 01 02 03 04 05 06||00||00||X; stateless ctx_sl=00 01 02 03 04 05 06 00 00 (len=9), msg_sl=empty gives sl_in[32:75]=X||00||09||00 01 02 03 04 05 06 00 00||X — byte-for-byte identical. leaf_height=0 passes index check (L1949-1951, leaf_depth=255 >= FXMSS_INDEX_BITS=64). The record's claim that bytes [32:48] and [48:66] always block equality is false. For outer-sf vs inner-sl at |ctx_sl|+|msg_sl|=7, the record claims 2^256 work (h_in_sf=sl_root||sf_root); actually h_in_sf[0:16]=sl_root, h_in_sf[16]=0, h_in_sf[17]=7, h_in_sf[25:32]=sf_root[0:7] (200 fixed bits), leaf=sf_root[7:16] — 2^200 not 2^256. The null result's qu | kimi-k3.1-pro: At PIN-R1-bip-impl commit 4a01ad55578d83931ffa4b29f6a8931691725a12, impl/shrincs.py:533 hashes R||pk_seed||sl_root||M; :1669 wraps M as 00||len(ctx)||ctx||message, and :1935 supplies message=sf_root||msg. Thus sl_in is R||pk_seed||sl_root||00||len(ctx)||ctx||sf_root||msg, not the record's order. My clean-room byte reconstruction reproduced the candidate's 75-byte inner-input equality with equal roots, empty stateful ctx/msg, leaf=00 09 00 01 02 03 04 05 06, and stateless ctx=00 01 02 03 04 05 06 00 00; their SHA-256 digests also matched. Height/index come from the

## Supporting evidence

Pinned impl/shrincs.py: H_msg_sl 515-533; contextualized message 1671-1678; stateless call with sf_root||message 1935; H_msg_sf 535-561; stateful leaf parsing 1943-1964. Witness for exact inner-input equality: let R,pk_seed be arbitrary and sf_root=sl_root=X. Stateful side: ctx_sf=msg_sf=empty, leaf_height=0, leaf_index bytes 09 00 01 02 03 04 05 06. Then H_msg_sf inner = R||pk||X||00 09 00 01 02 03 04 05 06||00||00||X (75 B). Stateless side: ctx_sl=00 01 02 03 04 05 06 00 00, msg_sl=empty, same R; H_msg_sl inner = R||pk||X||00||09||ctx_sl||X||empty, byte-for-byte identical. leaf_height=0 gives leaf_depth=255, so the leaf_index<2^leaf_depth check is skipped (1949), making the witness reachable. For the c=7 outer/inner alignment: sf outer bytes 32..72 = h_in||leaf; sl inner bytes 32..72 = sl_root||00||07||ctx||sf_root. Put sf_root[7:16] in leaf and satisfy h_in[0:16]=sl_root, h_in[16]=0, h_in[17]=7, h_in[25:32]=sf_root[0:7]; only 200 bits are fixed (ctx supplies the other 7 bytes), contradicting 'h_in_sf must equal sl_root||sf_root'.
