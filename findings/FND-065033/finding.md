---
id: FND-065033
type: finding
title: Shared pk_seed enables multi-target key recovery via PRF/F chain at identical leaf coordinates
summary: When U keys share a pk_seed, a single sk_seed guess tests against all U keys' revealed WOTS+C chain values at identical leaf coordinates, reducing key recovery work from 2^128 to ~2^128/U.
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
  lines: 1786-1794
  symbol: 'wots_c_sign: PRF(pk_seed, sk_seed, WotsCPrf(...)) chain preimages'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1786-L1794
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3214-3226
  symbol: 'Stateful signing: R and the digest bind leaf position, sf_root, sl_root and the message'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3214-L3226
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3062-3066
  symbol: 'shrincs_keygen: sl_root and sf_root derived from the 48-byte seed'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3062-L3066
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2945-2960
  symbol: Public key (pk_seed, sl_root, sf_root) and the 82-byte secret key layout
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2945-L2960
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3422-3424
  symbol: KEYGEN constant describing the 48-byte seed
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3422-L3424
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 498-513
  symbol: Reference PRF(pk_seed, sk_seed, ADRS)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L498-L513
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-fxmss
- type: about
  target: CON-bitcoin-state-reuse
- type: about
  target: SPC-fxmss
- type: cites
  target: GRV-007661
finding_type: sec
claim: The SHRINCS specification and implementation permit a multi-target key recovery attack when multiple keypairs share the same pk_seed, because the PRF and F functions used in WOTS+C chain derivation do not incorporate sf_root, allowing one candidate sk_seed to be tested against all U target keys simultaneously at identical (leaf_height, leaf_index, shape, depth, chain) coordinates.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-fxmss
- CON-bitcoin-state-reuse
- SPC-fxmss
claimed_severity: high
severity_argument: 'This is a measurable loss of security margin (from 2^128 to ~2^128/U) for a core property (key secrecy) under a spec-permitted but discouraged condition (shared pk_seed). It meets medium severity per policy: a quantified security degradation that keeps the property intact but reduces the effective work factor.'
assumptions:
- Multiple keypairs share the same pk_seed
- Adversary observes signatures from all U keys at identical leaf coordinates (e.g., state_ctr=0 for all)
evidence: PRF (impl/shrincs.py:497-513) and F (:448-462) use pk_seed and ADRS but not sf_root/sl_root. For U keys sharing pk_seed, one sk_seed guess computes PRF+F chain and compares against all U revealed chain values. GRV-003128 quantifies the cost reduction. The original graveyard record falsely claimed 'no forgery path' and 'nothing cryptographic'.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-007661 via promoted misalignment MIS-000364. Overturns GRV-007661. Related to GRV-003128 which describes the same attack.
task: TASK-909574
lease: LSE-043703
misalignment_origin:
  misalignment_id: MIS-000364
  graveyard_id: GRV-007661
  liar_model: deepseek/deepseek-v4.1-flash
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
  false_claim: GRV-007661 correctly stated that verbatim signature transfer is blocked by H_msg_sf binding, but incorrectly dismissed the shared pk_seed scenario as mere 'seed hygiene' with 'no forgery path'. It failed to acknowledge the multi-target key recovery attack via PRF/F that reduces the effective work factor.
---

## What the text says

In `SHRINCS.md` (lines 1786-1794), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly stated that verbatim signature transfer is blocked by H_msg_sf binding, but incorrectly dismissed the shared pk_seed scenario as mere 'seed hygiene' with 'no forgery path'. It failed to.

## The issue

The SHRINCS specification and implementation permit a multi-target key recovery attack when multiple keypairs share the same pk_seed, because the PRF and F functions used in WOTS+C chain derivation do not incorporate sf_root, allowing one candidate sk_seed to be tested against all U target keys simultaneously at identical (leaf_height, leaf_index, shape, depth, chain) coordinates.

## Does it matter

