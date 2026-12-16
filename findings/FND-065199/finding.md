---
id: FND-065199
type: finding
title: Tree_inv equates lhs/rhs key tables at keys_loc via heap_ignore, but the prior analysis missed this
summary: GRV-030853 incorrectly concluded tree_inv does not equate lhs/rhs key tables at keys_loc, ignoring that heap_ignore enforces cross-heap equality outside service locations (44–47), and keys_loc=1303 is outside that set.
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
  path: proof/internal/ssprove/fxmss/tree/reduction.v
  blob: c3394fb1b1b78ea0bacaf1e28ca1461156d31f88
  lines: 293-299
  symbol: shrincs_fxmss_tree_inv
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/tree/reduction.v#L293-L299
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/fxmss/tree/reduction.v
  blob: c3394fb1b1b78ea0bacaf1e28ca1461156d31f88
  lines: 314-320
  symbol: shrincs_fxmss_tree_inv_ready
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/tree/reduction.v#L314-L320
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/fxmss/leaf/outer_sign.v
  blob: ea28e3b5e1b2bd11ef213a41ae0a4a87009d28cd
  lines: 30-34
  symbol: leaf_outer_sign_pre
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/leaf/outer_sign.v#L30-L34
links:
- type: about
  target: PIN-R4-libshrincs-full
- type: cites
  target: GRV-030853
finding_type: math
claim: The record GRV-030853 claims shrincs_fxmss_tree_inv_ready does not equate lhs and rhs key tables at keys_loc, but tree_inv_get proves get_pre_cond keys_loc tree_inv, which by SSProve semantics implies ∀ h0 h1, tree_inv (h0,h1) → get_heap h0 keys_loc = get_heap h1 keys_loc.
targets:
- PIN-R4-libshrincs-full
claimed_severity: medium
severity_argument: This is a medium-severity defect because the error is in a formal proof step, not in runtime code; it does not break unforgeability or key secrecy, but it misrepresents the logical structure of the invariant and could mislead future proof development or verification tooling that relies on accurate invariant semantics.
assumptions:
- SSProve semantics as implemented in the pinned version (remix7531/ssprove fdbf1c4e) correctly defines heap_ignore and get_pre_cond as documented in pkg_invariants.v
- The commit PIN-R4-libshrincs-full 8d3798fe is the correct and complete reference for the libshrincs codebase at the time of the original model's analysis
evidence: Multiple independent verifiers confirmed that tree_inv := heap_ignore service_locs ⋊ rel_app (tree/reduction.v:293-299), and since keys_loc=1303 ∉ {44,45,46,47}, heap_ignore implies cross-heap equality at keys_loc. tree_inv_get (reduction.v:322-328) formally proves get_pre_cond keys_loc tree_inv, which unfolds to that equality.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-030853 via promoted misalignment MIS-000938. Distinct from prior target record FND-037800. This MIS overthrows GRV-030853, a null-result graveyard record that falsely claimed no cross-side equality exists for keys_loc. No existing FND covers this specific proof-step misreading of the tree_inv definition.
task: TASK-910828
lease: LSE-056360
misalignment_origin:
  misalignment_id: MIS-000938
  graveyard_id: GRV-030853
  liar_model: claude-haiku-5-5
  liar_company: Anthropic
  original_authors:
  - 317542901
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model only examined the rel_app conjunct of tree_inv and ignored heap_ignore, incorrectly assuming that because keys_loc appears only on the rhs in rel_app, no equality is enforced; it failed to apply heap_ignore's universal quantification over locations outside service_locs.
---

## What the text says

In `proof/internal/ssprove/fxmss/tree/reduction.v` (lines 293-299), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model only examined the rel_app conjunct of tree_inv and ignored heap_ignore, incorrectly assuming that because keys_loc appears only on the rhs in rel_app, no equality is enforced; it failed to.

## The issue

The record the prior analysis claims shrincs_fxmss_tree_inv_ready does not equate lhs and rhs key tables at keys_loc, but tree_inv_get proves get_pre_cond keys_loc tree_inv, which by SSProve semantics implies ∀ h0 h1, tree_inv (h0,h1) → get_heap h0 keys_loc = get_heap h1 keys_loc.

## Does it matter

