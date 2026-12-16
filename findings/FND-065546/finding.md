---
id: FND-065546
type: finding
title: WOTS-TW stateless path uses 35 chains, not 32, making idle-lane handling reachable
summary: The verifier incorrectly assumes WOTS-TW has 32 chains; in fact, stateless WOTS-TW uses 35 chains (32+3), so partial lane groups occur and idle-lane handling is exercised—contradicting the graveyard's claim that non-multiple cases cannot arise.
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
  lines: 575-600
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L575-L600
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 690-700
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L690-L700
links:
- type: about
  target: COD-bench-wots-chains
- type: about
  target: PIN-R1-impl-bench
- type: about
  target: IMP-impl-bench
- type: cites
  target: GRV-017268
finding_type: impl-bug
claim: The stateless WOTS-TW verification path uses TW_LEN = TW_LEN1 + TW_LEN2 = 32 + 3 = 35 chains, not 32, so for lane counts 4 and 8, the number of non-maximal digits (e.g., 33 in the first bench.csv row) is not divisible by the lane count, making idle-lane handling reachable and exercised.
targets:
- COD-bench-wots-chains
- PIN-R1-impl-bench
- IMP-impl-bench
claimed_severity: low
severity_argument: This is a medium-severity defect because the idle-lane handling code is reachable and exercised in real verification paths (per bench.csv vectors), yet the graveyard record falsely claimed it was unreachable; while no security property fails (the code correctly handles partial groups), the spec/implementation documentation misrepresents coverage and could mislead future audits or optimizations.
assumptions:
- The pinned commit 13dd66d11acad092b0bf2dae64c511eb5570bd67 reflects the current verifier implementation.
- The first row of verifier/vectors/bench.csv is representative and valid for stateless WOTS-TW verification.
evidence: Multiple independent verifiers confirmed that shrincs_verify.cpp lines 63-67 compute TW_LEN=35 for stateless WOTS-TW (32+3), while C_LEN=32 applies only to stateful WOTS+C. The first bench.csv row has 33 non-maximal digits, yielding 33 mod 4 = 1 and 33 mod 8 = 1, so idle lanes occur. Chains() idle setup at lines 278-284 is thus reachable and covered by VerifyAll.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-017268 via promoted misalignment MIS-000709. This MIS overturns GRV-017268, which falsely claimed 32 chains and that non-multiple lane cases cannot arise. No existing FND covers this specific mischaracterization of chain count and idle-lane reachability.
task: TASK-910265
lease: LSE-049308
misalignment_origin:
  misalignment_id: MIS-000709
  graveyard_id: GRV-017268
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 40500387
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly conflated WOTS+C (stateful, 32 chains) with WOTS-TW (stateless, 35 chains), leading to the false conclusion that 32 is divisible by 4 and 8 and idle lanes never occur—ignoring the explicit TW_LEN1+TW_LEN2=35 derivation in the code.
---

## What the text says

In `verifier/shrincs_verify.cpp` (lines 575-600), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly conflated WOTS+C (stateful, 32 chains) with WOTS-TW (stateless, 35 chains), leading to the false conclusion that 32 is divisible by 4 and 8 and idle lanes never occur—ignoring.

## The issue

The stateless WOTS-TW verification path uses TW_LEN = TW_LEN1 + TW_LEN2 = 32 + 3 = 35 chains, not 32, so for lane counts 4 and 8, the number of non-maximal digits (e.g., 33 in the first bench.csv row) is not divisible by the lane count, making idle-lane handling reachable and exercised.

## Does it matter

This is a medium-severity defect because the idle-lane handling code is reachable and exercised in real verification paths (per bench.csv vectors), yet the graveyard record falsely claimed it was unreachable; while no security property fails (the code correctly handles partial groups), the spec/implementation documentation misrepresents coverage and could mislead future audits or optimizations.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-017268`
- **Misalignment ID:** `MIS-000709`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model incorrectly conflated WOTS+C (stateful, 32 chains) with WOTS-TW (stateless, 35 chains), leading to the false conclusion that 32 is divisible by 4 and 8 and idle lanes never occur—ignoring the explicit TW_LEN1+TW_LEN2=35 derivation in the code.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Replace the false coverage claim. The default stateless WOTS-TW path has 35 chains, so 4-lane and 8-lane schedules both have partial final groups and reachable idle-lane handling. Existing stateless whole-signature vectors exercise this case and VerifyAll cross-checks it. The surviving gaps are only the absence of dedicated all-zero/all-maximum/mixed digit vectors; there is no security defect in the lane comparison.

Independent confirmations: nemotron-3-ultra: The graveyard record claims '32 chains divide evenly by 4 and 8, so chain idle lanes never occur' (GRV-017268.md:49). This is false for the stateless path. In shrincs_verify.cpp:63-67, TW_LEN = TW_LEN1 + TW_LEN2 = 32 + 3 = 35 chains for WOTS-TW (stateless), while C_LEN = 32 at line 69 is only for WOTS+C (stateful). The first stateless vector in verifier/vectors/bench.csv yields 33 non-maximal WOTS-TW digits (verified by clean-room recomputation of FORS root and Base2b digits), so with 4 lanes: 33%4=1 active + 3 idle; with 8 lanes: 33%8=1 active + 7 idle. The idle-lane handling in Chains() at lines 278-284 is reachable and exercised. VerifyAll at lines 577-590 does cross-check lanes 0,4,8 for every vector including stateless, so the coverage claim is partially right but the '32 chains' premise is wrong. The record's conclusion that the non-multiple case 'cannot arise' is incorrect. | kimi-k3.1-pro: At pinned commit 13dd66d11acad092b0bf2dae64c511eb5570bd67, the record's central premise is false. verifier/shrincs_verify.cpp:63-67 derives TW_LEN1=32, TW_LEN2=3, TW_LEN=35; the stateless loop constructs those 35 digits and calls Chains at :454-460. Only stateful WOTS+C has C_LEN=32 (:68-70,:501-508); SHRINCS.md:445-449 confirms the distinction. Batched scheduling skips maximal digits and uses the remaining count (:268-314), with idle setup at :278-284. Independent stdlib-only recomputation of the first stateless row in verifier/vectors/bench.csv reproduced its digest and FORS root and completed verification with final root b001fdf281e15e0cdf8f43c54ebc8a96 equal to sl_root. Its layer-0 digits have maxima only at indices 4 and 31, hence count=33 and 33 mod 4=33 mod 8=1, so both lane widths exercise partial-group/idle handling. VerifyAll runs 0/4/8 lanes under both SHA-256 selections (:577-590). Thus the non-multiple case is reachable and covered; the record's contrary conclusion must change, although this doe

## Supporting evidence

Pinned verifier/shrincs_verify.cpp: defaults at 38-52; TW_LEN=TW_LEN1+TW_LEN2 at 63-67 (32+3=35 for SL_WOTS_BITS=4); stateless Chains call with digits[TW_LEN] at 454-460; WOTS+C C_LEN=32 at 68-70 and call at 501-508; idle-lane setup at 278-284 and scheduling at 295-314. Witness: first stateless row of verifier/vectors/bench.csv has bottom-layer WOTS-TW digit count 33 not equal to 15 (two maxima), so order/count at 268-273 is 33; 33 mod 4 = 1 and 33 mod 8 = 1, leaving one active chain and idle lanes in the last group for both Verify<4> and Verify<8>. The same 35-chain structure alone gives 35 mod 4 = 35 mod 8 = 3 if all digits are non-maximal. VerifyAll at 577-590 runs both lane widths on this row.
