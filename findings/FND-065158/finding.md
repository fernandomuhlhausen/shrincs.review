---
id: FND-065158
type: finding
title: SHRIMPS fallback MBS calculation omits WOTS+C digit-sum filter probability
summary: The graveyard record's fallback MBS bound of ~2^68 incorrectly assumes candidate messages pass four WOTS+C verification layers. Each layer rejects unless 16 base-256 digits sum to 2040, a 2^-9.55 probability, so only 2^-38.2 of candidates survive, raising the effective cost to…
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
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
  lines: 70-80
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L70-L80
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '238'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L238
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2148-2165
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2148-L2165
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3286-3298
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3286-L3298
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3322-3333
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3322-L3333
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3438-3440
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3438-L3440
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1195-1201
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1195-L1201
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1923-1935
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1923-L1935
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1959-1970
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1959-L1970
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-shrimps
- type: about
  target: CON-buff-security
- type: about
  target: CON-digital-signature
- type: about
  target: CON-pors-fp
- type: about
  target: CON-hypertree
- type: about
  target: IMP-famc-hashsig
- type: cites
  target: GRV-013046
finding_type: math
claim: The fallback MBS bound stated in GRV-013046 (2^68 evaluations, or 2^64 after an 8-bit filter costing 2^72 Hmsg calls) is unachievable because it ignores the mandatory probability p^4 ≈ 2^-38.2 that a candidate message passes the four lower WOTS+C verification layers required for a layer-3 root graft.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-shrimps
- CON-buff-security
- CON-digital-signature
- CON-pors-fp
- CON-hypertree
- IMP-famc-hashsig
- SPC-shrincs-keys
- SPC-shrincs-composite
- COD-bip-impl-shrincs-verify
- COD-bip-impl-r1-hypertree
claimed_severity: medium
severity_argument: This is a medium-severity defect because it constitutes a measurable loss of security margin (the claimed bound is off by a factor of 2^38). While the core property remains intact, the error misstates the effective work required for a message-binding attack.
assumptions:
- The graft attack fixes the PORS body and layers 0-3 signature bytes.
- The WOTS+C digit-sum verification is a deterministic filter applied to each candidate.
evidence: At hashsig commit da711b11, fallbackSPHINCS uses D=5 WOTS+C layers with S=2040. Verification recomputes digits and rejects unless sum equals 2040 (probability ~1/748 = 2^-9.55 per layer). For a layer-3 graft, four lower layers must pass, giving survival probability p^4 = 2^-38.2. The record's claimed 2^64 usable roots after filtering therefore requires ~2^(64+8+38.2) = 2^110.2 raw candidates.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-013046 via promoted misalignment MIS-000596. Overturns GRV-013046. References FND-002215's WOTS-TW graft analysis but correctly notes it does not apply to WOTS+C layers.
task: TASK-910015
lease: LSE-047109
misalignment_origin:
  misalignment_id: MIS-000596
  graveyard_id: GRV-013046
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 289396684
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model falsely claimed a fallback MBS of ~2^68 by applying a WOTS-TW graft analysis to WOTS+C layers, ignoring the digit-sum verification filter that rejects most candidate messages before a layer-3 root is computed.
---

## What the text says

In `SHRINCS.md` (lines 70-80), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed a fallback MBS of ~2^68 by applying a WOTS-TW graft analysis to WOTS+C layers, ignoring the digit-sum verification filter that rejects most candidate messages before a layer-3.

## The issue

The fallback MBS bound stated in the prior analysis (2^68 evaluations, or 2^64 after an 8-bit filter costing 2^72 Hmsg calls) is unachievable because it ignores the mandatory probability p^4 ≈ 2^-38.2 that a candidate message passes the four lower WOTS+C verification layers required for a layer-3 root graft.

## Does it matter

