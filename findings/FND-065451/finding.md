---
id: FND-065451
type: finding
title: Default R1 differential run aborts at round 0, never executing Unbalanced(255) or any differential…
summary: The default R1 differential fuzzer run aborts on round 0 due to depth-zero structure rejection, preventing execution of all later scheduled structures including Unbalanced(255) and all differential comparisons.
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
- pin: PIN-R1-impl-yuvadm
  path: fuzz/diff_fuzz.py
  lines: 219-223
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/fuzz/diff_fuzz.py#L219-L223
- pin: PIN-R1-impl-yuvadm
  path: fuzz/src/bin/verify_oracle.rs
  lines: 82-82
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/fuzz/src/bin/verify_oracle.rs#L82-L82
- pin: PIN-R1-impl-yuvadm
  path: fuzz/src/bin/verify_oracle.rs
  lines: 112-112
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/fuzz/src/bin/verify_oracle.rs#L112-L112
- pin: PIN-R1-impl-yuvadm
  path: src/params.rs
  lines: 15-15
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/params.rs#L15-L15
- pin: PIN-R1-impl-yuvadm
  path: src/keygen.rs
  lines: 123-141
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/keygen.rs#L123-L141
- pin: PIN-R1-impl-yuvadm
  path: src/sign.rs
  lines: 131-146
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/sign.rs#L131-L146
- pin: PIN-R1-impl-yuvadm
  path: src/reference_tests.rs
  lines: 157-163
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/reference_tests.rs#L157-L163
links:
- type: about
  target: PIN-R1-impl-yuvadm
- type: cites
  target: GRV-007312
finding_type: vector-gap
claim: The record GRV-007312 claimed that Unbalanced(255) is 'covered' and that the harness 'covers Unbalanced(255)', but in reality the default R1 differential run aborts at round 0 before reaching index 11 where Unbalanced(255) is scheduled, and executes zero differential comparisons.
targets:
- PIN-R1-impl-yuvadm
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin: the differential fuzzer is intended to compare implementations across tree shapes and depths, but the default run fails to execute any comparison due to a preventable abort at round 0. The spec permits depth-zero structures, and the harness does not guard against their rejection, creating a gap between scheduled and executed coverage.'
assumptions:
- The default R1 differential run uses the default cap of 10 and no custom parameters.
- The Python implementation rejects depth-zero FXMSS structures with InvalidFxmssStructure() for both shapes.
- The Rust oracle's default keygen/sign calls use the default cap and do not override it.
evidence: Multiple verifiers independently confirmed that diff_fuzz.py schedules (FXMSS_SHAPE_UNBALANCED, 0) at index 0 and (FXMSS_SHAPE_UNBALANCED, 255) at index 11; round 0 calls shrincs_keygen on depth-zero structure, which returns an error in impl/shrincs.py:1716-1717, causing AssertionError before oracle.keygen, aborting the run and preventing execution of index 11 and all subsequent entries.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-007312 via promoted misalignment MIS-000089. GRV-007312 correctly listed scheduled structures and cap behavior but incorrectly conflated list membership with executed coverage. It cited FND-006120, which addresses depth-zero rejection but not the differential fuzzer abort behavior.
task: TASK-907860
lease: LSE-036917
misalignment_origin:
  misalignment_id: MIS-000089
  graveyard_id: GRV-007312
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 149037656
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model claimed Unbalanced(255) is 'covered' and the harness 'covers Unbalanced(255)', but this confuses static list membership with dynamic execution; the default run aborts before index 11, so no coverage occurs.
---

## What the text says

In `fuzz/diff_fuzz.py` (lines 219-223), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model claimed Unbalanced(255) is 'covered' and the harness 'covers Unbalanced(255)', but this confuses static list membership with dynamic execution; the default run aborts before index 11, so no coverage occurs.

## The issue

The record the prior analysis claimed that Unbalanced(255) is 'covered' and that the harness 'covers Unbalanced(255)', but in reality the default R1 differential run aborts at round 0 before reaching index 11 where Unbalanced(255) is scheduled, and executes zero differential comparisons.

## Does it matter

This is a measurable loss of security margin: the differential fuzzer is intended to compare implementations across tree shapes and depths, but the default run fails to execute any comparison due to a preventable abort at round 0. The spec permits depth-zero structures, and the harness does not guard against their rejection, creating a gap.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007312`
- **Misalignment ID:** `MIS-000089`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The model claimed Unbalanced(255) is 'covered' and the harness 'covers Unbalanced(255)', but this confuses static list membership with dynamic execution; the default run aborts before index 11, so no coverage occurs.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the record's 'covered'/'partly' conclusion to distinguish list membership from executed coverage. Balanced 11..64 remains unscheduled and inaccessible with a non-default cap through the oracle; additionally, the round-0 depth-zero assertion prevents all R1 differential comparisons, including the scheduled Unbalanced(255) case.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. diff_fuzz.py:219-223 schedules Unbalanced(255) at index 11 but round 0 uses index 0 (Unbalanced(0)). Line 231-232 calls Python shrincs_keygen and asserts success. PIN-R1-bip-impl impl/shrincs.py:1713-1719 returns Err(InvalidFxmssStructure()) for depth 0, causing AssertionError at round 0. The oracle (verify_oracle.rs:82,112) calls keygen/sign with default cap 10 (params.rs:15; keygen.rs:123-124; sign.rs:131-145), so balanced 11..64 unreachable. The record's claim that Unbalanced(255) is 'covered' confuses list membership with executed coverage; the default run aborts before index 11. | glm-5.3: Independently confirmed at PIN-R1-impl-yuvadm (fa5eb85) and PIN-R1-bip-impl (4a01ad5). The record's inventory is correct: diff_fuzz.py:219-223 lists unbalanced depths 0,1,2,7,8,9,16,63,64,65,128,255 (index 11 = Unbalanced(255)) plus balanced 0..5; verify_oracle.rs:82/112 call default keygen/sign with no cap field in the protocol; params.rs:15 sets DEFAULT_MAX_BALANCED_DEPTH=10; keygen.rs:123-141 and sign.rs:131-146 delegate to the _with_max_balanced_depth variants with that cap; keygen.rs:83-88 returns BalancedDepthLimit above it; reference_tests.rs:157-162 only asserts refusal at depths 11/64; grep shows _with_max_balanced_depth only under src/. The misalignment also reproduces: R1 impl/shrincs.py:1716-1717 returns Err(InvalidFxmssStructure) for depth 0 (either shape; FXMSS_SHAPE_UNBALANCED=0 at :153), diff_fuzz.py round 0 selects structures[0]=(UNBALANCED,0) and asserts Python keygen success at :231-232 before oracle.keygen at :235, so the default run aborts with AssertionError at round 0 (finally closes the oracle) and never reaches index 11; zero differential comparisons execute. This matches merged FND-006120, which the record itself cites in Related, so the record's conclusio

## Supporting evidence

At PIN-R1-impl-yuvadm fuzz/diff_fuzz.py:219-236, structures starts with Unbalanced(0) and places Unbalanced(255) at index 11. Round 0 evaluates Python shrincs_keygen and asserts the result is not an error before RustOracle.keygen. At PIN-R1-bip-impl impl/shrincs.py:1713-1719, depth zero returns InvalidFxmssStructure for either shape. Reproduce with the default R1 differential run: AssertionError occurs on round 0, finally closes the oracle, and no later list entry runs. Balanced evidence remains fuzz/diff_fuzz.py:219-223 (0..5 only), verify_oracle.rs:79-112 (default calls), keygen.rs:123-141/sign.rs:131-146 and params.rs:15 (cap 10).
