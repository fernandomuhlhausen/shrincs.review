---
id: FND-065266
type: finding
title: FORS subset-cover replay cost under fixed R is 2^59.55, not 2^87.5
summary: The graveyard record's analysis of a buggy fixed-R signer overstates the forging cost. A target-covering replay attack requires ~2^59.55 digest evaluations and at most 10 signing responses, not a 2^87.5 full-digest collision.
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
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 262-292
  symbol: slh_dsa_verify digest split
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L262-L292
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '1097'
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1097-L1097
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2804-2817
  symbol: slh_dsa_digest_message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2804-L2817
links:
- type: about
  target: COD-net-node-shrincs-slh-dsa
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-net-node-shrincs-params
- type: cites
  target: GRV-011021
finding_type: math
claim: Under the premise of a signer that fixes a known R across messages, the cost to forge a signature for a chosen target message is approximately 2^59.55 H_msg_sl evaluations and at most 10 signing responses, not 2^87.5 as claimed in GRV-011021.
targets:
- COD-net-node-shrincs-slh-dsa
- PIN-R1-net-node
- PIN-R1-bip
- COD-net-node-shrincs-params
claimed_severity: high
severity_argument: This is a medium severity defect because it constitutes a large, quantitative error in a claimed security bound under a conditional scenario. While the core property (unforgeability) remains intact for a conforming signer, the misstated cost is a material discrepancy in the security analysis.
assumptions:
- The signer is buggy and fixes a known R across signing requests.
- The attacker can make chosen-message signing queries.
evidence: The digest uses 130 FORS bits (10 indices × 13 bits), 36 tree bits, and 9 leaf bits. Under fixed R, the attacker can fix a target message's instance (45 bits) and grind signing queries to collect the 10 required FORS preimages one by one. Expected cost is 2^58 * H_10 ≈ 2^59.55, as confirmed by multiple verifiers and referenced in GRV-001154 and GRV-001728.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011021 via promoted misalignment MIS-000500. Overturns GRV-011021. References GRV-001154 and GRV-001728 for the same derivation.
task: TASK-909894
lease: LSE-045787
misalignment_origin:
  misalignment_id: MIS-000500
  graveyard_id: GRV-011021
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265171537
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed a forging attack under a buggy fixed-R signer required a 175-bit full-digest birthday collision costing ~2^87.5 work. It missed the more efficient FORS subset-cover replay attack, which is explicitly contemplated in the spec and reduces the cost to ~2^59.55.
---

## What the text says

In `src/crypto/shrincs.cpp` (lines 262-292), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed a forging attack under a buggy fixed-R signer required a 175-bit full-digest birthday collision costing ~2^87.5 work. It missed the more efficient FORS subset-cover replay attack, which.

## The issue

Under the premise of a signer that fixes a known R across messages, the cost to forge a signature for a chosen target message is approximately 2^59.55 H_msg_sl evaluations and at most 10 signing responses, not 2^87.5 as claimed in the prior analysis.

## Does it matter

This is a medium severity defect because it constitutes a large, quantitative error in a claimed security bound under a conditional scenario. While the core property (unforgeability) remains intact for a conforming signer, the misstated cost is a material discrepancy in the security analysis.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011021`
- **Misalignment ID:** `MIS-000500`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed a forging attack under a buggy fixed-R signer required a 175-bit full-digest birthday collision costing ~2^87.5 work. It missed the more efficient FORS subset-cover replay attack, which is explicitly contemplated in the spec and reduces the cost to ~2^59.55.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV stops at a one-query full-digest collision and materially overstates the work needed in its own buggy fixed-R co-signing scenario. The real defect is the missed multi-response FORS subset-cover replay: a chosen-message attacker needs about 2^59.55 digest evaluations and at most ten signing responses, not 2^87.5 for a 175-bit collision. The conforming R1 construction still blocks prediction through secret sk_prf; this verdict concerns the conditional analysis and quantitative conclusion, not a newly claimed R1 implementation bug.

Independent confirmations: nemotron-3-ultra: The graveyard record claims a buggy fixed-R signer enables a 175-bit birthday collision at ~2^87.5 work. This overstates the true cost. The digest uses 130 FORS bits (10 indices × 13 bits), 36 tree bits, 9 leaf bits = 175 bits (PIN-R1-bip SHRINCS.md:452-460, 2804-2817). A cheaper FORS target-covering replay exists: fix target M* to get instance I* (45 bits) and 10 indices; grind signing queries onto I* to collect all 10 target preimages. Per-index cost 2^(45+13)=2^58; coupon collector over 10 trees gives 2^58 × H_10 = 2^59.55 trials (PIN-R1-bip SHRINCS.md:2537-2544 describes FORS index-set mixing; impl/shrincs.py:1488-1500 shows per-index leaf/path layout). This is independently confirmed in GRV-001154:231-239 and GRV-001728:234-237. The conforming R1 construction (R = PRF_msg_sl(sk_prf, opt_rand, M) at SHRINCS.md:1097) still blocks this because sk_prf is secret; the misalignment is the record's quantitative error in its own buggy-signer analysis. | glm-5.3: Independently confirmed at the pinned sources. Split 130+36+9=175: shrincs.cpp:29-43,262-292 (FORS 10x13, tree 36, leaf 9) = SHRINCS.md:417-460,2783-2817. R=PRF_msg_sl(sk_prf,opt_rand,M) (SHRINCS.md:1097,2862-2866), so conforming R1 never fixes R; reviewer concedes this and claims no R1 defect. Under the record's own premise (fixed R, knowable from signature bytes, shrincs.cpp:265) digests are offline-computable; instance=(tree_index,leaf_index)=45 bits, index set 10x13 bits. Same instance shares one FORS key (ADRS-bound: shrincs.cpp:245-252; impl/shrincs.py:1488-1500) and its hypertree signature certifies that fixed pubkey (shrincs.cpp:292; SHRINCS.md:2868-2874), so revealed leaves/paths mix across responses - SHRINCS.md:2537-2545 itself contemplates subset-cover grinding. Target-covering replay: fix M, grind requests landing

## Supporting evidence

PIN-R1-net-node src/crypto/shrincs.cpp:225-253 selects one of 8192 preimages in each of ten FORS trees from the 130-bit digest and recovers the FORS public key; :262-292 derives the 36+9-bit instance, computes that key, and checks the supplied hypertree signature. PIN-R1-bip SHRINCS.md:2783-2817 gives the same digest split; :2850-2874 shows signing at that instance and hypertree-signing its fixed FORS public key; :2901-2922 verifies them; :2537-2544 explicitly permits mixing previous preimages. impl/shrincs.py:1462-1500 gives the per-index leaf/path layout. Counterexample: (1) under fixed known R, choose target M and compute its instance I and ten indices; (2) for u=10,...,1, grind request messages until one lands on I and reveals an uncovered target index (expected 2^58/u evaluations), obtaining the corresponding signatures; (3) concatenate those ten revealed leaves/paths with the hypertree signature from any response on I. It verifies for M because I fixes the FORS public key. Total expectation 2^58*sum(1/u)=2^59.55; GRV-001154 lines 231-239 independently records this exact target-covering replay. ECC compromise then supplies the other 0x07 parts as in the task premise.
