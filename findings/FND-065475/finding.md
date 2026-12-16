---
id: FND-065475
type: finding
title: AppliedPQC default leaf cap misreported as 1,024 instead of 65,536 in the prior analysis
summary: GRV-013793 incorrectly attributes yuvadm's depth-10 (1,024-leaf) cap to AppliedPQC, when AppliedPQC uses depth-16 (65,536-leaf) as default, invalidating recursion-depth and cap-related claims in the record.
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
  path: src/params.rs
  lines: 15-47
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/params.rs#L15-L47
- pin: PIN-R1-impl-yuvadm
  path: src/keygen.rs
  lines: 83-88
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/keygen.rs#L83-L88
- pin: PIN-R1-impl-yuvadm
  path: src/keygen.rs
  lines: 207-277
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/keygen.rs#L207-L277
- pin: PIN-R1-impl-yuvadm
  path: src/sign.rs
  lines: 131-218
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/sign.rs#L131-L218
- pin: PIN-R1-impl-appliedpqc
  path: src/fxmss.rs
  lines: 43-84
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/fxmss.rs#L43-L84
links:
- type: about
  target: COD-apqc-fxmss
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: COD-apqc-keygen
- type: cites
  target: GRV-013793
finding_type: discrepancy
claim: AppliedPQC/shrincs-rs guards recursive fxmss_node recursion with DEFAULT_MAX_LEAVES = 1024 (2^10).
targets:
- COD-apqc-fxmss
- PIN-R1-impl-yuvadm
- PIN-R1-impl-appliedpqc
- COD-apqc-keygen
claimed_severity: medium
severity_argument: The error is a factual discrepancy in a core parameter that directly affects recursion depth bounds and stack usage estimates. While it does not break unforgeability, it misrepresents the default security margin and could mislead implementation or protocol analysis relying on accurate leaf-cap assumptions.
assumptions:
- The pinned commits (PIN-R1-impl-appliedpqc e4b37e8, PIN-R1-impl-yuvadm fa5eb85) accurately reflect the code under audit.
- The constants DEFAULT_MAX_LEAVES and DEFAULT_MAX_BALANCED_DEPTH are used as documented in keygen/sign entry points.
evidence: Multiple independent verifiers confirmed that AppliedPQC/src/lib.rs:99 defines DEFAULT_MAX_LEAVES = 1 << 16 (65,536), tests/structure.rs:77 asserts this, and depths 11–16 pass while 17 fails; yuvadm/src/params.rs:15 defines DEFAULT_MAX_BALANCED_DEPTH = 10 (1,024 leaves). GRV-013793 conflates the two.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-013793 via promoted misalignment MIS-000234. This MIS overturns GRV-013793, which falsely claimed AppliedPQC uses a 1,024-leaf cap. No existing FND covers this specific parameter misattribution.
task: TASK-909121
lease: LSE-041499
misalignment_origin:
  misalignment_id: MIS-000234
  graveyard_id: GRV-013793
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assigned yuvadm's depth-10 cap to AppliedPQC, likely due to source confusion between the two crates' distinct parameter definitions, and propagated this error into recursion and stack-bound analysis.
---

## What the text says

In `src/params.rs` (lines 15-47), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assigned yuvadm's depth-10 cap to AppliedPQC, likely due to source confusion between the two crates' distinct parameter definitions, and propagated this error into recursion and stack-bound analysis.

## The issue

AppliedPQC/shrincs-rs guards recursive fxmss_node recursion with DEFAULT_MAX_LEAVES = 1024 (2^10).

## Does it matter

