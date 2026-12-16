---
id: FND-065183
type: finding
title: Shrincs_sf_verify_with_digest ignores R bytes, contradicting claimed byte-level non-malleability
summary: The shrincs_sf_verify_with_digest function ignores all 16 R bytes, accepting 2^128 signature variants for a fixed message digest, contradicting the graveyard record's claim of unique encoding per signature.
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
  lines: 828-847
  symbol: shrincs_sf_parse
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L828-L847
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 789-802
  symbol: shrincs_sf_index_size; shrincs_sf_signature_size; shrincs_sf_encode
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L789-L802
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 66-72
  symbol: int_to_bytes; int_from_bytes
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L66-L72
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 408-418
  symbol: wots_c_pubkey_from_sig
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L408-L418
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 565-585
  symbol: fxmss_pubkey_from_sig
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L565-L585
- pin: PIN-R4-libshrincs-full
  path: proof/schemes.v
  blob: aace82b5f5212531a8e1a7fa1ea01a98eb7cc055
  lines: 349-362
  symbol: shrincs_sf_recover_with_digest; shrincs_sf_verify_with_digest
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/schemes.v#L349-L362
- pin: PIN-R4-libshrincs-full
  path: proof/schemes.v
  blob: aace82b5f5212531a8e1a7fa1ea01a98eb7cc055
  lines: 507-517
  symbol: shrincs_verify_finish
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/schemes.v#L507-L517
- pin: PIN-R4-libshrincs-full
  path: proof/games.v
  blob: d2114609fc00094a2eab11cf29e8e3a1cfc6be03
  lines: 899-913
  symbol: stateful_rom.check_body
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/games.v#L899-L913
- pin: PIN-R4-libshrincs-full
  path: proof/theorem.v
  blob: 710bd04adfbd5458fadc72343a7237a306c852a5
  lines: 94-104
  symbol: shrincs_fxmss_correct_and_secure (statement comment)
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/theorem.v#L94-L104
- pin: PIN-R4-bip
  path: bip-XXXX/impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1937-1970
  symbol: shrincs_verify (stateful branch)
  permalink: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX/impl/shrincs.py#L1937-L1970
- pin: PIN-R4-bip
  path: bip-XXXX.md
  blob: 1269d9fabe800d835f1cec0a09066c6c3a4cb763
  lines: 248-255
  symbol: Why not a hybrid scheme? (strong unforgeability)
  permalink: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md#L248-L255
links:
- type: about
  target: COD-libshrincs-full-fxmss-core
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: PIN-R4-bip
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-026345
finding_type: discrepancy
claim: For a fixed message digest, shrincs_sf_verify_with_digest accepts any 16-byte R value, creating 2^128 accepted signature variants, directly contradicting the claim that 'every stateful byte string that shrincs_sf_verify_with_digest can accept is the unique encoding of its parsed fields'.
targets:
- COD-libshrincs-full-fxmss-core
- PIN-R4-libshrincs-full
- PIN-R4-bip
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because the EU-CMA game uses R via H_msg_sf, so the core unforgeability property remains intact. However, the spec's claimed byte-level non-malleability property for shrincs_sf_verify_with_digest is false.
assumptions:
- The pinned code at libshrincs@8d3798fe is correct
- The message digest is fixed externally
evidence: schemes.v:350-354 shows shrincs_sf_recover_with_digest parses R but discards it when calling fxmss_pubkey_from_sig. schemes.v:357-362 shows shrincs_sf_verify_with_digest takes message_digest as parameter and never uses R. A reproducible witness shows two signatures differing only in R both verify against the same public key with fixed digest.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-026345 via promoted misalignment MIS-000885. Overturns GRV-026345 which falsely claimed unique encoding per signature. No existing FND covers this exact discrepancy.
task: TASK-910593
lease: LSE-053028
misalignment_origin:
  misalignment_id: MIS-000885
  graveyard_id: GRV-026345
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 261454507
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed shrincs_sf_verify_with_digest enforces unique encoding of all parsed fields, but it incorrectly assumed R was used in verification when it is actually ignored for fixed-digest verification.
---

## What the text says

In `proof/spec.v` (lines 828-847), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed shrincs_sf_verify_with_digest enforces unique encoding of all parsed fields, but it incorrectly assumed R was used in verification when it is actually ignored for fixed-digest verification.

