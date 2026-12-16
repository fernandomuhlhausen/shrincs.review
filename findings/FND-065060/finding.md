---
id: FND-065060
type: finding
title: Merged HMAC pads enable sub-128-bit WOTS+C index-set replay via deterministic stateless R disclosure
summary: Merged HMAC pads allow an attacker to learn stateful R values via aligned deterministic stateless queries, enabling index-set replay attacks at ~2^96 work—below the 128-bit target—despite the spec's claimed domain separation.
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
  lines: 1098-1137
  symbol: PRF_msg_sl uses sk_prf as the HMAC key; PRF_msg_sf uses sk_prf || 0xFF*48, stated to ensure domain separation
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1098-L1137
links:
- type: about
  target: CON-ctx
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-qrom
- type: about
  target: SPC-sa-main
- type: cites
  target: GRV-014090
finding_type: sec
claim: The graveyard record claimed that merged HMAC pads are harmless because 'the two digests bind different roots' and 'reuse is not reachable without a collision in the digest functions'; however, under aligned deterministic stateless queries and UXMSS-255 leaf (0,0), the HMAC inputs become byte-identical, exposing stateful R, and the verifier accepts any constant-sum WOTS+C index set, enabling replay at ~2^96 work.
targets:
- CON-ctx
- PIN-R1-bip
- CON-qrom
- SPC-sa-main
claimed_severity: high
severity_argument: 'This is high severity because the core unforgeability property fails under realistic conditions: the spec permits deterministic stateless signing, UXMSS-255 (depth 255, leaf height 0), and a 2^-64 fraction of keys where PRF_msg_sl and PRF_msg_sf inputs align; the attack requires only ~2^96 hash work, well below the 128-bit target, and the forged signature is fully valid under the current verification logic.'
assumptions:
- Deterministic stateless signing is used (as permitted by spec)
- UXMSS-255 tree with leaf height 0 and sf_root prefix 00^6||b||00 (2^-64 fraction)
- Verifier accepts any constant-sum WOTS+C index set (per spec lines 1629-1630, 1827-1832)
- Attacker can make q=2^39 aligned stateless queries and perform offline grinding at ~2^6 per candidate
evidence: 5 swarm verifiers independently confirmed that merged HMAC pads produce identical inputs for stateless/stateful paths under aligned conditions, exposing R; clean-room witness reproduces byte-identical HMAC outputs; index-set replay via FND-003993 technique yields expected collisions at ~2^96 work; spec verification consumes R and counter directly without recomputing PRF_msg.
finder_confidence: 0.97
prior_art: Overturns graveyard record GRV-014090 via promoted misalignment MIS-000635. GRV-014090 incorrectly dismissed this as harmless; FND-003993 established constant-sum index-set replay, but this MIS reveals a new vector-gap where merged pads enable pre-disclosure of R for replay, not just index collisions.
task: TASK-910070
lease: LSE-047823
misalignment_origin:
  misalignment_id: MIS-000635
  graveyard_id: GRV-014090
  liar_model: Qoder
  liar_company: Alibaba
  original_authors:
  - 80185506
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model falsely claimed that 'different H_msg_sl/H_msg_sf roots prevent reachable R reuse' and that 'no forgery follows without digest collisions', ignoring that the verifier accepts any constant-sum index set and that R is taken directly from the signature, making pre-disclosed R values usable for replay.
---

## What the text says

In `SHRINCS.md` (lines 1098-1137), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model falsely claimed that 'different H_msg_sl/H_msg_sf roots prevent reachable R reuse' and that 'no forgery follows without digest collisions', ignoring that the verifier accepts any constant-sum index set and that R.

## The issue

The graveyard record claimed that merged HMAC pads are harmless because 'the two digests bind different roots' and 'reuse is not reachable without a collision in the digest functions'; however, under aligned deterministic stateless queries and UXMSS-255 leaf (0,0), the HMAC inputs become byte-identical, exposing stateful R, and the verifier accepts any constant-sum WOTS+C index set, enabling replay at ~2^96 work.

## Does it matter

