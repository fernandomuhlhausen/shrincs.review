---
id: FND-065016
type: finding
title: Unguarded leaf-index bound creates consensus split for owner-built out-of-range signatures
summary: A verifier without the R1 leaf-index bound (or with only a width check) accepts signatures for leaf indices outside the FXMSS tree, while R1 rejects them. This is a consensus split, not merely a liveness issue.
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
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 405-407
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L405-L407
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 522-556
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L522-L556
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2396-2397
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2396-L2397
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2419-2426
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2419-L2426
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2471-2472
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2471-L2472
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3296-3314
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3296-L3314
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 106-110
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L106-L110
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1945-1951
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1945-L1951
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-fxmss-pubkey-from-sig
- type: about
  target: SPC-fxmss
- type: about
  target: CON-fxmss
- type: about
  target: COD-bip-impl-shrincs-verify
- type: about
  target: SPC-shrincs-algorithms
- type: about
  target: SPC-value-types
- type: cites
  target: GRV-003807
finding_type: discrepancy
claim: The R1 specification (SHRINCS.md L3312-3314) rejects signatures where leaf_index >= 2**leaf_depth for leaf_depth < 64. A verifier implementation that omits this bound (or implements it only as a width check using signed 1<<31) will accept signatures for leaf indices outside the valid tree range, creating a consensus discrepancy.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- COD-bip-impl-fxmss-pubkey-from-sig
- SPC-fxmss
- CON-fxmss
- COD-bip-impl-shrincs-verify
- SPC-shrincs-algorithms
- SPC-value-types
- COD-bip-impl-r1-parameters
claimed_severity: high
severity_argument: This is a medium severity discrepancy because it creates a measurable consensus split where independent implementations can disagree on signature validity for owner-built keys with out-of-range leaf indices, violating the specification's intended behavior.
assumptions:
- The R1 specification's leaf-index bound check is correctly implemented in reference code
- Owner-built keys with leaf indices outside the tree are syntactically valid but semantically invalid per spec
evidence: Multiple verifiers confirmed that R1 rejects signatures with leaf_index >= 2**leaf_depth (SHRINCS.md L3312-3314). Counterexamples show that deleting this bound allows acceptance of signatures with leaf_index=2 for depth=1 tree (where valid range is 0-1). The walk algorithm (L2471-2507) computes parent addresses correctly regardless of index validity.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003807 via promoted misalignment MIS-000241. Overturns GRV-003807 which falsely claimed unsafe spellings 'never accept an index that R1 rejects'. Related to GRV-003305, GRV-006459 which demonstrate the split.
task: TASK-909247
lease: LSE-041362
misalignment_origin:
  misalignment_id: MIS-000241
  graveyard_id: GRV-003807
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 289396684
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003807 incorrectly stated that unguarded or width-only bounds only affect liveness/rejection and 'never accept an index that R1 rejects'. In reality, they accept owner-built signatures with out-of-range leaf indices that R1 rejects, creating a consensus split.
---

## What the text says

In `SHRINCS.md` (lines 405-407), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly stated that unguarded or width-only bounds only affect liveness/rejection and 'never accept an index that R1 rejects'. In reality, they accept owner-built signatures with out-of-range leaf indices that.

## The issue

The R1 specification (SHRINCS.md L3312-3314) rejects signatures where leaf_index >= 2**leaf_depth for leaf_depth < 64. A verifier implementation that omits this bound (or implements it only as a width check using signed 1<<31) will accept signatures for leaf indices outside the valid tree range, creating a consensus discrepancy.

## Does it matter

This is a medium severity discrepancy because it creates a measurable consensus split where independent implementations can disagree on signature validity for owner-built keys with out-of-range leaf indices, violating the specification's intended behavior.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003807`
- **Misalignment ID:** `MIS-000241`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-003807 incorrectly stated that unguarded or width-only bounds only affect liveness/rejection and 'never accept an index that R1 rejects'. In reality, they accept owner-built signatures with out-of-range leaf indices that R1 rejects, creating a consensus split.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the record's port analysis. An unguarded or width-only leaf-index bound is not merely a liveness/rejection issue: it accepts owner-built keys whose leaf index is outside the R1 tree. The R1 null result stands because R1 has the bound, but the claim that unsafe spellings can only reject honest signatures (or differ only on a hash hit) is wrong and materially understates the consensus split.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. GRV-003807 claims unsafe port spellings 'never accept an index that R1 rejects' and 'width-only checking changes no verdict short of a hash hit' (citing GRV-002766). This is false. GRV-003305:113 and GRV-006459:137-140,208-210 demonstrate that a key owner can build a key with sf_root at an out-of-tree address (e.g., FxmssTree(255,1) for depth 1, index 2). R1 rejects such signatures at SHRINCS.md:3313/impl:1950; a verifier without the bound (or with only a width check, as in the signed 1<<31 example at GRV-003807:167) accepts them. No hash break needed. This is a consensus split, not merely a liveness issue. GRV-006459's Class C table (112 inputs over 56 depths) confirms: R1 rejects all, nobound accepts all. The pinned node's tests also pass with its bound deleted (GRV-006459:178-188). GRV-003807's port analysis materially understates the risk. | kimi-k3.1-pro: At 4a01ad55, R1's core null result is sound: SHRINCS.md:3307-3314 decodes at most eight index bytes and evaluates 2**leaf_depth only below depth 64; exact arithmetic is specified at SHRINCS.md:524,545-556. Node d8b78453 src/crypto/shrincs.cpp:364 and bench 13dd66d1 verifier/shrincs_verify.cpp:476 also retain guards. But GRV-003807.md:166-168 is wrong that a width-only check changes verdicts only on a hash hit. The public key directly supplies sf_root (SHRINCS.md:3286-3288), verification is shape-agnostic (:2212), and the walk is defined for every index and preserves high bits through parent addresses (:2471-2507), ending at (255,leaf_index>>depth), before comparison with sf_root (:3329-3333). My clean-room stdlib implementation exactly reproduced the candidate's d=1,index=2 witness: sf_root=850c3ec576c26f66b996e3e1fa48977f and the 548-byte signature's SHA-256=31198c503210a0a81422ac220d12758e73f20dea70c175dcea98368712cc4c43. R1 rejects at :3313; deleting the bound recovers that root and accepts. Independently,

## Supporting evidence

Pinned paths: SHRINCS.md L2471-2472 (path walk defined for every leaf_index), L3312-3314 (sole range gate); impl/shrincs.py L1341-1370 (parent addresses retain leaf_index>>level), L1949-1951 (gate); node src/crypto/shrincs.cpp L319-332 and L364 (same walk and gate). Counterexample: depth d=1, leaf_height=254, leaf_index=2 (R1 limit 2). Build WOTS+C leaves at indices 2 and 3, set sf_root=H(pk_seed,FxmssTree(255,1),pk2||pk3), sign with leaf 2 and sibling pk3. R1 rejects at L3313; deleting the guard computes the same root and accepts. Clean-room witness values: sk_seed=00..0f, pk_seed=10..1f, sk_prf=20..2f, sl_root=30..3f, shape=1, depth=1, R=0^16, ctx='ctx', msg='owner-built out-of-range leaf' give sf_root=850c3ec576c26f66b996e3e1fa48977f and a 548-byte signature (sha256 31198c503210a0a81422ac220d12758e73f20dea70c175dcea98368712cc4c43) whose root matches when the guard is removed. GRV-006459 sections 2-4 independently ran r1/nobound/masked versions over all 56 affected depths and the node verifier, including the signed-literal case.
