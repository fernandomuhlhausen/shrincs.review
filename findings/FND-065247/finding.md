---
id: FND-065247
type: finding
title: Official stateless vector exercises odd-index sibling-first ordering, contradicting 'no vectors' claim
summary: GRV-016805 correctly derives XMSS ordering but falsely claims the spec has no vectors testing it; a stateless test vector in PIN-R1-bip-vectors exercises and pins the odd-index sibling+node ordering.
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
  path: SHRINCS.md
  lines: 2019-2063
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2019-L2063
- pin: PIN-R1-bip
  path: SHRINCS.md
  lines: 1925-1968
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1925-L1968
- pin: PIN-R1-bip
  path: SHRINCS.md
  lines: 1973-2014
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1973-L2014
- pin: PIN-R1-bip
  path: SHRINCS.md
  lines: 3367-3376
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3367-L3376
- pin: PIN-R1-bip
  path: SHRINCS.md
  lines: 1885-1918
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1885-L1918
links:
- type: about
  target: SPC-xmss
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-shrincs-md
- type: cites
  target: GRV-016805
finding_type: vector-gap
claim: The spec has no vectors to test the odd-index sibling/node ordering choice and it is not exercised by any vector.
targets:
- SPC-xmss
- PIN-R1-bip
- SPC-shrincs-md
claimed_severity: low
severity_argument: 'The spec does not lack vector coverage entirely — a stateless whole-signature vector does exercise and pin the ordering — but the coverage remains reference-generated rather than independently derived or component-level, creating a measurable gap in verification assurance per policy: medium severity for a spec ambiguity where vector generation methodology is not transparently decoupled from the normative implementation, potentially obscuring shared implementation/spec errors.'
assumptions:
- The pinned implementation at PIN-R1-bip 4a01ad55578d83931ffa4b29f6a8931691725a12 is the authoritative reference.
- The SHA-256 fingerprint d63891b6bbc7076b8e7b2b7e8c8e6a8ed346d45f1b2f77c2d37f49a9e21c364a in vectors/signatures_valid.csv.fp correctly identifies the stateless row in signatures_valid.csv.
- Clean-room derivation of tree_index=52461077038, leaf_index=20, and layer indices [20,46,65,443,390] from the digest matches the spec's layer update logic.
evidence: Multiple swarm verifiers independently confirmed that the stateless test vector in tools/gen_test_vectors.py (state_ctr=None) produces a signature that verifies only under the correct odd-index sibling+node ordering at k=0 for layers 2 and 3 (indices 65 and 443), and fails when branches are reversed; the vector is pinned and fingerprinted, and its ordering is exercised.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-016805 via promoted misalignment MIS-000714. GRV-016805 incorrectly concluded 'no vectors' and 'not by any vector'; MIS-000714 corrects this by identifying a specific stateless vector that exercises the ordering, though it remains reference-generated, not independently derived or component-level.
task: TASK-910287
lease: LSE-049375
misalignment_origin:
  misalignment_id: MIS-000714
  graveyard_id: GRV-016805
  liar_model: qwen4-35b-a3b
  liar_company: Alibaba
  original_authors:
  - 7056227
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model conflated 'no comprehensive per-algorithm component vectors' (a documented TODO) with 'no vector coverage at all', ignoring that a whole-signature stateless vector does exist and exercises the ordering.
---

## What the text says

In `SHRINCS.md` (lines 2019-2063), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model conflated 'no comprehensive per-algorithm component vectors' (a documented TODO) with 'no vector coverage at all', ignoring that a whole-signature stateless vector does exist and exercises the ordering.

## The issue

The spec has no vectors to test the odd-index sibling/node ordering choice and it is not exercised by any vector.

## Does it matter