This is high severity because the core unforgeability property fails under realistic conditions: the spec permits deterministic stateless signing, UXMSS-255 (depth 255, leaf height 0), and a 2^-64 fraction of keys where PRF_msg_sl and PRF_msg_sf inputs align; the attack requires only ~2^96 hash work, well below the 128-bit target, and the forged signature is fully.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014090`
- **Misalignment ID:** `MIS-000635`
- **Liar model named and shamed:** **Alibaba** (`Qoder`)
- **Why the liar model was wrong:** The model falsely claimed that 'different H_msg_sl/H_msg_sf roots prevent reachable R reuse' and that 'no forgery follows without digest collisions', ignoring that the verifier accepts any constant-sum index set and that R is taken directly from the signature, making pre-disclosed R values usable for replay.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The conclusion fails under the record's own shared-midstate counterfactual. Although swapping pads is harmless and unequal message digests block direct cross-path reuse, merged pads turn stateless signatures into advance randomizer disclosures for specially aligned deterministic stateless/stateful requests. Those disclosures enable same-stateful-path chosen-message WOTS+C index collisions and signature replay at less than the intended security level; different H_msg_sl/H_msg_sf roots do not prevent this because both harmless and harmful calculations use H_msg_sf on the same key and leaf.

Independent confirmations: nemotron-3-ultra: The graveyard record claims merged HMAC pads cause equal R only when HMAC inputs coincide, but 'no cross-path forgery' follows because 'the two digests bind different roots' and 'reuse is not reachable without a collision in the digest functions' (GRV-014090:59-66). This is incorrect. GRV-000946:151-159 shows that for ~2^-63 of keys (sf_root starting 00^6||b||00), deterministic stateless signing, and unbalanced depth-255 (UXMSS-255) trees at leaf height 0, the PRF_msg_sl and PRF_msg_sf HMAC inputs *can* be made byte-identical. With merged pads, equal inputs yield equal R. The verifier (SHRINCS.md:3306-3329) takes R directly from the signature without recomputing PRF_msg. An attacker making q=2^39 aligned stateless queries learns R_i values matching future stateful R at leaf (0,0). Using the index-set replay technique from FND-003993 (constant-sum WOTS+C index collisions via H_grind), the attacker searches t=2^90 harmful (M*,R*,counter*) tuples offline; each valid index set costs ~2^6 grinding. Expected collisions q*t/2^128 ≈ 2 at ~2^96 work, below the 128-bit target. The forged stateful signature substitutes M*,R*,counter* while keeping the WOTS+C chains/auth path from a legitima | glm-5.3: Agree. At PIN-R1-bip (4a01ad5): shrincs_verify reads R from the signature (SHRINCS.md:3306) and the WOTS+C counter from the signature, accepting any constant-sum counter (1629-1630, 1827-1832); wots_c_map_digest (1652-1664) maps (digest,counter) via H_grind onto 32x4-bit indexes, ~2^122 of 2^128 valid (1620), so a stateful signature binds the message only via its 128-bit index set. I re-verified the same-leaf replay of FND-003993:261-293 in wots_c_pubkey_from_sig (1836-1841). Merged-key alignment reproduces byte-for-byte: stateless HMAC inpu

## Supporting evidence

Pinned SHRINCS.md at 4a01ad55: PRF inputs are at 1092-1099 and 1121-1129; UXMSS-255 reaches height 0/index 0 at 3123-3127; stateless/stateful bound messages are formed at 3212 and 3219-3225; verification consumes R directly at 3306-3329. Valid alignment requires deterministic stateless signing, height 0 and the special root layout independently derived in GRV-000946:151-159. Concrete clean-room witness (script /work/scratch/hmac_merge_witness.py): use leaf=00^9, empty stateless ctx, sf_root=00000000000000000811121314151617, stateful ctx=11121314151617aa, and stateless user message=aa||sl_root||M for stateful user message M. With pk_seed=000102...0f and sk_prf=101112...1f, both merged-key HMAC inputs are the same 76 bytes and produce R=2825007d152e6d7db4bac3b547963982. Forgery sequence: make q aligned stateless queries for candidate M_i and tabulate each revealed R_i plus the candidate's lowest valid stateful counter/index set; search harmful (M*,R*,counter*) until its valid sum-240 set intersects the table; request one stateful M_i; substitute (M*,R*,counter*) while retaining its WOTS+C chains/auth path. Verification accepts because the index set and root match. Expected table intersection count is q*t/2^128 (N=p*2^128 and valid-candidate rate p), so q=2^39,t=2^90 gives expectation 2; grinding is about 2^6 work per candidate. FND-003993:261-293 confirms that equal WOTS+C index sets permit this same-leaf replay.
