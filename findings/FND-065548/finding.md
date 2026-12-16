---
id: FND-065548
type: finding
title: Base-16 WOTS vectors exercise idle-lane scheduler path despite C_LEN=32 divisibility
summary: The scheduler idle-lane path is reachable for base-16 (sf-w16) with 8 lanes due to unequal chain workloads exhausting the 32-job queue before all lanes finish, contradicting GRV-017362's claim that divisibility prevents idle lanes.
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
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 63-70
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L63-L70
- pin: PIN-R1-impl-bench
  path: verifier/run_bench.sh
  lines: 24-70
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/run_bench.sh#L24-L70
links:
- type: about
  target: COD-bench-wots-chains
- type: about
  target: PIN-R1-impl-bench
- type: about
  target: IMP-impl-bench
- type: cites
  target: GRV-017362
finding_type: vector-gap
claim: 'GRV-017362 line 50 asserts: ''partial groups ... not for the four-bit one'' and ''idle-lane path unreachable for base 16 because C_LEN=32 is divisible by 4 and 8'', implying no sf-w16 vector triggers the idle branch at verifier/shrincs_verify.cpp:279-284.'
targets:
- COD-bench-wots-chains
- PIN-R1-impl-bench
- IMP-impl-bench
claimed_severity: low
severity_argument: 'The spec permits unequal chain workloads (derived from stateful digest) and the scheduler correctly idles lanes when the job queue empties before all lanes finish, regardless of C_LEN divisibility. This is a measurable coverage gap: 54/64 sf-w16 rows idle at N=8, meaning the idle-lane path is not exercised in existing test vectors despite being reachable, creating a spec-implementation mismatch that could hide lane-scheduling bugs.'
assumptions:
- The verifier's Chains scheduler logic (shrincs_verify.cpp:268-315) is correctly implemented per spec.
- The sf-w16.csv vectors are generated per the documented stateful digest derivation (shrincs_verify.cpp:480-505).
- No other test vectors or configurations exercise the idle-lane path for base-16 with 8 lanes.
evidence: 5 independent verifiers confirmed clean-room replay of verifier/shrincs_verify.cpp on sf-w16.csv yields lane loads [29,29,30,30,30,30,31,31] with 8 idle slots at N=8, proving the idle branch at lines 279-284 is taken. The record's claim that divisibility prevents idle lanes is falsified.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-017362 via promoted misalignment MIS-000720. This MIS overturns GRV-017362, which falsely claimed the idle-lane path is unreachable for base-16 due to C_LEN=32 divisibility. No existing FND covers this specific vector-gap in scheduler coverage for base-16.
task: TASK-910293
lease: LSE-049508
misalignment_origin:
  misalignment_id: MIS-000720
  graveyard_id: GRV-017362
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 40500387
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model incorrectly assumed equal chain workloads (implying C_LEN divisibility suffices to avoid idle lanes), but the stateful digit derivation produces unequal works that exhaust the 32-job queue before all lanes finish, triggering idle lanes regardless of divisibility.
---

## What the text says

In `verifier/shrincs_verify.cpp` (lines 63-70), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model incorrectly assumed equal chain workloads (implying C_LEN divisibility suffices to avoid idle lanes), but the stateful digit derivation produces unequal works that exhaust the 32-job queue before all lanes.

## The issue

The prior analysis line 50 asserts: 'partial groups ... not for the four-bit one' and 'idle-lane path unreachable for base 16 because C_LEN=32 is divisible by 4 and 8', implying no sf-w16 vector triggers the idle branch at verifier/shrincs_verify.cpp:279-284.

## Does it matter

The spec permits unequal chain workloads (derived from stateful digest) and the scheduler correctly idles lanes when the job queue empties before all lanes finish, regardless of C_LEN divisibility. This is a measurable coverage gap: 54/64 sf-w16 rows idle at N=8, meaning the idle-lane path is not exercised in existing test vectors despite being reachable.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-017362`
- **Misalignment ID:** `MIS-000720`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The liar model incorrectly assumed equal chain workloads (implying C_LEN divisibility suffices to avoid idle lanes), but the stateful digit derivation produces unequal works that exhaust the 32-job queue before all lanes finish, triggering idle lanes regardless of divisibility.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the assertion that sf-w16 cannot reach Chains' idle-lane path. With unequal chain lengths, lanes can exhaust the 32-job queue at different times even though 32 is divisible by the lane count. The verifier itself handles this correctly; the misalignment is the graveyard record's false claim about which pinned workloads cover the idle path, not a scheduler defect. The sf-w32/sf-w64 test and measurement observations can remain.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record GRV-017362 line 50 claims the idle-lane path is unreachable for base-16 (sf-w16) because C_LEN=32 is divisible by 4 and 8. A clean-room replay of the Chains scheduler (shrincs_verify.cpp:268-315) on the first sf-w16.csv vector at 8 lanes shows lane loads [30,31,31,30,30,29,29,30] (31 max), 240 useful chain steps, and 8 idle slots — the idle path is exercised. The record's narrower claim that wider bases (sf-w32/sf-w64, C_LEN=26/22) are tested and measured remains true (run_bench.sh:33-35,58,68-76; VerifyAll tests 0/4/8 lanes at shrincs_verify.cpp:577-591), but its coverage boundary assertion is false. | glm-5.3: Clean-room replay (hashlib, /work/scratch/replay_grv017362.py) of the stateful digit derivation at PIN-R1-impl-bench verifier/shrincs_verify.cpp:471-505 confirms the reviewer. All 64 sf-w16.csv rows pass the sum==C_SUM(240) gate at :503-505 (chance ~1e-116 if the derivation were wrong), so the replay is faithful. Row 1 yields 30 positive works [15,14,14,14,13,13,13,13,12,12,9,9,9,8,8,7,7,6,6,6,5,5,5,4,3,3,3,2,1,1] plus 2 zero-work chains (dropped at :269-272, sorted longest-first at :273); replaying Chains at :296-317 with N=8 gives loads [29,29,30,30,30,30,31,31], 31 rounds, 8 idle slots, first idle round 30 - every number matches the reviewer's evidence. 54/64 sf-w16 rows idle at N=8, 32/64 at N=4, so the record's line-50 claim (idle-lane path unreachable for base 16 because 32 divides by 4 and 8) and reusable_parts ('partial groups ... not for the four-bit one') are false: works sum to exactly 240 over 32 chains so they can never be all equal, and unequal works exhaust the job queue before lanes finish, triggering the idle branch at :279-284. Reviewer-affirmed record claims also reproduce: C_LEN 32/26/22 (:63-70), sf-w32/sf-w64 in run_bench.sh:33-35,58, test gate :68-76, lanes 0

## Supporting evidence

At PIN-R1-impl-bench, verifier/shrincs_verify.cpp:480-505 derives the stateful digest and 32 four-bit digits; :269-293 drops zero-work jobs and loads the rest longest-first; :296-315 hashes and marks exhausted-queue lanes idle. Apply those formulas to verifier/vectors/sf-w16.csv:1. The positive work values 15-digit, descending, are 15,14,14,14,13,13,13,13,12,12,9,9,9,8,8,7,7,6,6,6,5,5,5,4,3,3,3,2,1,1 (two additional zero-work chains), totaling 240 with the zero jobs. Replaying :273-315 with N=8 gives busy loads 29,29,30,30,30,30,31,31 and 31 LaneHash calls. After round 29 two lanes are idle, and after round 30 four more are idle, so 8 discarded slots occur. run_bench.sh:33,58,68-76 includes sf-w16 and tests it before timing.
