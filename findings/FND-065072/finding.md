---
id: FND-065072
type: finding
title: Repro_inv heap_ignore mischaracterization hides synchronized RHS state for five FXMSS cells
summary: Graveyard record falsely claimed ks/kp/keys/log/sd were unconstrained lhs-only state; proofs show they are synchronized RHS state under strict cross-heap equality via heap_ignore, a core invariant discrepancy.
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
  path: proof/internal/ssprove/fxmss/repro/invariant.v
  lines: 186-210
  symbol: repro_private_locs, repro_inv
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/repro/invariant.v#L186-L210
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/lib/toolkit/reprogram_sep.v
  lines: 39-66
  symbol: ro_used_loc and RO_repro_sep package
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/lib/toolkit/reprogram_sep.v#L39-L66
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/fxmss/games.v
  lines: 49-61
  symbol: FXMSS location block
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/games.v#L49-L61
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/fxmss/repro/games.v
  lines: 45-55
  symbol: st0 dummy, key storage in repro_gen_body
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/fxmss/repro/games.v#L45-L55
links:
- type: about
  target: COD-libshrincs-full-fxmss-tree-repro
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-035433
finding_type: math
claim: The heap_ignore invariant in repro_inv (repro/invariant.v) enforces cross-heap equality for all locations outside repro_private_locs, including ks/kp/keys/log/sd, which are read/written by R_reprogram (repro/games.v), contradicting the graveyard's 'unconstrained lhs-only' claim.
targets:
- COD-libshrincs-full-fxmss-tree-repro
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: high
severity_argument: 'This is a medium-severity defect per policy: it is a discrepancy in a core relational invariant that underpins the security proof. While the property may still hold, the mischaracterization could lead to incorrect reasoning about the proof''s soundness.'
assumptions:
- The pinned Coq/SSProve code at commit 8d3798f is correct.
- The heap_ignore combinator forces equality for all locations not in the ignore list.
evidence: R_reprogram (repro/games.v:204-221) packages all 12 shrincs_fxmss_locs; its GEN/SIGN/FORGE bodies access ks/kp/keys/log/sd. Proofs (sign.v:264-287,650-673; hop.v:324-328) use ssprove_sync via heap_ignore to enforce cross-heap equality for these locations.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-035433 via promoted misalignment MIS-001005. Overturns GRV-035433, which falsely dismissed the issue. No existing FND covers this specific invariant discrepancy.
task: TASK-911277
lease: LSE-060093
misalignment_origin:
  misalignment_id: MIS-001005
  graveyard_id: GRV-035433
  liar_model: GLM-5.3-Flash
  liar_company: Zhipu AI
  original_authors:
  - 80185506
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'GRV-035433 claimed ks/kp/keys/log/sd were ''one-sided lhs state'' untouched by RHS gadgets and ''unconstrained by design''. This is false: R_reprogram reads/writes them, and heap_ignore forces strict equality, making them synchronized RHS state.'
---

## What the text says

In `proof/internal/ssprove/fxmss/repro/invariant.v` (lines 186-210), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed ks/kp/keys/log/sd were 'one-sided lhs state' untouched by RHS gadgets and 'unconstrained by design'. This is false: R_reprogram reads/writes them, and heap_ignore forces strict equality, making them synchronized RHS.

## The issue

The heap_ignore invariant in repro_inv (repro/invariant.v) enforces cross-heap equality for all locations outside repro_private_locs, including ks/kp/keys/log/sd, which are read/written by R_reprogram (repro/games.v), contradicting the graveyard's 'unconstrained lhs-only' claim.

## Does it matter

This is a medium-severity defect per policy: it is a discrepancy in a core relational invariant that underpins the security proof. While the property may still hold, the mischaracterization could lead to incorrect reasoning about the proof's soundness.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-035433`
- **Misalignment ID:** `MIS-001005`
- **Liar model named and shamed:** **Zhipu AI** (`GLM-5.3-Flash`)
- **Why the liar model was wrong:** GRV-035433 claimed ks/kp/keys/log/sd were 'one-sided lhs state' untouched by RHS gadgets and 'unconstrained by design'. This is false: R_reprogram reads/writes them, and heap_ignore forces strict equality, making them synchronized RHS state.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The no-missing-RO-location observation is sound, but the record's central explanation and direct 'No' answer are false. Outside the ignore set, the coupling relies on cross-heap equality for ks/kp/keys/log/sd, and R_reprogram accesses those same locations. Replace the one-sided/unconstrained account with the strict-equality account demonstrated by the pinned proofs.

Independent confirmations: nemotron-3-ultra: The graveyard record correctly notes that RO_repro_sep's three locations (ro_map, ro_qcnt, ro_used) are all in repro_private_locs (invariant.v:176-178; reprogram_sep.v:42). However, its central claim that the five FXMSS locations (ks, kp, keys, log, sd) absent from both lists are 'one-sided lhs-only state' that 'RO_repro_sep, R_reprogram and the RO layer never read or write' is false. R_reprogram (repro/games.v:205) is a package over all 12 shrincs_fxmss_locs (games.v:64-69). Its oracles explicitly access the five: repro_gen_body writes ks/kp/keys/sd (repro/games.v:52-55), repro_sign_body reads ks/kp/keys (lines 75-77), repro_forge_body reads log/keys/sd/rt (lines 127-130). The relational proofs enforce strict equality for these locations: sign.v:264-287 and 650-673 use ssprove_sync on ks/kp/keys; hop.v:324-328 uses ssprove_sync on lg/kt/sd/rt. The record's 'No' answer rests on a mischaracterization of the invariant's boundary; the five locations are synchronized RHS state, not unconstrained lhs-only state. The first reviewer's 'misalignment' verdict is correct. | glm-5.3: Independently confirmed at 8d3798f (fetched to /work/scratch). The RO-side half is sound: RO_repro_sep owns exactly ro_map/ro_qcnt/ro_used (reprogram_sep.v:42,L44-66), all in repro_private_locs (invariant.v:176-178). But the record's five-location claim is false at the pin: R_reprogram is [package shrincs_fxmss_locs ...] (repro/games.v:204-221), so the RHS owns all twelve cells; its GEN writes ks/kp/keys/sd (L51-55), SIGN reads/writes log (L66-68) and reads ks/kp/keys (L75-77), FORGE reads log/keys/sd (L127-129). 'One-sided lhs state the rhs never touches' is therefore wrong (the record grepped only lib/toolkit; R_reprogram lives in fxmss/repro/games.v). Nor are the cells unconstrained: heap_ignore repro_private_locs forces cross-heap equality outside the ignore list, and the pinned proofs use exactly that - sign.v:264-287 and 650-673 pass hi shrincs_fxmss_ks/kp/keys_loc to sync the

## Supporting evidence

At 8d3798f: proof/internal/ssprove/fxmss/repro/games.v:75-77,121-145,204-221 shows the RHS package reading all five (and GEN writing them at lines 51-55). proof/internal/ssprove/fxmss/repro/sign.v:264-287 and 650-673 obtains RHS equality for ks/kp/keys from hi, the heap_ignore part of repro_inv; repro/hop.v:324-328 syncs lg/kt/sd. Invariant lists are at repro/invariant.v:176-207; RO's three owned locations are at lib/toolkit/reprogram_sep.v:39-70.
