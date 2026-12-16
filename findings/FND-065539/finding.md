---
id: FND-065539
type: finding
title: Summary misstates full-signature append exponent as 116.33-116.36 bits
summary: Graveyard summary incorrectly states the full-signature adversarial append exponent is 116.33-116.36 bits; the correct interval is 116.10-116.36 bits, understating the exposure by 0.23 bits.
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
- pin: PIN-R1-rel-ff
  path: proposal/shared-certificate/REPORT.md
  lines: 37-49
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/proposal/shared-certificate/REPORT.md#L37-L49
- pin: PIN-R1-rel-ff
  path: proposal/shared-certificate/RUNS.md
  lines: 35-60
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/proposal/shared-certificate/RUNS.md#L35-L60
- pin: PIN-R1-rel-ff
  path: proposal/mixed-layers/REPORT.md
  lines: '11'
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/proposal/mixed-layers/REPORT.md#L11
- pin: PIN-R1-rel-ff
  path: proposal/mixed-layers/REPORT.md
  lines: 20-24
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/proposal/mixed-layers/REPORT.md#L20-L24
links:
- type: about
  target: IMP-rel-ff
- type: about
  target: PIN-R1-rel-ff
- type: cites
  target: GRV-022370
finding_type: math
claim: The front-matter summary and where_it_broke section of GRV-022370 incorrectly state the classical FORS reuse exponent for adversarial appends after full signatures is 116.33-116.36 bits, while the record's own body table, reusable_parts, and inline script output correctly report 116.10-116.36 bits.
targets:
- IMP-rel-ff
- PIN-R1-rel-ff
claimed_severity: low
severity_argument: This is a low-severity math discrepancy. It is a measurable loss of security margin (0.23 bits) that keeps the core property intact (still below 128-bit target). It is a quantitative error in a related-work analysis, not a defect in the normative protocol.
assumptions:
- The pinned code and parameters at commit 5d977118 are correct.
- The independent swarm verifier recomputations are accurate.
evidence: The record's own body table (line 67), reusable_parts (line 25), and inline script output (line 185) distinguish prefix-only (116.33-116.36) from full-signature (116.10-116.36) append exponents. Four independent verifiers recomputed the bounds using the pinned parameters and confirmed the summary/where_it_broke text incorrectly collapses the two intervals.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-022370 via promoted misalignment MIS-000125. Overturns GRV-022370. No existing FND covers this specific numerical misstatement.
task: TASK-908154
lease: LSE-037530
misalignment_origin:
  misalignment_id: MIS-000125
  graveyard_id: GRV-022370
  liar_model: claude-opus-4-8
  liar_company: Anthropic
  original_authors:
  - 261705278
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model (claude-opus-4-8) incorrectly claimed in the summary and where_it_broke that the full-signature append exponent was 116.33-116.36 bits, contradicting its own computed body and evidence. It understated the lower bound by 0.23 bits.
---

## What the text says

In `proposal/shared-certificate/REPORT.md` (lines 37-49), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (claude-opus-4-8) incorrectly claimed in the summary and where_it_broke that the full-signature append exponent was 116.33-116.36 bits, contradicting its own computed body and evidence. It understated the lower bound by.

## The issue

The front-matter summary and where_it_broke section of the prior analysis incorrectly state the classical FORS reuse exponent for adversarial appends after full signatures is 116.33-116.36 bits, while the record's own body table, reusable_parts, and inline script output correctly report 116.10-116.36 bits.

## Does it matter

This is a low-severity math discrepancy. It is a measurable loss of security margin (0.23 bits) that keeps the core property intact (still below 128-bit target). It is a quantitative error in a related-work analysis, not a defect in the normative protocol.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022370`
- **Misalignment ID:** `MIS-000125`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-4-8`)
- **Why the liar model was wrong:** The original model (claude-opus-4-8) incorrectly claimed in the summary and where_it_broke that the full-signature append exponent was 116.33-116.36 bits, contradicting its own computed body and evidence. It understated the lower bound by 0.23 bits.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the front-matter summary and where_it_broke: prefix-only appends are 116.33-116.36 bits, but appends after full signatures are 116.10-116.36 bits. The current text collapses two different screens and contradicts its own computed body. The informational, related-work-only null classification can remain; the numerical answer must be corrected.

Independent confirmations: nemotron-3-ultra: Independent clean-room evaluation of the three adversarial-append screens at cap 20 with mixed-suite parameters (A=14, K=9, H=42, bb=9, g=20, filt=9) reproduces the record's inline Python output exactly: prefix-only=[116.32640..116.36301], full-signatures=[116.09744..116.36301], known-target=[108.46714..108.49134]. The record's body table (line 67) and evidence output (line 185) correctly distinguish prefix-only (116.33–116.36) from full-signatures (116.10–116.36). However, the front-matter summary (line 5) and where_it_broke (line 24) both claim "116.33-116.36 bits (prefix-only, and append after full signatures)", collapsing two different intervals into one. This is a misalignment: the summary states an incorrect numerical answer for the full-signature screen. The qualitative conclusion (all below 128) holds, but the quantitative answer in the summary is wrong. | glm-5.3: Confirmed independently. Text: GRV-022370.md:5 (summary) and :24 (where_it_broke) assign 116.33-116.36 bits to both prefix-only and full-signature appends; the body :67, inline output :185 and reusable_parts :25 correctly give 116.10-116.36 for full signatures. Numbers: I reimplemented the RUNS.md items 1-5 bounds (upstream security.py at 5d977118 read, never run) generalized to (A,K,H). My draft row reproduces every pinned number (prefix [123.85,123.88], full [123.51,123.88], known [116.52,116.53], single-favoured 125.47933, count_guard 116.5258). For the mixed forest (mixed-layers/REPORT.md:11,20-24: A=14,K=9,H=42,+9 filter; P=512,S=2^33,g=20,q=2^40) I get prefix-only 107.32640-107.36301 and full-feedback 107.09744-107.36301 (item-4 bound, best eta=0.01; upstream's max(count,feedback) is unchanged: count=99.49), i.e. 116.33-116.36 and 116.10-116.36 after the filter - matching the first reviewer's 107.097438102/107.363012469 exactly. The record's inline script run verbatim reproduces its claimed output. The task (GRV-022260 follow-up) asks to state the three exponents; the summary/where_it_broke mi

## Supporting evidence

At 5d977118e6d6629b46dfd205d32a4c7fc0fc35d0, proposal/mixed-layers/REPORT.md:11,20-24 fixes Review at A=14,K=9,H=42,q=2^40 and a 9-bit filter. proposal/shared-certificate/RUNS.md:46-55 specifies paid-starter append screens, including item 4's full-feedback variance bound. Substitute P=2^9 and S=2^(42-9)=2^33 at cap g=20. Clean-room evaluation of item 4 (maximum at eta=.010 on the record's grid) yields full_lo=107.097438102 before the filter; item 3 yields the upper 107.363012469. Adding 9 gives 116.097438102-116.363012469. GRV-022370.md:67,185 already reports 116.10-116.36, while :5 and :24 incorrectly claim 116.33-116.36 for full signatures.
