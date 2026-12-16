---
id: FND-065493
type: finding
title: GET /status byte counts reveal leaf count, not unique tree depth and shape
summary: The public_bytes and secret_bytes_cache fields in the status endpoint are functions of leaf count N, not unique tree depth/shape. Distinct tree shapes with equal N produce identical byte counts, contradicting the spec claim.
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
  path: node/src/service.rs
  lines: 195-229
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L195-L229
- pin: PIN-R1-impl-mpc
  path: node/src/http.rs
  lines: 114-152
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/http.rs#L114-L152
links:
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: COD-mpc-node-service
- type: about
  target: IMP-impl-mpc
- type: about
  target: FND-000542
- type: about
  target: FND-007463
- type: cites
  target: GRV-009297
finding_type: discrepancy
claim: The formulas for public_bytes and secret_bytes_cache in Node::status() are functions solely of leaf count N (public=8224+32N, secret=13763040+24576N). Therefore, distinct tree shapes (balanced/unbalanced) with equal N produce identical byte counts, meaning these fields do not uniquely identify tree depth and shape as claimed.
targets:
- PIN-R1-impl-mpc
- COD-mpc-node-service
- IMP-impl-mpc
- FND-000542
- FND-007463
claimed_severity: medium
severity_argument: This is a low-severity discrepancy. The spec incorrectly claims a unique mapping from byte counts to tree parameters, but the actual mapping is ambiguous for certain shape/depth pairs. This does not break a core security property, but it is a spec/implementation discrepancy that could cause confusion.
assumptions:
- The formulas in node/src/service.rs lines 205-214 are correct.
- The tree node count T=2N-1 holds for both balanced and unbalanced trees as per shrincs/src/stateful.rs.
evidence: 'Analysis of PIN-R1-impl-mpc code shows public_bytes=8224+32N and secret_bytes_cache=13763040+24576N, where N is leaf count. Concrete counterexample: balanced depth=2 (N=4) and unbalanced depth=3 (N=4) yield identical byte counts (public=8352, secret=13861344). Clean-room enumeration confirms 8 such cross-shape collisions.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009297 via promoted misalignment MIS-000419. Overturns GRV-009297, which falsely claimed public_bytes and secret_bytes_cache 'uniquely identify (depth, balanced)'. No existing FND covers this specific discrepancy.
task: TASK-909695
lease: LSE-044693
misalignment_origin:
  misalignment_id: MIS-000419
  graveyard_id: GRV-009297
  liar_model: Gemini 4 Neon
  liar_company: Google
  original_authors:
  - 8721496
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-009297) claimed the byte counts 'algebraically determine tree depth, balanced/unbalanced shape'. This is false because the formulas depend only on leaf count N, allowing distinct tree shapes with equal N to collide.
---

## What the text says

In `node/src/service.rs` (lines 195-229), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) claimed the byte counts 'algebraically determine tree depth, balanced/unbalanced shape'. This is false because the formulas depend only on leaf count N, allowing distinct tree shapes.

## The issue

The formulas for public_bytes and secret_bytes_cache in Node::status() are functions solely of leaf count N (public=8224+32N, secret=13763040+24576N). Therefore, distinct tree shapes (balanced/unbalanced) with equal N produce identical byte counts, meaning these fields do not uniquely identify tree depth and shape as claimed.

## Does it matter

This is a low-severity discrepancy. The spec incorrectly claims a unique mapping from byte counts to tree parameters, but the actual mapping is ambiguous for certain shape/depth pairs. This does not break a core security property, but it is a spec/implementation discrepancy that could cause confusion.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009297`
- **Misalignment ID:** `MIS-000419`
- **Liar model named and shamed:** **Google** (`Gemini 4 Neon`)
- **Why the liar model was wrong:** The original model (GRV-009297) claimed the byte counts 'algebraically determine tree depth, balanced/unbalanced shape'. This is false because the formulas depend only on leaf count N, allowing distinct tree shapes with equal N to collide.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-009297 incorrectly claims public_bytes and secret_bytes_cache algebraically determine both tree depth and balanced/unbalanced shape. They reveal only the stateful leaf count N; distinct allowed structures with equal N collide. The valid conclusion is that status exposes exact total capacity and remaining leaves N-used_leaves, while shape and depth are ambiguous for counterexamples such as balanced(2) and unbalanced(3). This narrows the record; it does not deny the unauthenticated telemetry exposure.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict of 'misalignment' is correct. The graveyard record claims public_bytes and secret_bytes_cache uniquely determine (depth, balanced) and thus exact tree depth/shape. Analysis of PIN-R1-impl-mpc at node/src/service.rs:205-214, shrincs/src/chains.rs:29-46, and shrincs/src/stateful.rs:27-87 shows both formulas reduce to functions of N (leaf count) only: public_bytes = 8224 + 32*N, secret_bytes_cache = 13763040 + 24576*N. Since T = 2*N-1 for both balanced (N=2^d) and unbalanced (N=d+1) trees (stateful.rs:50-87), distinct shapes with equal N collide. Concrete counterexample: balanced depth=2 (N=4) and unbalanced depth=3 (N=4) both yield public_bytes=8352 and secret_bytes_cache=13861344 (verified at /work/scratch/verify_status.py). The record's central stronger claim is false; the valid conclusion is that status exposes exact total capacity N and remaining leaves N-used_leaves, while shape/depth are ambiguous for such collisions. | glm-5.3: Independently confirmed at PIN-R1-impl-mpc 431a014. status() formulas (node/src/service.rs:207-210): lanes=top_offset+top_pks.len()*35, cache=W*lanes*3*16+384, public=48+tree.len()*16+top_pks.len()*16. top_offset=32N (service.rs:88,110; WOTS_C_CHAIN_COUNT=32, shrincs/src/params.rs:5); top_pks.len()=2^9=512 constant (shrincs/src/chains.rs:36; params.rs:10; one tip per chain, ff4/src/keygen.rs:16,29); Fxmss nodes=2N-1 for both shapes (shrincs/src/stateful.rs:57-87, verified by simulation). So public=8224+32N and secret_cache=13763040+24576N, functions of N alone. Clean-room enumeration (/work/scratch/glm_check_grv009297.py) over keygen-legal depths (service.rs:77-78: balanced 1..=16, unbalanced 1..=255) finds exactly 8 cross-shape collisions, e.g. balanced(2) vs unbalanced(3): both N=4, T=7, public_bytes=8352, secret_bytes_cache=13861344. The record's claim (

## Supporting evidence

At PIN-R1-impl-mpc commit 431a01456b2376fb9bb0082ba7da2b19af1822e0: node/src/service.rs:85-117 computes N leaves, top_offset=N*32, and fixed top_pks; :195-229 emits used_leaves and formulas lanes=top_offset+top_pks.len()*35, cache=16*lanes*3*16+4*3*32+96, public=48+tree.len()*16+top_pks.len()*16. shrincs/src/chains.rs:29-46 fixes top_pks.len()=2^9=512. shrincs/src/stateful.rs:27-47 gives N=2^d (balanced) or d+1 (unbalanced); :50-87 yields T=2N-1 nodes for both. Substitute: public=8224+32N and secret_bytes_cache=13763040+24576N. Concrete counterexample: keygen shape=balanced&depth=2 versus shape=unbalanced&depth=3 both give N=4,T=7,public_bytes=48+7*16+512*16=8352 and secret_bytes_cache=96+768*(4*32+512*35)+384=13861344. A clean-room enumeration at /work/scratch/check_status_capacity.py asserts these values and finds eight balanced/unbalanced collisions.
