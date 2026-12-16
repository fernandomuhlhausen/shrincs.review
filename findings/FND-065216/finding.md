---
id: FND-065216
type: finding
title: ITS-R ROM bound is quadratic q^2/2^255, contradicting universal linear q/2^128 claim
summary: Graveyard record falsely claimed every primitive ROM bound in theorem.v is linear q/2^128 or 2q/2^128. The ITS-R bound for 32-byte H_msg_sl is q/2^130 + q^2/2^255, which is quadratic and uses 2^255 denominator.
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
  lines: 269-291
  symbol: 16-byte truncating tweakable hashes and PRF
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L269-L291
- pin: PIN-R4-libshrincs-full
  path: proof/schemes.v
  blob: aace82b5f5212531a8e1a7fa1ea01a98eb7cc055
  lines: 130-135
  symbol: shrincs_thf
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/schemes.v#L130-L135
- pin: PIN-R4-libshrincs-full
  path: proof/theorem.v
  blob: 710bd04adfbd5458fadc72343a7237a306c852a5
  lines: 272-374
  symbol: classical ROM bounds
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/theorem.v#L272-L374
links:
- type: about
  target: CON-libshrincs-proof-architecture
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: CON-formal-verification-map
- type: cites
  target: GRV-035228
finding_type: math
claim: 'The graveyard record''s universal statement ''Every primitive ROM bound in proof/theorem.v is q/2^128 or 2q/2^128'' is falsified by the ITS-R ROM bound at theorem.v:358-363: AdvOf(shrincs_itsr_rom_game) ≤ q/2^130 + q^2/2^255.'
targets:
- CON-libshrincs-proof-architecture
- PIN-R4-libshrincs-full
- CON-formal-verification-map
claimed_severity: medium
severity_argument: 'This is a low severity math discrepancy: the error is a false universal claim about proof structure, not a core security property break. The actual ITS-R bound remains sound; the defect is purely in the record''s completeness.'
assumptions:
- The pinned commit 8d3798fe60f03e12ad71669e55e1e993d7737029 is correct
- The theorem.v bounds are correctly parsed
evidence: proof/theorem.v:358-363 shows ITS-R bound q/2^130 + q^2/2^255; schemes.v:558-563 defines ITS-R KHF with 32-byte H_msg_sl; itsr_concrete_pull.v:199-201 shows underlying quadratic bound d(d+1)/2^255. At q=2^128, bound = 9/4 vs claimed q/2^128 = 1.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-035228 via promoted misalignment MIS-001002. Overturns GRV-035228's universal claims; no existing FND covers this specific bound discrepancy.
task: TASK-911269
lease: LSE-059972
misalignment_origin:
  misalignment_id: MIS-001002
  graveyard_id: GRV-035228
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 81634424
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'The original model claimed every primitive ROM bound in theorem.v is linear q/2^128 or 2q/2^128 and only the 32-byte message digest term uses 2^256. This is false: the ITS-R bound is quadratic q^2/2^255 and uses 32-byte output.'
---

## What the text says

In `proof/spec.v` (lines 269-291), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed every primitive ROM bound in theorem.v is linear q/2^128 or 2q/2^128 and only the 32-byte message digest term uses 2^256. This is false: the ITS-R bound is quadratic.

## The issue

The graveyard record's universal statement 'Every primitive ROM bound in proof/theorem.v is q/2^128 or 2q/2^128' is falsified by the ITS-R ROM bound at theorem.v:358-363: AdvOf(shrincs_itsr_rom_game) ≤ q/2^130 + q^2/2^255.

## Does it matter

This is a low severity math discrepancy: the error is a false universal claim about proof structure, not a core security property break. The actual ITS-R bound remains sound; the defect is purely in the record's completeness.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-035228`
- **Misalignment ID:** `MIS-001002`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed every primitive ROM bound in theorem.v is linear q/2^128 or 2q/2^128 and only the 32-byte message digest term uses 2^256. This is false: the ITS-R bound is quadratic q^2/2^255 and uses 32-byte output.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result must be narrowed. It is valid for the 16-byte Th/PRF games, but false as a statement about every primitive ROM bound in proof/theorem.v: the separate ITSR theorem for 32-byte H_msg_sl has a q^2/2^255 term, so not all bounds are linear q/2^128 and the FXMSS 2^256 term is not the only non-2^128 case. This is a defect in the record's completeness claim, not in the pinned proof.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'every primitive ROM bound in proof/theorem.v is q/2^128 or 2q/2^128' and 'only the 32-byte message digest term uses 2^256'. This is falsified by the ITSR ROM bound at theorem.v:358-363: AdvOf(shrincs_itsr_rom_game) <= q/2^130 + q^2/2^255. The ITSR khf at schemes.v:558-563 has kh_N := bytes 32 and uses H_msg_sl (spec.v:294-295, 32-byte output). This bound is quadratic (q^2 term), uses 32-byte output (not 16-byte), and has denominator 2^255 (not 2^256). At q=2^128, ITSR bound = 9/4 while q/2^128 = 1. The FXMSS 2^256 term at theorem.v:128 is separate. The record's universal 'every' and 'only' claims are false. | kimi-k3.1-pro: At 8d3798fe60f03e12ad71669e55e1e993d7737029, the 16-byte analysis is accurate: proof/schemes.v:82-84 truncates Th to 16 bytes, schemes.v:130-135 sets th_N/th_dN to bytes 16/dBytes 16, and proof/theorem.v:280-332 gives the stated linear bounds. The universal conclusion is nevertheless false. In the same classical-ROM section, theorem.v:338-367 states the ITSR bound and its numeric corollary q/2^130 + q^2/2^255 for p <= 2^40. proof/schemes.v:558-563 sets kh_N = bytes 32, kh_eval = H_msg_sl, and kh_dN = dBytes 32; proof/spec.v:294-295 confirms H_msg_sl returns 32 bytes. proof/internal/ssprove/rom/itsr_concrete_pull.v:199-201 bounds Pull d p by d(d+1)/2^255, and lines 222-238 derive the quadratic small-q bound. Exact arithmetic reproduces q=2^128 => 9/4 versus q/2^128 = 1; additionally q=2^127 gives 5/8 versus 1/2, so the discrepancy is not only a vacuous greater-than-one bound. The record therefore omits a primitive ROM exception and must narrow its every/linear/no-pairwise claims, while its 16-byte-specific result survives.

## Supporting evidence

At PIN-R4-libshrincs-full (8d3798fe): proof/schemes.v:558-563 defines shrincs_itsr_khf with kh_N := bytes 32 and kh_eval := H_msg_sl; proof/theorem.v:358-367 states AdvOf (shrincs_itsr_rom_game p q) A <= q/2^130 + q^2/2^255 for p <= 2^40; proof/internal/ssprove/rom/itsr_concrete_pull.v:199-201 shows the underlying Pull bound d(d+1)/2^255. Concrete check: q=2^128 gives q/2^130 + q^2/2^255 = 9/4, not q/2^128 = 1.
