---
id: FND-065082
type: finding
title: Chain helpers silently accept start==stop (including negative) bypassing Address.to_bytes
summary: wots_tw_chain_iter and wots_c_chain_iter assert only start <= stop < 16; start==stop (e.g., -1,-1) yields empty range and returns node without calling Address.pack/to_bytes, contradicting the graveyard's claim that negative values fail loudly and only b<=0 under -O is silent.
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
  lines: 39-46
  symbol: to_bytes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L39-L46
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
  symbol: Value types comment
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L171-L181
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 611-684
  symbol: wots_tw_chain_iter, wots_c_chain_iter
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L611-L684
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1744-1785
  symbol: shrincs_sf_leaf_select
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1744-L1785
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 482-518
  symbol: Value Types
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L482-L518
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-r1-utilities
- type: about
  target: COD-bip-impl-r1-value-types
- type: cites
  target: GRV-002977
finding_type: impl-bug
claim: The record claimed that negative values fail loudly in chain helpers and that the only silent case is b<=0 under python -O; in fact, start==stop (including negative) passes the assertion and returns node silently without reaching to_bytes, and under -O, start==stop=16 also returns node silently.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- COD-bip-impl-r1-utilities
- COD-bip-impl-r1-value-types
claimed_severity: medium
severity_argument: 'This is a medium-severity defect because it reveals a spec-implementation mismatch in the direct-helper contract: the implementation allows silent success for inputs that violate the intended precondition (start >= 0), and the record''s exhaustive analysis was materially incorrect. While no public entry point triggers this (so no forgery risk), the error undermines confidence in the reference implementation''s robustness and could mislead future audits or custom integrations that call these helpers directly.'
assumptions:
- The pinned implementation at commit 4a01ad55578d83931ffa4b29f6a8931691725a12 is the authoritative reference.
- Direct calls to wots_tw_chain_iter/wots_c_chain_iter/base_2b are not part of the public API but may be used in custom tooling or future extensions.
- The task (TASK-010577) explicitly asked whether malformed direct-helper calls can silently succeed.
evidence: Five independent verifiers confirmed that wots_tw_chain_iter and wots_c_chain_iter assert only start <= stop < 16, and with start==stop (including -1), the range is empty, so the loop never executes and node is returned unchanged without invoking Address.pack/to_bytes. Under python -O, start==stop=16 also passes and returns node; base_2b(...,out_len=0) returns [] without error.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-002977 via promoted misalignment MIS-000152. This MIS overturns GRV-002977, which incorrectly concluded that negative values fail loudly and identified only b<=0 under -O as a silent case. No existing FND covers this specific silent-start==stop behavior in chain helpers.
task: TASK-908478
lease: LSE-038334
misalignment_origin:
  misalignment_id: MIS-000152
  graveyard_id: GRV-002977
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 261338165
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely assumed that negative start/stop would raise an error before the loop, and that only b<=0 under -O caused silent behavior; it missed that start==stop (including negative) satisfies the assertion and produces an empty range, skipping the to_bytes call entirely.
---

## What the text says

In `impl/shrincs.py` (lines 39-46), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely assumed that negative start/stop would raise an error before the loop, and that only b<=0 under -O caused silent behavior; it missed that start==stop (including negative) satisfies the.

## The issue

The record claimed that negative values fail loudly in chain helpers and that the only silent case is b<=0 under python -O; in fact, start==stop (including negative) passes the assertion and returns node silently without reaching to_bytes, and under -O, start==stop=16 also returns node silently.

## Does it matter

This is a medium-severity defect because it reveals a spec-implementation mismatch in the direct-helper contract: the implementation allows silent success for inputs that violate the intended precondition (start >= 0), and the record's exhaustive analysis was materially incorrect. While no public entry point triggers this (so no forgery risk), the error undermines confidence in the.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002977`
- **Misalignment ID:** `MIS-000152`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely assumed that negative start/stop would raise an error before the loop, and that only b<=0 under -O caused silent behavior; it missed that start==stop (including negative) satisfies the assertion and produces an empty range, skipping the to_bytes call entirely.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the record's claimed exhaustive negative/too-large analysis. Empty chain ranges bypass the ADRS to_bytes check, so negative and out-of-range direct calls can silently succeed; the 'one silent case' statement and reusable harness warning are false. The public API remains protected by normative caller preconditions, so this does not imply a reference code defect, but it changes the answer to the task's direct-helper question.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's analysis against PIN-R1-bip-impl/impl/shrincs.py. In wots_tw_chain_iter (L645-L649) and wots_c_chain_iter (L680-L684), the guard is `assert start <= stop < 16`. With start=stop=-1, this passes (-1 <= -1 < 16 is True) and range(-1,-1) is empty, so the loop never executes and node returns without ever reaching to_bytes (L44-45). Under python -O, assertions are removed: start=stop=16 passes and returns node; start=0,stop=16 iterates j=0..15 (16 steps) without error. For base_2b (L78-L96), out_len=0 under -O skips the loop and returns [] (not 'all zeros' as the record states). The record claims 'negative values fail loudly' and identifies only 'b<=0 under -O' as a silent case - both are false. The chain helpers silently succeed when start==stop (any value passing the assertion, including negatives), and base_2b silently returns [] when out_len=0 under -O. No public entry point (shrincs_keygen/sign/verify) reaches these arguments per the record's own call-site trace, so no reference forgery defect exists, but the record's exhaustive-analysis claim and harness warning are materially incorrect. | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, impl/shrincs.py:645 and :680 assert only start <= stop < 16. The loops at :647-649 and :682-684 are empty when start == stop, so (-1,-1) satisfies the assertion and both chain helpers return node unchanged without reaching Address.pack/to_bytes (:277-282, :39-46), normally and under -O. My clean-room reproduction also observed, under -O, (16,16) returning node, (0,16) visiting j=0..15 without error, and base_2b(...,4,0) returning [] (:78-96); (-1,0) instead raised OverflowError, confirming the distinction the record missed. TASK-010577:44-46 expressly asks whether malformed direct-helper calls can silently succeed. Thus GRV-002977:4-5,65-66 gives the wrong answer: its negative-values-fail-l

## Supporting evidence

Pinned impl/shrincs.py L647-650 (wots_tw_chain_iter), L682-684 (wots_c_chain_iter), L44-45 (to_bytes) and L78-96 (base_2b). Reproduce with arbitrary 16-byte node/pk_seed: wots_tw_chain_iter(node,-1,-1,pk_seed,0,0,0,0) returns node under normal Python; wots_c_chain_iter(node,-1,-1,pk_seed,0,0,0) likewise. Under python3 -O, wots_tw_chain_iter(node,16,16,pk_seed,0,0,0,0) returns node and (0,16) iterates j=0..15 without error; base_2b(b'x',4,0) returns [].
