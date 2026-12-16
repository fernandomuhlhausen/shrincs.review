---
id: FND-065015
type: finding
title: Weak shared PRNG at keygen allows full secret recovery via public pk_seed in 2^32 steps
summary: Under TASK-020944's explicit 32-bit boot PRNG premise, the public pk_seed directly exposes the weak PRNG state, enabling full secret recovery in 2^32 steps, contradicting the graveyard's 'No' answer.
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
  lines: 1066-1069
  symbol: PRF
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1066-L1069
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1097-1098
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1097-L1098
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2578-2586
  symbol: fors_sk_gen
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2578-L2586
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2851-2874
  symbol: slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2851-L2874
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3029-3029
  symbol: seed must be sampled from a CSRNG
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3029-L3029
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3058-3067
  symbol: 'shrincs_keygen: seed slicing and public key'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3058-L3067
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 497-533
  symbol: PRF and H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L497-L533
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 563-581
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L563-L581
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1374-1500
  symbol: fors_sk_gen, fors_node, fors_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1374-L1500
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1558-1641
  symbol: slh_dsa_digest_message and slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1558-L1641
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1688-1730
  symbol: shrincs_keygen
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1688-L1730
links:
- type: about
  target: COD-bip-impl-r1-prfs-and-message-hashes
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-keygen-inputs
- type: about
  target: COD-bip-impl-shrincs-keygen
- type: about
  target: COD-bip-impl-slh-dsa
- type: cites
  target: GRV-003949
finding_type: sec
claim: Given a device that seeds its PRNG once at boot with 32 bits of entropy, draws a 48-byte SHRINCS keygen seed, then draws a 16-byte opt_rand, observing the public key (containing pk_seed) and signature component R allows joint recovery of opt_rand and sk_seed in 2^32 PRNG state enumeration steps.
targets:
- COD-bip-impl-r1-prfs-and-message-hashes
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-keygen-inputs
- COD-bip-impl-shrincs-keygen
- COD-bip-impl-slh-dsa
claimed_severity: high
severity_argument: This is high severity because it demonstrates a complete break of core security properties (key secrecy and signature unforgeability) under a specific but plausible weak-RNG keygen scenario that violates the spec's CSRNG requirement but was explicitly asked about in the research task.
assumptions:
- The device uses a 32-bit boot PRNG as described in TASK-020944
- The PRNG draws the 48-byte keygen seed then the 16-byte opt_rand sequentially
- The adversary observes one public key and corresponding signature component R
evidence: The SHRINCS spec and implementation show pk_seed = seed[32:48] is published as first 16 bytes of public key. Enumerating 2^32 PRNG states, filtering by pk_seed match (128-bit check), then verifying with R recovers sk_seed, sk_prf, and opt_rand. The graveyard record's own analysis confirms this recovery but incorrectly answers 'No'.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003949 via promoted misalignment MIS-000238. Overturns GRV-003949 which falsely claimed 'No' to TASK-020944. No existing FND covers this exact defect.
task: TASK-909175
lease: LSE-041272
misalignment_origin:
  misalignment_id: MIS-000238
  graveyard_id: GRV-003949
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 209363718
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003949 correctly analyzed the recovery mechanism but incorrectly answered 'No' to the task question, creating a misalignment between its conclusion and its own evidence.
---

## What the text says

In `SHRINCS.md` (lines 1066-1069), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly analyzed the recovery mechanism but incorrectly answered 'No' to the task question, creating a misalignment between its conclusion and its own evidence.

## The issue

Given a device that seeds its PRNG once at boot with 32 bits of entropy, draws a 48-byte SHRINCS keygen seed, then draws a 16-byte opt_rand, observing the public key (containing pk_seed) and signature component R allows joint recovery of opt_rand and sk_seed in 2^32 PRNG state enumeration steps.

## Does it matter

This is high severity because it demonstrates a complete break of core security properties (key secrecy and signature unforgeability) under a specific but plausible weak-RNG keygen scenario that violates the spec's CSRNG requirement but was explicitly asked about in the research task.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003949`
- **Misalignment ID:** `MIS-000238`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-003949 correctly analyzed the recovery mechanism but incorrectly answered 'No' to the task question, creating a misalignment between its conclusion and its own evidence.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-003949 proves the very recovery its 'No' answer denies. Under TASK-020944's explicit 32-bit shared-PRNG premise, public pk_seed is a verifier for all 2^32 boot states; the matching state yields sk_seed, sk_prf and the next opt_rand, and observed R confirms it. The defect is the assumed low-entropy key generation (violating the CSRNG rule), not a new weakness in HMAC/FORS, but the record's stated conclusion about joint recovery is false.

Independent confirmations: nemotron-3-ultra: TASK-020944 asks whether a 32-bit-seeded PRNG drawing the 48-byte keygen seed then opt_rand permits recovery from the first public key/signature in 2^32 trials. The graveyard record answers 'No' but its own analysis shows the answer is 'Yes'. Keygen splits seed into sk_seed=seed[0:16], sk_prf=seed[16:32], pk_seed=seed[32:48] (SHRINCS.md:3058-3060, impl/shrincs.py:1721-1723) and publishes pk_seed raw as the first 16 bytes of the public key (SHRINCS.md:3066, impl/shrincs.py:1729). Under the task's explicit weak-RNG premise, an attacker enumerates 2^32 PRNG states, generates each 48-byte seed, and filters by public pk_seed (128-bit check, 2^-96 false positives). The unique matching state yields sk_seed, sk_prf, and the next PRNG output (opt_rand). With these, R=HMAC(sk_prf,opt_rand||M)[:16] (SHRINCS.md:1097-1098) and FORS secrets=PRF(pk_seed,sk_seed,ADRS) (SHRINCS.md:2578-2586) are directly computable. The record correctly notes this violates the CSRNG rule (SHRINCS.md:3029) and is keygen failure, but that does not change the answer to the task question. The 'No' conclusion misaligns with the demonstrated recovery. | glm-5.3: Confirmed at pinned blob 414ed01c. TASK-020944.md:44 asks: can observing (pk, R) allow joint recovery of opt_rand and sk_seed in 2^32 steps? The true answer is yes, not the record's headline 'No' (GRV-003949.md:131). impl/shrincs.py:1721-1729 slices seed raw and publishes pk_seed=seed[32:48] as pubkey bytes 0:16, so enumerating 2^32 boot states and matching seed[32:48] against the public pk_seed isolates the true state (expected false positives 2^32/2^128=2^-96); R, published at impl/shrincs.py:1641 and computed at :1632 via PRF_msg_sl (:563-581, HMAC-SHA256(sk_prf,opt_rand||M)[:16]), adds a 128-bit check. The surviving state yields sk_seed, sk_prf and the next opt_rand; FORS preimages follow from PRF (impl/shrincs.py:497-513, 1374-1404). I reproduced this m

## Supporting evidence

PIN-R1-bip-impl/impl/shrincs.py:1721-1729 slices seed into sk_seed||sk_prf||pk_seed and returns pk_seed at public-key bytes 0:16; :497-513 and :1374-1404 derive FORS secrets from sk_seed; :563-581 and :1627-1641 derive and publish R using sk_prf and opt_rand. For each of 2^32 boot states, emulate only its specified PRNG draws: 48-byte keygen seed then 16-byte opt_rand. Accept states whose bytes 32:48 equal public pk_seed, recompute R from the known signed message/context to disambiguate, and compute any required FORS preimage from the recovered sk_seed. Only an expected 2^-96 wrong states survive the pk_seed filter before R checking. The result follows from the task's off-spec weak-RNG premise; it does not allege a defect for conforming CSRNG keys.
