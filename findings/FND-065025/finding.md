---
id: FND-065025
type: finding
title: Stateful leaf_height glitch leaks adjacent UXMSS leaf when verify-before-release omitted
summary: A stateful leaf_height fault produces a signature rejected by verification, but leaks the full WOTS+C chain of the adjacent leaf; if the same leaf is reused (e.g., counter 63→64 in depth-70 UXMSS), the spec permits forgery per L2978, and R1 does not mandate…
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
  lines: 3121-3127
  symbol: 'shrincs_sf_leaf_select: UXMSS selects (1, FXMSS_HEIGHT-1-state_ctr)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3121-L3127
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3214-3237
  symbol: 'shrincs_sign: leaf_position, R, digest, fxmss_sign and the header encoding'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3214-L3237
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3301-3310
  symbol: 'shrincs_verify: header height and index parsing'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3301-L3310
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3322-3330
  symbol: 'shrincs_verify: digest recomputed with the header''s leaf_height and leaf_index'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3322-L3330
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1652-1665
  symbol: 'wots_c_map_digest: H_grind over WotsCGrind(node_height, node_index)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1652-L1665
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1770-1794
  symbol: 'wots_c_sign: grind with (node_height, node_index); chains with WotsCPrf including shape and depth'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1770-L1794
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 994-1014
  symbol: 'H_grind: hashes the leading 10 bytes of the ADRS, i.e. height, index and type'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L994-L1014
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3364
  symbol: 'Computation Faults: verify-before-release is not a countermeasure; fault countermeasures are a MUST'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3364
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-fxmss
- type: about
  target: CON-bxmss
- type: about
  target: SPC-computation-faults
- type: cites
  target: GRV-006489
finding_type: vector-gap
claim: R1's Computation Faults section (L3359–3364) does not mandate verify-before-release for stateful leaf_height glitches, yet such a glitch can leak the adjacent UXMSS leaf’s chain values, and if reused (e.g., counter 63→64), enables a WOTS+C two-use forgery as documented in L2978.
targets:
- PIN-R1-bip
- CON-fxmss
- CON-bxmss
- SPC-computation-faults
claimed_severity: high
severity_argument: The fault does not produce a valid signature, so the core unforgeability property holds *if* verify-before-release is used. However, R1 only states stateful faults are 'less likely to enable forgeries' (L3364) and does not require verify-before-release for them. When implementations omit this check, the leaked chain values combined with a second honest use on the same leaf permit a forgery, violating the security model under realistic deployment conditions.
assumptions:
- Implementations may omit verify-before-release for stateful faults per R1’s permissive language (L3364).
- UXMSS depth-70 counters 63 and 64 map to the same leaf index with heights differing by one bit (191 vs 190), enabling reuse of the same WOTS+C key.
evidence: Spec analysis at SHRINCS.md L3221, L3224–3226, L1659, L1786–1793, L3301–3310, L3325–3329, L1828, L3359–3364, L2978; implementation mapping at impl/shrincs.py L1774–1782, L1864–1882, L1944–1970; 5 swarm verifiers independently confirmed the misattribution of the stateless-fault sentence (L3360) to a stateful scenario and verified the root-check rejection and chain leak.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-006489 via promoted misalignment MIS-000325. GRV-006489 incorrectly claimed R1 already mandates countermeasures for this fault class by misapplying the stateless-fault sentence (L3360) to stateful faults; the MIS correctly identifies this as a spec gap analogous to FND-004383, but no existing FND explicitly covers the *stateful* leaf_height glitch and adjacent-leaf chain leak under omitted verify-before-release.
task: TASK-909535
lease: LSE-043278
misalignment_origin:
  misalignment_id: MIS-000325
  graveyard_id: GRV-006489
  liar_model: deepseek/deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The graveyard record falsely cited L3360 (stateless signing) as justification that verify-before-release does not detect this fault class, while its own analysis proves the stateful fault produces a root mismatch and is rejected—hence verify-before-release *would* catch it, and the residual chain leak constitutes a forgery vector when reused.
---

## What the text says

In `SHRINCS.md` (lines 3121-3127), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The graveyard record falsely cited L3360 (stateless signing) as justification that verify-before-release does not detect this fault class, while its own analysis proves the stateful fault produces a root mismatch and is.

