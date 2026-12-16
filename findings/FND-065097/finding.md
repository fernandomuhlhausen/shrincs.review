---
id: FND-065097
type: finding
title: Economic model for theft of public sweeps incorrectly omits confirmation probability and honest fee…
summary: The graveyard record's economic threshold for theft of a public sweep is mathematically incorrect, omitting the 1/p factor from confirmation probability and the miner's forgone honest fee comparison.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 18-41
  symbol: Abstract and Motivation
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L18-L41
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-abstract
- type: about
  target: IMP-net-explorer
- type: cites
  target: GRV-004841
finding_type: math
claim: The economic model in GRV-004841 incorrectly states theft is profitable for any V > F + c when t is short against T. The correct threshold from its own model E = exp(-t/T)*(V - F') - c > 0 is V > F' + c * exp(t/T). The record also fails to compare theft profit with the honest fee F the miner forgoes.
targets:
- PIN-R1-bip
- SPC-abstract
- IMP-net-explorer
claimed_severity: medium
severity_argument: This is a medium severity defect because it constitutes a measurable loss of security margin in the economic analysis. The incorrect threshold could mislead about the safety of public sweeps under quantum recovery, though the core cryptographic property remains intact.
assumptions:
- The attacker's key recovery time t and cost c are as modeled.
- The mempool replacement policy allows higher-fee conflicts without opt-in RBF.
- Miners are profit-maximizing.
evidence: GRV-004841's own model E = exp(-t/T)*(V - F') - c yields break-even at V > F' + c*exp(t/T), not V > F + c. Counterexample at t=T, V=F+2c gives negative profit. Censorship effect (exp(h*t/T)) is a 20x factor at t=60min, h=0.5, not 'small'. The record never derives the required comparison with forgone honest fee F.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004841 via promoted misalignment MIS-000284. Overturns GRV-004841. No existing FND covers this exact mathematical error in the economic model.
task: TASK-909449
lease: LSE-042647
misalignment_origin:
  misalignment_id: MIS-000284
  graveyard_id: GRV-004841
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 274053079
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model falsely claimed theft pays for any V > F + c once t is short against T, and that censorship only changes odds by a 'small factor'. Its own equations disprove both claims.
---

## What the text says

In `SHRINCS.md` (lines 18-41), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed theft pays for any V > F + c once t is short against T, and that censorship only changes odds by a 'small factor'. Its own.

## The issue

The economic model in the prior analysis incorrectly states theft is profitable for any V > F + c when t is short against T. The correct threshold from its own model E = exp(-t/T)*(V - F') - c > 0 is V > F' + c * exp(t/T). The record also fails to compare theft profit with the honest fee F the miner forgoes.

## Does it matter

This is a medium severity defect because it constitutes a measurable loss of security margin in the economic analysis. The incorrect threshold could mislead about the safety of public sweeps under quantum recovery, though the core cryptographic property remains intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004841`
- **Misalignment ID:** `MIS-000284`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed theft pays for any V > F + c once t is short against T, and that censorship only changes odds by a 'small factor'. Its own equations disprove both claims.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record's no-threshold/any-V-above-F-plus-c answer does not follow from its own model and does not answer the requested miner payoff comparison. Successful recovery has probability p, so cost recovery requires V>F'+c/p (or the corresponding expression with censorship); a pool must also compare this with the honest fees it forgoes. Preserve the valid observation that RBF permits theft without censorship and that no SHRINCS primitive is broken, but reject the stated economic threshold and censorship conclusion.

Independent confirmations: nemotron-3-ultra: First reviewer's verdict 'misalignment' is correct. GRV-004841.md:58-71 states theft expected profit = exp(-t/T)×(V-F')-c and claims this is positive for any V>F+c when t is not long against T. This is false: solving exp(-t/T)×(V-F')>c gives V>F'+c·exp(t/T). At t=T=10, V=F+2c yields profit = e⁻¹(2c)-c ≈ -0.264c < 0. GRV-004841.md:73-88 claims censorship changes odds by a 'small factor'; at t=60,T=10,h=0.5 the table shows p rising from 0.002 to 0.05, a 20.1x increase (exp(-3)/exp(-6)). The record also never derives the required comparison with forgone honest fee F per block. PIN-R1-net-node src/validation.cpp:491-504,830-841 confirms full RBF (allow_replacement=true, no SignalsOptInRBF check); doc/policy/mempool-replacements.md:9-44 lists omitted replacement conditions (absolute fee, incremental relay rate, cluster limit, feerate diagram). PIN-R1-bip SHRINCS.md:18-32 correctly confirms migration economics is outside the signature spec. The valid observations (RBF enables theft without censorship; no SHRINCS primitive broken) are preserved, but the economic threshold and censorship conclusion are wrong. | glm-5.3: Independently confirmed. The record's own model E=exp(-t/T)(V-F')-c (GRV-004841.md:67) breaks even at V*=F'+c*exp(t/T), not V>F+c as its summary (L5), where_it_broke (L40) and L69 claim. Counterexample reproduces: t=T, V=F+2c gives E=e^-1*2c-c=-0.264c<0. At t=60min the true threshold is F'+403c, so 'no high threshold' and 'theft pays once the value exceeds the fee plus recovery cost' are false when t is comparable to T. L86 ('does not create a value threshold') contradicts the model: censorship lowers V* by exp(h*t/T), 20.1x at t=60,h=0.5, matching the record's own table (L79-84: 0.002->0.05) - not a 'small factor' without threshold effect. TASK-029992.md:42-44 asks exactly for this threshold V vs

## Supporting evidence

TASK-029992.md:42-44; GRV-004841.md:58-71,73-88. Counterexample: T=t, F' approximately F, V=F+2c gives p=e^-1 and E=e^-1(2c)-c=-0.264c despite V>F+c. At t=60,T=10,h=.5, censorship raises e^-6 to e^-3, about 20.1x, and c/p changes accordingly. PIN-R1-net-node src/validation.cpp:491-504,830-841 and doc/policy/mempool-replacements.md:9-44 establish both full RBF and the omitted replacement conditions. PIN-R1-bip SHRINCS.md:18-32 confirms migration economics is outside the signature specification.
