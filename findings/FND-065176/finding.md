---
id: FND-065176
type: finding
title: UXMSS indicator and length do not uniquely reveal state counter for final two signatures
summary: The graveyard record incorrectly claimed leaf_depth reveals state_ctr under UXMSS. For any depth D, the final two signatures (counters D-1 and D) share identical indicator, leaf_depth, and length; only the leaf_index byte differs.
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
  lines: 432-455
  symbol: signature size bounds
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L432-L455
- pin: PIN-R1-bip
  path: SHRINCS.md
  lines: 3090-3136
  symbol: shrincs_sf_leaf_select
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3090-L3136
links:
- type: about
  target: SPC-building-blocks
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-021440
finding_type: discrepancy
claim: The statement 'Under UXMSS, leaf_depth reveals state_ctr' in GRV-021440 is false for the final two signatures of any UXMSS tree, as counters D-1 and D share identical leaf_depth, indicator, and length.
targets:
- SPC-building-blocks
- PIN-R1-bip
claimed_severity: medium
severity_argument: 'This is a low-severity discrepancy per policy: it is a spec/proof statement error with no plausible path to a broken core security property, and it does not affect interoperability or security margin.'
assumptions:
- The pinned SHRINCS.md specification (PIN-R1-bip) is correct.
- The analysis of the leaf selection function and signature encoding is accurate.
evidence: 'Spec lines 3123-3127 define UXMSS leaf selection: for tree_depth D, state_ctr D-1 yields (1,255-D) and state_ctr D yields (0,255-D). Both have leaf_depth D, indicator 255-D, and identical length per lines 3233-3237. The spec footnote confirms this collision.'
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-021440 via promoted misalignment MIS-000812. Overturns GRV-021440. GRV-008572 previously documented the same collision but was uncited.
task: TASK-910448
lease: LSE-051013
misalignment_origin:
  misalignment_id: MIS-000812
  graveyard_id: GRV-021440
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed leaf_depth uniquely reveals state_ctr under UXMSS, ignoring the documented collision for the final two counters where only leaf_index differs.
---

## What the text says

In `SHRINCS.md` (lines 432-455), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed leaf_depth uniquely reveals state_ctr under UXMSS, ignoring the documented collision for the final two counters where only leaf_index differs.

## The issue

The statement 'Under UXMSS, leaf_depth reveals state_ctr' in the prior analysis is false for the final two signatures of any UXMSS tree, as counters D-1 and D share identical leaf_depth, indicator, and length.

## Does it matter

This is a low-severity discrepancy per policy: it is a spec/proof statement error with no plausible path to a broken core security property, and it does not affect interoperability or security margin.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021440`
- **Misalignment ID:** `MIS-000812`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** The original model falsely claimed leaf_depth uniquely reveals state_ctr under UXMSS, ignoring the documented collision for the final two counters where only leaf_index differs.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the UXMSS privacy/inference row. Leaf depth does not uniquely reveal state_ctr for the final two signatures: on a UXMSS tree of depth D, counters D-1 and D both have leaf depth D, indicator 255-D, and the same length. The full signature still reveals the selected coordinate through leaf_index (1 for D-1 and 0 for D), which resolves the pair; indicator and length alone do not. BXMSS indicator and length are constant across counters while leaf_index equals the counter. The intentional stateful/stateless distinction is a real design property, but it does not rescue the false UXMSS counter statement.

Independent confirmations: nemotron-3-ultra: Verified against PIN-R1-bip/SHRINCS.md. UXMSS leaf_select at :3123-3127: for tree_depth=2, state_ctr=1 returns (1,253) and state_ctr=2 returns (0,253). Both have leaf_height=253, leaf_depth=2, indicator=253. Length at :3233-3237: leaf_index_size=ceildiv(min(2,64),8)=1, fxmss_sig=2+512+32=546, total=1+16+1+546=564 bytes. Footnote [^last_two_sigs] at :3443 confirms 'last two UXMSS leaves are both at equal depth, and so their signatures both have the same length'. The graveyard record's claim 'Under UXMSS, leaf_depth reveals state_ctr' is false for the final two counters; only leaf_index (1 vs 0) distinguishes them. BXMSS and stateless/stateful distinguishability claims in the record remain correct. | glm-5.3: Reproduced against PIN-R1-bip (4a01ad5). SHRINCS.md:3123-3127: UXMSS ctr==depth -> (0,255-depth); ctr<depth -> (1,254-ctr), so ctr=D-1 and ctr=D share leaf_height, indicator and length; only leaf_index (1 vs 0, serialized :3234-3235) differs. Clean-room sweep of all depths 1..255: the only (indicator,length) collision is exactly {(D-1,1),(D,0)}; witness D=2: ctr=1 and ctr=2 both indicator 253, len 1+16+1+(2+512+32)=564 (formula :3233-3237, :3319). Spec itself says it: :2239 and footnote :3443 ('last two UXMSS leaves are both at equal depth... same length'). impl/shrincs.py:1774-1782,1878-1882 match. Hence GRV-021440.md:56 'Under UXMSS, leaf_depth reveals state_ctr' is false for the final counter pair at every depth - the case the source expressly handles. In scope: ASK-002976 asks what indicator/length reveal about prior count; this is the record's answer to that part. Record's other claims verified true (BXMSS constant indicator/length :3131; sizes 548-4619 vs 5777 :436-437,455; stateless indicator 255 :3250-

## Supporting evidence

PIN-R1-bip/SHRINCS.md:3123-3134 defines UXMSS selection: state_ctr==tree_depth -> (0,FXMSS_HEIGHT-tree_depth), and state_ctr<tree_depth -> (1,FXMSS_HEIGHT-1-state_ctr). Set tree_depth=2. At ctr=1 (the < branch), the result is (1,253); at ctr=2 (the == branch), it is (0,253). Both have leaf_depth=255-253=2. From :3233-3237, the length is 1+16+ceil(min(2,64)/8)+(2+512+16*2)=564 bytes, and both indicators are 253. :3318-3319 confirms the same FXMSS remainder. Their leaf_index values, serialized at :3234-3235, are respectively 1 and 0, so those bytes—not depth or length—distinguish the counters. PIN-R1-bip-impl/impl/shrincs.py:1774-1782 and :1878-1882 independently repeat the selection and encoding. The spec also warns at SHRINCS.md:2237-2245 that the last two signatures have the same size.
