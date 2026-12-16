---
id: FND-065151
type: finding
title: The prior analysis wrongly claimed FIPS 205 SHA2 fallback universally fails due to 22/32-byte ADRS mismatch
summary: The graveyard record incorrectly asserted that SHRINCS's 22-byte ADRS and FIPS 205's 32-byte ADRS produce disjoint hash inputs, causing all stock fallback signatures to fail; in fact, FIPS 205 SHA2 uses a compressed 22-byte ADRSc in tweakable hashes, making interoperability…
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 99-135
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L99-L135
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 157-168
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L157-L168
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 260-282
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L260-L282
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 306-311
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L306-L311
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 464-470
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L464-L470
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1930-1975
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1930-L1975
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1688-1730
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1688-L1730
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1744-1785
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1744-L1785
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-hypertree
- type: about
  target: SPC-stateless-parameters
- type: about
  target: COD-bip-impl-r1-hypertree
- type: cites
  target: GRV-011827
finding_type: discrepancy
claim: 'GRV-011827 claimed: ''a stock FIPS 205 ADRS is 32 bytes (4-byte layer, 12-byte tree), so every address-consuming tweaked hash input differs and roots mismatch'' and concluded ''by-design non-interoperability; no defect in the pinned impl.'''
targets:
- PIN-R1-bip-impl
- SPC-hypertree
- SPC-stateless-parameters
- COD-bip-impl-r1-hypertree
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin in the spec''s interoperability narrative: the record''s false claim that all FIPS 205 SHA2 fallbacks fail misleads implementers into believing a thin wrapper is impossible, when in fact byte-for-byte compatibility is achievable per SHRINCS.md:3412 and FIPS 205''s ADRSc definition, creating a plausible misuse hazard where compliant implementations could be unnecessarily rejected.'
assumptions:
- FIPS 205 SHA2 parameter sets use the compressed 22-byte ADRSc in tweakable hash invocations (T_sl, T_k, F, H, etc.), as specified in FIPS 205 Section 4.2 and confirmed by SHRINCS.md:3412
- SHRINCS's Address.pack produces exactly 22 bytes (1+8+1+12) consumed by the tweakable hashes in impl/shrincs.py
- A conformant FIPS 205 SHA2 implementation exposes a way to configure ADRSc as 22 bytes via parameter set selection
evidence: Multiple swarm verifiers independently confirmed that SHRINCS.md:660-662 defines a 22-byte address, SHRINCS.md:3412 explicitly aligns it with FIPS 205's ADRSc, and impl/shrincs.py:267-282 serializes to 22 bytes used in hash calls at lines 400-414, 448-478, 497-513. The record's premise conflates internal 32-byte ADRS with the 22-byte wire format actually used in SHA2 tweakable hashes.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011827 via promoted misalignment MIS-000540. This MIS overturns GRV-011827, which falsely concluded null-result due to a technical error in interpreting ADRS formats. No existing FND covers this specific discrepancy between the spec's stated alignment and the graveyard's erroneous rejection of interoperability.
task: TASK-909938
lease: LSE-046348
misalignment_origin:
  misalignment_id: MIS-000540
  graveyard_id: GRV-011827
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 261676361
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assumed FIPS 205 SHA2 implementations feed a 32-byte ADRS into tweakable hashes, when in fact FIPS 205 defines and uses a compressed 22-byte ADRSc for SHA2 parameter sets, and SHRINCS.md explicitly confirms this alignment.
---

## What the text says

In `impl/shrincs.py` (lines 99-135), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assumed FIPS 205 SHA2 implementations feed a 32-byte ADRS into tweakable hashes, when in fact FIPS 205 defines and uses a compressed 22-byte ADRSc for SHA2 parameter sets.

## The issue

The prior analysis claimed: 'a stock FIPS 205 ADRS is 32 bytes (4-byte layer, 12-byte tree), so every address-consuming tweaked hash input differs and roots mismatch' and concluded 'by-design non-interoperability; no defect in the pinned impl.'

## Does it matter

