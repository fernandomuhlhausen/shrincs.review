---
id: FND-065168
type: finding
title: Incorrect structural exclusion bound for BXMSS depth 64 in sf_out/sl_in match analysis
summary: Graveyard record GRV-028551 claimed at least 99.6% of keys structurally exclude the forced sf_out/sl_in match for all contexts. For BXMSS depth 64, the actual exclusion fraction is ~96.9%, invalidating the claimed bound.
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
- pin: PIN-R4-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1744-1785
  symbol: 'shrincs_sf_leaf_select: UXMSS returns (0, 255-d) or (1, 254-ctr); BXMSS returns (ctr, 255-d)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L1744-L1785
- pin: PIN-R4-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1713-1719
  symbol: 'shrincs_keygen structure checks: shape 0 or 1, depth not zero, BXMSS depth at most 64'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L1713-L1719
- pin: PIN-R4-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 535-561
  symbol: 'H_msg_sf: leaf = leaf_height(1) || leaf_index(8, big-endian) in both SHA-256 inputs'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L535-L561
- pin: PIN-R4-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1926-1955
  symbol: 'shrincs_verify: indicator 255 is stateless; any height below 255 is taken, index bound only below depth 64'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L1926-L1955
- pin: PIN-R4-bip-src
  path: SHRINCS.md
  blob: 63d6e69c432cb5bc8dff6589069e332be7ff48c8
  lines: 2196-2312
  symbol: 'FXMSS Tree Shapes: UXMSS depth up to 255 recommended, BXMSS up to 64, custom shapes, verifier shape-agnostic'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/SHRINCS.md#L2196-L2312
links:
- type: about
  target: SPC-fxmss-shapes
- type: about
  target: PIN-R4-bip-impl
- type: about
  target: PIN-R4-bip-src
- type: cites
  target: GRV-028551
finding_type: math
claim: The probability bound 'at least 1 - 2^-8 of keys (99.6%)' for structural exclusion of the forced sf_out/sl_in match, as stated in GRV-028551 summary and lines 143-167, is mathematically incorrect for the admissible BXMSS depth 64 structure.
targets:
- SPC-fxmss-shapes
- PIN-R4-bip-impl
- PIN-R4-bip-src
claimed_severity: medium
severity_argument: 'This is a low-severity math defect: a core security property (unforgeability) remains intact, but a claimed security-margin bound is quantitatively wrong by a measurable factor (~2.7% absolute error). The error does not create a new forgery route or break the 2^200 work bound.'
assumptions:
- The pinned implementation (PIN-R4-bip-impl) defines BXMSS_MAX_DEPTH=FXMSS_INDEX_BITS=64.
- The forced leaf condition from GRV-026913 is correct.
- sf_root bytes are independent and uniformly random.
evidence: For BXMSS depth 64, shrincs_sf_leaf_select returns (state_ctr, 191) for any 64-bit state_ctr. Per-context reachability requires sf_root[14-c]=191 (1/256). Union over 8 contexts is 1-(255/256)^8 ≈ 0.0308, making the unreachable fraction ~0.969, not ≥0.996. Multiple verifiers reproduced this calculation against the pinned code.
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-028551 via promoted misalignment MIS-000733. Overturns GRV-028551. No existing FND covers this specific bound error.
task: TASK-910328
lease: LSE-049892
misalignment_origin:
  misalignment_id: MIS-000733
  graveyard_id: GRV-028551
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 18668756
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-028551 incorrectly aggregated per-context probabilities, claiming a union bound of 'at least 1-2^-8' for all contexts. For BXMSS depth 64, the correct union probability is ~7.89*2^-8, violating the claimed lower bound.
---

## What the text says

In `impl/shrincs.py` (lines 1744-1785), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly aggregated per-context probabilities, claiming a union bound of 'at least 1-2^-8' for all contexts. For BXMSS depth 64, the correct union probability is ~7.89*2^-8, violating the claimed lower.

## The issue

The probability bound 'at least 1 - 2^-8 of keys (99.6%)' for structural exclusion of the forced sf_out/sl_in match, as stated in the prior analysis summary and lines 143-167, is mathematically incorrect for the admissible BXMSS depth 64 structure.

## Does it matter