## The issue

R1's Computation Faults section (L3359–3364) does not mandate verify-before-release for stateful leaf_height glitches, yet such a glitch can leak the adjacent UXMSS leaf’s chain values, and if reused (e.g., counter 63→64), enables a WOTS+C two-use forgery as documented in L2978.

## Does it matter

The fault does not produce a valid signature, so the core unforgeability property holds *if* verify-before-release is used. However, R1 only states stateful faults are 'less likely to enable forgeries' (L3364) and does not require verify-before-release for them. When implementations omit this check, the leaked chain values combined with a second honest use on the.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006489`
- **Misalignment ID:** `MIS-000325`
- **Liar model named and shamed:** **DeepSeek** (`deepseek/deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The graveyard record falsely cited L3360 (stateless signing) as justification that verify-before-release does not detect this fault class, while its own analysis proves the stateful fault produces a root mismatch and is rejected—hence verify-before-release *would* catch it, and the residual chain leak constitutes a forgery vector when reused.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record's null result fails because it applies the stateless-fault sentence at SHRINCS.md L3360 to a stateful fault that, by its own analysis, produces a signature rejected by shrincs_verify. Verification before release would prevent the leak; R1's stateful sentence (L3364) only says such faults are 'less likely' and names no check. In the concrete UXMSS depth-70 case below, the released faulted blob exposes all 32 chain values of the next genuine leaf, and the next honest counter signs another vector under that same leaf. That is the WOTS+C two-use condition R1 says permits forgeries (L2978), not a null result. This is the same gap documented in findings/FND-004383.

Independent confirmations: nemotron-3-ultra: First reviewer's misalignment verdict is correct. The graveyard record claims R1's Computation Faults section says verify-before-release does not detect this fault class, citing L3360. But L3359-3360 explicitly concerns stateless signing: 'a computation fault during stateless signing can cause a WOTS-TW key in the hypertree to sign two different values... A signature produced under such a fault can still pass verification, so verifying a signature before releasing it does not detect the fault.' The record's own analysis (lines 130-156) proves the stateful leaf_height glitch produces a blob that fails the verifier's root check (inconsistent digest and chain addresses). Thus verify-before-release WOULD catch this stateful fault. L3364 only states stateful faults are 'less likely to enable forgeries' and mandates no check. The record misattributes the stateless-fault guarantee to a stateful scenario, invalidating its null-result conclusion that 'R1 already mandates countermeasures for exactly this class.' The adjacent-leaf two-use residual exposure (chain values from leaf h^1 released without valid signature) is a real spec gap when implementations skip verify-before-release. | kimi-k3.1-pro: At 4a01ad55578d83931ffa4b29f6a8931691725a12, the mechanism and textual objection reproduce. impl/shrincs.py:1774-1782 maps UXMSS depth 70 counters 63 and 64 to (index 1, heights 191 and 190). shrincs_sign binds R/digest to the original position and later serializes the header (impl/shrincs.py:1864-1882), while wots_c_sign derives all 32 chain openings using WotsCPrf and chain steps at node_height (impl/shrincs.py:944-959; parameters at 100,125-131). Thus a post-

## Supporting evidence

At commit 4a01ad55, impl/shrincs.py L1774-1782 maps UXMSS depth 70, counter 63 to leaf i=(index 1, height 191), and counter 64 to j=(index 1, height 190). Signer: L1864-1874 computes R/digest and grinds at 191 (wots_c_sign L944-959); a fault after H_grind makes the PRF/chain steps use 190. Header encoding is L1878-1882. If the header stays 191, the verifier (L1944-1970) walks the leaked values under height-191 addresses and the root mismatches; if it becomes 190, the digest/map changes and it also mismatches. Thus verify-before-release catches the blob. But the blob still contains leaf j's 32 chain values at a fresh constant-sum vector; the later honest counter-64 signature on j supplies a second vector for the same WOTS+C key. SHRINCS.md L2978 states two uses permit forgeries. SHRINCS.md L3359-3360 is explicitly the stateless case; L3364 provides no stateful verification requirement.
