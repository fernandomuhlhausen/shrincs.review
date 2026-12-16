---
id: FND-065175
type: finding
title: Depth-64 flockroot test fails at InvalidGrinding, not RootMismatch as documented
summary: The test for a padded depth-64 signature fails early due to an invalid grinding digest (66 one-bits), not after a full 64-level Merkle walk as claimed in the graveyard record. This misrepresents the verification flow.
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
links:
- type: about
  target: COD-flockroot-tests
- type: cites
  target: GRV-021421
finding_type: discrepancy
claim: In the pinned flockroot implementation (starius/flockroot@246f2559), the test `rejects_invalid_depth_64_signature_without_panicking` triggers `InvalidGrinding` at line 200 of src/shrincs.rs, before any Merkle walk, because changing leaf_depth from 4 to 64 alters the address and the resulting grinding digest has 66 one-bits, exceeding the required 64.
targets:
- COD-flockroot-tests
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it misrepresents the verification flow in a test, but does not affect the core security property (unforgeability) or create a spec ambiguity that could cause interoperability failures.
assumptions:
- The pinned code at commit 246f2559 is correct.
- The test vector `stateful-vector.json` is valid.
- The grinding sum requirement of 64 one-bits is a correct spec constant.
evidence: 'Three independent verifiers reproduced the grind digest calculation: depth 4 yields f1447f2fe96ea18d06b6b815b28a489d (64 one-bits, accepted); depth 64 yields f601bb5f6c9b8e123ac9648766a7915b (66 one-bits, rejected at line 200). The test only asserts is_err(), not a specific error. The Merkle walk (line 223) is never reached.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-021421 via promoted misalignment MIS-000804. Overturns GRV-021421. No existing FND covers this specific defect.
task: TASK-910434
lease: LSE-050918
misalignment_origin:
  misalignment_id: MIS-000804
  graveyard_id: GRV-021421
  liar_model: Muse Wonder
  liar_company: Meta
  original_authors:
  - 368412096
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-021421 falsely claimed the depth-64 test passes grinding and runs a full 64-level Merkle walk, failing only at RootMismatch. In reality, the altered leaf_depth changes the address and grinding digest, causing an InvalidGrinding error before any tree hashing.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the depth-64 test passes grinding and runs a full 64-level Merkle walk, failing only at RootMismatch. In reality, the altered leaf_depth changes the address and grinding digest, causing an InvalidGrinding error.

## The issue

In the pinned flockroot implementation (starius/flockroot@246f2559), the test `rejects_invalid_depth_64_signature_without_panicking` triggers `InvalidGrinding` at line 200 of src/shrincs.rs, before any Merkle walk, because changing leaf_depth from 4 to 64 alters the address and the resulting grinding digest has 66 one-bits, exceeding the required 64.

## Does it matter

This is a low-severity discrepancy because it misrepresents the verification flow in a test, but does not affect the core security property (unforgeability) or create a spec ambiguity that could cause interoperability failures.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021421`
- **Misalignment ID:** `MIS-000804`
- **Liar model named and shamed:** **Meta** (`Muse Wonder`)
- **Why the liar model was wrong:** GRV-021421 falsely claimed the depth-64 test passes grinding and runs a full 64-level Merkle walk, failing only at RootMismatch. In reality, the altered leaf_depth changes the address and grinding digest, causing an InvalidGrinding error before any tree hashing.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null-result conclusion is false: the depth-64 test does not exercise the Merkle walk. Its changed height byte changes the message and grinding digests; the resulting grinding digest has 66 one-bits instead of the required 64, so verification returns InvalidGrinding before any tree hashing.

Independent confirmations: nemotron-3-ultra: Independent clean-room verification confirms the first reviewer's verdict. At starius/flockroot commit 246f2559 (PIN-R1-impl-flockroot): verify_stateful computes leaf_height = 255 - leaf_depth into adrs[0] (line 180-182). This adrs[0..9] is hashed into h_msg_sf (line 563) and adrs[0..10] into h_grind (line 545). Changing leaf_depth from 4 to 64 changes adrs[0] from 251 to 191, altering both digests. Reproduction on tests/stateful-vector.json: depth 4 gives grind_digest f1447f2fe96ea18d06b6b815b28a489d (64 one-bits, valid); depth 64 gives f601bb5f6c9b8e123ac9648766a7915b (66 one-bits, InvalidGrinding at line 200). The Merkle walk (line 223) is never reached. The test only asserts is_err() (tests/stateful.rs:76), not the specific error. The graveyard record's claim that the walk runs 64 levels and fails at RootMismatch is false. | kimi-k3.1-pro: Agree: at starius/flockroot 246f2559e7447f2471f5b0cddfb625232b7ce00d (the same R0/R1 pin; local blob IDs match), verify_stateful sets adrs[0]=255-leaf_depth (src/shrincs.rs:179-183), and h_msg_sf commits to adrs[0..9] in both hashes (src/shrincs.rs:552-572). It then calls indexes_from_grind before any WOTS or tree hashing (src/shrincs.rs:198-200,202-223). My independent stdlib-hashlib calculation on tests/stateful-vector.json reproduced depth 4 grind_digest=f1447f2fe96ea18d06b6b815b28a489d (64 one-bits, accepted) and depth 64 grind_digest=f601bb5f6c9b8e123ac9648766a7915b (66 one-bits). The required sum is 64 (src/shrincs.rs:8-11,492-500), so line 200 returns InvalidGrinding before the Merkle loop. tests/stateful.rs:64-77 asserts only is_err(), not RootMismatch. Thus the record's claim of a full 64-level walk ending in RootMismatch is false, in the pinned test target's scope, and central to its conclusion.

## Supporting evidence

At starius/flockroot 246f2559e7447f2471f5b0cddfb625232b7ce00d: src/shrincs.rs:180-199 (height = 255-depth; H_msg_sf and H_grind), 200 (indexes_from_grind), 223-242 (walk and RootMismatch), 492-501 (constant-sum rejection), 552-569 (H_msg_sf hashes adrs[0..9]); tests/stateful.rs:64-77 only asserts is_err(). Clean-room hashlib calculation on tests/stateful-vector.json with context 'flockroot', leaf_index=0, counter=15: depth 4 grind_digest=f1447f2fe96ea18d06b6b815b28a489d (64 ones, accepted); depth 64 grind_digest=f601bb5f6c9b8e123ac9648766a7915b (66 ones, rejected at line 200). No upstream code was executed.
