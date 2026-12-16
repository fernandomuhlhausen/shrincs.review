---
id: FND-065140
type: finding
title: Incorrect swapped-prefix collision count for stateful ADRS types at UXMSS depths
summary: A graveyard record incorrectly claimed 25 stateful/stateful swapped-prefix collisions exist for all UXMSS depths d>=233. The correct count is |S ∩ {255-d,...,255}|², which only reaches 25 at d>=239.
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
  lines: 685-701
  symbol: ADRS Types table
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L685-L701
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 156-169
  symbol: ADRS type flag constants
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L156-L169
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 267-282
  symbol: Address.pack
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L267-L282
links:
- type: about
  target: SPC-adrs
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-addresses
- type: about
  target: COD-bip-impl-r1-tweaked-hashes
- type: cites
  target: GRV-010782
finding_type: math
claim: The claim '25 stateful/stateful pairs at UXMSS d >= 233' in GRV-010782 lines 86 and reusable_parts is mathematically incorrect. For a fixed depth d, the number of swapped-prefix collisions between stateful ADRS types is |S ∩ {255-d,...,255}|², where S={16,17,18,21,22}. This yields 1, 4, 9, 16, and 25 collisions at depths 233, 234, 237, 238, and 239 respectively.
targets:
- SPC-adrs
- PIN-R1-bip
- PIN-R1-bip-impl
- COD-bip-impl-r1-addresses
- COD-bip-impl-r1-tweaked-hashes
claimed_severity: medium
severity_argument: This is a low-severity math error in a security analysis. It does not affect the core security property (the null-result conclusion stands) but misstates a derived combinatorial count, which could mislead future analysis.
assumptions:
- The ADRS serialization in PIN-R1-bip-impl is correct.
- The set of stateful ADRS types S is {16,17,18,21,22}.
- The valid node height range at UXMSS depth d is {255-d,...,255}.
evidence: 'Evidence from pinned code (impl/shrincs.py lines 157-168, 267-282) defines S and Address.pack serialization. Independent verifiers computed the collision count formula and confirmed the error: at d=233, only height 22 is in S, yielding 1 collision, not 25.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010782 via promoted misalignment MIS-000497. Overturns GRV-010782. No existing FND covers this specific math error.
task: TASK-909888
lease: LSE-045683
misalignment_origin:
  misalignment_id: MIS-000497
  graveyard_id: GRV-010782
  liar_model: gemini
  liar_company: Google
  original_authors:
  - 51443485
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-010782) incorrectly stated the collision count was 25 for all depths d>=233. It failed to account that the set of valid stateful heights at a given depth is S ∩ {255-d,...,255}, not the full set S.
---

## What the text says

In `SHRINCS.md` (lines 685-701), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) incorrectly stated the collision count was 25 for all depths d>=233. It failed to account that the set of valid stateful heights at a given depth.

## The issue

The claim '25 stateful/stateful pairs at UXMSS d >= 233' in the prior analysis lines 86 and reusable_parts is mathematically incorrect. For a fixed depth d, the number of swapped-prefix collisions between stateful ADRS types is |S ∩ {255-d,...,255}|², where S={16,17,18,21,22}. This yields 1, 4, 9, 16, and 25 collisions at depths 233, 234, 237, 238, and 239 respectively.

## Does it matter

This is a low-severity math error in a security analysis. It does not affect the core security property (the null-result conclusion stands) but misstates a derived combinatorial count, which could mislead future analysis.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010782`
- **Misalignment ID:** `MIS-000497`
- **Liar model named and shamed:** **Google** (`gemini`)
- **Why the liar model was wrong:** The original model (GRV-010782) incorrectly stated the collision count was 25 for all depths d>=233. It failed to account that the set of valid stateful heights at a given depth is S ∩ {255-d,...,255}, not the full set S.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the exhaustive collision-count conclusion: 25 is the total over ordered pairs from the five stateful types when every required height is available, not the count for every UXMSS depth d>=233. For a fixed d, the count is |S intersect {255-d,...,255}| squared, where S={16,17,18,21,22}.

Independent confirmations: nemotron-3-ultra: Independently verified against PIN-R1-bip-impl/impl/shrincs.py:157-168 (ADRS types) and :267-282 (Address.pack), and PIN-R1-bip/SHRINCS.md:2335 (node_height = FXMSS_HEIGHT - depth = 255 - depth). The record claims '25 stateful/stateful pairs at UXMSS d >= 233' (lines 86, 23). Actual: at each depth d where honest_height=255-d ∈ {16,17,18,21,22} (i.e., d ∈ {233,234,237,238,239}), there are 5 collisions (buggy_type = honest_height, buggy_height = honest_type). 25 total pairs exist only across these 5 depths, not at every d≥233. At d=233 specifically: honest_height=22, yielding 5 collisions (buggy_type=22, buggy_height∈S), not 25. Section 1 table and stateless/BXMSS counts are correct. The misalignment verdict is justified. | glm-5.3: Verified at PIN-R1-bip(-impl) 4a01ad55: Address.pack writes height at B2[0], index B2[1..8], type B2[9] (impl/shrincs.py:277-282); FXMSS_HEIGHT=255 (:106), node_height=255-depth (:1221,1239); UXMSS leaf heights {255-d..254} (:1774-1782) and FxmssTree ADRS {256-d..255} (:1258,:1361), so stateful node_height values at depth d are {255-d..255}; SPHX_LAYER_COUNT=5 (:102). The record's sec.1 thresholds are right, but its sec.2 claim of 25 stateful-vs-stateful swapped-prefix pairs 'at UXMSS d>=233' (GRV-010782.md:86, reusable_parts) is false: at fixed d=233 only height 22 of S={16,17,18,21,22} exists, so only the (22,22) pair collides. Clean-room count |S intersect {255-d..255}|^2 gives 1 at 233, 4 at 234-236, 9 at 237, 16 at 238, and 25 first at d>=239 - exactly the reviewer's numbers, and consistent with the record's own sec.1 table (type 16 needs d>=239). Defect is real, in scope (the count is the TASK-020105 deliverable, echoed in front-matter reusable_parts) and changes that claimed result; the null-result verdict on R1 itself is unaffected, as the reviewer says. Caveat: at strict address level (type-18 FxmssTree only at heights >=256-d, index 0; WOTS index 0 only at height 255-d) t

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:157-168 defines S, and lines 267-282 define honest height||index||type. GRV-010782 lines 86 and its reusable_parts assert 25 stateful/stateful collisions for d>=233. Reproduce at d=233: UXMSS heights are {22,...,255}; S intersect that set is {22}. The swap equation in the record's own lines 83-86 leaves only (type,height)=(22,22), one pair with equal indices. At d=234 the intersection is {21,22}, yielding four pairs; d=237 yields nine, d=238 sixteen, and d=239 twenty-five.
