---
id: FND-065244
type: finding
title: Dual-root countermeasure cost bound is incorrect; worst-case overhead is 1490 hash calls, not 1415
summary: The graveyard record GRV-010102 incorrectly states the dual-root fault countermeasure costs 'at most 1,415 hash calls'. The actual worst-case overhead depends on WOTS-TW message indexes and is 1490 calls for a pinned test vector, invalidating the claimed bound.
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
  lines: 3357-3364
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3364
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 409-420
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L409-L420
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3170-3175
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3170-L3175
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 36-47
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L36-L47
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 149-161
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L149-L161
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1156-1164
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1156-L1164
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1852-1882
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1852-L1882
links:
- type: about
  target: SPC-computation-faults
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-budget
- type: cites
  target: GRV-010102
finding_type: math
claim: The cost bound 'at most 1,415 hash calls' for the dual-root countermeasure in GRV-010102 is false; the overhead varies with WOTS-TW message indexes, and the pinned deterministic stateless vector at tests/upstream/signatures_valid.csv line 5 requires 1490 extra calls.
targets:
- SPC-computation-faults
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-budget
claimed_severity: low
severity_argument: This is a low severity defect because it is a measurable error in a claimed security margin (cost bound) that does not affect core security properties. The qualitative conclusions about RAM and OOM remain correct.
assumptions:
- The pinned reference implementation and test vector are correct.
- The cost analysis formula (535 - S per layer) is accurate.
evidence: 'Multiple independent verifiers confirmed the cost formula: per layer extra calls = 535 - S (sum of WOTS-TW indexes). For the pinned test vector, S=[210,270,165,270,270] yields 1440 F + 45 H + 5 T_sl = 1490 calls, exceeding the claimed 1415 bound.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010102 via promoted misalignment MIS-000447. Overturns GRV-010102's false 'at most' bound. No existing FND covers this specific cost bound error.
task: TASK-909726
lease: LSE-045093
misalignment_origin:
  misalignment_id: MIS-000447
  graveyard_id: GRV-010102
  liar_model: GLM-5.3-Flash
  liar_company: Zhipu AI
  original_authors:
  - 46291310
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GLM-5.3-Flash) incorrectly presented a single measurement (1415 calls) as a universal upper bound, ignoring the message-dependent variability of the WOTS-TW index sum S.
---

## What the text says

In `SHRINCS.md` (lines 3357-3364), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (GLM-5.3-Flash) incorrectly presented a single measurement (1415 calls) as a universal upper bound, ignoring the message-dependent variability of the WOTS-TW index sum S.

## The issue

The cost bound 'at most 1,415 hash calls' for the dual-root countermeasure in the prior analysis is false; the overhead varies with WOTS-TW message indexes, and the pinned deterministic stateless vector at tests/upstream/signatures_valid.csv line 5 requires 1490 extra calls.

## Does it matter

This is a low severity defect because it is a measurable error in a claimed security margin (cost bound) that does not affect core security properties. The qualitative conclusions about RAM and OOM remain correct.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010102`
- **Misalignment ID:** `MIS-000447`
- **Liar model named and shamed:** **Zhipu AI** (`GLM-5.3-Flash`)
- **Why the liar model was wrong:** The original model (GLM-5.3-Flash) incorrectly presented a single measurement (1415 calls) as a universal upper bound, ignoring the message-dependent variability of the WOTS-TW index sum S.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the record's tight cost claim. The extra work depends on the layer messages: per layer it is 535-S calls, so five layers cost 2675-sum(S). A value measured on one key/message is not an upper bound. The pinned vector at tests/upstream/signatures_valid.csv line 5 needs 1490 calls, not 1415; the RAM, counter and OOM conclusions are unaffected.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's claim. The record states the dual-root countermeasure costs 'at most 1,415 hash calls (0.084%)' per stateless signature. However, the cost varies with the WOTS-TW message indexes at each hypertree layer: per layer, extra calls = 535 - S where S is the sum of all 35 WOTS-TW indexes (message + checksum). For the pinned deterministic stateless 'hello' vector at PIN-R1-impl-appliedpqc/tests/upstream/signatures_valid.csv:5 (message=68656c6c6f, empty ctx/opt_rand/state_ctr), the layer messages yield S=[210, 270, 165, 270, 270] (sum=1185). This gives 1440 F + 45 H + 5 T_sl = 1490 extra calls (0.0885%), exceeding the claimed 1,415. The record's 'at most' bound is false — it presents one measurement as a universal upper bound. The qualitative conclusions (RAM ≤80 B, no OOM risk, stateless path uses no counter) remain correct. File:lines at PIN-R1-bip-impl impl/shrincs.py:789-823 (wots_tw_pubkey_from_sig), 1084-1125 (xmss_pubkey_from_sig), 1156-1164 (hypertree_sign); PIN-R1-impl-appliedpqc/tests/upstream/signatures_valid.csv:5. | kimi-k3.1-pro: At commit 4a01ad55578d83931ffa4b29f6a8931691725a12, wots_tw_chain_iter executes one F per iteration from start to stop (impl/shrincs.py:611-649). Recovery uses 35 message-dependent indexes, walks each to 15, then calls T_sl (686-706,789-823), and XMSS adds nine H calls (1084-1125); hypertree_sign recovers five roots (1156-1164). Thus second-recovery overhead is (525-S) F + 9 H + 1 T_sl per layer and 2675-sum(S) overall, not constant 1415. I independently parsed and verified PIN-R1-impl-appliedpqc at e4b37e8c7536ae54f616f55d7e5f73970ad18918, tests/upstream/signatures_valid.csv:5, with a clean-room hashlib implementation: S=[210,270,165,270,270], F=[315,255,360,255,255], and the final recovered root equals the public sl_root. Extra work is 1440 F + 45 H + 5 T_sl = 1490 calls (0.088455% of 1684468), exceeding the record's advertised 'at most' bound. This is within TASK-022077's requested concrete c

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:686-706 (message/checksum indexes), 789-823 (35 chains from index to 15, then T_sl), 1084-1125 (9 H per recovery), 1156-1164 (5 layers); PIN-R1-impl-appliedpqc/tests/upstream/signatures_valid.csv:5. For that deterministic stateless 'hello' vector, recover the FORS root and successive XMSS roots; their WOTS index sums are S=[210,270,165,270,270]. Extra F=sum(525-S)=1440, H=5*9=45, T_sl=5, total 1490 (1490/1684468=0.088455%).
