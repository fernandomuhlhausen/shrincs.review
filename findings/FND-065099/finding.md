---
id: FND-065099
type: finding
title: The prior analysis's 'only leaf>=512' classification is false; in-range FORS/XMSS slice mismatch can reuse…
summary: The graveyard record incorrectly claims only leaf values >=512 cause WOTS-TW key reuse in mis-sliced implementations. Counterexamples show in-range leaf values (<512) with mismatched top9/low9 slices can reuse the same layer-0 WOTS-TW key to sign different FORS instances.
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
  lines: 439-462
  symbol: Stateless constants (SPHX_TREE_INDEX_BITS, digest field sizes, m = 24)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L439-L462
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 512-518
  symbol: Entry assertions are normative; implementations need not check them at run time
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L512-L518
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 665-673
  symbol: Stateless ADRS format
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L665-L673
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1993-2063
  symbol: xmss_sign, xmss_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1993-L2063
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2104-2165
  symbol: hypertree_sign, hypertree_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2104-L2165
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2804-2818
  symbol: slh_dsa_digest_message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2804-L2818
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2851-2875
  symbol: slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2851-L2875
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 138-146
  symbol: SPHX_TREE_INDEX_BITS, SPHX_DIGEST_*_SIZE
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L138-L146
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 256-334
  symbol: Address.pack, WotsTw*, XmssTree, Fors*
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L256-L334
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1044-1201
  symbol: xmss_sign, xmss_pubkey_from_sig, hypertree_sign, hypertree_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1044-L1201
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1558-1641
  symbol: slh_dsa_digest_message, slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1558-L1641
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: SPC-hypertree
- type: about
  target: SPC-stateless-parameters
- type: about
  target: SPC-slh-dsa
- type: about
  target: SPC-adrs
- type: about
  target: COD-bip-impl-slh-dsa
- type: cites
  target: GRV-004979
finding_type: ambiguity
claim: GRV-004979's categorical claim 'only a leaf of 512 or more makes a mis-slice reuse a WOTS-TW key' is false. A hypothetical implementation that slices the 9-bit leaf field differently for FORS (top9 bits) vs XMSS (low9 bits) can reuse the same layer-0 WOTS-TW key for two different FORS instances even when both derived leaf indices are <512.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- COD-bip-impl-r1-hypertree
- SPC-hypertree
- SPC-stateless-parameters
- SPC-slh-dsa
- SPC-adrs
- COD-bip-impl-slh-dsa
claimed_severity: medium
severity_argument: 'This is a low-severity spec ambiguity/discrepancy: the original record makes an incorrect categorical security claim about implementation hazards, but R1 itself is safe. The defect is a misleading classification that could cause incorrect security analysis of non-compliant implementations.'
assumptions:
- A hypothetical non-compliant implementation slices the 9-bit leaf field differently for FORS and XMSS
- The implementation uses raw_leaf>>7 for FORS keypair_index and raw_leaf%512 for XMSS leaf_index
evidence: 'Counterexample: digest bytes 0x0000 vs 0x0200 give XMSS leaf=0 (both), FORS keypair=0 vs 4 (both <512). Same WOTS key (0,T,0) signs FORS instances (T,0) and (T,4). Probability matches FORS-only unreduced case. GRV-004979''s own mask-8 row (leaves<256) also contradicts the ''only'' claim.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004979 via promoted misalignment MIS-000288. Overturns GRV-004979's false categorical claim. No existing FND covers this specific classification error.
task: TASK-909455
lease: LSE-042732
misalignment_origin:
  misalignment_id: MIS-000288
  graveyard_id: GRV-004979
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 15660621
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-004979 incorrectly claimed only leaf>=512 causes WOTS-TW key reuse in mis-sliced implementations. It overlooked that in-range leaf values with mismatched top9/low9 slices can also cause key reuse, as demonstrated by counterexamples.
---

## What the text says

In `SHRINCS.md` (lines 439-462), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly claimed only leaf>=512 causes WOTS-TW key reuse in mis-sliced implementations. It overlooked that in-range leaf values with mismatched top9/low9 slices can also cause key reuse, as demonstrated by.

## The issue

The prior analysis's categorical claim 'only a leaf of 512 or more makes a mis-slice reuse a WOTS-TW key' is false. A hypothetical implementation that slices the 9-bit leaf field differently for FORS (top9 bits) vs XMSS (low9 bits) can reuse the same layer-0 WOTS-TW key for two different FORS instances even when both derived leaf indices are <512.

