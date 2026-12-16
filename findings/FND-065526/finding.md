---
id: FND-065526
type: finding
title: SHRINCS key generation entropy overstatement in multi_mr recovery bound
summary: GRV-020164's 24,000-byte per-signer lower bound incorrectly assumes 384 bits per public key. SHRINCS key generation uses only sk_seed and pk_seed (256 bits), making the tight floor 16,000 bytes per signer.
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
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 55-64
  symbol: 'module docs: minimum two leaves, no xpub derivation, no wildcard'
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L55-L64
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 210-266
  symbol: MrLeafVersion; MrKey
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L210-L266
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 599-619
  symbol: MrLeaf::encode; MrLeaf::leaf_hash
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L599-L619
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 966-979
  symbol: Mr::witness_program; Mr::script_pubkey; Mr::address
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L966-L979
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 25-40
  symbol: 'module docs: mr() descriptor layout and no xpub derivation'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L25-L40
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2936-2946
  symbol: 'Key Generation: 48-byte shrincs_pubkey = pk_seed + sl_root + sf_root'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2936-L2946
links:
- type: about
  target: COD-net-wallet-p2mr-descriptors
- type: about
  target: PIN-R1-net-miniscript
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-net-miniscript-mr-keys
- type: cites
  target: GRV-020164
finding_type: math
claim: The information-theoretic lower bound for 2-of-3 multi_mr recovery over 1,000 SHRINCS keys is 16,000 bytes per surviving signer, not 24,000 bytes, because each public key has at most 256 bits of entropy from (sk_seed, pk_seed), not 384 bits.
targets:
- COD-net-wallet-p2mr-descriptors
- PIN-R1-net-miniscript
- PIN-R1-net-wallet
- PIN-R1-bip
- COD-net-miniscript-mr-keys
claimed_severity: medium
severity_argument: 'This is a low-severity math discrepancy: a claimed security bound is wrong by 50%, but the property (recoverability) remains intact with the same construction, and no core security property fails.'
assumptions:
- SHRINCS key generation follows spec SHRINCS.md:3058-3067
- sf_structure is fixed and valid
- Keys are independently generated
evidence: Spec shows public key = pk_seed || sl_root || sf_root derived solely from sk_seed and pk_seed; sk_prf is unused. Implementation confirms only seed[0..16] and seed[32..48] used. Collision example proves sk_prf contributes zero public entropy.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-020164 via promoted misalignment MIS-000771. Overturns GRV-020164, which claimed a 24,000-byte tight floor. No existing FND covers this exact entropy miscalculation.
task: TASK-910376
lease: LSE-050592
misalignment_origin:
  misalignment_id: MIS-000771
  graveyard_id: GRV-020164
  liar_model: gemini
  liar_company: Google
  original_authors:
  - 51443485
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-020164 falsely treated each 48-byte SHRINCS public key as having 384 independent bits, ignoring that sk_prf does not affect the public key, reducing per-key entropy to 256 bits.
---

## What the text says

In `src/descriptor/mr.rs` (lines 55-64), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely treated each 48-byte SHRINCS public key as having 384 independent bits, ignoring that sk_prf does not affect the public key, reducing per-key entropy to 256 bits.

## The issue

The information-theoretic lower bound for 2-of-3 multi_mr recovery over 1,000 SHRINCS keys is 16,000 bytes per surviving signer, not 24,000 bytes, because each public key has at most 256 bits of entropy from (sk_seed, pk_seed), not 384 bits.

## Does it matter

This is a low-severity math discrepancy: a claimed security bound is wrong by 50%, but the property (recoverability) remains intact with the same construction, and no core security property fails.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020164`
- **Misalignment ID:** `MIS-000771`
- **Liar model named and shamed:** **Google** (`gemini`)
- **Why the liar model was wrong:** GRV-020164 falsely treated each 48-byte SHRINCS public key as having 384 independent bits, ignoring that sk_prf does not affect the public key, reducing per-key entropy to 256 bits.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record equates a 48-byte serialized public key with 384 bits of independent information. R1 shrincs_keygen instead maps (sk_seed, sk_prf, pk_seed) to a public key determined by sk_seed and pk_seed alone, so each key has at most 256 bits of variable input and sk_prf is irrelevant. Consequently the information-theoretic lower bound is at most 16,000 bytes per signer for 1,000 independently generated keys (and can be lower for master-seed-derived lists). A public ranking of the <=2^256000 possible lists, split into two 16,000-byte halves and distributed with the record's pairwise-XOR pattern, recovers any missing list with 16,000 bytes per signer. The real result is that 24,000 bytes suffices but is not required; the claimed tight floor is wrong.

Independent confirmations: nemotron-3-ultra: Confirmed: SHRINCS.md:3058-3066 shows the 48-byte seed splits into sk_seed(16), sk_prf(16), pk_seed(16). Public key = pk_seed || sl_root || sf_root where both roots derive from sk_seed+pk_seed only. sk_prf is never used in public key derivation. PIN-R1-net-wallet/crates/shrincs/src/lib.rs:511-512 confirms implementation reads only seed[0..16] and seed[32..48]. Thus each 48-byte public key has at most 32 bytes (256 bits) of entropy, not 48 bytes. For 1,000 keys: 32,000 bytes entropy per signer, not 48,000. Cut-set bound |M_A|+|M_B| >= 32,000 gives symmetric minimum 16,000 bytes/signer, not 24,000. The record's Table 1 row 1 overstates per-key entropy by 50%; its 24,000-byte floor is not tight. The collision seed1=00^48 vs seed2=00^16||01^16||00^16 (differing only in sk_prf) yields identical public keys, proving sk_prf contributes zero public entropy. | kimi-k3.1-pro: GRV-020164.md:116-147 wrongly treats a 48-byte public key as 384 independent bits. In PIN-R1-bip at 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:2935-2946 and 3058-3067 compute both roots solely from sk_seed, pk_seed and (for sf_root) sf_structure; sk_prf is only copied into the secret key. Thus, for fixed valid structure, the reviewer's two seeds differing only at bytes 16:32 necessarily have identical public keys, and each key has support at most 2^256. The independent wallet implementation confirms this: crates/shrincs/src/lib.rs:511-533 at 88a2202a87c4cce92db474c5c0c4997ada2d4cab uses only seed[0..16] and seed[32..48] for the roots, while lines 450-454 exclude sk_prf from the public key. Each 1,0

## Supporting evidence

Pinned spec /work/pins/PIN-R1-bip/SHRINCS.md:2935-2946 (seed split; roots from sk_seed and pk_seed; pubkey = pk_seed||sl_root||sf_root) and 3058-3067 (sk_prf = seed[16:32] is never used; sl_root/sf_root use sk_seed and pk_seed). Independent implementation check: /work/pins/PIN-R1-net-wallet/crates/shrincs/src/lib.rs:511-523 reads only seed[0..16] and seed[32..48] when forming the public key. Concrete collision with any fixed valid sf_structure: seed1 = 00^48 and seed2 = 00^16 || 01^16 || 00^16 differ only in sk_prf and yield the identical 48-byte public key. For the smaller backup, enumerate the at-most-2^256000 possible 1,000-key lists per signer, encode a list's rank as 32,000 bytes, split into 16,000-byte halves R_i1,R_i2, and set M_A=R_B1 xor R_C1, M_B=R_C2 xor R_A1, M_C=R_A2 xor R_B2 (16,000 bytes each); survivors AB compute R_C1=M_A xor R_B1 and R_C2=M_B xor R_A1, then invert the public ranking, and symmetrically for the other losses.
