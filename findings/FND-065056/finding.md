---
id: FND-065056
type: finding
title: All-chain step-0 cmov fault leaks forgeable WOTS+C leaf secret
summary: A fault forcing step-0 output across all 32 WOTS+C chains reveals the leaf's complete one-time secret. An attacker can forge signatures for arbitrary messages under the same leaf index and authentication path, breaking the key's EUF-CMA security.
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
  lines: 3357-3365
  symbol: Computation Faults
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3365
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 918-960
  symbol: wots_c_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L918-L960
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-computation-faults
- type: about
  target: CON-digital-signature
- type: about
  target: CON-lamport-ots
- type: cites
  target: GRV-012515
finding_type: sec
claim: If a cmov/predicate fault forces the output of the step-0 secret across all 32 WOTS+C chains in a signature, the released (invalid) signature reveals the leaf's full one-time secret. An attacker can then forge valid signatures for arbitrary messages under the same leaf index and FXMSS authentication path.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-computation-faults
- CON-digital-signature
- CON-lamport-ots
claimed_severity: high
severity_argument: This directly breaks the EUF-CMA security of the full SHRINCS key, as compromise of a single leaf secret enables forgery. The spec's security model assumes leaf isolation protects against faults, but this fault bypasses that isolation. The severity is high because the core unforgeability property fails under a fault condition the spec permits and does not mandate verification before release to prevent.
assumptions:
- An attacker can cause a specific cmov/predicate fault during signature generation.
- The faulted, invalid signature is released to the attacker.
- The attacker can perform a grinding search for a counter value producing a valid sum-240 digit vector.
evidence: Pinned code shows wots_c_sign derives 32 chain secrets; a fault outputting all step-0 values reveals them. The faulted signature fails normal verification but contains the leaf index and auth path. Verification (shrincs_verify) uses the signature's R directly and does not check it against PRF_msg_sf, allowing reuse with a forged message. Grinding for a valid digit vector is feasible (~66 trials).
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-012515 via promoted misalignment MIS-000587. Overturns GRV-012515, which falsely claimed the fault impact was isolated and would be caught by verify-before-release. Related to the principle in GRV-002619 (single leaf compromise breaks EUF-CMA) and FND-002809 (invalid fault output forgery).
task: TASK-909998
lease: LSE-047006
misalignment_origin:
  misalignment_id: MIS-000587
  graveyard_id: GRV-012515
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61910634
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-012515 incorrectly claimed a step-0 cmov fault would be caught by verification and that its impact 'stays isolated to one consumed leaf'. The faulted signature is invalid, but its release reveals the leaf secret, enabling full forgery, which is not isolated.
---

## What the text says

In `SHRINCS.md` (lines 3357-3365), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly claimed a step-0 cmov fault would be caught by verification and that its impact 'stays isolated to one consumed leaf'. The faulted signature is invalid, but its release.

## The issue

If a cmov/predicate fault forces the output of the step-0 secret across all 32 WOTS+C chains in a signature, the released (invalid) signature reveals the leaf's full one-time secret. An attacker can then forge valid signatures for arbitrary messages under the same leaf index and FXMSS authentication path.

## Does it matter

This directly breaks the EUF-CMA security of the full SHRINCS key, as compromise of a single leaf secret enables forgery. The spec's security model assumes leaf isolation protects against faults, but this fault bypasses that isolation. The severity is high because the core unforgeability property fails under a fault condition the spec permits and does.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012515`
- **Misalignment ID:** `MIS-000587`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-012515 incorrectly claimed a step-0 cmov fault would be caught by verification and that its impact 'stays isolated to one consumed leaf'. The faulted signature is invalid, but its release reveals the leaf secret, enabling full forgery, which is not isolated.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

A cmov/predicate or loop-index fault that forces step-0 output across all 32 WOTS+C chains reveals the complete one-time secret of the signing leaf. Although the emitted signature fails verification, releasing it lets an attacker sign arbitrary messages under that leaf: reuse its public index/authentication path, grind R* and a sum-240 digit vector, and compute each chain from the exposed start. The resulting signature verifies under the SHRINCS public key. Therefore leaf isolation and WotsCPrf do not make the fault impact-free; verification before release would prevent this case, but the R1 reference does not perform it and the record's 'even if emitted unverified' conclusion is wrong.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that a global cmov fault forcing step-0 output across all 32 WOTS+C chains reveals every chain start sk_i = PRF(pk_seed, sk_seed, WotsCPrf(...)). The faulted signature fails verification for the original message (impl/shrincs.py:990-997 advances from indexes[i] to 15), but if released, the attacker knows all 32 sk_i, the leaf index, and the FXMSS auth path. For any target message M*, the attacker chooses R*, computes bound_message*, grinds a counter yielding indexes d*_i summing to 240, computes sigma_i = F^{d*_i}(sk_i), and constructs a signature with the same leaf index/auth path. Verification (impl/shrincs.py:1959-1970) uses R* directly in H_msg_sf, derives the same d*_i, advances sigma_i to chain tips, reconstructs sf_root, and accepts — it never checks R* == PRF_msg_sf(...). GRV-002619 (L198) explicitly confirms compromising one leaf breaks EUF-CMA for the full key. The graveyard record's claim that 'even if emitted unverified' the fault 'stays isolated to one consumed leaf' misses that single-leaf WOTS+C key compromise IS a full key forgery break. The spec's Computation Faults section (SHRINCS.md:3364-3365) states stateful faults are 'l | glm-5.3: Independently confirmed every step. wots_c_sign emits 32 chains (impl/shrincs.py:951-958; WOTS_C_CHAIN_COUNT=32, :125), so an all-chain step-0 cmov fault publishes the leaf's complete one-time secret. The faulted sig is invalid (wots_c_pubkey_from_sig advances digits to 15, :990-997), but shrincs_verify takes R from the signature, never checks PRF_msg_sf (:1943-1970; H_msg_sf :535-561 uses only public inputs), and fxmss_pubkey_from_sig climbs

## Supporting evidence

Pinned impl/shrincs.py: wots_c_sign derives sk_i via WotsCPrf and writes chain values at 951-958; wots_c_pubkey_from_sig advances supplied values at 990-997; fxmss_pubkey_from_sig rebuilds the leaf/root at 1353-1369; shrincs_verify accepts any valid leaf under sf_root at 1943-1970 and does not validate R against PRF_msg_sf; shrincs_sign returns at 1872-1882 without verifying. Witness: fault every chain to output sk_i=F^0(sk_i). Read the 32 starts from the invalid signature. For target M*, choose R*, find a counter whose H_grind digits d*_i sum to 240, set chain i to F^{d*_i}(sk_i), and retain the faulted leaf index and FXMSS path. Verification succeeds by construction. Expected grinding is about 1/0.015226=65.7 trials. Prior confirmation that one compromised leaf breaks the key's EUF-CMA: GRV-002619; invalid-fault-output forgery precedent: FND-002809.