## The issue

For a fixed message digest, shrincs_sf_verify_with_digest accepts any 16-byte R value, creating 2^128 accepted signature variants, directly contradicting the claim that 'every stateful byte string that shrincs_sf_verify_with_digest can accept is the unique encoding of its parsed fields'.

## Does it matter

This is a low-severity discrepancy because the EU-CMA game uses R via H_msg_sf, so the core unforgeability property remains intact. However, the spec's claimed byte-level non-malleability property for shrincs_sf_verify_with_digest is false.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-026345`
- **Misalignment ID:** `MIS-000885`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed shrincs_sf_verify_with_digest enforces unique encoding of all parsed fields, but it incorrectly assumed R was used in verification when it is actually ignored for fixed-digest verification.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the result to exact-length/index canonicality and remove the claims that every byte is bound and no one-byte variant verifies. At fixed message_digest, shrincs_sf_recover_with_digest ignores R entirely, so there are 2^128 accepted R variants for every otherwise accepted stateful signature. The EU-CMA freshness analysis is separate and need not change.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that shrincs_sf_verify_with_digest (schemes.v:357-362) ignores all 16 R bytes. shrincs_sf_recover_with_digest (schemes.v:350-354) parses R but calls fxmss_pubkey_from_sig (spec.v:566-585) without it, and the message_digest is supplied externally. Therefore for a fixed digest, any R value verifies, giving 2^128 accepted variants per signature. The graveyard record's claim that 'every stateful byte string that shrincs_sf_verify_with_digest can accept is the unique encoding of its parsed fields' is false. The record's Check D tests the full shrincs_sf_verify (which computes digest via H_msg_sf using R), not shrincs_sf_verify_with_digest with a fixed digest. The EU-CMA game uses R via fxmss_sf_verify_query (schemes.v:378-384) to select the ROM digest, so this does not create a full-game forgery, but it directly refutes the record's claimed property of shrincs_sf_verify_with_digest. | glm-5.3: Confirmed at PIN-R4-libshrincs-full (8d3798fe, blobs match pin). schemes.v:350-355 shrincs_sf_recover_with_digest parses (h,R,i,fsig) then calls fxmss_pubkey_from_sig with only i,h,fsig,message_digest,pk_seed: R is discarded. schemes.v:357-362 shrincs_sf_verify_with_digest takes message_digest as a parameter and never computes H_msg_sf; H_msg_sf (spec.v:299-302) appears only in the concrete shrincs_verify (spec.v:892-911). spec.v:828-847 parse puts no guard on R. My clean-room script (scratch/repro_grv026345.py) reproduces the reviewer's witness exactly: h=254, index=0, counter=11 (H_grind nibble sum 240), zero seed/digest/chains/sibling recovers root 6ab5ece3ccfb6acb52cccc3f8433a2f3; s=fe||00^16||00||000b||00^512||00^16 and s'=fe||01||00^15||... are both 548 bytes, differ only in R, and both verify against pk=00^32||root at fixed digest; 20 random R values also verify. This refutes the record's lines 149-152 ('R ... enter[s] H_msg_sf', 'No bit is read and then ignored') and the summary's 'no byte that can change and still verify' for

## Supporting evidence

Pinned schemes.v:349-362 shows R is parsed and then omitted from fxmss_pubkey_from_sig; spec.v:830-847 shows changing R does not affect any parse guard. Reproducible witness using proof/spec.v H_grind/F/T_sf/H (including its 4-byte grind pad): public key = 00^32 || 6ab5ece3ccfb6acb52cccc3f8433a2f3, message_digest=00^32, empty message and context, h=254, index=0, counter=11 (base-4 digits sum to 240), 32 zero 16-byte chain values, and one zero 16-byte sibling. Let s = fe || 00^16 || 00 || 000b || 00^512 || 00^16, and s' = fe || 01 || 00^15 || 00 || 000b || 00^512 || 00^16. Both are 548 bytes and evaluate to the same root under identical fixed digest; my clean-room hashlib model reproduced both acceptances. They differ only in R. schemes.v:378-384 uses R for the game ROM key, so no automatic full-game forgery is claimed.
