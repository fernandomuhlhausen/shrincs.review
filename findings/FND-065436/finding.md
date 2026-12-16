---
id: FND-065436
type: finding
title: Reused R across leaves enables known-R chosen-message collision at next leaf despite per-leaf ADRS
summary: GRV-017452 falsely claimed cross-leaf R reuse is harmless; public R from earlier signature enables FND-003993-style collision at next leaf with ~2^68 work, as per its own admitted known-R case.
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
- pin: PIN-R1-impl-gsr
  path: gsr/stateful.gsr
  lines: 73-124
  symbol: stateful leaf
  permalink: https://github.com/bitcoin-gsr/shrincs-gsr/blob/83ec6cc7f2028736796c44b8cb67019930792ebb/gsr/stateful.gsr#L73-L124
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1200-1209
  symbol: H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1200-L1209
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3215-3225
  symbol: shrincs_sign stateful R
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3215-L3225
links:
- type: about
  target: COD-gsr-stateful-script
- type: about
  target: PIN-R1-impl-gsr
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-017452
finding_type: sec
claim: 'The record claims ''Same R on different leaves: harmless'' (L55-56, L79-80), but also admits ''a constant or reused R... Security then falls to collision resistance, about 2^68 compressions'' (L57-59, L81-84), and the protocol publicly reveals R in sig[1:17] before the next leaf''s message is chosen, enabling a one-query chosen-message collision without WOTS+C reuse.'
targets:
- COD-gsr-stateful-script
- PIN-R1-impl-gsr
- PIN-R1-bip
claimed_severity: high
severity_argument: 'This is a high-severity defect because the core unforgeability property fails under realistic conditions: an adversary who observes one valid signature learns R and can mount a chosen-message collision at a different leaf with ~2^68 compressions, requiring only one honest signature at that leaf and no key reuse. The spec permits signer R reuse (via PRF_msg_sf derivation) and does not prevent public R exposure, so the attack is executable in practice.'
assumptions:
- The signer reuses the same R across leaves (e.g., due to PRF seed reuse or implementation flaw), and the adversary observes at least one prior signature revealing R.
- The adversary can choose the second message adaptively after learning R (standard chosen-message model for collision-based forgeries).
- The per-leaf ADRS (leaf position) is publicly inferable from signature metadata (height/index embedded in sig).
evidence: Multiple swarm verifiers independently confirmed that stateful.gsr L82 exposes R in sig[1:17], and SHRINCS.md L1200-1209 binds R and per-leaf A into H_msg_sf, but A does not hide R from offline grinding. FND-003993 provides the exact known-R one-query collision construction (~2^68 compressions), and GRV-017452's own text admits this case while incorrectly labeling cross-leaf R reuse as 'harmless'.
finder_confidence: 0.97
prior_art: 'Overturns graveyard record GRV-017452 via promoted misalignment MIS-000729. GRV-017452 misaligned with FND-003993: it correctly cites FND-003993''s known-R case but falsely concludes cross-leaf R reuse is harmless, whereas FND-003993''s section 6 explicitly covers any party (including an adversary who observed a prior signature) learning R before the message is fixed. No existing FND covers the specific cross-leaf reuse scenario with public R exposure.'
task: TASK-910320
lease: LSE-049794
misalignment_origin:
  misalignment_id: MIS-000729
  graveyard_id: GRV-017452
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 300223672
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model incorrectly conflated per-leaf ADRS binding with R unpredictability, ignoring that A changes the hash input but not the digest's entropy when R is known; its own admission of the 2^68 known-R case directly contradicts the 'harmless' claim.
---

## What the text says

In `gsr/stateful.gsr` (lines 73-124), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model incorrectly conflated per-leaf ADRS binding with R unpredictability, ignoring that A changes the hash input but not the digest's entropy when R is known; its own admission of the.

## The issue

The record claims 'Same R on different leaves: harmless' (L55-56, L79-80), but also admits 'a constant or reused R... Security then falls to collision resistance, about 2^68 compressions' (L57-59, L81-84), and the protocol publicly reveals R in sig[1:17] before the next leaf's message is chosen, enabling a one-query chosen-message collision without WOTS+C reuse.

