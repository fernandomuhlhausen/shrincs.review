---
id: FND-065043
type: finding
title: 'Stateful SHRINCS offline forgery: attacker-chosen R enables offline grinding without secret key'
summary: In stateful verification, R is an unauthenticated signature field. An attacker with two signatures on a leaf can choose R arbitrarily, compute message digests offline, and grind counters to find dominating WOTS+C vectors, enabling offline forgery attempts without signing oracle…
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
  lines: 3214-3229
  symbol: The bound message, digest and grind that the signature commits to
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3214-L3229
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1121-1129
  symbol: The randomizer is keyed by the signer's secret
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1121-L1129
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1411-1421
  symbol: The checksum that bounds reuse
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1411-L1421
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '312'
  symbol: The counter is never reused under the same key pair
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L312
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2965-2970
  symbol: Contexts restrict signature validity to a use case
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2965-L2970
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-shrincs-sign
- type: about
  target: COD-bip-impl-r1-prfs-and-message-hashes
- type: cites
  target: GRV-010483
finding_type: sec
claim: The graveyard record GRV-010483 falsely claims that with sk_prf secret, the digest for a candidate message cannot be computed offline, requiring an online query for each forgery attempt. In reality, R is read directly from the signature, and H_msg_sf/H_grind use only public inputs, enabling fully offline grinding.
targets:
- PIN-R1-bip
- COD-bip-impl-shrincs-sign
- COD-bip-impl-r1-prfs-and-message-hashes
claimed_severity: high
severity_argument: This is a high severity defect because it directly breaks a core security assumption (offline infeasibility) stated in the graveyard rationale. The ability to perform unlimited offline grinding on chosen messages significantly increases forgery probability beyond the documented bounds, though the core property remains intact under the two-signature reuse model.
assumptions:
- Attacker has observed two valid signatures on the same leaf
- Attacker can choose arbitrary R values
- Sighash preimage construction is under attacker control
evidence: Pinned impl/shrincs.py shows R parsed from signature at line 1943; H_msg_sf called at 1963-1965 uses only public inputs; H_grind and wots_c_map_digest at 480-495 and 848-850 are public; verification accepts any counter yielding sum 240. Concrete digest reproductions confirm no sk_prf dependency.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010483 via promoted misalignment MIS-000460. Overturns GRV-010483; relates to GRV-000516 section 1.5 which independently documents fresh-R offline attack.
task: TASK-909739
lease: LSE-045178
misalignment_origin:
  misalignment_id: MIS-000460
  graveyard_id: GRV-010483
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed sk_prf prevents offline digest evaluation, stating 'the digest for a candidate message cannot be computed offline at all'. This is incorrect because R is an unauthenticated signature field, not derived from sk_prf, enabling offline computation of message digests.
---

## What the text says

In `SHRINCS.md` (lines 3214-3229), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed sk_prf prevents offline digest evaluation, stating 'the digest for a candidate message cannot be computed offline at all'. This is incorrect because R is an unauthenticated signature.

## The issue

The Prior graveyard analysis falsely claims that with sk_prf secret, the digest for a candidate message cannot be computed offline, requiring an online query for each forgery attempt. In reality, R is read directly from the signature, and H_msg_sf/H_grind use only public inputs, enabling fully offline grinding.

## Does it matter

This is a high severity defect because it directly breaks a core security assumption (offline infeasibility) stated in the graveyard rationale. The ability to perform unlimited offline grinding on chosen messages significantly increases forgery probability beyond the documented bounds, though the core property remains intact under the two-signature reuse model.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010483`
- **Misalignment ID:** `MIS-000460`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model falsely claimed sk_prf prevents offline digest evaluation, stating 'the digest for a candidate message cannot be computed offline at all'. This is incorrect because R is an unauthenticated signature field, not derived from sk_prf, enabling offline computation of message digests.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Replace the secret-randomizer/online-query rationale. R is an unauthenticated signature field and both H_msg_sf and H_grind are public. After two signatures on one leaf, an attacker chooses R per candidate message, computes the digest, grinds counters offline, and tests constant-sum vectors for componentwise dominance of the revealed per-chain minima. Sighash type does not change per-candidate cost, but ANYONECANPAY|NONE increases the number of independently grindable candidate transactions and therefore aggregate offline throughput/success probability.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict 'misalignment' is correct. In SHRINCS stateful verification (impl/shrincs.py:1943, SHRINCS.md:3306), R = signature[1:17] is read directly from the signature — an unauthenticated field chosen by the signer/attacker. H_msg_sf (impl:535-561, spec:1200-1210) and H_grind/wots_c_map_digest (impl:480-495, 825-853) use only public inputs (pk_seed, sf_root, leaf position, message_digest, counter); sk_prf is not required. An attacker with two signatures on one leaf learns the component-wise minimum of two WOTS+C index vectors. For any candidate message M (sighash preimage), they can choose any R, compute message_digest = H_msg_sf(R,...) offline, grind counter=0..65535 through wots_c_map_digest, and test whether the resulting indexes dominate the revealed minima and sum to WOTS_C_CONSTANT_SUM=240 (impl:127-131). This is entirely offline; no signing oracle query is needed. The graveyard record's claim that 'the digest cannot be evaluated offline without sk_prf' (GRV-010483.md:33-34, 98-99, 105-106) is false. ANYONECANPAY|NONE does not change per-candidate cost but increases the number of independently grindable candidate transactions, raising aggregate forgery prob | kimi-k3.1-pro: At pinned 4a01ad55578d83931ffa4b29f6a8931691725a12, PRF_msg_sf is used only by the signer (impl/shrincs.py:583-606,1864-1870). Verification instead reads R directly from the signature (impl/shrincs.py:1943), builds the public bound message, and calls H_msg_sf without any secret (1961-1966; definition 535-561). H_grind is likewise public (480-495); verification accepts any signature counter yielding sum 240 (848-850,983-997), and public chain iteration permits construction above the two revealed componentwise minima (651-684,990-997). My clean-room hashlib check reproduc

## Supporting evidence

Pinned impl/shrincs.py: R is parsed at 1943; H_msg_sf is called at 1963-1965 and defined at 560-561 using only R, pk_seed, sf_root, leaf and message; H_grind at 480-495 and wots_c_map_digest at 848-850 use only public values; wots_c_pubkey_from_sig at 983-997 accepts any counter giving sum 240. Reproduce: take a reused leaf with revealed minima m_i; for any candidate sighash M, set ctx empty, bound_message=0x00||0x00||sl_root||M, choose R=0^16, compute digest=H_msg_sf(R,pk_seed,sf_root,leaf_height,leaf_index,bound_message), iterate counter=0..65535 through H_grind/base_2b, and test sum=240 and indexes[i]>=m_i. Concrete digest check with pk_seed=00..0f, sf_root=10..1f, sl_root=20..2f, leaf_height=0, leaf_index=0, M=00..1f and R=0^16 gives 5a1a70fa8a3570d0fc5f5704d433c03152e04556ef7efdf2beee9ad26a56376a; R=01^16 gives 866444d037694bc85e76746165536c235144872fdc4afb9b9bbd8b5442b710df. Neither uses sk_prf. GRV-000516 section 1.5 independently documents this fresh-R offline attack.
