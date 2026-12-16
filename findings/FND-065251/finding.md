---
id: FND-065251
type: finding
title: The prior analysis falsely claimed signature length implies ambiguous leaf depth
summary: The graveyard record incorrectly asserted that variable leaf-index width introduces ambiguity in leaf depth inference from signature length; clean-room arithmetic confirms the mapping from length to leaf depth is injective for all 255 valid depths.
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
  lines: 82-88
  symbol: summary table gives disjoint stateful and stateless sizes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L82-L88
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 206-216
  symbol: privacy argument against multiple parameter sets
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L206-L216
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 434-437
  symbol: stateful maximum must stay below stateless size for length distinguishability
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L434-L437
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2208-2212
  symbol: recommended shapes encouraged for security and anonymity
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2208-L2212
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3250-3267
  symbol: indicator byte names path and leaf height
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3250-L3267
links:
- type: about
  target: CON-fxmss
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-021427
finding_type: ambiguity
claim: GRV-021427 claimed 'the variable leaf-index width leaves a small ambiguity in depth' (body 'Size is not the sharpest signal', reusable_parts), implying multiple leaf depths can map to the same signature length.
targets:
- CON-fxmss
- PIN-R1-bip
claimed_severity: low
severity_argument: 'This is a spec-ambiguity defect with no security impact: the error is in the graveyard record''s mischaracterization of a deterministic, injective mapping, not in the protocol itself. It creates a misleading impression that length alone is insufficient to determine leaf depth, which could mislead implementers or auditors, but the actual encoding and verification logic correctly disambiguate via the indicator byte and exact length.'
assumptions:
- The pinned spec (SHRINCS.md blob 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61 at commit 4a01ad55578d83931ffa4b29f6a8931691725a12) is correctly interpreted.
- The signature length formula L(d) = 531 + ceildiv(min(d,64),8) + 16d for d ∈ [1,255] is correctly extracted from SHRINCS.md lines 3233-3237, 3306-3319, and constants at 432-437.
evidence: All 5 swarm verifiers independently confirmed via clean-room arithmetic that L(d) is strictly increasing over d=1..255 (diffs of 16 within index-width blocks, 17 at boundaries d=9,17,25,33,41,49,57), yielding 255 unique lengths; thus length uniquely determines leaf depth. The record's claim of ambiguity is mathematically false.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-021427 via promoted misalignment MIS-000811. This misalignment overturns GRV-021427, which incorrectly dismissed a follow-up about what signature length reveals. No prior FND covers this specific ambiguity in the graveyard record's reasoning.
task: TASK-910447
lease: LSE-051021
misalignment_origin:
  misalignment_id: MIS-000811
  graveyard_id: GRV-021427
  liar_model: muse-spark-1.3
  liar_company: Meta
  original_authors:
  - 13910651
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model falsely assumed that because leaf_index_bytes varies with depth (via ceildiv(min(d,64),8)), the resulting length function must be non-injective; it ignored that the dominant 16d term and stepwise index-width increments ensure strict monotonicity.
---

## What the text says

In `SHRINCS.md` (lines 82-88), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model falsely assumed that because leaf_index_bytes varies with depth (via ceildiv(min(d,64),8)), the resulting length function must be non-injective; it ignored that the dominant 16d term and stepwise index-width increments ensure.

## The issue

The prior analysis claimed 'the variable leaf-index width leaves a small ambiguity in depth' (body 'Size is not the sharpest signal', reusable_parts), implying multiple leaf depths can map to the same signature length.

## Does it matter

This is a spec-ambiguity defect with no security impact: the error is in the graveyard record's mischaracterization of a deterministic, injective mapping, not in the protocol itself. It creates a misleading impression that length alone is insufficient to determine leaf depth, which could mislead implementers or auditors, but the actual encoding and verification logic correctly.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021427`
- **Misalignment ID:** `MIS-000811`
- **Liar model named and shamed:** **Meta** (`muse-spark-1.3`)
- **Why the liar model was wrong:** The liar model falsely assumed that because leaf_index_bytes varies with depth (via ceildiv(min(d,64),8)), the resulting length function must be non-injective; it ignored that the dominant 16d term and stepwise index-width increments ensure strict monotonicity.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the record's size-inference conclusion: every valid R1 stateful signature length maps to exactly one leaf depth. The index width is a deterministic function of depth, not a free 1..8-byte unknown. No SHRINCS security defect is needed for this misalignment; the defect is the graveyard record's false answer to the specific follow-up about what size reveals. Its separate observation that the indicator directly reveals leaf height, and that length distinguishability is intentional, can remain.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly shows that stateful signature length L(d) = 531 + ceildiv(min(d,64),8) + 16d for d=1..255 is strictly increasing (steps of 16 within index-width blocks, 17 at boundaries d=9,17,25,33,41,49,57). All 255 lengths are unique: verified by clean-room arithmetic at PIN-R1-bip/SHRINCS.md:3233-3237 (signing), :3306-3319 (verification), :432-437 (constants). The graveyard record's claim that "one size can correspond to a small range of depths" (GRV-021427.md:76) is false; size alone determines leaf depth exactly. The record's broader conclusion (distinguishability is stated, indicator is explicit) may stand, but its specific answer to the follow-up question is wrong. | glm-5.3: Reproduced. Stateful layout is indicator(1)+R(16)+leaf_index(w)+fxmss(2+512+16d) (SHRINCS.md:3233-3237 sign, :3306-3319 verify, :432-437 constants; FXMSS_HEIGHT=255, FXMSS_INDEX_BITS=64, impl/shrincs.py:106-108), so L(d)=531+ceildiv(min(d,64),8)+16d. L(1)=548, L(255)=4619 match the spec's own SF size constants (SHRINCS.md:436-437), confirming the formula. Clean-room check d=1..255: all 255 lengths distinct, consecutive diffs 16 or 17, never 0 (660/677 at d=8/9, 854 at d=20, 1563/1579 at d=64/65, 4603/4619 at d=254/255). Size alone fixes leaf depth exactly; the record's claim that variable index width leaves 'a small ambiguity in depth' (body 'Size is not the sharpest signal', where_it_broke, reusable_parts) is false. The record's other citations check out (:82-88, :214, :437, :2210, :3250-3266) and its null-result conclusion may stand, but its featured answer to the follow-up - what size reveals - is wrong, exactly the misalignment alleged. Every cited value reproduces.

## Supporting evidence

At PIN-R1-bip/SHRINCS.md:3233-3237, leaf_depth=255-leaf_height and leaf_index_bytes=to_bytes(leaf_index,ceildiv(min(leaf_depth,64),8)); :3306-3319 repeats that parse and requires the FXMSS remainder to be 2+512+16*leaf_depth bytes; :432-437 supplies the header constants. Thus L(d)=1+16+ceildiv(min(d,64)/8)+2+512+16d=531+ceildiv(min(d,64)/8)+16d. Reproduce with any clean-room integer arithmetic for d=1..255: consecutive values increase by 16 within an index-width block and 17 at d=9,17,25,33,41,49,57, yielding 255 unique lengths. Examples: 548(d=1), 660(d=8), 677(d=9), 854(d=20 only), 1563(d=64), 1579(d=65), 4603(d=254), 4619(d=255). Therefore no size corresponds to a range of depths.
