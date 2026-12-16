---
id: FND-065187
type: finding
title: XMSS node index p unbound in slh_honest_call breaks per-type injectivity claim
summary: The predicate slh_honest_call's XMSS clause does not constrain the node index p, allowing p and p+2^32 to produce identical packed addresses, contradicting the graveyard's claim of per-type injectivity.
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
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 170-176
  symbol: ADRS type flags
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L170-L176
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  lines: 191-198
  symbol: 'pack: the 22-byte address'
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L191-L198
- pin: PIN-R4-libshrincs-full
  path: proof/schemes.v
  blob: aace82b5f5212531a8e1a7fa1ea01a98eb7cc055
  lines: 233-241
  symbol: slh_wots_hash_class, slh_wots_pk_class, slh_tree_class
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/schemes.v#L233-L241
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/hypertree/layer.v
  lines: 24-25
  symbol: slh_coord_ok
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/hypertree/layer.v#L24-L25
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/hypertree/layer.v
  lines: 88-113
  symbol: slh_honest_call, slh_case_ok
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/hypertree/layer.v#L88-L113
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/wots/schedule.v
  lines: 20-21
  symbol: slh_layer_trees
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/wots/schedule.v#L20-L21
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/model/address.v
  lines: 20-26
  symbol: wots hash, wots pk and xmss addresses
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/model/address.v#L20-L26
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/model/address.v
  lines: 35-39
  symbol: shrincs_slh_address_of_inj
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/model/address.v#L35-L39
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/sampling/th_form.v
  lines: 21-33
  symbol: slh_th_tweak
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/sampling/th_form.v#L21-L33
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/wots/classes.v
  lines: 51-70
  symbol: class disjointness lemmas
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/wots/classes.v#L51-L70
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/wots/classes.v
  lines: 73-108
  symbol: slh_uint_inj, slh_coord_wf, slh_wots_hash_tweak_inj
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/wots/classes.v#L73-L108
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/wots/universe.v
  lines: 323-333
  symbol: wots_tweak_inj
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/wots/universe.v#L323-L333
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/wots/pk_hop.v
  lines: 67-90
  symbol: slh_wots_pk_tweak_inj, pk_targets_uniq
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/wots/pk_hop.v#L67-L90
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/wots/pk_hop.v
  lines: 174-183
  symbol: pk_wit
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/wots/pk_hop.v#L174-L183
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/fors/tree_fresh.v
  lines: 25-44
  symbol: slh_xmss_tweak_inj
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/fors/tree_fresh.v#L25-L44
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/fors/tree_hop_ok.v
  lines: 144-146
  symbol: slh_tree_hop_pin
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/fors/tree_hop_ok.v#L144-L146
links:
- type: about
  target: COD-libshrincs-full-slh-hypertree
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-027421
finding_type: math
claim: The XMSS disjunct of slh_honest_call (layer.v:101-104) existentially binds p:nat with only slh_coord_ok(l,t,k) and 0<h<=9, placing no upper bound on p. Since slh_th_tweak applies uint U32 to p (wrapping modulo 2^32), distinct p values (e.g., 0 and 2^32) yield identical 22-byte serialized addresses, violating the claimed injectivity within the XMSS type.
targets:
- COD-libshrincs-full-slh-hypertree
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: This is a medium severity defect because it constitutes a measurable loss of security margin (the injectivity property fails) within the formal model, though scheduled-target lemmas later bound p. It creates a discrepancy between the claimed mathematical property and the actual Coq definitions.
assumptions:
- The Coq definitions in PIN-R4-libshrincs-full at commit 8d3798fe are correct.
- The witness p=0 and p=2^32 are both natural numbers satisfying slh_honest_call's XMSS clause.
evidence: layer.v:101-104 shows slh_honest_call's XMSS clause binds p without constraint. th_form.v:27-28 applies uint U32 to p, which wraps modulo 2^32. spec.v:191-198 serialization produces identical 22-byte output for p=0 and p=2^32. slh_xmss_tweak_inj (tree_fresh.v:25-44) explicitly requires p,p'<2^32, confirming the missing bound.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-027421 via promoted misalignment MIS-000901. Overturns GRV-027421 which falsely claimed per-type injectivity for slh_honest_call. No existing FND covers this exact defect.
task: TASK-910615
lease: LSE-054067
misalignment_origin:
  misalignment_id: MIS-000901
  graveyard_id: GRV-027421
  liar_model: claude-sonnet-5-5
  liar_company: Anthropic
  original_authors:
  - 6794541
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-027421 claimed 'the WOTS chain, WOTS public-key and XMSS tweaks are each injective under width hypotheses that the ranges satisfy' but omitted the XMSS node index p from its range analysis, allowing counterexamples where p wraps modulo 2^32.
---

## What the text says

In `proof/spec.v` (lines 170-176), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'the WOTS chain, WOTS public-key and XMSS tweaks are each injective under width hypotheses that the ranges satisfy' but omitted the XMSS node index p from its range.

