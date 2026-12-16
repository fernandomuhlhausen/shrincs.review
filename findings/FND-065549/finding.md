---
id: FND-065549
type: finding
title: AppliedPQC stateful verification hash count off by one, misstates exact bound
summary: The graveyard record claimed a worst-case of 496 fixed-input hashes plus one h_msg_sf. The correct count is 497 fixed-input hashes plus one h_msg_sf, due to an omitted H_grind call in WOTS+C verification.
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
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 363-396
  symbol: Shrincs::verify
- pin: PIN-R1-impl-appliedpqc
  path: src/fxmss.rs
  lines: 117-145
  symbol: fxmss_pubkey_from_sig
- pin: PIN-R1-impl-appliedpqc
  path: src/params.rs
  lines: 13-73
  symbol: WOTS_C_CONSTANT_SUM; FXMSS_HEIGHT; SF_SIGNATURE_SIZE_MAX
links:
- type: about
  target: COD-apqc-verify
- type: about
  target: PIN-R1-impl-appliedpqc
- type: cites
  target: GRV-018783
finding_type: math
claim: The exact worst-case fixed-input hash count for Shrincs::verify stateful path at leaf_height=0 is 497, not 496, as proven by the mandatory S::h_grind call in wots_c_map_digest.
targets:
- COD-apqc-verify
- PIN-R1-impl-appliedpqc
claimed_severity: low
severity_argument: This is a low-severity math discrepancy. The core bounded-work conclusion remains intact, and the security margin is unaffected. The error is a precise numerical misstatement in a security-relevant bound.
assumptions:
- The pinned code at AppliedPQC/shrincs-rs@e4b37e8c is correct.
- The hash function calls are counted as per the implementation's control flow.
evidence: Code inspection of src/wots.rs lines 265-278 shows an S::h_grind call at line 273 during every WOTS+C verification. This adds one fixed-input hash not counted in the graveyard record's sum of 240 chain steps, 1 t_l, and 255 Merkle steps.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-018783 via promoted misalignment MIS-000730. Overturns GRV-018783. No existing FND covers this specific exact-bound error.
task: TASK-910325
lease: LSE-049821
misalignment_origin:
  misalignment_id: MIS-000730
  graveyard_id: GRV-018783
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61910634
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model (GRV-018783) claimed a ceiling of 496 fixed-input hashes, omitting the H_grind evaluation. It was wrong because it failed to account for all hash function calls in the WOTS+C verification path.
---

## What the text says

In `src/lib.rs` (lines 363-396), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) claimed a ceiling of 496 fixed-input hashes, omitting the H_grind evaluation. It was wrong because it failed to account for all hash function calls in the.

## The issue

The exact worst-case fixed-input hash count for Shrincs::verify stateful path at leaf_height=0 is 497, not 496, as proven by the mandatory S::h_grind call in wots_c_map_digest.

## Does it matter

This is a low-severity math discrepancy. The core bounded-work conclusion remains intact, and the security margin is unaffected. The error is a precise numerical misstatement in a security-relevant bound.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-018783`
- **Misalignment ID:** `MIS-000730`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model (GRV-018783) claimed a ceiling of 496 fixed-input hashes, omitting the H_grind evaluation. It was wrong because it failed to account for all hash function calls in the WOTS+C verification path.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the exact accounting from 496 to 497 fixed-input hash evaluations plus one h_msg_sf call. The record counted only 240 chain steps, the final chain-tip compression and 255 Merkle steps, omitting the H_grind call that derives and validates the signature's sum-240 digit vector. This does not create unbounded work; it falsifies the record's central tight numerical bound.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's misalignment verdict. The graveyard record claims 496 fixed-input hashes (240 WOTS+C chain steps + 1 t_l + 255 Merkle) plus h_msg_sf. However, wots_c_map_digest (src/wots.rs:265-278) calls S::h_grind at line 273 during encode_verify (src/wots.rs:317-329) for every WOTS+C verification, including valid signatures. This adds 1 H_grind evaluation before the 240 chain steps. The exact bound at leaf_height=0 (leaf_depth=255) is 1 H_grind + 240 F + 1 T_sf + 255 H = 497 fixed-input hashes, plus 1 h_msg_sf at src/lib.rs:384. The record's central numerical bound (496) is falsified; the bounded-work conclusion survives but the exact accounting is wrong. | glm-5.3: Independently traced the stateful verify path at PIN-R1-impl-appliedpqc e4b37e8c; every step reproduces. lib.rs:386 -> fxmss.rs:132 calls wots_c_pubkey_from_sig; pubkey_from_sig (wots.rs:147) runs WotsC::encode_verify (wots.rs:317-329) -> wots_c_map_digest (wots.rs:265-278), which executes one S::h_grind at wots.rs:273 BEFORE the sum-240 gate at line 277, on every signature reaching the chains (off-sum counters spend it too, then exit at wots.rs:147 before the chain loop). A valid counter then costs 240 f chain steps (wots.rs:150-156, 32*15-240) plus one S::t (wots.rs:158), plus leaf_depth S::h (fxmss.rs:134-143). At indicator 0 (leaf_depth 255, length 4619, params.rs:68-71, recomputed) that is 1+240+1+255=497 fixed-input hash calls plus h_msg_sf (lib.rs:384). My clean-room recount confirms 497 as the max over all leaf heights. The record states 496 in title, summary, where_it_broke and conclusion and never mentions h_grind; no counting convention yields 496 (tree+chain only would be 495). The no-DoS conclusion survives, as the reviewer says, but the record's central exact-bound claim misaligns with the code, so 'misalignment' is correct.

## Supporting evidence

At PIN-R1-impl-appliedpqc e4b37e8c: src/wots.rs:137-159 (encode_verify precedes chains), src/wots.rs:265-278 (one S::h_grind at line 273), src/wots.rs:317-329 (WotsC counter decode), src/fxmss.rs:117-145 (WOTS recovery followed by leaf_depth H calls), and src/lib.rs:363-395 (stateful depth/message hash). Witness: any valid 4,619-byte signature with indicator 0, such as a depth-255 UXMSS signature, has leaf_depth 255 and a valid sum-240 counter. Trace it: 1 H_grind, 240 F chain steps, 1 T_sf, and 255 H calls = 497 before separately counting h_msg_sf. A malformed off-sum counter still performs the omitted H_grind but exits before the chains.
