---
id: FND-065349
type: finding
title: Universal epistemic claim about P2MR rejected spends is false for duplicated-leaf trees
summary: The graveyard record's claim that a rejected ECC spend reveals only one leaf and never proves an output is an all-ECC tree is incorrect for duplicated-leaf trees like the Tripwire output, where the sibling hash equals the leaf hash, revealing the entire tree.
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
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  lines: 2268-2292
  symbol: depth-zero exception; ECC leaf disabled check
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2268-L2292
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  lines: 160-165
  symbol: every output expected to have a PQC leaf
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L160-L165
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  lines: 196-224
  symbol: Tripwire effect; paying to P2MR standard everywhere
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L196-L224
links:
- type: about
  target: SPC-net-node-p2mr-standardness
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-021517
finding_type: ambiguity
claim: 'The universal epistemic claim in GRV-021517 that ''a rejected spend attempt: reveals one leaf, not the tree... sibling subtrees stay hidden and might contain a PQC leaf'' and that a failed attempt is ''not proof of loss'' is falsified for the specific case of duplicated-leaf trees, as constructed in the node''s own Tripwire output (p2mr.cpp:25-31).'
targets:
- SPC-net-node-p2mr-standardness
- PIN-R1-net-node
claimed_severity: medium
severity_argument: This is a low-severity spec/ambiguity defect because it misstates the epistemic capabilities of observers for a specific, non-standard tree shape, but does not affect core security properties or create a forgery route. It is a measurable discrepancy in the documented reasoning.
assumptions:
- The Tripwire tree is constructed as two identical ECC leaves (p2mr.cpp:25-31).
- The control block in a Taproot witness reveals the leaf script and a sibling hash (BIP341).
evidence: Code review of p2mr.cpp shows Tripwire root = TapBranch(H,H) where H = TapLeaf(0xc4, script). Interpreter validation (interpreter.cpp:2265-2292) shows a rejected spend with control block [sig, script, 0xc5||H] passes root check, avoids depth-zero, and rejects at ECC_DISABLED. Since sibling H equals leaf H, both leaves are known to be ECC, proving the entire tree.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-021517 via promoted misalignment MIS-000819. Overturns GRV-021517. No existing FND covers this specific epistemic claim error for duplicated-leaf trees.
task: TASK-910465
lease: LSE-051195
misalignment_origin:
  misalignment_id: MIS-000819
  graveyard_id: GRV-021517
  liar_model: muse-spark-1.3
  liar_company: Meta
  original_authors:
  - 13910651
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed universally that a rejected ECC spend reveals only one leaf and sibling subtrees stay hidden, making it impossible to prove an output is an all-ECC tree. This is wrong for duplicated-leaf trees where the sibling hash equals the leaf hash, revealing both leaves.
---

## What the text says

In `src/script/interpreter.cpp` (lines 2268-2292), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed universally that a rejected ECC spend reveals only one leaf and sibling subtrees stay hidden, making it impossible to prove an output is an all-ECC tree. This.

## The issue

The universal epistemic claim in the prior analysis that 'a rejected spend attempt: reveals one leaf, not the tree... sibling subtrees stay hidden and might contain a PQC leaf' and that a failed attempt is 'not proof of loss' is falsified for the specific case of duplicated-leaf trees, as constructed in the node's own Tripwire output (p2mr.cpp:25-31).

## Does it matter

This is a low-severity spec/ambiguity defect because it misstates the epistemic capabilities of observers for a specific, non-standard tree shape, but does not affect core security properties or create a forgery route. It is a measurable discrepancy in the documented reasoning.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021517`
- **Misalignment ID:** `MIS-000819`
- **Liar model named and shamed:** **Meta** (`muse-spark-1.3`)
- **Why the liar model was wrong:** The original model falsely claimed universally that a rejected ECC spend reveals only one leaf and sibling subtrees stay hidden, making it impossible to prove an output is an all-ECC tree. This is wrong for duplicated-leaf trees where the sibling hash equals the leaf hash, revealing both leaves.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Qualify the record's universal epistemic claim. A single ECC-disabled rejected spend is not always insufficient evidence: when its disclosed leaf/subtree equals the sibling hash structure, it can reconstruct the whole tree. In the two-identical-ECC-leaf case, an observer can prove both leaves are 0xc4 and correctly mark the output unspendable after the Tripwire.

Independent confirmations: nemotron-3-ultra: First reviewer's counterexample holds. The graveyard record claims universally that 'a rejected spend attempt: reveals one leaf, not the tree... sibling subtrees stay hidden and might contain a PQC leaf' (GRV-021517.md:74-80). This is false for duplicated-leaf trees. Tripwire itself (p2mr.cpp:25-31; p2mr-pqc.md:186-194) uses two identical ECC leaves: root=TapBranch(H,H). A spend witness [sig, L, 0xc5||H] reveals leaf version 0xc4, script L, and sibling hash H. Since sibling H equals leaf H, both leaves are L (ECC); no PQC leaf can exist. Interpreter verifies root at L2265-2268, depth>0 at L2270, then rejects at L2287 (ECC_DISABLED). An observer seeing this rejected spend proves the output is an all-ECC tree without a descriptor. The record's universal epistemic claim is incorrect; the misalignment verdict is justified. | glm-5.3: Verified at PIN-R1-net-node (d8b7845). Reviewer's code reading holds: interpreter.cpp:2265-2268 commitment check, 2270-2277 depth-zero anyone-can-spend, 2287 SCRIPT_ERR_P2MR_ECC_DISABLED before ExecuteWitnessScript; validation.cpp:2518 sets the flag post-trip. p2mr.cpp:25-31 builds the Tripwire root as ComputeTapbranchHash(leaf_hash,leaf_hash); doc/p2mr-pqc.md:186-194 confirms two identical ECC leaves. Clean-room Python (BIP341 tagged hashes) reproduced the counterexample: for S=<66B key>OP_CHECKSIG, H=TapLeaf(0xc4,S), program=TapBranch(H,H), the post-trip witness [132 arbitrary bytes, S, 0xc5||H] passes control/commitment checks, m=1 avoids depth zero, rejects at line 2287 before signature checks; cross-checked by deriving the published Tripwire address tb1zd8qd9ha9... from the same construction. Since the control sibling equals the disclosed leaf hash, the witness proves the whole tree (both leaves 0xc4; a hidden PQC sibling or deeper tree needs a tagged-hash collision); the node's own test p2mr_tests.cpp:275-282 uses this exact control block. This falsifies the record's universal claims (summary 'reveals one leaf not the tree'

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp:2265-2292 validates TapLeaf/root, then depth, then rejects 0xc4. src/script/p2mr.cpp:25-31 constructs root=TapBranch(H,H); doc/p2mr-pqc.md:186-194 specifies two identical ECC Tripwire leaves. Reproduction: choose S=<66-byte key> OP_CHECKSIG, H=ComputeTapleafHash(0xc4,S), program=ComputeTapbranchHash(H,H), and post-trip witness [132 arbitrary bytes,S,0xc5||H]. Its root passes, m=1 avoids depth zero, and ECC_DISABLED fires before signature checks. Since control sibling H equals disclosed leaf H, both leaves are S; no PQC leaf can be hidden.
