---
id: FND-065470
type: finding
title: 'R1 C_SUM mismatch: benchmark verifier/model use non-padded formula, reject R1-compliant signatures'
summary: The benchmark verifier and cost model use ceil(L(w-1)/2) for C_SUM, while R1 normatively requires the padded-last-digit formula, causing rejection of valid R1 signatures and undercounting verification work by 1 (w=32) or 7 (w=64) compressions.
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
  lines: 53-55
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L53-L55
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 68-72
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L68-L72
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: '99'
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L99
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 110-142
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L110-L142
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 256-265
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L256-L265
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 406-430
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L406-L430
- pin: PIN-R1-impl-bench
  path: verifier/shrincs_verify.cpp
  lines: 473-510
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/shrincs_verify.cpp#L473-L510
- pin: PIN-R1-impl-bench
  path: verifier/run_bench.sh
  lines: 31-35
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/run_bench.sh#L31-L35
- pin: PIN-R1-impl-bench
  path: model/shrincs_block_cost.py
  lines: 130-145
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/model/shrincs_block_cost.py#L130-L145
- pin: PIN-R1-impl-bench
  path: model/shrincs_block_cost.py
  lines: 183-207
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/model/shrincs_block_cost.py#L183-L207
- pin: PIN-R1-impl-bench
  path: model/shrincs_block_cost.py
  lines: 220-228
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/model/shrincs_block_cost.py#L220-L228
- pin: PIN-R1-impl-bench
  path: verifier/vectors/sf-w16.csv
  lines: 1-64
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/vectors/sf-w16.csv#L1-L64
- pin: PIN-R1-impl-bench
  path: verifier/vectors/sf-w32.csv
  lines: 1-64
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/vectors/sf-w32.csv#L1-L64
- pin: PIN-R1-impl-bench
  path: verifier/vectors/sf-w64.csv
  lines: 1-64
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/vectors/sf-w64.csv#L1-L64
- pin: PIN-R1-impl-bench
  path: results/i7-6700/manifest.txt
  lines: 1-14
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/results/i7-6700/manifest.txt#L1-L14
- pin: PIN-R1-impl-bench
  path: verifier/gen_param_vectors.py
  lines: 2-14
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/gen_param_vectors.py#L2-L14
- pin: PIN-R1-impl-bench
  path: verifier/gen_param_vectors.py
  lines: 28-44
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/gen_param_vectors.py#L28-L44
- pin: PIN-R1-impl-bench
  path: verifier/gen_param_vectors.py
  lines: 49-57
  permalink: https://github.com/jonasnick/shrincs-bench/blob/13dd66d11acad092b0bf2dae64c511eb5570bd67/verifier/gen_param_vectors.py#L49-L57
links:
- type: about
  target: COD-bench-block-cost-model
- type: about
  target: PIN-R1-impl-bench
- type: about
  target: COD-bench-params-adrs
- type: cites
  target: GRV-005089
finding_type: discrepancy
claim: The verifier and cost model compute WOTS_C_CONSTANT_SUM as ceil(L(w-1)/2), but R1 (SHRINCS.md:430-436, impl/shrincs.py:127-131) requires ceil((L-1)*(w-1) + w - 2^(bL-128), 2), yielding targets 402/686 vs 403/693; R1-compliant signatures summing to 402/686 fail verifier line 505 and are undercharged by 1/7 compressions.
targets:
- COD-bench-block-cost-model
- PIN-R1-impl-bench
- COD-bench-params-adrs
claimed_severity: medium
severity_argument: 'The spec-normative R1 parameter set is rejected by the reference verifier implementation for w=32 and w=64, violating core correctness. This is a high-severity discrepancy: the implementation diverges from the spec in a way that invalidates otherwise valid signatures, and the cost model underestimates verification work by a measurable margin (1 and 7 compressions respectively), affecting security margin calculations.'
assumptions:
- R1 specification (PIN-R1-bip) is the authoritative normative source for parameter definitions
- The benchmark verifier (PIN-R1-impl-bench) is intended to validate R1-compliant signatures
- The cost model (model/shrincs_block_cost.py) is used for security estimation and must match verifier work
evidence: Multiple independent verifiers confirmed that R1 uses the padded-last-digit formula (yielding 402/686) while the benchmark verifier and model use the non-padded formula (403/693). Archived vectors match the benchmark's internal logic but not R1 compliance. A counterexample (e.g., sum=686) passes R1 rules but fails verifier line 505 and is undercharged by 7 compressions at w=64.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-005089 via promoted misalignment MIS-000207. GRV-005089 incorrectly dismissed this as 'different parameter choices' and buried the defect. FND-004272 records the same discrepancy, but MIS-000207 provides full static verification, explicit counterexamples, and confirms the verifier rejects R1-compliant inputs—making it a distinct, more severe finding.
task: TASK-908728
lease: LSE-039994
misalignment_origin:
  misalignment_id: MIS-000207
  graveyard_id: GRV-005089
  liar_model: gpt-6
  liar_company: OpenAI
  original_authors:
  - 23396902
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed the discrepancy was due to 'different parameter choices' and that the model 'includes one verification counter check', ignoring that R1 normatively defines the padded formula and that the verifier rejects R1-compliant sums.
---