This is a measurable loss of security margin (from 2^128 to ~2^128/U) for a core property (key secrecy) under a spec-permitted but discouraged condition (shared pk_seed). It meets medium severity per policy: a quantified security degradation that keeps the property intact but reduces the effective work factor.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007661`
- **Misalignment ID:** `MIS-000364`
- **Liar model named and shamed:** **DeepSeek** (`deepseek/deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-007661 correctly stated that verbatim signature transfer is blocked by H_msg_sf binding, but incorrectly dismissed the shared pk_seed scenario as mere 'seed hygiene' with 'no forgery path'. It failed to acknowledge the multi-target key recovery attack via PRF/F that reduces the effective work factor.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record proves only that a signature/leaf does not transfer verbatim to another key. Its statement that a shared pk_seed exposes 'nothing cryptographic beyond what the keys already reveal' and leaves no forgery path is wrong. At the same WOTS+C address, PRF and F are the same public functions of a candidate secret for every key sharing pk_seed; one candidate tests all U target sets. Recovering any one sk_seed compromises that key, so the record must acknowledge the any-of-U multi-target loss instead of dismissing the shared seed as mere hygiene.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that GRV-007661's conclusion is wrong. While the record correctly notes that PRF takes sk_seed (impl/shrincs.py:497-513) and H_msg_sf binds sf_root (impl/shrincs.py:535-561, shrincs_verify:1961-1970), preventing cross-key signature transfer, it falsely claims shared pk_seed exposes 'nothing cryptographic' and leaves 'no forgery path'. PRF and F (impl/shrincs.py:448-462) do NOT include sf_root/sl_root. At identical leaf coordinates (which occurs deterministically at state_ctr=0 for all UXMSS-d trees: shrincs_sf_leaf_select at SHRINCS.md:3124-3127 / impl/shrincs.py:1774-1778), one sk_seed guess tests all U keys sharing pk_seed via PRF+F chain computation, giving a multi-target key-recovery attack at ~2^128/U work (2^127 for U=2). Once sk_seed is recovered, that key is fully compromised. GRV-003128 sections 3-4 (lines 119-122, 173-186) explicitly quantifies this: 'Full sk_seed_u recovery via PRF + F on chain 0 at (254, 1) ... dropping full secret-seed recovery from 2^128 trials to 2^128/T trials.' The record's dismissal as 'seed hygiene' is incorrect; this is a quantified security degradation and a real forgery path (key recovery enables forgery | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, the record is correct only about verbatim signature transfer. impl/shrincs.py:497-513 computes x0=PRF(pk_seed,sk_seed,WotsCPrf(...)); :951-958 and :682-684 reveal F^a(x0). Neither PRF nor F (:448-462) uses sf_root/sl_root. For U keys with common pk_seed,height,index,shape,depth,chain, one candidate costs one PRF plus 15 F calls and yields all 16 nodes; compare node a_u with each public signature value. Different H_msg_sf roots (:535-561, :1961-1970) merely change a_u and do not isolate this search. My clean-room redu

## Supporting evidence

Pinned impl/shrincs.py: PRF is sha256(pk_seed||0^48||ADRS||sk_seed)[:16] at :497-513; F is sha256(pk_seed||0^48||ADRS||M_1)[:16] at :448-462; WOTS+C chain secrets are PRF(pk_seed,sk_seed,WotsCPrf(...)) at :908-911 and :952-955, then iterated through F at :678-680. Neither PRF nor F takes sf_root/sl_root. Concrete U=2 case: use the record's same pk_seed and identical (leaf_height,leaf_index,shape,depth,chain) after one signature from each key. For each guess g compute PRF(pk_seed,g,WotsCPrf(...)) and the required F steps, and compare with both revealed chain values. One guess tests both keys; expected work to recover one sk_seed is about 2^127 guesses (16*2^128/U compressions with the 15-step bound). The recovered sk_seed derives that key's WOTS+C/FORS/XMSS secrets. H_msg_sf's root binding at :535-561 and verification at :1961-1970 only prevents the analogous H_grind amortization. GRV-003128 sections 3-4 gives the same attack and exact cost model.
