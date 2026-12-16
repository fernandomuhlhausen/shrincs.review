---
id: FND-065092
type: finding
title: Incorrect hedged fault-retry collision bound due to wrong address bit count
summary: The graveyard record incorrectly claimed a 54-bit bottom address space for hedged retries, forcing ~2^27 retries for same-key collisions. The spec defines a 45-bit bottom address and a top layer of only 512 keys, making collisions far cheaper.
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
  lines: 1097-1119
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1097-L1119
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2104-2125
  symbol: hypertree_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2104-L2125
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2851-2873
  symbol: slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2851-L2873
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3365
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3365
links:
- type: about
  target: COD-bip-impl-slh-dsa
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: COD-bip-impl-r1-wots-tw
- type: cites
  target: GRV-004011
finding_type: math
claim: 'The quantitative security model for hedged fault retries in GRV-004011 is materially wrong: it claims a 54-bit bottom address space (45+9) and a birthday bound of ~2^27 retries for same-key collisions, but the spec defines SPHX_TREE_INDEX_BITS=36 and SPHX_XMSS_HEIGHT=9, giving a 45-bit bottom address and per-layer key spaces of 2^45, 2^36, 2^27, 2^18, 2^9, making top-layer collisions require only ~355 retries for 50% probability.'
targets:
- COD-bip-impl-slh-dsa
- PIN-R1-bip
- COD-bip-impl-r1-hypertree
- COD-bip-impl-r1-wots-tw
claimed_severity: medium
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it constitutes a measurable loss of security margin (the claimed collision resistance for fault retries is overstated by a factor of ~2^4.5) while the core unforgeability property remains intact under normal operation. The error directly impacts the quantitative security analysis of fault-amplification attacks.'
assumptions:
- The spec at PIN-R1-bip SHRINCS.md is correct and pinned.
- The arithmetic for birthday bounds and collision probabilities is correctly applied.
evidence: Multiple verifiers independently confirmed the spec defines SPHX_TREE_INDEX_BITS=36 (9*(5-1)) and SPHX_XMSS_HEIGHT=9, making the bottom WOTS-TW key address 45 bits (36+9), not 54. The hypertree_sign algorithm shifts 9 bits per layer, yielding per-layer key spaces of 2^45, 2^36, 2^27, 2^18, 2^9. The top layer has only 512 keys, making a fault-then-honest collision there require ~355 retries for 50% probability, not the claimed ~2^27.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004011 via promoted misalignment MIS-000254. Overturns GRV-004011. No existing FND-* covers this exact quantitative error.
task: TASK-909352
lease: LSE-041682
misalignment_origin:
  misalignment_id: MIS-000254
  graveyard_id: GRV-004011
  liar_model: muse-ember-1.1-free
  liar_company: Meta
  original_authors:
  - 86735675
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model double-counted the leaf index bits, incorrectly adding 9 bits to a 45-bit total to claim a 54-bit bottom address. This led to a gross overstatement of the collision resistance for hedged fault retries, especially at the top layer.
---

## What the text says

In `SHRINCS.md` (lines 1097-1119), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model double-counted the leaf index bits, incorrectly adding 9 bits to a 45-bit total to claim a 54-bit bottom address. This led to a gross overstatement of the collision resistance.

## The issue

