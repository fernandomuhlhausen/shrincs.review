---
id: FND-065091
type: finding
title: Asymptotic claim 'no Omega(R/sqrt(|X_1|)) attack when q << R' is false
summary: The graveyard record's universal asymptotic claim is contradicted by a classical birthday distinguisher (Remark 9) achieving constant advantage at R = sqrt(|X_1|) with q=1 << R.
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
baseline: R3
pins:
- pin: PIN-R3-sa
  path: Reprogramming-Techniques.pdf
  blob: ad88d36154817c849d0ae743a2d385d230e7ab62012cb788a8b7592ffca7fff0
  symbol: Definition 5, Lemma 5, Remark 9
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/Reprogramming-Techniques.pdf
links:
- type: about
  target: SPC-sa-reprogramming
- type: about
  target: PIN-R3-sa
- type: cites
  target: GRV-023198
finding_type: math
claim: The statement 'no quantum adversary can achieve Omega(R/sqrt(|X_1|)) advantage when q << R' (GRV-023198) is false; a counterexample exists with R = sqrt(|X_1|), q=1, achieving advantage ~0.393.
targets:
- SPC-sa-reprogramming
- PIN-R3-sa
claimed_severity: medium
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it is a measurable loss of claimed security margin (the asymptotic bound is wrong) while the core property (unforgeability) remains intact under the SHRINCS parameters.'
assumptions:
- The definitions and formulas in Reprogramming-Techniques.pdf (PIN-R3-sa) are correct.
- The counterexample uses the classical birthday distinguisher described in Remark 9.
evidence: Using Remark 9's distinguisher with N=|X_1|=k^2, R=k, |Y|=N^2, q=1, the advantage gap is P(|Y|,R)(1-P(N,R)) -> 1-e^(-1/2) ≈ 0.393, which is Ω(R/√N) since R/√N=1.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-023198 via promoted misalignment MIS-000253. Overturns GRV-023198. No existing FND covers this specific asymptotic falsity.
task: TASK-909335
lease: LSE-041683
misalignment_origin:
  misalignment_id: MIS-000253
  graveyard_id: GRV-023198
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61064299
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-023198) claimed a universal asymptotic result ('no Omega(R/sqrt(|X_1|)) attack when q << R') without the necessary hypothesis that R/sqrt(|X_1|) -> 0.
---

## What the text says

In `Reprogramming-Techniques.pdf`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) claimed a universal asymptotic result ('no Omega(R/sqrt(|X_1|)) attack when q << R') without the necessary hypothesis that R/sqrt(|X_1|) -> 0.

## The issue

The statement 'no quantum adversary can achieve Omega(R/sqrt(|X_1|)) advantage when q << R' (the prior analysis) is false; a counterexample exists with R = sqrt(|X_1|), q=1, achieving advantage ~0.393.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it is a measurable loss of claimed security margin (the asymptotic bound is wrong) while the core property (unforgeability) remains intact under the SHRINCS parameters.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023198`
- **Misalignment ID:** `MIS-000253`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model (GRV-023198) claimed a universal asymptotic result ('no Omega(R/sqrt(|X_1|)) attack when q << R') without the necessary hypothesis that R/sqrt(|X_1|) -> 0.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The hybrid separation does not imply the stated universal attack-nonexistence result. The correct conclusion needs R/sqrt(|X_1|)->0 (or an equivalent small-advantage regime). At R=Theta(sqrt |X_1|), the classical birthday distinguisher in Remark 9 has constant advantage while q<<R, so it is Omega(R/sqrt |X_1|). Lemma 5 itself is not shown unsound; the false statement is the record's stronger asymptotic answer.

Independent confirmations: nemotron-3-ultra: The first reviewer's counterexample is mathematically sound and correctly refutes the graveyard record's asymptotic claim. Remark 9 (PIN-R3-sa, p.27, stream 26) explicitly describes a birthday distinguisher: 'The idea is a birthday distinguisher. Calls can cover it only if its charge is of order R^2. Calls on one input return the values of O... let A make R calls with s=1, t=R, and q=0.' The reviewer extends this to q=1 with N=|X_1|=k^2, R=k, |Y|=N^2, showing the Repro_0-Repro_1 gap is P(|Y|,R)(1-P(N,R)) → 1-e^(-1/2) ≈ 0.393 while R/√N=1. This is an Ω(R/√N) attack with q=1=o(R), directly contradicting the record's claim that 'no quantum adversary can achieve Omega(R/sqrt(|X_1|)) when q << R'. The SHRINCS numerical bound (2^-49 at q=0, R=2^40, |X_1|=2^128) is correct but doesn't salvage the false asymptotic statement. Definition 5 (p.20, stream 19) and Remark 9 (pp.27-28, stream 26) support the reviewer's argument. The verdict 'misalignment' is correct: the record's conclusion overstates what Lemma 5/Remark 9 imply. | glm-5.3: Verified against the pinned PDF (Reprogramming-Techniques.pdf, SHA-256 ad88d36..., commit 1507370c, matching PIN-R3-sa/PIN-R1-sa). Remark 9 (pp.27-28) gives, for the adversary making R calls on one x_2 with no query, outputting 1 iff two returned values collide: Pr1=1-P(|Y|,R), Pr0=1-P(|X1|,R)P(|Y|,R), P(N,R)=prod_{i<R}(1-i/N); gap=P(|Y|,R)(1-P(|X1|,R)). Clean-room numerics (exact fractions) at N=k^2, R=k, |Y|=k^4: gap -> 1-e^-1/2 = 0.3935 (0.39342 at k=4096), with q=0 or one dummy query (q=1>0 as ASK-004303 posits), so q<<R and R/sqrt(N)=1: advantage is Theta(R/sqrt|X1|). This refutes GRV-023198.md lines 51 and 72 ('no quantum adversary can achieve Omega(R/sqrt(|X_1|)) advantage when q << R') and the title's 'no Omega(R/sqrt(|X_1|)) attack exists'. The record's own Hop-1 term R(R-1)/(2|X1|) equals Theta(R^2/|X1|)=Theta(R/sqrt|X1|) at R=Theta(sqrt|X1|), so its bound cannot rule the att

## Supporting evidence

PIN-R3-sa, Reprogramming-Techniques.pdf at commit 1507370cb408d53e527c4411de88079adf7f2972, Definition 5 (p.20) and Remark 9 (pp.27-28). Let N=k^2, R=k, |Y|=N^2 and |X_2|>=R. Issue one dummy ordinary query at a second input never used again, then R Reprogram calls at one fixed x_2, and accept iff two returned values collide. Remark 9 defines P(N,R)=prod_{i<R}(1-i/N), and gives Pr_1=1-P(|Y|,R), Pr_0=1-P(N,R)P(|Y|,R). Hence the gap is P(|Y|,R)(1-P(N,R))->1-e^(-1/2)=0.393469..., while q=1=o(R) and R/sqrt N=1. This directly witnesses the forbidden Omega behavior.
