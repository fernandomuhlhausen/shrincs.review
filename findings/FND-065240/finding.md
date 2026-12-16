---
id: FND-065240
type: finding
title: Graveyard record mischaracterizes BXMSS-only mutant's effect on UXMSS signatures
summary: The graveyard record incorrectly states a BXMSS-only leaf equality would reject all but the last UXMSS signature. The correct analysis shows it would reject only the first D-2 signatures for depth D, accepting the last two.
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
  lines: 2418-2426
  symbol: fxmss_sign leaf condition with the unbalanced disjunction
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2418-L2426
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3123-3131
  symbol: 'Selector: UXMSS leaves at two height families, BXMSS leaves at one'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3123-L3131
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2241-2266
  symbol: UXMSS exhausts after depth + 1 signatures; BXMSS keeps a constant size
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2241-L2266
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3316-3320
  symbol: Verifier body length scales with leaf_depth, so spine frames are shorter
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3316-L3320
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1836-1852
  symbol: Reference fxmss_sign assertions
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1836-L1852
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-uxmss
- type: about
  target: CON-bxmss
- type: about
  target: CON-fxmss
- type: cites
  target: GRV-008921
finding_type: discrepancy
claim: The graveyard record GRV-008921 claims a hypothetical BXMSS-only leaf equality would reject 'every UXMSS leaf with index 1, i.e. counters 0 through depth - 1 - all but the last signature of the key', which is false for depths D>=2; it would reject only counters 0 through D-2, accepting both the penultimate (counter D-1) and final (counter D) signatures.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-uxmss
- CON-bxmss
- CON-fxmss
claimed_severity: low
severity_argument: This is a low-severity discrepancy because it corrects a technical inaccuracy in a null-result record. The core security property (R1's disjunction) remains sound, and the error pertains only to a hypothetical, non-existent mutant's behavior.
assumptions:
- The pinned SHRINCS.md and impl/shrincs.py at commit 4a01ad55578d83931ffa4b29f6a8931691725a12 are correct.
- The leaf selector logic described in SHRINCS.md:3123-3127 is authoritative.
evidence: The leaf selector maps UXMSS counter c<D to (leaf_index=1, leaf_height=255-1-c) and c=D to (leaf_index=0, leaf_height=255-D). For the penultimate counter c=D-1, leaf_height=255-D, which satisfies the BXMSS equality 255-leaf_height == D. Thus, both the last two signatures pass, contradicting the graveyard's 'all but the last' claim. This is confirmed by multiple verifiers and a footnote at SHRINCS.md:3443.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-008921 via promoted misalignment MIS-000405. Overturns GRV-008921. No existing FND covers this specific mischaracterization.
task: TASK-909675
lease: LSE-044432
misalignment_origin:
  misalignment_id: MIS-000405
  graveyard_id: GRV-008921
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-008921) incorrectly claimed a BXMSS-only equality would reject all UXMSS spine leaves except the final one. It failed to account for the penultimate leaf's height being equal to the final leaf's height, making it also satisfy the equality.
---

## What the text says

In `SHRINCS.md` (lines 2418-2426), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) incorrectly claimed a BXMSS-only equality would reject all UXMSS spine leaves except the final one. It failed to account for the penultimate leaf's height being equal.

## The issue

The Prior graveyard analysis claims a hypothetical BXMSS-only leaf equality would reject 'every UXMSS leaf with index 1, i.e. counters 0 through depth - 1 - all but the last signature of the key', which is false for depths D>=2; it would reject only counters 0 through D-2, accepting both the penultimate (counter D-1) and final (counter D) signatures.

## Does it matter

This is a low-severity discrepancy because it corrects a technical inaccuracy in a null-result record. The core security property (R1's disjunction) remains sound, and the error pertains only to a hypothetical, non-existent mutant's behavior.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008921`
- **Misalignment ID:** `MIS-000405`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model (GRV-008921) incorrectly claimed a BXMSS-only equality would reject all UXMSS spine leaves except the final one. It failed to account for the penultimate leaf's height being equal to the final leaf's height, making it also satisfy the equality.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record is right that R1's own disjunction admits UXMSS leaves, but wrong about the exact effect of the proposed bad port. At UXMSS depth D, penultimate counter D-1 is (index 1, height 255-D), so it satisfies the BXMSS equality and is not rejected. Only counters 0 through D-2 fail for D>=2; at D=1 both stateful leaves pass. There is no source defect to fix, but the graveyard record's completeness/exhaustion claim must be corrected.

Independent confirmations: nemotron-3-ultra: Verified against pinned sources. The selector (SHRINCS.md:3123-3127; impl/shrincs.py:1774-1778) maps UXMSS counter D-1 to (1, 255-D) and counter D to (0, 255-D). Both satisfy the BXMSS equality 255-leaf_height == D. The footnote at SHRINCS.md:3443 confirms 'The last two UXMSS leaves are both at equal depth'. For D>=2, only counters 0..D-2 fail; for D=1 both pass. The graveyard record's claims 'every spine leaf', 'all but the last', and 'exhausted after a single signature' are incorrect. | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:3123-3127 maps UXMSS counter c<D to (1,255-1-c) and c=D to (0,255-D); impl/shrincs.py:1774-1778 is identical. At c=D-1, the height is therefore 255-D, so the BXMSS-only equality accepts the penultimate index-1 leaf as well as the final leaf. SHRINCS.md:3443 independently confirms their equal depth. My clean-room enumeration of every D=1..255 found accepted counters D-1 and D (both counters when D=1), with only 0..D-2 rejected. For D=2, c0/c1/c2 are (1,254)/(1,253)/(0,253), so only c0 fails. This refutes the record's 'every spine leaf', 'all but the last', and single-signature-exhaustion claims (GRV-008921.md:5,36-37,118-124). R1's actual disjunction is correct (SHRINCS.md:2419-2426; impl/shrincs.py:1289-1297); the reproduced defect is the graveyard record's false failure-set and consequence characterization, supporting misalignment.

## Supporting evidence

Pinned files: /work/pins/PIN-R1-bip/SHRINCS.md:2419-2426 (fxmss_sign disjunction), 3123-3127 (selector), 3443 (last two leaves at equal depth); /work/pins/PIN-R1-bip/impl/shrincs.py:1289-1297 and 1774-1778. Concrete counterexample: tree_shape=UNBALANCED, tree_depth=2. The selector gives c0=(1,254), for which 255-254=1 != 2; c1=(1,253), for which 255-253=2; and c2=(0,253), also 2. A BXMSS-equality mutant therefore rejects only c0 and accepts both c1 and c2, contradicting 'all but the last'. At D=255, c254=(1,0) and c255=(0,0) both pass, while c0..c253 fail.