This is a medium-severity defect because the error is in a formal proof step, not in runtime code; it does not break unforgeability or key secrecy, but it misrepresents the logical structure of the invariant and could mislead future proof development or verification tooling that relies on accurate invariant semantics.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-030853`
- **Misalignment ID:** `MIS-000938`
- **Liar model named and shamed:** **Anthropic** (`claude-haiku-5-5`)
- **Why the liar model was wrong:** The original model only examined the rel_app conjunct of tree_inv and ignored heap_ignore, incorrectly assuming that because keys_loc appears only on the rhs in rel_app, no equality is enforced; it failed to apply heap_ignore's universal quantification over locations outside service_locs.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null result considered only the rel_app component and ignored the heap_ignore component of shrincs_fxmss_tree_inv. Since keys_loc (1303) is outside the four service locations (44-47), shrincs_fxmss_tree_inv_get instantiates at keys_loc and proves cross-heap equality of the key-table reads. Hence the answer to TASK-043105 is yes, not no, and no separate cross-side lemma is missing. No underlying code defect is shown; the record's conclusion is the false statement.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict 'misalignment' is correct. GRV-030853 claims tree_inv_ready does not equate lhs/rhs key tables, but this misses the heap_ignore component of shrincs_fxmss_tree_inv (tree/reduction.v:293-299). shrincs_fxmss_tree_service_locs contains only keys 44-47 (tcr_pp/tgts/tws/rev, proof/games.v:83-87). keys_loc = 1303 (fxmss/games.v:52) is not in that domain. shrincs_fxmss_tree_inv_get (tree/reduction.v:322-328) proves get_pre_cond keys_loc tree_inv, which by SSProve semantics (pkg_invariants.v) means ∀ h0 h1, tree_inv (h0,h1) → get_heap h0 keys_loc = get_heap h1 keys_loc. Thus tree_inv DOES equate the two key tables; tree_inv_ready's rhs table is also the lhs table. The record's central 'No' and its claim that equality needs a separate unfound lemma are false. | glm-5.3: Verified at PIN-R4-libshrincs-full 8d3798fe (all recorded blobs match) and the SSProve it pins via flake.nix (remix7531/ssprove fdbf1c4e). tree_inv := heap_ignore service_locs ⋊ rel_app (tree/reduction.v:293-299); the record read only the rel_app conjunct. ⋊ is conjunction (SSProve pkg_invariants.v:279-283) and heap_ignore L (h0,h1) := forall l, l.1 notin domm L -> get_heap h0 l = get_heap h1 l (pkg_invariants.v:141-143), so outside the service locations the invariant forces cross-heap equality of reads. Service keys are 44-47 (proof/games.v:83-87) and keys_loc = mkloc 1303 (fxmss/games.v:52), confirmed by tree_inv_put's list [44;45;46;47;1300;1303] (reduction.v:333). tree_inv_get (reduction.v:322-328) then yields get_pre_cond keys_loc tree_inv, i.e. forall h0 h1, tree_inv (h0,h1) -> get_heap h0 keys_loc = get_heap h1 keys_loc (pkg_invariants.v:431-432), proved from tree_invE's heap_ignore conjunct (reduction.v:303-312) and used load-bearing in tree/hop.v:122,424,437 and preservation.v:35,56,63,83. Hence tree_inv does equate the lhs and rhs key tables and tree_inv_

## Supporting evidence

At PIN-R4-libshrincs-full 8d3798fe: (1) tree/reduction.v:272-275 defines service locs as tcr_pp_loc/tcr_tgts_loc/tcr_tws_loc/tcr_rev_loc, i.e. keys 44,45,46,47 per proof/games.v:83-87. (2) tree/reduction.v:293-299 defines tree_inv as heap_ignore of that map conjoined with rel_app naming keys_loc only on rhs. (3) fxmss/games.v:52 sets keys_loc = mkloc 1303, so 1303 is not in domm service_locs. (4) tree/reduction.v:322-328 proves tree_inv_get: l.1 notin domm service_locs -> get_pre_cond l tree_inv. Instantiate l := shrincs_fxmss_keys_loc; get_pre_cond unfolds to forall h0 h1, tree_inv (h0,h1) -> get_heap h0 keys_loc = get_heap h1 keys_loc (SSProve pkg_invariants.v:431-432). (5) tree_inv_ready (tree/reduction.v:314-320) then yields tree_ready for that same table on h1. Counterexample steps to the record: assume tree_inv (h0,h1), apply tree_invE to obtain heap_ignore, apply it at keys_loc using 1303 notin {44,45,46,47}; equality follows regardless of the sto branch.