## Does it matter

This is a low-severity spec ambiguity/discrepancy: the original record makes an incorrect categorical security claim about implementation hazards, but R1 itself is safe. The defect is a misleading classification that could cause incorrect security analysis of non-compliant implementations.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004979`
- **Misalignment ID:** `MIS-000288`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-004979 incorrectly claimed only leaf>=512 causes WOTS-TW key reuse in mis-sliced implementations. It overlooked that in-range leaf values with mismatched top9/low9 slices can also cause key reuse, as demonstrated by counterexamples.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-004979 should not teach reviewers that leaf>=512 is the only dangerous class. Any FORS/XMSS slice mismatch can make the FORS instance depend on digest bits absent from the WOTS key address; an in-range top9/low9 mismatch reuses a layer-0 WOTS-TW key exactly as the unreduced FORS-only case does. The record's own mask-8 row also reuses parent keys with leaves<256. R1 is not vulnerable because it uses one reduced leaf for both, but the 'only' conclusion is false.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'only a leaf of 512 or more makes a mis-slice reuse a WOTS-TW key' (GRV-004979.md:134-136). This is false. The pinned reference impl/shrincs.py shows: SPHX_XMSS_HEIGHT=9 (L140), slh_dsa_digest_message reduces leaf_index mod 512 (L1587-1588), and both fors_sign (L1462, keypair_index→FORS address word1 L319) and hypertree_sign→xmss_sign (L1158, leaf_index→keypair_index→WOTS-TW address word1 L304) use the same leaf_index in R1. A buggy port can slice differently: use low9 (mod 512) for XMSS and top9 (>>7) for FORS keypair_index. For digest leaf bytes 00 00 vs 02 00: XMSS leaf = 0 in both (in range), FORS keypair = 0 vs 4 (both in range <512). The same layer-0 WOTS-TW key (0,T,0) signs FORS instance (T,0) and (T,4) — two different values. Pair probability = 2^-36 * 2^-9 * 127/128 = 2^-45*127/128, matching the record's own FORS-only unreduced rate. The record's own table row 'layer mask 8 bits' (L231, 9394 pairs, leaves<256) is another in-range counterexample. R1 is not vulnerable (it uses one reduced leaf for both), but the 'only leaf>=512' classification is incorrect. | kimi-k3.1-pro: At 4a01ad5 (both cited blobs verified), R1 itself is safe: impl/shrincs.py:1583-1588 reduces both fields, :1635-1639 and :1678-1683 pass one leaf to FORS and the hypertree, and :1156-1161/:1195-1199 bound later leaves. But the record's broader classification is false. Let a hypothetical port use raw_leaf>>7 for FORS and raw_leaf%512 for XMSS. Big-endian raw leaves 0x0000 and 0x0200 give XMSS index 0 both times and FORS indices 0 and 4; every derived index is <512. The same layer-0 WOTS key (0,T,0) therefore signs different FORS public keys: WOTS uses the XMSS keypair (:780-787, :1071-1080), while FORS encodes its distinct keypair in word1 (:314-334, :1537-1553). The exact random-pair rate is 2^-36 * 2^-9 * 127/128 = 2^-45*127/128, or 3.96875 expect

## Supporting evidence

Pinned reference: /work/pins/PIN-R1-bip/impl/shrincs.py (PIN-R1-bip-impl blob 414ed01c): :1583-1588 computes one reduced tree/leaf; :1635-1639 and :1678-1683 pass that same leaf to FORS and hypertree; :314-334 put keypair_index in FORS word1; :1156-1161/:1195-1199 do the layer update. Counterexample parser input: fix digest[0:22], set digest[22:24]=00 00 vs 02 00. XMSS leaf = word mod 512 = 0 in both; FORS keypair = word >> 7 = 0 vs 4 (both <512). Same WOTS key (0,T,0) signs FORS instance (T,0) vs (T,4), whose roots differ. Random-digest pair probability = 2^-36 (tree) * 2^-9 (low9) * 127/128 (top9 differs) = 2^-45*127/128, about 4 pairs at q=2^24. Also, the record's mask-8 row: T and T+256 give layer-1 key (T>>9, T mod 256), leaf <256, but different layer-0 tree roots.