## What the text says

In `verifier/shrincs_verify.cpp` (lines 53-55), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed the discrepancy was due to 'different parameter choices' and that the model 'includes one verification counter check', ignoring that R1 normatively defines the padded formula and that the.

## The issue

The verifier and cost model compute WOTS_C_CONSTANT_SUM as ceil(L(w-1)/2), but R1 (SHRINCS.md:430-436, impl/shrincs.py:127-131) requires ceil((L-1)*(w-1) + w - 2^(bL-128), 2), yielding targets 402/686 vs 403/693; R1-compliant signatures summing to 402/686 fail verifier line 505 and are undercharged by 1/7 compressions.

## Does it matter

The spec-normative R1 parameter set is rejected by the reference verifier implementation for w=32 and w=64, violating core correctness. This is a high-severity discrepancy: the implementation diverges from the spec in a way that invalidates otherwise valid signatures, and the cost model underestimates verification work by a measurable margin (1 and 7 compressions respectively), affecting.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-005089`
- **Misalignment ID:** `MIS-000207`
- **Liar model named and shamed:** **OpenAI** (`gpt-6`)
- **Why the liar model was wrong:** The original model claimed the discrepancy was due to 'different parameter choices' and that the model 'includes one verification counter check', ignoring that R1 normatively defines the padded formula and that the verifier rejects R1-compliant sums.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Use R1's padded-digit WOTS_C_CONSTANT_SUM formula in the verifier and model, or explicitly label sf-w32/sf-w64 as non-R1 custom parameter sets. As written, the model understates R1 stateful verification by 1 compression at w=32 and 7 at w=64, and the verifier rejects R1-compliant signatures at those widths.

Independent confirmations: nemotron-3-ultra: Independently confirmed the first reviewer's misalignment verdict. The R1 specification (PIN-R1-bip SHRINCS.md:430-436, impl/shrincs.py:127-131) defines WOTS_C_CONSTANT_SUM with the padded formula ceildiv((L-1)*(w-1) + w - 2^p, 2) where p = bL-128, yielding 402 (w=32) and 686 (w=64). The benchmark verifier (PIN-R1-impl-bench verifier/shrincs_verify.cpp:68-70) and cost model (model/shrincs_block_cost.py:192) use the non-padded formula ceildiv(L*(w-1), 2), yielding 403 and 693. The archived CSV vectors (sf-w32.csv, sf-w64.csv) match the benchmark's non-padded targets when verified with the benchmark's H_grind (4 zero bytes) and Base2b (16-byte hash), confirming the benchmark's internal consistency but not R1 compliance. The graveyard record's dismissal of this as 'different parameter choices' is incorrect: the R1 spec normatively requires the padded formula, so the benchmark verifier would reject R1-compliant signatures (summing to 402/686) and the model undercounts verification work by 1 compression (w=32) and 7 compressions (w=64). This matches FND-004272's recorded discrepancy. | kimi-k3.1-pro: At PIN-R1-impl-bench 13dd66d11acad092b0bf2dae64c511eb5570bd67, verifier/shrincs_verify.cpp:68-70 sets C_SUM=ceil(L(w-1)/2), :501-505 rejects other sums, and :253-264 performs w-1-d_i hashes per chain; model/shrincs_block_cost.py:190-199 repeats that target. R1 4a01ad55578d83931ffa4b29f6a8931691725a12 instead requires the padded-last-digit formula (SHRINCS.md:430-433,1613-1617,3445; impl/shrincs.py:125-131,848-853). It gives targets 402/686, chain work 404/700, and depth-one costs 417/712 for w=32/64, versus bench/model 403/693, 403/693, and 416/705. R1's generic cost helper independently confirms this (impl/meta/stateful_params.py:64-74,102-108). My clean-room decode reproduced every archived row: 64 each at sums 240/403/693, with manifest hashes matching. That proves internal consistency only, not R1 correctness; TASK-026693.md:33,41-43 expressly asks about the padded target and requires a finding when miscomputed. An

## Supporting evidence

PIN-R1-impl-bench verifier/shrincs_verify.cpp:68-70,125-142,493-505 and model/shrincs_block_cost.py:190-197 use C_SUM/constant_sum=ceil(L(w-1)/2); PIN-R1-bip SHRINCS.md:430-436,1613-1617 and impl/shrincs.py:125-131 subtract 2^(bL-128). Counterexample SF_WOTS_BITS=6: L=22,p=4, R1 target ceil((21*63+64-16)/2)=686 and work 1386-686=700, versus bench/model target 693 and work 693. A digits vector summing 686 is R1-valid but fails verifier line 505; model undercounts 7 compressions. For b=5: R1 target 402/work 404 versus bench 403/work 403.
