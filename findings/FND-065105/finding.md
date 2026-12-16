---
id: FND-065105
type: finding
title: The prior analysis incorrectly claimed no 42-byte T_sf/H_grind block-2 alignment possible
summary: The record falsely asserted 'no alignment is possible' for the 42-byte window B2[22:64], but clean-room verification shows alignment occurs when d0=d1=d2=15; however, full-block inputs differ at byte 9 (type 17 vs 22), preserving security.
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
  lines: 1011-1013
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1011-L1013
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 922-923
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L922-L923
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1820-1841
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1820-L1841
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1689-1698
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1689-L1698
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 697-700
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L697-L700
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 735-750
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L735-L750
links:
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-006506
finding_type: ambiguity
claim: The record claimed 'the raw tips it exposes can never align with H_grind's block' (SHRINCS.md:1820-1841,1011-1013), specifically that T_sf B2[22:64] and H_grind B2[22:64] cannot be equal.
targets:
- PIN-R1-bip
claimed_severity: medium
severity_argument: 'This is a spec-level ambiguity: the record''s absolute denial of alignment contradicts the actual behavior of the hash construction under permitted inputs, creating a misleading impression that the protocol prevents a specific forgery route that is in fact structurally possible. While the security conclusion survives due to differing full-block inputs, the spec does not clarify why alignment is harmless, risking implementer confusion or incorrect threat modeling.'
assumptions:
- The SHA-256 padding and block structure in SHRINCS.md (PIN-R1-bip) are correctly implemented and used as specified.
- The attacker can choose the message and grinding counter to force d0=d1=d2=15 under sum-240, and set signature[2:44] to the resulting H_grind B2[22:64] bytes.
evidence: Multiple independent verifiers confirmed via clean-room SHA-256 scripts that when d0=d1=d2=15 (probability ~2^-18.55), the 42-byte window T_sf B2[22:64] equals H_grind B2[22:64]; e.g., with counter=27432, digest=b0861ac6...a2079, signature[2:44] set to W=ba723c62...03a0 yields exact alignment. However, B2[9] differs (17 vs 22) and full inputs differ in length and padding, preventing whole-block collision.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-006506 via promoted misalignment MIS-000327. Distinct from prior target record FND-000205. This MIS overturns GRV-006506, which incorrectly concluded 'no alignment is possible' and treated the byte-9 difference as sufficient to rule out any window alignment. No existing FND covers this specific ambiguity about 42-byte window alignment under forced digit-15 conditions.
task: TASK-909537
lease: LSE-043292
misalignment_origin:
  misalignment_id: MIS-000327
  graveyard_id: GRV-006506
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 149037656
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly generalized from the whole-block input difference (byte 9 type mismatch) to assert absolute impossibility of 42-byte window alignment, ignoring that the window is a substring and the attacker can directly set the raw tip bytes to match H_grind's output for that window.
---

## What the text says

In `SHRINCS.md` (lines 1011-1013), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly generalized from the whole-block input difference (byte 9 type mismatch) to assert absolute impossibility of 42-byte window alignment, ignoring that the window is a substring and the attacker.

## The issue

The record claimed 'the raw tips it exposes can never align with H_grind's block' (SHRINCS.md:1820-1841,1011-1013), specifically that T_sf B2[22:64] and H_grind B2[22:64] cannot be equal.

## Does it matter

This is a spec-level ambiguity: the record's absolute denial of alignment contradicts the actual behavior of the hash construction under permitted inputs, creating a misleading impression that the protocol prevents a specific forgery route that is in fact structurally possible. While the security conclusion survives due to differing full-block inputs, the spec does not clarify.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006506`
- **Misalignment ID:** `MIS-000327`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly generalized from the whole-block input difference (byte 9 type mismatch) to assert absolute impossibility of 42-byte window alignment, ignoring that the window is a substring and the attacker can directly set the raw tip bytes to match H_grind's output for that window.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the record rather than treating it as a defect: the cost calculation stands, and a candidate signature can align T_sf B2[22:64] with H_grind B2[22:64]. The security conclusion survives only because B2[9] remains 17 vs 22, the full block inputs differ, and T_sf continues for eight more blocks, so the aligned window yields neither equal chaining states nor a valid root.

Independent confirmations: nemotron-3-ultra: The DP counts are correct: N(32,240)/16^32 = 2^-6.037, N(29,195)/16^32 = 2^-18.549, 15.7079% within 2^16 counters. The alignment claim in the record is wrong: when d0=d1=d2=15, wots_c_chain_iter does zero steps for chains 0-2, so signature[2:44] (42 bytes) becomes M_l[0:42] = T_sf B2[22:64]. H_grind B2[22:64] = digest[12:32]||zeros(8)||counter||padding[0:12] (42 bytes). An attacker forging a signature can set signature[2:44] to this value, making the 42-byte window align. The record states 'no alignment is possible' (SHRINCS.md:1820-1841,1011-1013,922-923,735-750,697-700); this absolute claim is false. The security conclusion survives because full block-2 inputs differ at byte 9 (type 17 vs 22) and T_sf hashes 10 blocks vs 2, but the record's conclusion 'no alignment is possible' is incorrect. | glm-5.3: Confirmed at PIN-R1-bip (shrincs-bip 4a01ad5). Clean-room script reproduces the DP exactly: N(32,240)/16^32=2^-6.0373, N(29,195)/16^32=2^-18.5489 (~2^18.5=383,515 grinds), 15.7079% within 2^16; the record's cost half is right. But TASK-020077:44 asks whether raw sig bytes can align with H_grind's 42-byte window, and the record's 'no alignment is possible' is false there. Per SHRINCS.md:1011-1012 the H_grind input is pk_seed(16)+zeros(48)+ADRS[:10]+digest+zeros(8)+counter (116B), so B2[22:64]=digest[12:32]||zeros(8)||counter||0x80||zeros(3)||8-byte len 0x..03a0. Per :922-923 T_sf B2[22:64] is the first 42 tip bytes; per :1836-1839 digit 15 makes wots_c_chain_iter(chain,15,15) a no-op, so a candidate supplies those bytes raw. Digits derive from H_grind's output, independent of chain bytes, so signature[2:44]:=H_grind B2[22:64] aligns the windows, no circularity. The reviewer's example reproduces byte-for-byte: H_msg_sf (:1200-1209,:3219) digest b0861ac6..a2079; H_grind(27432)=fff375a5..862a5, digits 15,15,15, sum 240; the 42-byte W matches and T_sf B2[22:64]==H_grind B2[22:64]. The record's type byte (17v22 at B2[9], input byte 73) and 598B/10

## Supporting evidence

SHRINCS.md:922-923,1011-1012,1200-1209,1820-1841. Concrete H_msg_sf input: R=4730f3ef7650b650f2fdab7de298d95f, pk_seed=000102030405060708090a0b0c0d0e0f, sf_root=101112131415161718191a1b1c1d1e1f, sl_root=202122232425262728292a2b2c2d2e2f, leaf_height=0, leaf_index=0, ctx empty, message=4752562d303036353036 (bound_message=0000||sl_root||message). Digest=b0861ac6e9e79662f7e68417ba723c623c5d60222fa5ee86ee7e314fabea2079. H_grind with counter 27432 gives fff375a5c028cd07c248e811ed3862a5: digits start 15,15,15 and sum 240. Set signature[2:44] to W=ba723c623c5d60222fa5ee86ee7e314fabea207900000000000000006b288000000000000000000003a0 (42 bytes). Then T_sf B2[22:64]=H_grind B2[22:64]=W, while B2[9]=17/22 and the full blocks differ.