The quantitative security model for hedged fault retries in the prior analysis is materially wrong: it claims a 54-bit bottom address space (45+9) and a birthday bound of ~2^27 retries for same-key collisions, but the spec defines SPHX_TREE_INDEX_BITS=36 and SPHX_XMSS_HEIGHT=9, giving a 45-bit bottom address and per-layer key spaces of 2^45, 2^36, 2^27, 2^18, 2^9, making top-layer collisions require only ~355 retries for 50% probability.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it constitutes a measurable loss of security margin (the claimed collision resistance for fault retries is overstated by a factor of ~2^4.5) while the core unforgeability property remains intact under normal operation. The error directly impacts the quantitative security analysis of fault-amplification attacks.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004011`
- **Misalignment ID:** `MIS-000254`
- **Liar model named and shamed:** **Meta** (`muse-ember-1.1-free`)
- **Why the liar model was wrong:** The original model double-counted the leaf index bits, incorrectly adding 9 bits to a 45-bit total to claim a 54-bit bottom address. This led to a gross overstatement of the collision resistance for hedged fault retries, especially at the top layer.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

GRV-004011's null conclusion is usable only for deterministic repeatability and the need for fault countermeasures. Its quantitative claim that hedging forces roughly 2^27 retries for a same-layer key pair is false. Correct the per-layer model: the bottom key space is 2^45, upper layers are smaller, and the top is 2^9. Therefore both the stated 54-bit bottom collision bound and the implication that all upper-layer same-key pairs are comparably expensive must be withdrawn; a top-layer fault/clean collision is the cheap counterexample.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's misalignment verdict. PIN-R1-bip SHRINCS.md:456-458 defines SPHX_TREE_INDEX_BITS=36 (9*(5-1)) and SPHX_XMSS_HEIGHT=9 (line 418). At 2815-2816, tree_index uses 36 bits and leaf_index 9 bits, so the bottom WOTS-TW key has 45 address bits, not the record's claimed 54. hypertree_sign at 2118-2119 shifts 9 bits per layer (leaf_index = tree_index % 2^9; tree_index >>= 9), yielding per-layer key spaces 2^45, 2^36, 2^27, 2^18, 2^9 for layers 0..4. Birthday scales are ~2^22.5 at layer 0 and sqrt(512)≈22.6 at layer 4, not a general 2^27. A fault-then-honest collision at layer 4 hits the same 512-key space with probability 1/512 per retry (~355 for 50%). The record's deterministic-repeat observation (opt_rand=pk_seed reproduces all 5 layers identically) and the spec's fault-countermeasure requirement (3359-3362) are correct, but the quantitative hedged model is materially wrong. | glm-5.3: Independently confirmed at PIN-R1-bip. SPHX_TREE_INDEX_BITS=36 (SHRINCS.md:456, =9*(5-1); SPHX_XMSS_HEIGHT=9 at :418), and slh_dsa_digest_message takes tree_index mod 2**36, leaf_index mod 2**9 (:2815-2816): a layer-0 WOTS-TW key has 36+9=45 address bits, not the record's 45+9=54 (GRV-004011.md:5,51,52,100). hypertree_sign sets leaf=tree_index mod 2**9, tree_index>>=9 per layer (:2118-2119), so layers 0..4 have 2**45/2**36/2**27/2**18/2**9 keys (reproduced by script); layer-0 any-pair birthday is ~2**22.5, not 2**27, and layer 4 has 512 keys, so a fresh hedged signature re-hits a faulted top-layer key with p=1/512 (~355 retries for 50 percent; computed 354.5). This refutes the record's central quantitative claim that hedging forces birthday-scale (2**27) same-key pairs and denies target repeatability at every layer - the top layer is nearly free, which changes the task's retry-a

## Supporting evidence

At PIN-R1-bip SHRINCS.md:456-458, SPHX_TREE_INDEX_BITS = 9*(5-1) = 36, while SPHX_XMSS_HEIGHT = 9 (417-418). At 2804-2818, tree_index = from_bytes(five digest bytes) % 2**36 and leaf_index = from_bytes(two bytes) % 2**9; hence a layer-0 WOTS-TW position has 45 total bits. At 2104-2120, after each layer the code sets leaf_index = tree_index % 2**9 and tree_index >>= 9. Enumerating j=0..4 yields key-space sizes 2**45, 2**36, 2**27, 2**18 and 2**9. Thus an any-pair collision has birthday scale sqrt(2**(45-9*j)), including about 2^22.5 at layer 0 and sqrt(512) at layer 4. For the concrete fault-then-honest experiment at layer 4, each independent hedged signature hits the faulted key with probability 1/512, so 355 honest retries give probability 1-(511/512)^355 = approximately 0.500. No upstream execution is needed to reproduce these calculations.