## The issue

The XMSS disjunct of slh_honest_call (layer.v:101-104) existentially binds p:nat with only slh_coord_ok(l,t,k) and 0<h<=9, placing no upper bound on p. Since slh_th_tweak applies uint U32 to p (wrapping modulo 2^32), distinct p values (e.g., 0 and 2^32) yield identical 22-byte serialized addresses, violating the claimed injectivity within the XMSS type.

## Does it matter

This is a medium severity defect because it constitutes a measurable loss of security margin (the injectivity property fails) within the formal model, though scheduled-target lemmas later bound p. It creates a discrepancy between the claimed mathematical property and the actual Coq definitions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-027421`
- **Misalignment ID:** `MIS-000901`
- **Liar model named and shamed:** **Anthropic** (`claude-sonnet-5-5`)
- **Why the liar model was wrong:** GRV-027421 claimed 'the WOTS chain, WOTS public-key and XMSS tweaks are each injective under width hypotheses that the ranges satisfy' but omitted the XMSS node index p from its range analysis, allowing counterexamples where p wraps modulo 2^32.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Reject the null result as stated. The three abstract nat-tuple address constructors remain tag-separated and t<2^36 fits U64, but slh_honest_call does not constrain XMSS p to its 32-bit tree-index word. Consequently its domain contains distinct honest XMSS addresses with the same six-word tweak and 22-byte serialization. Restrict the claim to generated tree targets/slh_tree_shape (where p<2^(9-h)) or add the missing p bound before claiming per-type injectivity; this counterexample alone does not show the scheduled-target uniqueness proofs are unsound.

Independent confirmations: nemotron-3-ultra: The first reviewer's counterexample is valid. In layer.v:101-104, slh_honest_call's XMSS clause binds p existentially with only slh_coord_ok (l<5, t<2^36, k<512) and 0<h<=9 — no bound on p. The injectivity lemma slh_xmss_tweak_inj (tree_fresh.v:25-44) explicitly requires p,p'<wbase U32 (2^32). slh_th_tweak (th_form.v:27-28) applies uint U32 to the index, which wraps modulo 2^32 via wrepr (spec.v:64). Thus p=0 and p=2^32 produce identical tweaks and 22-byte serializations (spec.v:191-198 pack), yet both satisfy slh_honest_call. The graveyard record's claim of per-type injectivity (Section 2) is false for the XMSS type as stated in slh_honest_call. The scheduled tree-target lemmas (tree_fresh.v:91-116 slh_xmss_call_wf) do bound p, but they do not justify the universal honest-call claim. | glm-5.3: Independently confirmed at PIN-R4-libshrincs-full 8d3798f. layer.v:101-104: slh_honest_call's XMSS disjunct existentially binds p with only slh_coord_ok l t k and 0<h<=9 - no p bound. th_form.v:27-28 routes p through uint U32; spec.v:64 uint=wrepr of Z.of_nat, and wrepr reduces mod wbase=2^wbits (internal/common/bytes.v:26 wbaseE; wots/classes.v:73-80 slh_uint_inj needs i<2^32 for exactly this reason), so p and p+2^32 yield one tweak. slh_xmss_tweak_inj (fors/tree_fresh.v:25-29) explicitly requires p,p'<wbase U32. Witness l=0,t=2^36-1<2^36 (schedule.v:20-21, params.v:17-18), k=0, h=1, p in {0,2^32}: both instantiate the clause with y per layer.v:103-104, the 6-tuple addresses differ, yet a clean-room pack (spec.v:191-198,224-225) gives both the identical 22 bytes 000000000fffffffff02000000000000000100000000. This contradicts the record's title and where_it_broke ('injective within each type', 'width hypotheses that the ranges satisfy'): its section 1 ranges cover l,t,k,i,j,h

## Supporting evidence

PIN-R4-libshrincs-full at 8d3798fe60f03e12ad71669e55e1e993d7737029. proof/internal/ssprove/slh/hypertree/layer.v:24-25 gives slh_coord_ok and lines 101-104 give the XMSS honest-call disjunct with free p. proof/internal/ssprove/slh/fors/tree_fresh.v:25-44 shows the necessary p,p'<wbase U32 hypotheses. proof/internal/ssprove/slh/sampling/th_form.v:21-28 applies uint U32 to p; proof/spec.v:63-68 defines uint via wrepr and lines 191-198,224-225 serialize it as word3. Witness: for p in {0,4294967296}, set l=0,t=68719476735,k=0,h=1,ad_p=shrincs_slh_xmss_address(l,t,k) h p, and y_p to the two node values prescribed at layer.v:103-104. Both satisfy slh_coord_ok and 0<h<=9, hence slh_honest_call(ad_p,y_p). Yet uint U32 0 = uint U32(2^32), so both packed addresses are 22 bytes 000000000fffffffff02000000000000000100000000. A standard-library clean-room pack computation reproduced the equality.
