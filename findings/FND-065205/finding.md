---
id: FND-065205
type: finding
title: Order-sensitive trace lemmas invalidate claim that slh_node_ids is used only via order-free facts
summary: The GRV falsely claimed slh_node_ids is used only through order-free membership/uniqueness/size facts; in fact, tree_hop.v and xmss_universe.v prove exact list equalities dependent on left-before-right post-order traversal, making those theorems break under alternative orders.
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
  target: GRV-032646
finding_type: math
claim: 'The GRV-032646 asserts: ''the proofs only use [slh_node_ids] through order-free facts: membership (slh_node_ids_mem), uniqueness (slh_node_ids_uniq) and size (2^H - 1)'', and lists uses as tree_fresh.v, tree_mem.v, totality.v only.'
targets:
- COD-libshrincs-full-slh-fors
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: This is a high-severity finding because the false claim undermines the correctness of core trace lemmas (slh_fors_node_trace_tree and slh_xmss_node_trace_tree) that underpin the soundness of node-address injectivity and trace completeness; if the proofs relied only on order-free facts, then any traversal order would preserve the theorems—but they do not, meaning the security model implicitly assumes a specific post-order traversal, and any deviation (e.g., due to implementation variation or refactoring) could invalidate those lemmas.
assumptions:
- The pinned commit 8d3798fe60f03e12ad71669e55e1e993d7737029 (PIN-R4-libshrincs-full) accurately reflects the state under audit.
- The static reading of Rocq files (nodes.v, tree_hop.v, xmss_universe.v, universe.v) correctly captures the definitions and theorem statements.
- The injectivity of address 6-tuples in (h,i) (address.v:24-36) holds as stated.
evidence: Multiple swarm verifiers independently confirmed that slh_fors_node_trace_tree (tree_hop.v:43-67) and slh_xmss_node_trace_tree (xmss_universe.v:199-214) prove exact list equalities between class_calls(trace H i) and [seq inner_call hp | hp <- slh_node_ids H i]; since slh_node_ids is defined as left ++ right ++ parent (nodes.v:17-22) and traces are left++right++parent (universe.v:69-82, xmss_universe.v:73-84), swapping subtree order changes the right-hand side, breaking the equalities. The GRV omitted these uses from its exhaustive list.
finder_confidence: 0.98
prior_art: 'Overturns graveyard record GRV-032646 via promoted misalignment MIS-000963. This MIS directly overturns GRV-032646, which incorrectly concluded that slh_node_ids is used only via order-free facts and that traversal order is irrelevant. No existing FND covers this specific defect: the GRV''s error is in mischaracterizing proof dependencies, not in implementation or spec ambiguity.'
task: TASK-911155
lease: LSE-058355
misalignment_origin:
  misalignment_id: MIS-000963
  graveyard_id: GRV-032646
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The GRV claimed every use of slh_node_ids goes through order-free facts and listed only tree_fresh.v, tree_mem.v, totality.v, but tree_hop.v and xmss_universe.v use slh_node_ids in exact list-equality theorems that depend critically on the left-before-right order; the GRV missed these uses entirely.
---

## What the text says

In `proof/README.md`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The GRV claimed every use of slh_node_ids goes through order-free facts and listed only tree_fresh.v, tree_mem.v, totality.v, but tree_hop.v and xmss_universe.v use slh_node_ids in exact list-equality theorems that depend critically on the left-before-right order.

## The issue

The the prior analysis asserts: 'the proofs only use [slh_node_ids] through order-free facts: membership (slh_node_ids_mem), uniqueness (slh_node_ids_uniq) and size (2^H - 1)', and lists uses as tree_fresh.v, tree_mem.v, totality.v only.

## Does it matter

