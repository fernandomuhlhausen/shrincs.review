---
id: FND-065204
type: finding
title: Parameter change breaks FORS count reconciliation proof due to hardcoded constants
summary: Changing slh_fors_count in params.v makes the proof that equates the parameter-derived hop count with the hardcoded slh_fors_secret_count fail, contradicting the graveyard claim that only unused q7 becomes stale.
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
baseline: R4
pins:
- pin: PIN-R4-libshrincs-full
  path: proof/README.md
  blob: f41c533359aefb4d3be8c263e4f74f9303c15daf
links:
- type: about
  target: COD-libshrincs-full-slh-fors
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-032781
finding_type: discrepancy
claim: The equality proof slh_fors_secret_count_eq (which bridges parameter-derived hop_p and hardcoded slh_fors_secret_count) fails when slh_fors_count is changed from 10, because slh_fors_secret_count hardcodes 10 and 13 independently of params.v.
targets:
- COD-libshrincs-full-slh-fors
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: This is a spec/implementation discrepancy where parameter changes break a core reconciliation proof, potentially causing independent implementations to disagree on validity if they follow different parts of the codebase. It meets medium severity per policy/severity.yaml as a discrepancy that can plausibly make implementations disagree.
assumptions:
- The pinned code at 8d3798fe is correct.
- The Coq proof environment compiles as is.
evidence: schemes.v:668 hardcodes slh_fors_secret_count := 2^45 * 10 * 2^13. sim_data.v:46-54 proves slh_fors_secret_count = slh_fors_instance_count * slh_fors_span via slh_fors_pow_gen which hardcodes 10 and 13. Changing params.v:20 slh_fors_count from 10 to 11 makes this equality false, breaking the bridge proof.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-032781 via promoted misalignment MIS-000962. Overturns GRV-032781 which falsely claimed parameter changes would update all used bounds and leave only unused q7 stale.
task: TASK-911154
lease: LSE-058430
misalignment_origin:
  misalignment_id: MIS-000962
  graveyard_id: GRV-032781
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed changing slh_fors_count/slh_fors_height would update every theorem-facing bound and leave only q7 stale. This is false because slh_fors_secret_count is hardcoded with literals 10 and 13 and used in live bound terms, and the reconciliation proof depends on those exact literals.
---

## What the text says

In `proof/README.md`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed changing slh_fors_count/slh_fors_height would update every theorem-facing bound and leave only q7 stale. This is false because slh_fors_secret_count is hardcoded with literals 10 and 13 and used in live bound terms.

## The issue

The equality proof slh_fors_secret_count_eq (which bridges parameter-derived hop_p and hardcoded slh_fors_secret_count) fails when slh_fors_count is changed from 10, because slh_fors_secret_count hardcodes 10 and 13 independently of params.v.

## Does it matter

This is a spec/implementation discrepancy where parameter changes break a core reconciliation proof, potentially causing independent implementations to disagree on validity if they follow different parts of the codebase. It meets medium severity per policy/severity.yaml as a discrepancy that can plausibly make implementations disagree.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-032781`
- **Misalignment ID:** `MIS-000962`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed changing slh_fors_count/slh_fors_height would update every theorem-facing bound and leave only q7 stale. This is false because slh_fors_secret_count is hardcoded with literals 10 and 13 and used in live bound terms, and the reconciliation proof depends on those exact literals.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the null result: fors_leaf.q7 itself is unused and cannot affect the current proof, but the answer's claim that all theorem-facing budgets track slh_fors_count/slh_fors_height is wrong. The live public slh_fors_secret_count separately hardcodes 10 and 13 and is reconciled with the parameterized hop by a proof; parameter edits therefore stale both that public count and q7 (and make the reconciliation fail), rather than updating every used bound.

Independent confirmations: nemotron-3-ultra: The graveyard record claims changing slh_fors_count/slh_fors_height in params.v would update all used bounds and leave only q7 stale. This is false. At PIN-R4-libshrincs-full 8d3798fe: proof/schemes.v:668 hardcodes slh_fors_secret_count := 2^45 * 10 * 2^13; proof/theorem.v:207,247,257,259 and proof/audit/statement.v:145,185,195,197 consume it in four live bound terms. proof/internal/ssprove/slh/fors/sim_data.v:41-54 proves slh_fors_secret_count = slh_fors_instance_count * slh_fors_span via slh_fors_pow_gen which hardcodes 10 and 13 (line 42: expn 2 45 * 10 * c; line 51: c = expn 2 13). proof/internal/ssprove/shrincs/theorem.v:147-148 uses this equality for slh_fors_leaf_hop_p. Changing params.v:20 (slh_fors_count 10→11) makes hop_p = 2^45 * 11 * 2^13 while slh_fors_secret_count stays 2^45 * 10 * 2^13; the bridge proof slh_fors_secret_count_eq fails because slh_fors_pow_gen's hardcoded 10 no longer matches. Thus parameter edits stale both q7 (unused) and the live public slh_fors_secret_count (used), and break the reconciliation proof — directly refuting the record's 'only q7' claim. | glm-5.3: Confirmed at PIN-R4-libshrincs-full 8d3798fe (blobs match pin record). Record's narrow claim holds: leaf.v:31,51-55 q7/q7_target_count_bound are unreferenced outside leaf.v (grep: only comments naming the hop 'q7'); guards.v:3756-3758 checks the G_fors_leaf sampler. Hop cap is parameter-derived: leaf_hop.v:44 slh_fors_span := slh_fors_count * 2^slh_fors_height; :387-390 hop_p := slh_fors_instance_count * slh_fors_span; params.v:19-20. But the record's claim that a params change leaves ONLY q7 stale is false: schemes.v:668 slh_fors_secret_count := 2^45*10*2^13 hardcodes 10/13 independently of params.v and feeds live bound terms of shrincs_full_correct_and_secure at theorem.v:207,246-248,256-260 (plus raw literal 2^46*10*2*2^13 at theorem.v:250). The cap is tied to it only by pro

## Supporting evidence

At PIN-R4-libshrincs-full 8d3798fe: proof/internal/ssprove/slh/params.v:19-20 defines height/count; proof/internal/ssprove/slh/fors/leaf_hop.v:44 and :387-390 derives slh_fors_span and hop_p from them; proof/schemes.v:668 separately hardcodes slh_fors_secret_count; proof/theorem.v:246-248 and :256-260 consumes it; proof/internal/ssprove/shrincs/theorem.v:147-148 and proof/internal/ssprove/slh/fors/sim_data.v:46-54 equate the two counts. Witness: change only slh_fors_count at params.v:20 from 10 to 11. hop_p then contains 11*2^13 leaves per instance, while the three public terms retain 10*2^13; slh_fors_leaf_hop_p no longer holds by the shown proof.