This is a medium-severity defect because it constitutes a measurable loss of security margin (the claimed bound is off by a factor of 2^38). While the core property remains intact, the error misstates the effective work required for a message-binding attack.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013046`
- **Misalignment ID:** `MIS-000596`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed a fallback MBS of ~2^68 by applying a WOTS-TW graft analysis to WOTS+C layers, ignoring the digit-sum verification filter that rejects most candidate messages before a layer-3 root is computed.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record applies FND-002215's WOTS-TW layer-graft cost to WOTS+C layers. With fixed lower signatures, most candidate messages never produce a layer-3 root, so the claimed 2^68 (or 2^64 roots plus 2^72 Hmsg) cannot be achieved as written. Recompute the fallback bound including p^4=2^-38.19; the full-tau PORS-root route (about 2^84 root trials before MMax filtering) is the relevant simple alternative. This is a correction to the record's numerical answer, not a new SHRINCS protocol break.

Independent confirmations: nemotron-3-ultra: The graveyard record's fallback MBS claim of ~2^68 (or 2^64 evals + 2^72 Hmsg after 8-bit filter) incorrectly applies FND-002215's WOTS-TW graft analysis to SHRIMPS fallback's WOTS+C layers. At hashsig da711b11, fallbackSPHINCS uses D=5 layers of WOTS+C with S=2040 (shrimps.go:222-234). Each WOTS+C verification calls verifyDigits (wotsc/wots.go:418-434) which rejects unless 16 base-256 digits sum to 2040 — probability p≈1/748=2^-9.55 per layer. The layer-3 graft fixes the PORS body and layer-0..3 signature bytes, so a candidate yields a layer-3 root only if all four lower WOTS+C verifications accept it (xmss/xmss.go:168-169 → wotsc/wots.go:470-490, called per layer in sphincs/hypertree.go:143-159). Four layers pass with probability p^4=2^-38.2, so the claimed 2^72 Hmsg calls actually require 2^110.2. The record omits this mandatory filter. The correct simple bound is a full (tau, PORS-root) collision on 40+128=168 bits at ~2^84 trials (before MMax factor), which avoids all lower WOTS checks. Sibling/ownership arguments (shrimps.go:383-391,515-543,579-625; thash.go:122-136) are correct. | kimi-k3.1-pro: At hashsig da711b11, fallbackSPHINCS sets D=5 and WOTS+C S=2040 (go/shrimps/shrimps.go:222-234). Verification recomputes the PORS root and every hypertree layer (go/sphincs/sphincs.go:217-244; go/sphincs/hypertree.go:139-161); each XMSS layer calls WOTSPlusCPKFromSig (go/xmss/xmss.go:163-175), and verifyDigits rejects a digit sum other than 2040 (go/wotsc/wots.go:416-433,470-489). With R, the PORS body and layers 0..3 fixed for the layer-3 graft, these are four mandatory gates absent from R1's WOTS-TW graft. My clean-room exact DP over 16 base-256 digits gives Pr[sum=2040]=0.00133688584248=2^-9.546908 (1/748.0070), so survival is p^4=2^-38.187632. Obtaining about 2^64 usable layer-3 roots after top-8 filtering therefore needs abou

## Supporting evidence

At hashsig da711b11, fallbackSPHINCS sets D=5 and WOTS+C with S=2040 (go/shrimps/shrimps.go:222-234). HT.PKFromSig verifies every layer (go/sphincs/hypertree.go:143-159), XMSS calls WOTSPlusCPKFromSig (go/xmss/xmss.go:163-170), and verifyDigits errors unless the 16 base-256 digits sum to 2040 (go/wotsc/wots.go:420-431,470-489). Fix R, the PORS body, and layer-0..3 signature bytes as the graft requires. For the fallback parameters p=Pr[sum=2040]=1/748, so all four lower checks pass for only p^4=2^-38.19 of candidates. In the record's top-8-filtered variant, obtaining 2^64 usable layer-3 roots therefore takes 2^(64+8)*748^4=2^110.19 raw candidates, not 2^72 Hmsg calls; MMax (go/pors/pors.go:453-457) reduces the usable share further. A PORS-root collision with all 40 tau bits equal avoids those lower WOTS checks and costs about 2^84 root trials before the MMax constant.
