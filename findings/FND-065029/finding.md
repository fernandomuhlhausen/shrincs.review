---
id: FND-065029
type: finding
title: Gap-based recovery rule can cause WOTS+ leaf reuse by lowering counters
summary: The gap recovery rule proposed in GRV-006735 is unsafe. It can cause a key's counter to decrease after a later recovery, leading to reuse of a WOTS+ leaf, violating the SHRINCS spec's strict monotonicity and one-time-use requirements.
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
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 49-71
  symbol: Offloading
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L49-L71
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-docs-state-md
- type: about
  target: CON-bitcoin-state-reuse
- type: cites
  target: GRV-006735
finding_type: sec
claim: The gap recovery rule (add v-u to every counter in an older authentic table C_u, then re-issue) can, through a sequence of signing, state loss, and recovery operations, cause a key's counter to be lowered, leading to the reuse of a WOTS+ leaf, which violates SHRINCS.md:2978-2998 (counters must never decrement, leaves must never be reused).
targets:
- PIN-R1-bip
- SPC-docs-state-md
- CON-bitcoin-state-reuse
claimed_severity: high
severity_argument: This directly breaks a core security property (one-time use of WOTS+ leaves) under conditions permitted by the spec's state management model. The gap rule was proposed as a safe alternative to a strict rule, but its defect allows a forgery route.
assumptions:
- The host can lose state updates.
- The host can present older authentic tables for recovery.
- The device follows the proposed gap recovery rule.
evidence: A concrete 6-step counterexample demonstrates leaf reuse. Starting from C0=(0,0,0), a sequence of signing, state loss, and recoveries using the gap rule results in a key's counter decreasing from 3 to 2, causing the reuse of leaf 2. This violates the pinned SHRINCS.md requirements.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-006735 via promoted misalignment MIS-000346. Overturns GRV-006735, which falsely claimed the gap rule was safe. No existing FND covers this specific defect in the proposed recovery rule.
task: TASK-909556
lease: LSE-043389
misalignment_origin:
  misalignment_id: MIS-000346
  graveyard_id: GRV-006735
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 268575095
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-006735 claimed that adding the version gap (v-u) to every counter in an older table ensures safety because 'between version u and v, no key's counter rose by more than v-u'. This invariant is false because a recovery step itself increments the device version by 1 while raising ALL counters by the gap (>=2), allowing a later recovery to lower a counter.
---

## What the text says

In `docs/state.md` (lines 49-71), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed that adding the version gap (v-u) to every counter in an older table ensures safety because 'between version u and v, no key's counter rose by more than.

## The issue

The gap recovery rule (add v-u to every counter in an older authentic table C_u, then re-issue) can, through a sequence of signing, state loss, and recovery operations, cause a key's counter to be lowered, leading to the reuse of a WOTS+ leaf, which violates SHRINCS.md:2978-2998 (counters must never decrement, leaves must never be reused).

## Does it matter

This directly breaks a core security property (one-time use of WOTS+ leaves) under conditions permitted by the spec's state management model. The gap rule was proposed as a safe alternative to a strict rule, but its defect allows a forgery route.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006735`
- **Misalignment ID:** `MIS-000346`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** GRV-006735 claimed that adding the version gap (v-u) to every counter in an older table ensures safety because 'between version u and v, no key's counter rose by more than v-u'. This invariant is false because a recovery step itself increments the device version by 1 while raising ALL counters by the gap (>=2), allowing a later recovery to lower a counter.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's claim that the gap rule avoids leaf reuse is wrong: a recovery can inflate counters, and a later recovery from an older authentic table can lower them again onto a leaf already used. That violates the counter monotonicity/no-reuse requirements in SHRINCS.md:2978-2998. The strict offloading rule still safely falls back to stateless signing, but the proposed gap rule is not a safe alternative. A recovery design needs a per-key high-water mark or another mechanism that never moves a possibly used counter backwards.

Independent confirmations: nemotron-3-ultra: The first reviewer's counterexample is correct. The gap rule (GRV-006735.md:58,66) claims safety because 'between version u and v, no key's counter rose by more than v-u', but a recovery step raises ALL counters by the gap, so a later recovery from an older table can lower a counter that a lost signature already raised. Simulation confirms: C0=(0,0,0)→sign k0 lose C1→sign k0 save C2=(2,0,0)→recover C0+2→C3=(2,2,2)→sign k1 lose C4=(2,3,2)→recover C2+2→C5=(4,2,2) lowers k1 from 3 to 2→next k1 sign reuses leaf 2. This violates SHRINCS.md:2981 (counter 'must never decrement'), :2995 (counters modified only by specified updates), :2998 (unavailable state → stateless only). The model's 5-step bound (GRV-006735.md:74-78,92) missed the 6th-step reuse. The strict rule (state.md:59-72,158-159) remains safe per spec. | kimi-k3.1-pro: GRV-006735.md:58,66 asserts general safety from the claim that no key counter rises by more than v-u, but a recovery itself adds a whole gap to every key. Independent replay, saving C1 so no sign-after-loss assumption is needed: sign k0 twice, yielding C2=(2,0,0); recover C0 at current v2, yielding C3=(2,2,2); sign k1 at leaf 2 and lose C4; recover authentic C2 at v4, yielding C5=(4,2,2); the next k1 signature reuses leaf 2. Charging the newly issued v+1 instead yields C3=(3,3,3), C5=(5,3,3), and repeats leaf 3. These six legal events use only signing, loss and old authentic-table recovery from the record's model (GRV-006735.md:21,62,72), beyond its five-step enumeration. At PIN-R1-bip commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:2978-2982,2995 forbids leaf reuse and counter decreases; k1's live counter fell from 3 to 2 before the repeat. The strict behavior is supported by docs/state.md:71-72,158-159 and SHRINCS.md:2998, but that preserves only the stateless

## Supporting evidence

GRV-006735.md:58,66 states the faulty rule and proof. Reproduce with counters (k0,k1,k2), initially C0=(0,0,0), using the record's add-(v-u)-then-reissue rule: (1) sign k0, lose C1: k0 uses leaf 0, C1=(1,0,0); (2) sign k0, save C2: k0 uses leaf 1, C2=(2,0,0); (3) at current v=2 recover C0, add 2, issue C3=(2,2,2); (4) sign k1, lose C4: k1 uses leaf 2, C4=(2,3,2); (5) at v=4 recover saved C2, add 2, issue C5=(4,2,2); (6) sign k1: counter 2 selects leaf 2 a second time. Pinned requirements: PIN-R1-bip/SHRINCS.md:2978-2998 (reuse breaks security; counters never decrement and change only by specified updates); PIN-R1-bip/docs/state.md:59-72,158-159 (commitment update and stop on disagreement). If the gap is instead computed against the newly issued version, the same first four events give C3=(3,3,3), C5=(5,3,3), and step 6 reuses k1 leaf 3.
