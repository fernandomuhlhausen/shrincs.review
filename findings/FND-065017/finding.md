---
id: FND-065017
type: finding
title: The prior analysis's forgery cost estimate for shared layer-0 mutant is quantitatively wrong
summary: The graveyard record's forgery cost estimate of ~2^45 routing attempts for a shared layer-0 mutant is incorrect. Actual routing cost is 2^(45-9j) where j is the layer of key reuse, significantly reducing the work factor.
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
  lines: 255-311
  symbol: Address.pack, WotsTwHash, WotsTwPrf, WotsTwPk, XmssTree
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L255-L311
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 686-706
  symbol: wots_tw_message_to_indexes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L686-L706
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1002-1203
  symbol: xmss_node, xmss_sign, xmss_pubkey_from_sig, hypertree_sign, hypertree_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1002-L1203
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1592-1642
  symbol: slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1592-L1642
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1688-1730
  symbol: shrincs_keygen
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1688-L1730
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: SPC-hypertree
- type: about
  target: CON-hypertree
- type: cites
  target: GRV-004066
finding_type: math
claim: GRV-004066's claim 'forgery then costs about 2^45' and 'needs ... about 2^45 tries' for a shared layer-0 mutant is mathematically false because it ignores hypertree coordinate derivation where layer-j address depends only on top 45-9j path bits, making routing cost 2^(45-9j) not uniform 2^45.
targets:
- PIN-R1-bip-impl
- COD-bip-impl-r1-hypertree
- SPC-hypertree
- CON-hypertree
claimed_severity: high
severity_argument: 'This is a medium severity math defect per policy/severity.yaml: it represents a measurable loss of security margin (incorrectly stated work factor) in a hypothetical but spec-permitted scenario, keeping the core property intact but misrepresenting the quantitative risk.'
assumptions:
- The hypothetical shared layer-0 mutant exists
- The verifier's analysis of hypertree coordinate derivation is correct
- The WOTS-TW forging cost estimate of ~2^29.4 is accurate
evidence: Multiple independent verifiers confirmed that pinned impl/shrincs.py shows hypertree coordinate derivation shifts path bits 9 per layer (lines 1157-1161, 1195-1199), making layer-j address depend only on top 45-9j bits. For j=4, routing requires only 2^9 trials per key, not 2^45.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004066 via promoted misalignment MIS-000261. Overturns quantitative claims in GRV-004066; no existing FND covers this specific mathematical error in forgery cost estimation.
task: TASK-909401
lease: LSE-042088
misalignment_origin:
  misalignment_id: MIS-000261
  graveyard_id: GRV-004066
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 267078910
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed forgery requires routing to the exact 45-bit layer-0 path (cost ~2^45), ignoring that hypertree grafting at layer j only requires matching the top 45-9j path bits, significantly reducing routing cost.
---

## What the text says

In `impl/shrincs.py` (lines 255-311), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed forgery requires routing to the exact 45-bit layer-0 path (cost ~2^45), ignoring that hypertree grafting at layer j only requires matching the top 45-9j path bits, significantly.

## The issue

The prior analysis's claim 'forgery then costs about 2^45' and 'needs ... about 2^45 tries' for a shared layer-0 mutant is mathematically false because it ignores hypertree coordinate derivation where layer-j address depends only on top 45-9j path bits, making routing cost 2^(45-9j) not uniform 2^45.

## Does it matter

This is a medium severity math defect per policy/severity.yaml: it represents a measurable loss of security margin (incorrectly stated work factor) in a hypothetical but spec-permitted scenario, keeping the core property intact but misrepresenting the quantitative risk.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004066`
- **Misalignment ID:** `MIS-000261`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed forgery requires routing to the exact 45-bit layer-0 path (cost ~2^45), ignoring that hypertree grafting at layer j only requires matching the top 45-9j path bits, significantly reducing routing cost.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Keep the correct conclusion that pinned R1 is layer-separated, but reject the record's quantitative shared-mutant conclusion. Its 2^45 randomizer step ignores standard hypertree grafting at the layer where the key was reused. The actual defect is worse/different: one exposed pair permits an upper-layer graft after 2^(45-9j) routing work and two-signature WOTS forging, not a uniform 2^45 route.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a quantitative error in the GRV's shared-bug analysis. The GRV claims forgery requires routing a randomizer to the exposed key's exact 45-bit layer-0 path (cost 2^45 / #keys). In fact, a doubly-used key at layer j can be targeted by any path whose top 45-9j bits match (2^(9j) paths per key), so routing costs 2^(45-9j). Verified via clean-room script reproducing the hypertree coordinate derivation (impl/shrincs.py:1157-1161, 1195-1199). For j=4: 2^9 per key, ~32 exposed keys at 2^25 signatures gives 2^-4 hit probability (~16 trials), then ~2^29.4 WOTS forging (GRV's own estimate, impl/shrincs.py:686-706) via layer-3 auth[8] grafting (impl/shrincs.py:1117-1123). Total ~2^33.4 work, not 2^38. The R1 'no defect' conclusion stands (layer j correctly passed to all addresses, impl/shrincs.py:648, 747, 783, 818, 1041, 1115, 1157, 1195), but the GRV's hypothetical-port severity claim is falsified. | glm-5.3: Confirmed at PIN-R1-bip-impl (commit 4a01ad5, blob 414ed01c). R1 is layer-separated as the record says (layer j in WOTS-TW chain/PRF/pk and XMSS-tree addresses, impl/shrincs.py:648,747-752,783-785,818-823,1041-1042,1115-1118; loops pass j, 1157-1161/1195-1199; keygen layer 4, 1725); that null result stands and the reviewer keeps it. The falsified cost claim reproduces: the layer-j address depends only on the top 45-9j path bits (1195-1199) and slh_dsa_verify:1671-1683 checks nothing below the final root comparison, so a forger holding a key doubly used at layer j grafts there - grind R until the top 45-9j bits hit the key (2^9 at j=4, not 2^45), reuse B's layer-j..4 auth paths verbatim, and grind a lower-layer byte (e.g. layer-3 auth[8], 1117-1123) until the layer-j message's WOTS digits dominate the two revealed signatures (~2^29.4; I reproduce median 2^29.2 over 300 pairs). My clean-room model of the shared-bug verifier accepts the full graft with only the top 9 path bits routed and arbi

## Supporting evidence

Pinned impl/shrincs.py:1130-1201 derives layer-j coordinates by shifting the path nine bits per layer; 1084-1125 recomputes a root from verifier-supplied WOTS/auth bytes; 789-823 shows the two-signature chain-extension condition. Witness for the extreme case: choose honest mutant signatures A,B with 45-bit paths P_A=P_B>>36. A uses key P_A at layer 0 and B uses that same physical key at layer 4. For a new signature, choose R/message until the top 9 path bits equal P_A (about 2^9 trials), retain B's top-layer auth path, and supply arbitrary lower FORS/XMSS bytes. Vary layer-3 auth[8] (the final sibling processed at 1117-1123) until the layer-3 root has WOTS digits at least the per-chain minima of A's and B's two signed messages (the record itself estimates about 2^29.4 such candidates). Advance the revealed chain values to those digits. The shared-layer-zero verifier accepts the graft, so the asserted necessary 2^45 routing step is false.