This is a low-severity math defect: a core security property (unforgeability) remains intact, but a claimed security-margin bound is quantitatively wrong by a measurable factor (~2.7% absolute error). The error does not create a new forgery route or break the 2^200 work bound.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-028551`
- **Misalignment ID:** `MIS-000733`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-028551 incorrectly aggregated per-context probabilities, claiming a union bound of 'at least 1-2^-8' for all contexts. For BXMSS depth 64, the correct union probability is ~7.89*2^-8, violating the claimed lower bound.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct or remove GRV-028551's claim that at least 1-2^-8 of keys structurally exclude the match for every c and every admissible structure. BXMSS depth 64 permits every 64-bit index, so its all-context structural exclusion is about 96.9174%, not at least 99.6094%. The record's answers that no shape universally rules out the forced leaf and that separation still requires the 2^200 work bound need not change; the defect is the unsupported tight probability bound in its summary and lines 143-167.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's misalignment finding. At PIN-R4-bip-impl (aba7b302), impl/shrincs.py:1781 returns (state_ctr, 191) for BXMSS depth 64 for ANY UInt64 state_ctr because tree_depth (64) >= FXMSS_INDEX_BITS (64). For c=0..7, forced height = sf_root[14-c]; match requires sf_root[14-c]=191 (1/256 per c). Eight independent root bytes give union reachability 1-(255/256)^8 = 0.030826 = 7.89*2^-8, not <=2^-8. Never-reachable fraction = 0.9692, not >=0.9961. Concrete witness: shape=1, depth=64, c=0, sf_root[14]=0xbf, sf_root[15]=0, state_ctr=0, msg_sl=00^7 forces leaf (191,0), selected at counter 0. Graveyard lines 143-167 claim 'at least 99.6% of keys' exclusion; actual is ~96.9%. Qualitative conclusion (2^200 work bound) unchanged. | glm-5.3: Verified against the byte-identical pinned blob 414ed01c (/work/pins/PIN-R1-bip-impl/impl/shrincs.py, same blob the record cites at PIN-R4-bip-impl): L107-108 BXMSS_MAX_DEPTH=FXMSS_INDEX_BITS=64; L1718/L1849 admit BXMSS depth 64; L1779-1782 return (state_ctr,191) for every UInt64 counter at depth 64 with no counter bound; L560-561 leaf=height(1)||index(8,BE); L1938-1951 verifier takes any height<255. The record claims (summary, where_it_broke, body L165-167) 'for at least 1-2^-8 of keys (99.6%) the signer can never match, for any c ... that much is structural', and where_it_broke scopes its per-c analysis 'for every c and every structure', including 'BXMSS d=64 only if counters near 2^64 count'. Under that same accounting the candidate's math reproduces exactly: per-c reachability at d=64 is P(sf_root[14-c]=191)=1/256 on 8 distinct bytes sf_root[7..14]; union 1-(255/256)^8=0.030826=7.89*2^-8; never-reachable 96.92%<99.61%. The record's union table ('BXMSS depth 8 or 20 give 2^-16') omits depth 64, the one structure its own per-c table puts at 2^-8 for every c, so th

## Supporting evidence

At PIN-R4-bip-impl (aba7b302fbd97059a52f06c3feb2acde9d3f56e0), impl/shrincs.py:106-108 defines BXMSS_MAX_DEPTH=FXMSS_INDEX_BITS=64; :1779-1782 returns (state_ctr,255-depth) whenever depth>=64, without a counter bound. With c=|ctx_sl| in 0..7, the record's own forced condition is height=sf_root[14-c], top c+1 index bytes=sf_root[15-c:16], and remaining bytes=msg_sl. At depth 64 every such index is a valid state_ctr, so each c succeeds exactly when its distinct root byte equals 191. Eight independent 1/256 events yield 1-(255/256)^8=0.030826075519044704. Reproduce the direct witness with shape=1, depth=64, c=0, sf_root[14]=0xbf, sf_root[15]=0, state_ctr=0, msg_sl=seven zero bytes: the required leaf is (0xbf,0), exactly returned at counter 0. This counters the asserted all-context bound; it does not claim a protocol defect or reduce the independently derived 2^200 fixed-byte hash condition.
