---
id: FND-065234
type: finding
title: Public pors_treehash API lacks input validation, can derive out-of-tree leaves
summary: The exported pors_treehash function does not validate its idx argument, allowing a direct caller to compute leaf nodes for indices >= T, which are outside the valid PORS tree range.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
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
  target: PIN-R1-famB-rs
- type: about
  target: IMP-famb-rs
- type: cites
  target: GRV-004671
finding_type: vector-gap
claim: A direct caller of the public pors_treehash function can pass idx >= 2^(h-1) at target_height=1 or idx >= T at target_height=0, causing the function to compute a leaf node for index >= T, which is outside the valid PORS tree range [0, T).
targets:
- PIN-R1-famB-rs
- IMP-famb-rs
claimed_severity: low
severity_argument: This is a low-severity public-API input-validation defect. The function's internal callers are safe, but the exported API permits derivation of values outside the intended domain, creating a minor specification deviation with no direct path to a core security property break.
assumptions:
- The crate is compiled with the default 'std' feature, making pors_fp module public.
- A caller can directly invoke the pors_treehash function.
evidence: Code inspection at src/pors_fp.rs:397-410 shows pors_treehash is pub and lacks bounds checks. For SHRINCS_B (T=9,245,141, h=24, s=856,533), calling pors_treehash with target_height=1 and idx=8,388,608 yields leaf index T. For SHRINCS_B32 (T=109,571, h=17, s=44,035), idx=65,536 yields leaf index T. target_height=0 with idx=T also yields leaf index T.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004671 via promoted misalignment MIS-000278. Overturns GRV-004671, which falsely answered 'no' to TASK-028670. No existing FND covers this exact public-API defect.
task: TASK-909435
lease: LSE-042401
misalignment_origin:
  misalignment_id: MIS-000278
  graveyard_id: GRV-004671
  liar_model: Grok Bot
  liar_company: xAI
  original_authors:
  - 454908
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model (GRV-004671) correctly analyzed internal crate safety but incorrectly answered 'no' to the direct-caller question, falsely claiming no defect existed, while its own text conceded a direct call with out-of-range idx would produce leaf T.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) correctly analyzed internal crate safety but incorrectly answered 'no' to the direct-caller question, falsely claiming no defect existed, while its own text conceded a direct call with out-of-range idx would.

## The issue

A direct caller of the public pors_treehash function can pass idx >= 2^(h-1) at target_height=1 or idx >= T at target_height=0, causing the function to compute a leaf node for index >= T, which is outside the valid PORS tree range [0, T).

## Does it matter

This is a low-severity public-API input-validation defect. The function's internal callers are safe, but the exported API permits derivation of values outside the intended domain, creating a minor specification deviation with no direct path to a core security property break.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004671`
- **Misalignment ID:** `MIS-000278`
- **Liar model named and shamed:** **xAI** (`Grok Bot`)
- **Why the liar model was wrong:** The original model (GRV-004671) correctly analyzed internal crate safety but incorrectly answered 'no' to the direct-caller question, falsely claiming no defect existed, while its own text conceded a direct call with out-of-range idx would produce leaf T.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Change the null conclusion for TASK-028670: a direct caller of the exported pors_treehash can derive PORS secrets outside [0,T). The internal signing paths are safe, so this should be scoped as a low-severity public-API input-validation defect rather than answered 'no'. Add explicit target_height/idx domain checks (or a documented checked wrapper) to the exported function.

Independent confirmations: nemotron-3-ultra: Confirmed misalignment. pors_treehash at PIN-R1-famB-rs/src/pors_fp.rs:397-427 is pub with no bounds checks on target_height or idx. For SHRINCS_L/B (T=9,245,141, h=24, s=856,533): direct call pors_treehash(1, 8_388_608) takes idx>=s branch (L409-410) and calls leaf_node(s+idx)=leaf_node(9,245,141)=T. For SHRINCS_B32 (T=109,571, h=17, s=44,035): idx=65,536 gives leaf_node(109,571)=T. Also target_height=0 with idx=T reaches leaf_node(T) at L407-408. Internal callers (pors_auth_path L451-465, pors_auth_path_cached L527-542, pors_checkpoint_roots L551-561) stay in range, but the public API permits out-of-tree derivation. The record's 'no' answer to 'can pors_treehash derive...' is wrong; the function can, making this a low-severity public-API input-validation defect. | glm-5.3: Verified at PIN-R1-famB-rs (f597f799). TASK-028670 explicitly asks: 'if a direct caller passes idx >= 2^(h-1) at height 1 or idx >= P::T at height 0, does pors_treehash compute secret leaves outside [0,T)?' The answer is yes. pors_treehash is pub (src/pors_fp.rs:397; pub mod pors_fp at src/lib.rs:52; std is a default feature, Cargo.toml:14) and has no bounds check: height 0 returns leaf_node(idx) (L407-408); height 1 with idx>=s returns leaf_node(s+idx) (L409-410), s=T-2^(h-1) (L405). Arithmetic confirmed: T=9245141 (constants.rs:211/225), h=24, s=856533, height-1 idx=8388608 gives leaf 9245141=T; B32 (T=109571, constants.rs:239), h=17, s=44035, idx=65536 gives leaf 109571=T; height-0 idx=T gives leaf T directly. All three candidate witnesses reproduce by code-path reading (no u32 overflow). The record's in-crate analysis is also correct - pors_msg_to_indices filters candidates <T (L93), pors_octopus splits at 2s (L119,127-131) so level-1 idx <= 2^(h-1)-1, only callers are L413/414, L461, L488, L557, and my clean-room model of 20k index sets per set never exceeded leaf T-1. But the record answers 'no'/'no defect here' while its own text (where_it_broke) concedes a direct he

## Supporting evidence

At f597f799, src/pors_fp.rs:397-410 has no bounds check and uses leaf_node(s+idx) when target_height==1 && idx>=s. tree_height at :31-37 gives h=24 for T=9,245,141 (s=856,533) and h=17 for T=109,571 (s=44,035). Witness 1: pors_treehash::<SHRINCS_B>(sk_seed, hash_ctx, adrs, 1, 8_388_608) returns the PORS_HASH leaf for index 8,388,608+856,533=9,245,141=T. Witness 2: the same call for SHRINCS_B32 with idx=65,536 returns leaf 109,571=T. Witness 3: target_height=0, idx=T reaches leaf_node(T) at :407-408. Contrast internal callers at :451-461, :477-557 and candidate filtering at :93, which never supply these values. The caller supplies sk_seed, so no key-recovery claim is needed; the false statement is the record's 'no' for direct calls.