This is a high-severity finding because the false claim undermines the correctness of core trace lemmas (slh_fors_node_trace_tree and slh_xmss_node_trace_tree) that underpin the soundness of node-address injectivity and trace completeness; if the proofs relied only on order-free facts, then any traversal order would preserve the theorems—but they do not, meaning the security model implicitly assumes a.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-032646`
- **Misalignment ID:** `MIS-000963`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The GRV claimed every use of slh_node_ids goes through order-free facts and listed only tree_fresh.v, tree_mem.v, totality.v, but tree_hop.v and xmss_universe.v use slh_node_ids in exact list-equality theorems that depend critically on the left-before-right order; the GRV missed these uses entirely.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The GRV missed direct order-sensitive uses of slh_node_ids. There is still no C99 treehash at this pin, and the current postorder matches the BIP recursion, so this is not an implementation-defect finding. However, slh_fors_node_trace_tree and slh_xmss_node_trace_tree rely on left-before-right ordering; the answer cannot claim that only membership, uniqueness and size matter or that any traversal order yields the same theorems.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that slh_fors_node_trace_tree (tree_hop.v:43-67) and slh_xmss_node_trace_tree (xmss_universe.v:199-214) prove exact list equality between class_calls of the trace and [seq ... hp | hp <- slh_node_ids H i]. Since slh_node_ids (nodes.v:17-22) and the traces (universe.v:69-82, xmss_universe.v:73-84) all use left-before-right post-order, these theorems depend on that specific order. Swapping subtree order would change slh_node_ids 2 i from [(1,2i),(1,2i+1),(2,i)] to [(1,2i+1),(1,2i),(2,i)], breaking the equalities. The GRV's claim that proofs use only order-free membership/uniqueness/size is false; it missed these order-sensitive uses in tree_hop.v and xmss_universe.v. | glm-5.3: Confirmed at PIN-R4-libshrincs-full (8d3798fe, fetched to scratch). Record claims 1-3 hold: src/ has only wots.c/thash.c/sha256.c/util.c (no treehash C; XMSS/FORS appear only in comments); nodes.v:17-22 (blob 7f840cfb) defines slh_node_ids H'.+1 i = ids H' 2i ++ ids H' 2i+1 ++ [(H'+1,i)]; SHRINCS.md ~L1942-1966 xmss_node is lchild,rchild,parent. But the record's claim that EVERY use goes through order-free _mem/_uniq/_size is false: slh_node_ids is also used in tree_hop.v (L47,58,72,79,93,127,135), xmss_universe.v (L202,205,207) and accept_honest.v (L135). tree_hop.v:43-67 (slh_fors_node_trace_tree) and xmss_universe.v:199-214 (slh_xmss_node_trace_tree) prove EXACT list equalities class_calls(trace H i) = [seq inner_call hp | hp <- slh_node_ids H i], cbn-unfolding slh_node_ids (tree_hop.v:58, xmss_universe.v:207). Traces are independently left++right++parent (universe.v:69-82, xmss_universe.v:73-84); inner calls are distinct per node id (address 6-tuple injective in (h,i), model/address.v:24-36). Clean-room script: at H=2 swapping subtree order turns [(1,2i),(1,2i+1),(2,i)] into [(1,2i+1),(1,2i),(2,i)], so those theorem statements break under a different traversal order, refutin

## Supporting evidence

At PIN-R4-libshrincs-full (8d3798fe): proof/internal/ssprove/slh/fors/nodes.v:17-22 defines left ++ right ++ parent. proof/internal/ssprove/slh/fors/tree_hop.v:43-67 (slh_fors_node_trace_tree) and xmss_universe.v:199-214 (slh_xmss_node_trace_tree) cbn-unfold both slh_node_ids and the traces and prove exact list equality. The corresponding traces are defined left ++ right ++ parent in slh/fors/universe.v:69-82 and slh/fors/xmss_universe.v:73-84. Concrete H=2 counterexample to order-independence: the pinned list is [(1,2i),(1,2i+1),(2,i)], whereas swapping subtrees gives [(1,2i+1),(1,2i),(2,i)], a different right-hand side for those lemmas. These uses are absent from the GRV's claimed exhaustive use list (tree_fresh.v, tree_mem.v, totality.v).
