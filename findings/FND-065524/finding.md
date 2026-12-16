---
id: FND-065524
type: finding
title: Builder::cpa_ripple gate count rule fails for CSA-shifted additions, overcounts by 1 AND per 32-bit word
summary: The graveyard record's unqualified rule 'a non-exact n-bit add uses n-1 AND gates' is incorrect for CSA-shifted additions used in SHA-256 sums. Due to zero-initialized c[0] and folding, the shifted path yields n-2 ANDs (30 for n=32), not n-1.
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
- pin: PIN-R1-impl-mpc
  path: ff4/src/circuit/builder.rs
  lines: 145-163
  symbol: cpa_ripple
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/circuit/builder.rs#L145-L163
links:
- type: about
  target: COD-mpc-ff4-sha256-circuit
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-019413
finding_type: discrepancy
claim: In PIN-R1-impl-mpc, Builder::cpa_ripple with exact=false yields n-1 AND gates for a fresh-input CPA, but yields n-2 AND gates when the second operand is a CSA-produced carry vector with c[0]=zero, because and(xc,yc) folds to zero at bit 0. The SHA-256 compression routes 176 word additions through this shifted path, causing the graveyard's gate-count rule to overcount by 1 AND per addition.
targets:
- COD-mpc-ff4-sha256-circuit
- PIN-R1-impl-mpc
claimed_severity: medium
severity_argument: This is a low-severity discrepancy per policy/severity.yaml. It is a measurable deviation in claimed resource accounting (gate count) with no plausible path to a broken cryptographic property. The actual circuit still computes correct modular sums; the error is solely in the descriptive rule.
assumptions:
- The pinned code at commit 431a0145 is correct.
- The independent folding model and verifier reproductions are accurate.
- The and() folding logic (builder.rs:74-84) correctly eliminates gates with zero operands.
evidence: Code inspection shows csa initializes c[0]=zero (builder.rs:125). sum passes this carry vector to cpa_ripple. At ripple bit 0, yc=zero, so and(xc,yc) folds to zero, emitting no gate. Only bits 1..n-2 emit ANDs, giving n-2 retained gates. Independent models confirm direct fresh-word CPA yields 31 ANDs, CSA-shifted CPA yields 30 for n=32.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-019413 via promoted misalignment MIS-000756. Overturns GRV-019413. Cites GRV-002363 for SHA-256 compression gate counts, which actually align with the corrected 30-gate figure for shifted adds.
task: TASK-910357
lease: LSE-050301
misalignment_origin:
  misalignment_id: MIS-000756
  graveyard_id: GRV-019413
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 209363718
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-019413 falsely claimed a universal rule 'a non-exact n-bit add uses n-1 AND gates' and cited it as reusable knowledge. It failed to distinguish the CSA-shifted addition case, where c[0]=zero causes folding at bit 0, reducing the count to n-2.
---

## What the text says

In `ff4/src/circuit/builder.rs` (lines 145-163), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed a universal rule 'a non-exact n-bit add uses n-1 AND gates' and cited it as reusable knowledge. It failed to distinguish the CSA-shifted addition case, where c[0]=zero.

## The issue

In the prior analysis, Builder::cpa_ripple with exact=false yields n-1 AND gates for a fresh-input CPA, but yields n-2 AND gates when the second operand is a CSA-produced carry vector with c[0]=zero, because and(xc,yc) folds to zero at bit 0. The SHA-256 compression routes 176 word additions through this shifted path, causing the graveyard's gate-count rule to overcount by 1 AND per addition.

## Does it matter

This is a low-severity discrepancy per policy/severity.yaml. It is a measurable deviation in claimed resource accounting (gate count) with no plausible path to a broken cryptographic property. The actual circuit still computes correct modular sums; the error is solely in the descriptive rule.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-019413`
- **Misalignment ID:** `MIS-000756`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-019413 falsely claimed a universal rule 'a non-exact n-bit add uses n-1 AND gates' and cited it as reusable knowledge. It failed to distinguish the CSA-shifted addition case, where c[0]=zero causes folding at bit 0, reducing the count to n-2.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Keep the modular-correctness and final-carry conclusions, but withdraw the unqualified n-1 retained-gate rule. With a CSA-produced second operand, c[0]=zero and Builder's folding makes non-exact ripple cost n-2 emitted ANDs (30 at n=32); n-1 applies to the direct fresh-input CPA before such folding.

Independent confirmations: nemotron-3-ultra: The graveyard record's modular-correctness conclusion is sound: cpa_ripple (builder.rs:142-160) skips the final carry update when exact=false, correctly implementing (x+y) mod 2^n. However, its unqualified claim "a non-exact n-bit add uses n-1 AND gates (31 for 32 bits)" does not hold for the CSA-shifted additions used in Builder::sum. In csa (builder.rs:116-130), c[0] is initialized to zero (L125). sum (builder.rs:243-251) passes this carry vector to cpa. At ripple bit 0, yi=c[0]=zero and carry=zero, so xc=xi, yc=zero, and and(xc,yc) folds to zero (builder.rs:75-76). Only bits 1..n-2 emit ANDs, giving n-2 retained gates (30 for n=32). Fresh-input CPA (direct call) does yield n-1. sha256.rs:71-78 routes all hash sums through this modular path. My independent folding model reproduces direct=31, shifted=30. The candidate's misalignment verdict is correct: the record must distinguish the two cases. | glm-5.3: Independently confirmed at PIN-R1-impl-mpc. (1) The record's core stands: cpa_ripple (ff4/src/circuit/builder.rs:142-161) updates the carry only if i<n-1||exact (L150-155); my exhaustive n<=4 plus 2002-pair n=8 clean-room model matches (x+y) mod 2^n (non-exact) and x+y (exact). (2) Its gate-count invariant fails as stated: and() folds zero operands (builder.rs:74-84); csa leaves c[0]=zero (L125: vec![self.zero], loop writes only c[i+1]); sum passes c into cpa (L244-252). At shifted bit 0, yc=xor(zero,zero)=zero, so and(xc,yc) emits no gate; only bits 1..n-2 emit, giving n-2 ANDs. My independent folding model: direct fresh-word cpa_ripple = 31 ANDs at n=32, CSA-shifted cpa = 30; full ripple SHA-256 compression = 30,456 ANDs, exactly GRV-002363's figure, with per-add costs 92/154/185/31 matching its 176 shifted adds at 30 and 8 feed-forward at 31 (GRV-002363.md L127). sha256.rs:71-78,106,119-120,135 routes all 176 sum-path word adds through the shifted path with exact=false, so the record's 'n-1 ANDs (31 for a 32-bit SHA-256 word)' summary/answer/reusable_parts overcounts the dominant path by one and misreads GRV-0023

## Supporting evidence

PIN-R1-impl-mpc ff4/src/circuit/builder.rs:74-83 (and folding), 116-130 (csa zeroes c[0]), 142-160 (ripple), 243-251 (sum passes c into cpa). For 32-bit s,c from csa, at i=0: yi=carry=zero, yc=zero, so and(xc,yc)=zero without Gate::And; non-exact updates at i=1..30 remain, yielding 30. ff4/src/circuit/sha256.rs:71-78 routes every hash sum through this modular path. /work/scratch/check_cpa_ripple.py independently models the identities/folding and prints direct=31, shifted=30.