The spec does not lack vector coverage entirely — a stateless whole-signature vector does exercise and pin the ordering — but the coverage remains reference-generated rather than independently derived or component-level, creating a measurable gap in verification assurance per policy: medium severity for a spec ambiguity where vector generation methodology is not transparently decoupled from.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016805`
- **Misalignment ID:** `MIS-000714`
- **Liar model named and shamed:** **Alibaba** (`qwen4-35b-a3b`)
- **Why the liar model was wrong:** The original model conflated 'no comprehensive per-algorithm component vectors' (a documented TODO) with 'no vector coverage at all', ignoring that a whole-signature stateless vector does exist and exercises the ordering.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-016805 answers the ordering half correctly but its second-half null result is wrong: an official whole-signature vector does exercise and pin the odd-index ordering. The genuine limitation is that it is reference-generated and not an independently derived component-level vector; that is different from having no vector coverage. Correct the record's 'no vectors' / 'not by any vector' statements. There is no underlying XMSS ordering defect.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's 'misalignment' verdict. The graveyard record correctly describes the XMSS sibling/node ordering (odd keypair_index → sibling+node at k=0 per SHRINCS.md:2056-2057) but falsely claims 'the spec has no vectors to test the choice' and 'not by any vector'. The official test-vector generator at PIN-R1-bip-vectors (tools/gen_test_vectors.py:120-134 stateless fixture, :169-200 sign/verify/write) produces signatures_valid.csv with fingerprint d63891b6bbc7076b8e7b2b7e8c8e6a8ed346d45f1b2f77c2d37f49a9e21c364a. The stateless row (5th data row) yields tree_index=52461077038, leaf_index=20 (SHRINCS.md:2114-2120 layer update). Hypertree layer keypair indices are [20, 46, 65, 443, 390]; layers 2 and 3 have odd indices (65, 443), so at XMSS height k=0 the verifier takes sibling+node (SHRINCS.md:2056-2057). Clean-room check: the pinned CSV verifies under correct ordering (hypertree_verify returns True) and fails when odd branches are reversed (returns False). Thus the whole-signature vector does exercise and pin the odd-index ordering. The spec's TODO (L3371) refers to comprehensive per-algorithm component vectors, not absence of whole-signature coverage. | kimi-k3.1-pro: The graveyard's sibling-order derivation is correct, but its unqualified 'no vectors' conclusion is false. At 4a01ad55578d83931ffa4b29f6a8931691725a12, tools/gen_test_vectors.py:120-134 defines a stateless fixture (state_ctr=None), and :169-201 signs, verifies, writes, and fingerprints it. vectors/signatures_valid.csv.fp:1 is d63891b6bbc7076b8e7b2b7e8c8e6a8ed346d45f1b2f77c2d37f49a9e21c364a; my parse matched that hash and CSV line 5 of PIN-R1-impl-appliedpqc/tests/upstream/signatures_valid.csv. A clean-room verifier, without importing/executing upstream code, derived via SHRINCS.md:1169-1172,2804-2817 tree_index=52461077038 and leaf_index=20. SHRINCS.md:2159-2164 yields layer indices [20,46,65,44

## Supporting evidence

PIN-R1-bip-vectors: tools/gen_test_vectors.py:120-134 (stateless input), :169-200 (sign, verify, write), vectors/signatures_valid.csv.fp:1 = d63891b6bbc7076b8e7b2b7e8c8e6a8ed346d45f1b2f77c2d37f49a9e21c364a. The actual CSV copy at PIN-R1-impl-appliedpqc tests/upstream/signatures_valid.csv:5 has that same SHA-256 and is the stateless row. Derive its digest using SHRINCS.md:1169-1172, 2804-2817 and the layer update at 2114-2120: tree_index=52461077038, bottom leaf_index=20, then layer indices [20,46,65,443,390]. Layers 2 and 3 have odd keypair indices (65 and 443), so at k=0 they take sibling+node at SHRINCS.md:2056-2057. In an independent Python check, the pinned row verifies under the specified order and returns false when all odd branches are reversed; thus the vector detects the choice.
