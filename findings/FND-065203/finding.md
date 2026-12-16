---
id: FND-065203
type: finding
title: The prior analysis falsely claims FORS routes honest-leaf/corrupted-auth case to leaf hop instead of q4…
summary: The graveyard record incorrectly states that FORS handles the honest-leaf/corrupted-auth case via leaf hop or acceptance; static verification shows it instead triggers slh_fors_inner_collision and q4 tree-hop via merkle_forged_collision's auth-disjunct, making the coverage…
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
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 466-478
  symbol: xmss_pubkey_from_sig
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L466-L478
links:
- type: about
  target: COD-libshrincs-full-slh-hypertree
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-031244
finding_type: math
claim: 'GRV-031244 asserts: ''FORS routes this case to the leaf hop (GRV-027414)'' for the scenario where leaf'' = honest leaf but auth'' ≠ honest auth; this is false because slh_fors_leaf_collision requires secret'' ≠ honest secret (tree.v:234-237), so the case instead falls under slh_fors_inner_collision and q4 tree-hop.'
targets:
- COD-libshrincs-full-slh-hypertree
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: The defect is a mathematically incorrect routing claim in a core security proof component (FORS case analysis), which misrepresents how forged paths with equal leaf but corrupted auth are handled. While no soundness break occurs (the protocol remains secure), the misattribution undermines the correctness of the reduction argument and could mislead future proof engineering or formal verification efforts.
assumptions:
- The pinned commit 8d3798fe60f03e12ad71669e55e1e993d7737029 of libshrincs-full is the correct baseline for static analysis.
- The Rocq proof terms slh_fors_leaf_collision, slh_fors_inner_collision, merkle_forged_collision, and slh_tree_wit are used as defined in their respective source files.
evidence: Multiple independent verifiers confirmed that in tree.v:131-225, merkle_forged_collision accepts equal-leaf/corrupted-auth via its auth-disjunct (L133-134), yielding an inner-node collision; slh_fors_component_collision (L254-304) classifies this as slh_fors_inner_collision; roots.v:59-110 confirms classification; tree_wit.v:63-103 builds a candidate satisfying slh_tree_check; tree_hop_ok.v:116-122 installs it as q4 witness. The leaf hop's secret-difference premise (tree.v:234-237) is not met.
finder_confidence: 0.97
prior_art: Overturns graveyard record GRV-031244 via promoted misalignment MIS-000949. This MIS overturns GRV-031244, which falsely claimed FORS routes the equal-leaf/corrupted-auth case to leaf hop or acceptance. No existing FND covers this specific misclassification of FORS case routing in the hypertree reduction.
task: TASK-911105
lease: LSE-057651
misalignment_origin:
  misalignment_id: MIS-000949
  graveyard_id: GRV-031244
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 337476376
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assumed slh_tree_wit_fors (accept_honest.v:157) covers the equal-leaf case, but that lemma assumes leaf' ≠ honest leaf; the equal-leaf/corrupted-auth case instead activates merkle_forged_collision's auth-disjunct and routes to slh_fors_inner_collision and q4, not leaf hop.
---

## What the text says

In `proof/spec.v` (lines 466-478), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assumed slh_tree_wit_fors (accept_honest.v:157) covers the equal-leaf case, but that lemma assumes leaf' ≠ honest leaf; the equal-leaf/corrupted-auth case instead activates merkle_forged_collision's auth-disjunct and routes to slh_fors_inner_collision and q4.

## The issue

The prior analysis asserts: 'FORS routes this case to the leaf hop (the prior analysis)' for the scenario where leaf' = honest leaf but auth' ≠ honest auth; this is false because slh_fors_leaf_collision requires secret' ≠ honest secret (tree.v:234-237), so the case instead falls under slh_fors_inner_collision and q4 tree-hop.

## Does it matter

The defect is a mathematically incorrect routing claim in a core security proof component (FORS case analysis), which misrepresents how forged paths with equal leaf but corrupted auth are handled. While no soundness break occurs (the protocol remains secure), the misattribution undermines the correctness of the reduction argument and could mislead future proof engineering or.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-031244`
- **Misalignment ID:** `MIS-000949`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly assumed slh_tree_wit_fors (accept_honest.v:157) covers the equal-leaf case, but that lemma assumes leaf' ≠ honest leaf; the equal-leaf/corrupted-auth case instead activates merkle_forged_collision's auth-disjunct and routes to slh_fors_inner_collision and q4, not leaf hop.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null result is repairable, but the record's FORS explanation is false. With the honest leaf secret and a corrupted auth path that rejoins the honest root, slh_fors_leaf_collision is impossible because it requires secret' != honest secret (tree.v:234-237). Instead merkle_forged_collision fires via its auth' != honest-auth disjunct (tree.v:131-225), roots.v classifies slh_fors_inner_collision, and the level-k slh_fors_cand candidate satisfies slh_tree_check, so slh_tree_wit/q4 handles it. The record should cite that path collision, not claim leaf hop or acceptance only. The defect is the record's false coverage statement, not a demonstrated Rocq soundness break.

Independent confirmations: nemotron-3-ultra: The graveyard record claims FORS routes the honest-leaf/corrupted-auth case to the leaf hop or acceptance (GRV-027414). This is false. At tree.v:131-225, merkle_forged_collision accepts leaf'=leaf with auth'!=honest auth via the disjunct at L133-134 and yields an inner-node collision. At tree.v:290-304, slh_fors_component_collision returns slh_fors_inner_collision (right disjunct) when secret'=honest_secret but auth' differs. At roots.v:59-116, slh_fors_forgery_classify classifies this as the second disjunct with slh_fors_inner_collision. At tree_wit.v:63-103, slh_fors_cand builds per-level candidates and slh_tree_wit checks them via slh_tree_check. At tree_hop_ok.v:116-122, slh_tree_hop installs slh_tree_wit as the q4 tree-hop witness. The equal-leaf/corrupted-auth case is handled by the q4 union tree-class hop, not the leaf hop or acceptance. The hypertree half (layer.v:290-348) is correctly analyzed in the record. The defect is the record's false FORS coverage statement. | kimi-k3.1-pro: At 8d3798fe60f03e12ad71669e55e1e993d7737029 (paths below under proof/internal/ssprove/slh/), the hypertree description is accurate (hypertree/layer.v:290-302,309-344), but the FORS conclusion is not. fors/accept_honest.v:157-166 assumes a different leaf image, so it does not cover the asked case. With the honest secret/leaf and changed auth, fors/tree.v:131-142,166-225 still yields unequal ordered inputs hashing to the honest parent; tree.v:288-304 takes the inner-collision branch, whereas slh_fors_leaf_collision requires secret' != honest (tree.v:234-237; live q7 test at leaf_hop.v:258-264). roots.v:59-67,96-110 supplies the root-matching component classification. T

## Supporting evidence

At 8d3798fe: tree.v:131-225,234-237,254-318; roots.v:59-67,96-110; tree_wit.v:63-85,90-103; tree_hop_ok.v:116-122; accept_honest.v:114-137,141-153,157-184. Counterexample: keep the honest FORS secret and leaf image, replace auth with a different path that recovers the honest root, and choose the first bad level k from merkle_forged_collision; the candidate's target (slh_fors_inner_in), message difference (merkle_inputs_inj + slh_fors_message_inj), and hash equality all hold, so q4 fires while the leaf hop's secret inequality is false.
