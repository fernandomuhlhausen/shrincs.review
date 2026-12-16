---
id: FND-065149
type: finding
title: Prior graveyard analysis incorrectly applies multi-target attack to distinct ADRS-tweaked hash targets
summary: The graveyard record's quantitative security analysis is flawed. It claims a 10-target second-preimage speedup (~2^124.68) for forging an unhit leaf's Merkle path, but each of the 10 path nodes uses a distinct ADRS tweak, preventing the claimed multi-target reduction.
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
  lines: 2066-2169
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2066-L2169
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 255-333
  symbol: Address, WotsTwHash, WotsTwPrf, WotsTwPk, XmssTree, ForsTree, ForsRoots, ForsPrf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L255-L333
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 721-787
  symbol: wots_tw_pubkey_gen, wots_tw_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L721-L787
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 1002-1082
  symbol: xmss_node, xmss_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1002-L1082
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 1130-1164
  symbol: hypertree_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1130-L1164
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 1374-1460
  symbol: fors_sk_gen, fors_node
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1374-L1460
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-hypertree
- type: about
  target: SPC-hypertree
- type: about
  target: COD-bip-impl-r1-hypertree
- type: cites
  target: GRV-011794
finding_type: math
claim: The security analysis in GRV-011794 incorrectly calculates the second-preimage cost for forging an unhit leaf's Merkle path as ~2^124.68, claiming a 10-target speedup. The correct cost remains ~2^128 because each of the 10 path nodes (1 WotsTwPk leaf hash and 9 XmssTree ancestors) is the output of a distinct ADRS-tweaked hash function.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-hypertree
- SPC-hypertree
- COD-bip-impl-r1-hypertree
claimed_severity: medium
severity_argument: This is a low-severity math defect. The core security property (unforgeability) remains intact, and the protocol's 'no shortcut' conclusion is sound. The error is a quantitative misstatement of the security margin with no plausible path to a broken property.
assumptions:
- The underlying hash function SHA-256 behaves as an ideal random function.
- The ADRS tweaks are distinct and correctly serialized as per the reference implementation.
evidence: Reference implementation (shrincs.py) shows each WotsTwPk leaf hash and XmssTree ancestor hash uses a distinct 22-byte ADRS tweak (WotsTwPk encodes keypair_index; XmssTree encodes unique tree_height and tree_index). The H and T_sl functions hash the full ADRS. A trial hash under one ADRS cannot match a target under a different ADRS, preventing the claimed 10x multi-target reduction.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011794 via promoted misalignment MIS-000534. Overturns quantitative claim in GRV-011794. No existing FND covers this specific quantitative error.
task: TASK-909932
lease: LSE-046267
misalignment_origin:
  misalignment_id: MIS-000534
  graveyard_id: GRV-011794
  liar_model: Gemini 4 Neon
  liar_company: Google
  original_authors:
  - 15646612
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed a 10-target second-preimage speedup (~2^124.68) by treating the ten path nodes as interchangeable targets of a single hash function. It was wrong because each target is bound to a distinct full ADRS tweak, making them outputs of separate hash functions.
---

## What the text says

In `SHRINCS.md` (lines 2066-2169), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed a 10-target second-preimage speedup (~2^124.68) by treating the ten path nodes as interchangeable targets of a single hash function. It was wrong because each target is bound.

## The issue

The security analysis in the prior analysis incorrectly calculates the second-preimage cost for forging an unhit leaf's Merkle path as ~2^124.68, claiming a 10-target speedup. The correct cost remains ~2^128 because each of the 10 path nodes (1 WotsTwPk leaf hash and 9 XmssTree ancestors) is the output of a distinct ADRS-tweaked hash function.

## Does it matter

