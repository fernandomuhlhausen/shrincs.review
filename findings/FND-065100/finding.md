---
id: FND-065100
type: finding
title: Joint ITSR reprogramming scaling law incorrectly states crossover at q=p instead of q≈mp/2
summary: The graveyard record's piecewise scaling law for the joint reprogramming term is mathematically incorrect. The crossover between read-back and pq-dominated regimes occurs at q≈mp/2, not q=p, leading to an understatement of multi-key degradation in the intermediate regime.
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
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  symbol: Theorem F.3 and its proof (pp. 120-121); Lemma F.1 (p. 117); Lemma C.3, Corollary C.1 and Remark C.4 (pp. 94-96)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1151-1174
  symbol: H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1151-L1174
links:
- type: about
  target: PIN-R1-sa
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-itsr
- type: about
  target: CON-qrom
- type: about
  target: CON-fors
- type: cites
  target: GRV-007090
finding_type: math
claim: The scaling law stated in GRV-007090 ('e=1 grows as m when q<p and as sqrt(m) when q>p; e=1/2 grows as m^2 and m') is false for its own joint model S_m = mpq + mp(mp-1)/2 + 1. The true crossover point is q ≈ mp/2, not q=p, leading to intermediate-regime growth exponents of m*sqrt(p/(2q)) for e=1 and m^2*p/(2q) for e=1/2.
targets:
- PIN-R1-sa
- PIN-R1-bip
- CON-itsr
- CON-qrom
- CON-fors
claimed_severity: medium
severity_argument: 'This is a medium-severity defect per policy/severity.yaml: it constitutes a measurable loss of security margin (an understatement of multi-key reprogramming degradation by ~4.5 bits at m=2^20) while the core property remains intact. The error is in a claimed mathematical scaling law directly relevant to parameter selection.'
assumptions:
- The joint model S_m = mpq + mp(mp-1)/2 + 1 derived from PIN-R1-sa Theorem F.3 is correct.
- The H_msg_sl binding per key prevents search term growth, as stated in GRV-007090.
evidence: 'Direct high-precision evaluation of the joint model S_m with p=2^40, m=2^20, q=2^50 (q>p but q<mp/2) yields e=1 growth exponent 0.725 and e=1/2 exponent 1.45, contradicting the claimed exponents of 0.5 and 1.0. The crossover condition is derived algebraically from S_m: the mpq term dominates when q > (mp-1)/2 ≈ mp/2.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-007090 via promoted misalignment MIS-000299. Overturns GRV-007090. No existing FND-* covers this specific scaling law error.
task: TASK-909469
lease: LSE-042924
misalignment_origin:
  misalignment_id: MIS-000299
  graveyard_id: GRV-007090
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 2301075
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-007090 falsely claimed the reprogramming term's scaling switched regimes at q=p. The model's own formula shows the switch occurs at q ≈ mp/2, making the stated piecewise law incorrect for the intermediate regime q ∈ (p, mp/2).
---

## What the text says

In `SHRINCS-Security-Analysis.pdf`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the reprogramming term's scaling switched regimes at q=p. The model's own formula shows the switch occurs at q ≈ mp/2, making the stated piecewise law incorrect for the intermediate.

## The issue

The scaling law stated in the prior analysis ('e=1 grows as m when q<p and as sqrt(m) when q>p; e=1/2 grows as m^2 and m') is false for its own joint model S_m = mpq + mp(mp-1)/2 + 1. The true crossover point is q ≈ mp/2, not q=p, leading to intermediate-regime growth exponents of m*sqrt(p/(2q)) for e=1 and m^2*p/(2q) for e=1/2.

## Does it matter

This is a medium-severity defect per policy/severity.yaml: it constitutes a measurable loss of security margin (an understatement of multi-key reprogramming degradation by ~4.5 bits at m=2^20) while the core property remains intact. The error is in a claimed mathematical scaling law directly relevant to parameter selection.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007090`
- **Misalignment ID:** `MIS-000299`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-007090 falsely claimed the reprogramming term's scaling switched regimes at q=p. The model's own formula shows the switch occurs at q ≈ mp/2, making the stated piecewise law incorrect for the intermediate regime q ∈ (p, mp/2).
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Keep the disjoint-domain search conclusion, but reject the claimed complete piecewise scaling. The joint e=1 reprogramming ratio is sqrt(S_m/S_1), and the e=1/2 ratio is S_m/S_1. For p << q << mp, the multi-key execution remains read-back-dominated while the one-key baseline is pq-dominated, producing e=1 growth approximately m sqrt(p/(2q)) and e=1/2 growth approximately m^2p/(2q), not the stated sqrt(m) and m regimes.

Independent confirmations: nemotron-3-ultra: The candidate's misalignment verdict is correct. GRV-007090 claims the reprogramming term switches regimes at q=p (2^40), but the actual crossover in S_m = mpq + mp(mp-1)/2 + 1 is at q ≈ mp/2 = 2^59. At p=2^40, m=2^20, q=2^50 (q>p but q<mp/2), direct evaluation gives e=1 growth exponent 0.725 (not 0.5) and e=1/2 exponent 1.45 (not 1.0). The record's table values at q=60,80 happen to be numerically correct because q ≥ mp there, but the stated piecewise rule (q<p vs q>p) is wrong. The search term analysis (exponent 0 per key, due to H_msg_sl binding pk_seed+sl_root at SHRINCS.md:1169-1172) is correct. The defect is real, in scope, and changes the scaling conclusion. | glm-5.3: Independently confirmed. Theorem F.3 (PIN-R1-sa, SHRINCS-Security-Analysis.pdf p.120) gives S=pq+p(p-1)/2+1 with 4sqrt(S/|K|) (e=1) and 32S/|K| (e=1/2), single-key; H_msg_sl (PIN-R1-bip SHRINCS.md L1169-1172, blob 1fb1f2a) binds R||pk_seed||sha256(R||pk_seed||sl_root||M) per key, so the record's no-growth search conclusion stands. Clean-room recompute: Gamma(2^40)=2^-130.237718, and all the record's printed table values and q* figures (63.62->62.79 per-key e=1 at m=2^20) reproduce. But the record's stated law (title, summary, answer, where_it_broke) 'e=1 grows m when q<p, sqrt(m) when q>p; e=1/2 grows m^2 and m' is false in its own joint model S_m=mpq+mp(mp-1)/2+1: the mpq/read-back crossover is q=(mp-1)/2, not q=p. At p=2^40, m=2^20, q=2^50 (q>p, q<mp/2=2^59) I get e=1 log2 ratio 14.501055 (exponent 0.725053) and e=1/2 29.002111 (exponent 1.450106), matching the reviewer's evidence to the last digit, versus 10.0/20.0 claimed. Intermediate-regime growth is m*sqrt(p/2q) and m^2*p/(2q), understating multi-key reprogramming degradation by ~4.5 bits at m=2^20. Defect real, in scope (TASK-023222 asks exactly this scaling), and it changes the record's stated answer; the reviewer rightly

## Supporting evidence

PIN-R1-sa/SHRINCS-Security-Analysis.pdf pp.120-121 states 4 sqrt(S/|K|) and 32S/|K| with S=pq+p(p-1)/2+1. Substitute total challenges P=mp, as GRV-007090 itself does. Let p=2^40, m=2^20, q=2^50. Then q>p, yet mp=2^60>2q, so S_m is read-back-dominated. Direct high-precision evaluation gives log2(repro_m/repro_1)=14.501055 for e=1 (divide by log2 m=20: 0.725053), and 29.002111 for e=1/2 (exponent 1.450106). The claimed q>p regimes instead require exponents 0.5 and 1.