This is a measurable loss of security margin in the spec's interoperability narrative: the record's false claim that all FIPS 205 SHA2 fallbacks fail misleads implementers into believing a thin wrapper is impossible, when in fact byte-for-byte compatibility is achievable per SHRINCS.md:3412 and FIPS 205's ADRSc definition, creating a plausible misuse hazard where compliant implementations.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011827`
- **Misalignment ID:** `MIS-000540`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model incorrectly assumed FIPS 205 SHA2 implementations feed a 32-byte ADRS into tweakable hashes, when in fact FIPS 205 defines and uses a compressed 22-byte ADRSc for SHA2 parameter sets, and SHRINCS.md explicitly confirms this alignment.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-011827's central interoperability conclusion is wrong. A FIPS 205 SHA2 implementation with SHRINCS's custom parameters uses the same compressed 22-byte address bytes in its hash functions, so the record's disjoint-22/32-byte-image argument does not apply. The wrapper must adapt parameters, message binding and the indicator byte, but address width alone does not make all fallback signatures fail.

Independent confirmations: nemotron-3-ultra: The graveyard record's central argument fails: it claims SHRINCS's 22-byte Address and FIPS 205's 32-byte ADRS produce disjoint hash inputs, causing all stock-library fallback signatures to fail. This is incorrect. The pinned spec explicitly states at footnote [^adrs] (SHRINCS.md:3412): "The 22-byte ADRS format aligns with the ADRSc format in SLH-DSA and FIPS-205 for SHA2 parameter sets." FIPS 205 defines a compressed 22-byte ADRc for SHA2 that is used in the actual tweakable hash invocations (T_sl, T_k, F, H, etc.), not the 32-byte internal ADRS. The Relation to SLH-DSA section (SHRINCS.md:92-99) confirms a custom-parameter SLH-DSA implementation works with a thin wrapper. The impl/shrincs.py tweakable hashes (e.g., H at L464-L470, T_sl at L400-L414) all consume ADRS.serialize() which returns 22 bytes (Address.pack at L267-L282). A compliant FIPS 205 SHA2 library uses the same 22-byte ADRc in its hash functions, so the address bytes are NOT disjoint. The record's disjoint-images enumeration (22 vs 32 bytes) is factually wrong. Other mismatches exist (message binding sf_root+message at shrincs.py:1935, indicator byte 0xFF at L1933, ctx handling) requiring a wrapper, but the address | kimi-k3.1-pro: At PIN-R1-bip commit 4a01ad55578d83931ffa4b29f6a8931691725a12, the record's decisive premise fails: SHRINCS.md:660-662 defines the 22-byte address and SHRINCS.md:3412 explicitly identifies it with FIPS 205's SHA2 ADRSc; the full 32-byte ADRS is internal, not the byte string fed to SHA2 tweakable hashes. SHRINCS.md:92-99 says the algorithms match FIPS 205 and custom-parameter implementations need only a thin wrapper, while SHRINCS.md:2758-2762 states byte-for-byte compatibility. impl/shrincs.py:277-282 produces exactly 1+8+1+12=22 bytes, consumed by the hash functions at :400-414, :448-478 and :497-513. My clean-room implementation of ADRSc=ADRS[3]||ADRS[8:16]||ADRS[19]||ADRS[20:32] matched that packing for all seven statele

## Supporting evidence

SHRINCS.md:92-99 states that the SLH-DSA algorithms match FIPS 205 and a custom-parameter implementation works with a thin wrapper; L413-420 gives n=16, d=5, h'=9, a=13, k=10 and lg_w=4; L660-662 and L3412 state that the 22-byte ADRS aligns with FIPS 205 ADRSc for SHA2. impl/shrincs.py:1592-1641, 1855-1857 and 1933-1935 show the wrapper boundary: sign sf_root||message with ctx, prefix 0xff, then call slh_dsa_verify. A library hashing the full 32-byte internal ADRS would not be a correct FIPS 205 SHA2 implementation; it is not evidence that compliant stock SHA2 signatures all fail.