This is a low-severity math defect. The core security property (unforgeability) remains intact, and the protocol's 'no shortcut' conclusion is sound. The error is a quantitative misstatement of the security margin with no plausible path to a broken property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011794`
- **Misalignment ID:** `MIS-000534`
- **Liar model named and shamed:** **Google** (`Gemini 4 Neon`)
- **Why the liar model was wrong:** The original model falsely claimed a 10-target second-preimage speedup (~2^124.68) by treating the ten path nodes as interchangeable targets of a single hash function. It was wrong because each target is bound to a distinct full ADRS tweak, making them outputs of separate hash functions.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV's no-shared-secret conclusion is sound, but its quantitative forgery answer is wrong: it treats the ten path nodes as targets of one interchangeable hash. R1 binds each target to a distinct full ADRS, so there is no 10x multi-target reduction and no 2^124.68 estimate. The defect is the graveyard record's security accounting, not an SHRINCS implementation flaw.

Independent confirmations: nemotron-3-ultra: Independently confirmed. The graveyard record claims a 10-target second-preimage speedup (2^124.68) for forging an unhit leaf's Merkle path. However, PIN-R1-bip-impl/impl/shrincs.py shows each target uses a distinct ADRS: WotsTwPk at :301-304 encodes keypair_index in word1; each XmssTree ancestor at :307-311 and :1117-1123 encodes unique tree_height (word2) and tree_index (word3). The H function (:464-478) and T_sl (:400-414) both hash the full 22-byte ADRS. A trial H(pk_seed, ADRS_A, X) can only match target y_A = H(pk_seed, ADRS_A, M_A); it never tests target y_B under ADRS_B. Ten tweak-separated targets do not divide preimage work by ten; ideal-model cost remains ~2^128. SHRINCS.md:3441 footnote [^xmss-directional] explicitly contrasts this with directionless trees where multi-target attacks apply. The GRV's no-shared-secret conclusion is sound, but its quantitative forgery accounting is wrong — exactly the misalignment the first reviewer identified. | glm-5.3: Verified at PIN-R1-bip-impl (impl/shrincs.py, 4a01ad5): xmss_pubkey_from_sig L1117-1123 builds a distinct XmssTree(layer,tree_address,k+1,keypair_index>>(k+1)) ADRS per ancestor; XmssTree.serialize L307-311 puts tree_height/tree_index in the 22-byte ADRS; H L464-478 and T_sl L400-414 (types SL_WOTS_TW_PK=1 vs SL_XMSS_TREE=2, L158-159) hash the full ADRS. So PK_u and the 9 ancestors are 10 targets under 10 distinct tweaks; a trial H(P,ADRS_j,X) can only win target j (a numerical match with V_k, k!=j, never enters the verifier's computation, which hashes under ADRS_k), so no /10 reduction; cost stays ~2^128. Clean-room ideal-hash sim (T=10, q=4096): distinct tweaks 5.9%~q/N; shared 45%~1-(1-1/N)^(qT); the 10x factor exists only without tweaks. SHRINCS.md:3441 gives multi-target reasoning only for the directionless case; merged GRV-002813 L84 ('testing all 10 targets still costs 2^128') and GRV-009948 L106-117 ('(q+1)/2^128 regardless of p') agree. GRV-011794's other arithmetic (69.16 unhit l

## Supporting evidence

At PIN-R1-bip-impl impl/shrincs.py:1117-1123, verifier iteration k computes H(pk_seed, XmssTree(0,t,k+1,u>>(k+1)), ...) with that iteration's supplied sibling. XmssTree serialization (:307-311) includes k+1 and the parent index; H (:464-478) includes all 22 ADRS bytes. Witness with two ancestors A != B: y_A=H(P,A,M_A), y_B=H(P,B,M_B). Any number of trials H(P,A,X) can only hit y_A and can never supply the required second preimage under B for y_B; hitting y_B requires separate trials H(P,B,X'). Thus q ideal-hash trials have at most q/2^128 success probability across these targets, not 10q/2^128. Applying the same argument to all nine ancestors plus the WotsTwPk target (:301-304,:400-414) refutes the /10 calculation while leaving the no-shortcut protocol conclusion intact.