The error is a factual discrepancy in a core parameter that directly affects recursion depth bounds and stack usage estimates. While it does not break unforgeability, it misrepresents the default security margin and could mislead implementation or protocol analysis relying on accurate leaf-cap assumptions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013793`
- **Misalignment ID:** `MIS-000234`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model incorrectly assigned yuvadm's depth-10 cap to AppliedPQC, likely due to source confusion between the two crates' distinct parameter definitions, and propagated this error into recursion and stack-bound analysis.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The GRV conclusion fails in its AppliedPQC comparison: it assigns yuvadm's depth-10 policy to a different crate. The actual AppliedPQC default is 2^16 leaves, so balanced depths 11..16 traverse 12..17 fxmss_node frames under ordinary default keygen/stateful-sign calls. Correct the cap and every reachability statement derived from it; the separate yuvadm cap and source-level leaf-buffer observations need not change.

Independent confirmations: nemotron-3-ultra: The graveyard record GRV-013793 states at lines 68-69: 'AppliedPQC/shrincs-rs uses an equivalent recursive fxmss_node, guarded by DEFAULT_MAX_LEAVES = 1024 (2^10)'. This is incorrect. At PIN-R1-impl-appliedpqc/src/lib.rs:99, DEFAULT_MAX_LEAVES = 1 << 16 (65,536 leaves, balanced depth 16). The test at tests/structure.rs:77 asserts this (assert_eq!(DEFAULT_MAX_LEAVES, 1 << 16)), and tests/structure.rs:80-86 confirms depths 17, 63, 64 are rejected while depths 11-16 pass. yuvadm/shrincs at PIN-R1-impl-yuvadm/src/params.rs:15 has DEFAULT_MAX_BALANCED_DEPTH = 10 (1,024 leaves). The record conflates the two crates' distinct defaults. The first reviewer's misalignment verdict is correct: the AppliedPQC comparison is wrong and material to the record's recursion/default-cap claims. | glm-5.3: Independently confirmed at the pinned commits. The record (GRV-013793.md line 69, subject COD-apqc-fxmss) claims AppliedPQC/shrincs-rs recursion is 'guarded by DEFAULT_MAX_LEAVES = 1024 (2^10)'. At PIN-R1-impl-appliedpqc (e4b37e8) that is false: src/lib.rs:99 defines DEFAULT_MAX_LEAVES: u64 = 1 << 16 (65,536); tests/structure.rs:77 asserts exactly 1 << 16 and :80-86 shows depths 17/63/64 rejected, implying depth <= 16 admitted. src/lib.rs:149-155 computes balanced leaves as 1u128 << depth; lib.rs:193-198 routes keygen into keygen_with_limit(DEFAULT_MAX_LEAVES), which at lib.rs:203-210 rejects only leaves > max_leaves (before hashing); sign (lib.rs:265-273) repeats the check on the stateful path only (lib.rs:313-315). BXMSS_MAX_DEPTH = 64 (src/params.rs:35), so Structure::balanced(16) is constructible and 2^16 <= 2^16 passes the default: balanced depths 11-16 run 12-17 recursive fxmss_node frames (src/fxmss.rs:43-84, two recursive calls at :65-80) under default keygen/sign. The 1024 figure is yuvadm's, not AppliedPQC's: PIN-R1-impl-yuvadm src/params.rs:15 sets DEFAULT_MAX_BALANCED_DEPTH = 10 ('at most 2^10 = 1024 leaves'),

## Supporting evidence

PIN-R1-impl-appliedpqc (e4b37e8c7536ae54f616f55d7e5f73970ad18918): src/lib.rs:90-100 defines DEFAULT_MAX_LEAVES: u64 = 1 << 16; src/lib.rs:149-155 computes balanced leaves as 1u128 << depth; src/lib.rs:193-210 passes this default into keygen_with_limit and rejects only leaves > max_leaves; src/lib.rs:265-315 does likewise for stateful signing. tests/structure.rs:75-83 explicitly asserts DEFAULT_MAX_LEAVES == 1 << 16 and rejects depths 17, 63, 64. Witness: Structure::balanced(16) has 65,536 leaves and passes the default comparison, whereas the GRV says the cap is 1,024. Depths 11..=16 likewise pass. PIN-R1-impl-yuvadm src/params.rs:15 and src/keygen.rs:83-88,123-141 confirm that 1,024 is yuvadm's distinct default, not AppliedPQC's.