## Does it matter

This is a high-severity defect because the core unforgeability property fails under realistic conditions: an adversary who observes one valid signature learns R and can mount a chosen-message collision at a different leaf with ~2^68 compressions, requiring only one honest signature at that leaf and no key reuse. The spec permits signer R reuse (via.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-017452`
- **Misalignment ID:** `MIS-000729`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The liar model incorrectly conflated per-leaf ADRS binding with R unpredictability, ignoring that A changes the hash input but not the digest's entropy when R is known; its own admission of the 2^68 known-R case directly contradicts the 'harmless' claim.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the answer to distinguish two properties: R-independent node addresses and per-leaf ADRS prevent direct cross-leaf path/key transfer, but reused R disclosed by an earlier signature is attacker-known input for the next leaf. It enables FND-003993's two-message collision at that next leaf even when every WOTS+C leaf signs once. The record's own known-R paragraph states this and cannot coexist with its blanket 'harmless across leaves' conclusion.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record GRV-017452 correctly traces stateful.gsr L82-93 to SHRINCS.md L1200-1209 (H_msg_sf), confirming R and leaf address A are bound into both hash layers. However, its headline conclusion "Same R on different leaves: harmless" (L55, L79-80) is false for the exact reuse case ASK-000944 asks about. A first signature at leaf 0 reveals R in bytes 1:17 (stateful.gsr:82, SHRINCS.md:3237). If the signer reuses that R at leaf 1, the attacker knows R before the second message is chosen. The per-leaf A changes the hash input but does not make the digest unpredictable; the attacker can run FND-003993's chosen-message collision search at leaf 1 with the known R, costing ~2^68 compressions, without reusing any WOTS+C key. The record itself admits this at L81-84: "a constant or reused R... Security then falls to collision resistance, about 2^68 compressions." These two statements cannot both be true. The blanket 'harmless' answer must be rejected; FND-003993 supplies the surviving contrary case. | glm-5.3: Confirmed at PIN-R1-impl-gsr 83ec6cc7 and PIN-R1-bip 4a01ad5. Static trace right: stateful.gsr:82-93 matches H_msg_sf (SHRINCS.md:1200-1209; bound_message per :3219), and :94-124 addresses carry no R. R is public: sig[1:17] (stateful.gsr:82; signature layout SHRINCS.md:3237), and past signatures carry the leaf height/index (FND-003993 assumption 3), so a reused R is known before the later leaf's message is chosen; the public per-leaf A only changes the hash input being ground. FND-003993 section 5 (finding.md:272-293) is a one-query chosen-message collision needing no WOTS+C reuse ('One-time use does not help', :292-293); its section 6 extends it to any party learning R before the message is fixed. I independently reproduced its arithmetic: 32 4-bit digits summing to 240 (stateful.gsr:113; SHRINCS.md:433,1620

## Supporting evidence

Concrete case: use BXMSS-8, depth 8 (height 247), leaves i=0 and i=1. A valid signature for leaf 0 exposes its R in bytes 1:17. Configure the signer to reuse that R at leaf 1, where A changes to 247||BE8(1), and let the observer choose candidate messages before the next signature. At PIN-R1-impl-gsr stateful.gsr:77-93 and PIN-R1-bip SHRINCS.md:1200-1210, every such message candidate can be hashed and ground offline with the disclosed R; A changes the inputs but does not make the digest unpredictable. Search two later-message families until their 128-bit WOTS+C index vectors agree, then obtain one normal signature at leaf 1 for the harmless candidate. That signature also verifies for the colliding candidate at leaf 1, without using any WOTS+C leaf twice. FND-003993:272-293 gives this exact known-R one-query sequence and estimates about 2^68 compressions. Nothing at stateful.gsr:94-124 adds another R dependency that would remove it. The record's contradictory admission at lines 81-84 is itself further verification of the reuse branch.
