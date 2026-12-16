---
id: FND-065134
type: finding
title: 'H_grind digest layout misdescribed: digest fixed at B2[10..41], never shifts with z'
summary: The graveyard record falsely claimed the digest shifts across W[11..12] as z varies; pinned code and spec confirm digest always occupies bytes 10–41 of Block 2, with only zeros/counter/padding words moving.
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
  lines: 425-513
  symbol: F, H, H_grind
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L425-L513
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 992-1028
  symbol: H_grind
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L992-L1028
links:
- type: about
  target: SPC-h-grind
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-h-grind
- type: about
  target: SPC-performance
- type: cites
  target: GRV-010818
finding_type: discrepancy
claim: The record claims that for z=8, W[11]=digest[26..29] and W[12]=digest[30..31]||counter; for z=6, W[11]=digest[28..31]; for z=2, W[11]=counter||0x8000 — implying digest shifts left as z decreases.
targets:
- SPC-h-grind
- PIN-R1-bip-impl
- PIN-R1-bip
- COD-bip-impl-h-grind
- SPC-performance
claimed_severity: medium
severity_argument: 'This is a spec/implementation description discrepancy: the protocol’s security relies on fixed domain separation (ADRS[:10]||digest||zeros(z)||counter), and misrepresenting the layout could mislead implementers or auditors about padding structure, potentially causing interoperability or verification errors, though the actual SHA-256 padding and security bounds remain correct.'
assumptions:
- The pinned code at commit 4a01ad55578d83931ffa4b29f6a8931691725a12 reflects the intended H_grind definition.
- SHA-256 block structure and big-endian encoding are correctly implemented per the spec.
- The digest is 32 bytes and ADRS[:10] is 10 bytes, so digest always starts at byte offset 10 of Block 2.
evidence: 'Five independent verifiers confirmed via clean-room SHA-256 reconstruction that for counter=0x1234, W[11..12] values match digest fixed at B2[10..41] with zeros/counter moving: z=8 → W11=0x00000000, W12=0x00001234; z=6 → W11=0x00000000, W12=0x12348000; z=2 → W11=0x12348000, W12=0x00000000 — contradicting the record’s digest-shift claims.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-010818 via promoted misalignment MIS-000478. This MIS overturns GRV-010818, which incorrectly described the H_grind word layout. No existing FND covers this specific layout misdescription.
task: TASK-909814
lease: LSE-045409
misalignment_origin:
  misalignment_id: MIS-000478
  graveyard_id: GRV-010818
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 18007747
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assumed the padding structure was ADRS[:10]||zeros(z)||digest||counter, leading to the false conclusion that digest shifts across W[11..12] as z changes; the actual structure is ADRS[:10]||digest||zeros(z)||counter, fixing digest at B2[10..41].
---

## What the text says

In `impl/shrincs.py` (lines 425-513), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assumed the padding structure was ADRS[:10]||zeros(z)||digest||counter, leading to the false conclusion that digest shifts across W[11..12] as z changes; the actual structure is ADRS[:10]||digest||zeros(z)||counter, fixing digest at B2[10..41].

## The issue

The record claims that for z=8, W[11]=digest[26..29] and W[12]=digest[30..31]||counter; for z=6, W[11]=digest[28..31]; for z=2, W[11]=counter||0x8000 — implying digest shifts left as z decreases.

## Does it matter

This is a spec/implementation description discrepancy: the protocol’s security relies on fixed domain separation (ADRS[:10]||digest||zeros(z)||counter), and misrepresenting the layout could mislead implementers or auditors about padding structure, potentially causing interoperability or verification errors, though the actual SHA-256 padding and security bounds remain correct.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010818`
- **Misalignment ID:** `MIS-000478`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** The original model incorrectly assumed the padding structure was ADRS[:10]||zeros(z)||digest||counter, leading to the false conclusion that digest shifts across W[11..12] as z changes; the actual structure is ADRS[:10]||digest||zeros(z)||counter, fixing digest at B2[10..41].
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Rewrite the table from the pinned concatenation ADRS[:10] || digest || zeros(z) || counter. With z=8, W11 is zero and W12 is 0x0000||counter; with z=6, W11 is zero and W12 is counter||0x8000; with z=2, W11 is counter||0x8000 and W12 is zero. The digest never shifts. Although the final length/domain-separation null result is true, the record's central word-layout answer is false.

Independent confirmations: nemotron-3-ultra: Pinned sources impl/shrincs.py:495 and SHRINCS.md:1011-1012 define H_grind as sha256(pk_seed + zeros(48) + ADRS[:10] + digest + zeros(8) + counter). The graveyard record line 54 reverses digest and zeros(z), claiming Block-2 prefix = ADRS[:10] || zeros(z) || digest || counter. Clean-room Python (work/scratch/verify_grind.py) confirms: for z=8, W11=00000000 W12=0000||ctr W13=80000000 W15=03A0; z=6: W11=00000000 W12=ctr||8000 W13=00000000 W15=0390; z=2: W11=ctr||8000 W12=00000000 W13=00000000 W15=0370. Record's z=8 W11/W12 (digest[26..29], digest[30..31]||ctr) and z=6 W11 (digest[28..31]) are wrong; digest never shifts. Lengths, gaps, block counts, and type-22/length separation conclusion are correct. First reviewer's misalignment verdict is independently confirmed. | kimi-k3.1-pro: Confirmed at commit 4a01ad55578d83931ffa4b29f6a8931691725a12: impl/shrincs.py:495 and SHRINCS.md:1011-1012 concatenate ADRS[:10] || digest || 0^z || counter; to_bytes is big-endian (impl/shrincs.py:39-46). Digest therefore stays at B2[10..41] for every z. My independent clean-room SHA-256-padding reconstruction with counter=0x1234 yielded W11/W12/W13/W15: z=8 00000000/00001234/80000000/000003a0; z=6 00000000/12348000/00000000/00000390; z=2 12348000/00000000/00000000/00000370. The graveyard's prefix at GRV-010818.md:54 instead puts zeros before digest; a swapped-order negative control exactly reproduced its wrong z=8 and z=6 W11 cells. The evidence and proposed correction therefore reproduce, and the record's central requested layout/digest-shift conclusion is false. F/H remain 102/118 bytes (impl/shrincs.py:462,478), and address packing plus type 22 fixes B2[9]=22 (impl/shrincs.py:168,277-282), so the candidate correctly retains the two-block length/domain-separation result without curing the central misalignment.

## Supporting evidence

Pinned /work/pins/PIN-R1-bip-impl/impl/shrincs.py:495 and /work/pins/PIN-R1-bip/SHRINCS.md:1011-1012 give the field order. For counter=0x1234, Block-2 words W11..W13 are respectively: z=8: 00000000, 00001234, 80000000; z=6: 00000000, 12348000, 00000000; z=2: 12348000, 00000000, 00000000. W15 is 000003a0/00000390/00000370. This directly contradicts the record's claimed digest[26..29] in W11 for z=8 and digest[28..31] in W11 for z=6.
