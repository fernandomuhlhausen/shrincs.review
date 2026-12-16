---
id: FND-065120
type: finding
title: Specification incorrectly claims deterministic mode enables offline message grinding
summary: The specification falsely states that deterministic mode (opt_rand=pk_seed) makes the randomizer R a public constant, enabling offline message grinding. R is derived via HMAC-SHA256 keyed by secret sk_prf, making it unpredictable without the secret key.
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
  lines: 2850-2875
  symbol: 'slh_dsa_sign: the contextualized message, the deterministic fallback and R'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2850-L2875
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1166-1177
  symbol: 'H_msg_sl: the two-block construction over R, pk_seed, sl_root and M'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1166-L1177
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1199-1212
  symbol: H_msg_sf binds R, sf_root and the leaf position
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1199-L1212
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2809-2817
  symbol: Only the first 24 digest bytes are consumed, and the indices are masked from them
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2809-L2817
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1133-1137
  symbol: Stateful signing is deterministic because PRF_msg_sf takes no extra randomness
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1133-L1137
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-fxmss-sign
- type: about
  target: COD-bip-impl-fxmss-pubkey-from-sig
- type: about
  target: SPC-fxmss
- type: cites
  target: GRV-009314
finding_type: math
claim: The specification (GRV-009314) claims that in deterministic mode, 'the randomizer is a public constant, so an adversary can grind messages for a chosen index coordinate offline.' This is false because R = PRF_msg_sl(sk_prf, opt_rand, M) where sk_prf is secret, making R uncomputable without the secret key.
targets:
- PIN-R1-bip
- COD-bip-impl-fxmss-sign
- COD-bip-impl-fxmss-pubkey-from-sig
- SPC-fxmss
claimed_severity: medium
severity_argument: This is a medium severity discrepancy in the security analysis. It mischaracterizes a core security property (the unpredictability of R) in a documented variant, potentially leading to incorrect assumptions about the protocol's resistance to offline attacks.
assumptions:
- The pinned SHRINCS.md and impl/shrincs.py at commit 4a01ad5 are correct.
- HMAC-SHA256 is a secure PRF when the key is secret.
evidence: The specification and implementation show R is computed as HMAC-SHA256(key=sk_prf, message=opt_rand+M). sk_prf is part of the 82-byte secret key and not present in the 48-byte public key. Therefore, even with public opt_rand=pk_seed, R cannot be computed offline by an adversary.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009314 via promoted misalignment MIS-000425. Overturns GRV-009314. FND-003993 corroborates that deterministic-mode R is predictable only to sk_prf holders.
task: TASK-909704
lease: LSE-044767
misalignment_origin:
  misalignment_id: MIS-000425
  graveyard_id: GRV-009314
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
  false_claim: The original model (GRV-009314) falsely claimed that deterministic mode makes R a public constant, enabling offline grinding. It conflated the public input opt_rand with the secret-keyed PRF output R.
---

## What the text says

In `SHRINCS.md` (lines 2850-2875), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed that deterministic mode makes R a public constant, enabling offline grinding. It conflated the public input opt_rand with the secret-keyed PRF output R.

## The issue

The specification (the prior analysis) claims that in deterministic mode, 'the randomizer is a public constant, so an adversary can grind messages for a chosen index coordinate offline.' This is false because R = PRF_msg_sl(sk_prf, opt_rand, M) where sk_prf is secret, making R uncomputable without the secret key.

## Does it matter

This is a medium severity discrepancy in the security analysis. It mischaracterizes a core security property (the unpredictability of R) in a documented variant, potentially leading to incorrect assumptions about the protocol's resistance to offline attacks.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009314`
- **Misalignment ID:** `MIS-000425`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model (GRV-009314) falsely claimed that deterministic mode makes R a public constant, enabling offline grinding. It conflated the public input opt_rand with the secret-keyed PRF output R.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record must not claim that opt_rand=pk_seed enables offline message grinding. In both variants R is the output of a PRF keyed by secret sk_prf; publishing opt_rand does not reveal R or let an outsider evaluate the digest/index selection. The correct statement is that offline collision search is prevented by the secret-keyed randomizer as well as by any fresh randomness, while stateful R is deterministic but keyed. This false claim changes the record's explanation of what stops offline collisions and its assessment of the deterministic variant.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a false claim in GRV-009314. The record states (L134-136, L44-46) that the deterministic variant (opt_rand=pk_seed) lets an adversary 'precompute messages for a chosen index coordinate offline.' However, PRF_msg_sl is HMAC-SHA256 keyed by sk_prf (SHRINCS.md L1097-1098; impl/shrincs.py L563-581). sk_prf is derived from seed[16:32] (impl L1722), included in the 82-byte secret key (impl L1728), and absent from the 48-byte public key (impl L1729). Even with opt_rand=pk_seed (public), R=PRF_msg_sl(sk_prf, pk_seed, M) cannot be evaluated without the secret sk_prf. Thus offline digest/index computation is impossible in deterministic mode too. The stateful PRF_msg_sf is likewise keyed by sk_prf (SHRINCS.md L1121-1129; impl L583-606). The record's caveat about the deterministic variant is wrong; the first reviewer's misalignment verdict is correct. | glm-5.3: Independently confirmed at PIN-R1-bip (4a01ad5; blobs 1fb1f2a8/414ed01c recomputed). The record claims (summary, where_it_broke L44-47, reusable_parts) that in deterministic mode 'the randomizer is a public constant' so an adversary can grind messages offline. False: slh_dsa_sign sets opt_rand=pk_seed (impl/shrincs.py L1629-1630; SHRINCS.md L2862-2863) but still computes R=PRF_msg_sl(sk_prf,opt_rand,M) (impl L1632; spec L2865), and PRF_msg_sl is HMAC-SHA256 keyed by the secret sk_prf (impl L581; spec L1097-1098); sk_prf sits only in the 82-byte secret key (impl L1721-1728), not the 48-byte public key (impl L1729). So R is uncomputable offline without sk_prf in BOTH variants; the spec itself credits fresh opt_rand only with 'increased resistance to side-channel attacks' (spec L1092-1094) and says the adversary cannot control which index-sets the victim signs (L2540-2541). Stateful R=PR

## Supporting evidence

PIN-R1-bip impl/shrincs.py: PRF_msg_sl defined as hmac_sha256(key=sk_prf, message=opt_rand+M)[:16] at L563-581; deterministic branch and R computation at L1629-1633; secret-key layout including sk_prf at L1721-1729; stateful R=PRF_msg_sf(sk_prf,pk_seed,leaf_height,leaf_index,bound_message) at L1866. SHRINCS.md mirrors these at L1092-1098, L2862-2866 and L3219-3225. Reproduction: choose any candidate M and try to compute R in deterministic mode knowing only pk_seed, sl_root, sf_root and opt_rand=pk_seed; the HMAC key sk_prf is unavailable, so neither R nor the H_msg_sl/H_msg_sf digest can be evaluated. FND-003993 likewise requires sk_prf exposure before treating R as predictable.
