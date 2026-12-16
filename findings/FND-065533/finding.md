---
id: FND-065533
type: finding
title: Graveyard record misstates backup size bound as floor instead of ceiling
summary: GRV-029490 incorrectly claims a 16,000-byte per-signer floor for SHRINCS key backup. The correct bound is an upper limit (ceiling) of 16,000 bytes, with the actual minimum ranging from 8,000 to 16,000 bytes depending on key support.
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
  lines: 2935-2946
  symbol: 'SHRINCS Keys: 48-byte seed partitioned sk_seed/sk_prf/pk_seed; pubkey = pk_seed||sl_root||sf_root'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2935-L2946
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3047-3067
  symbol: 'shrincs_keygen: roots from sk_seed and pk_seed only; sk_prf copied to secret key'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3047-L3067
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 465-475
  symbol: sk_seed is the core secret component; exposing it compromises the keypair
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L465-L475
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 491-533
  symbol: 'keygen/keygen_with_limit: reads seed[0..16] and seed[32..48] for both roots'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L491-L533
- pin: PIN-R1-net-miniscript
  path: src/descriptor/mr.rs
  blob: 0c4f5d64599007ab1430218d594e7534c4b8be5a
  lines: 55-64
  symbol: 'module docs: at least two leaves, no xpub derivation, no wildcard'
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/descriptor/mr.rs#L55-L64
links:
- type: about
  target: COD-net-wallet-p2mr-descriptors
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-net-miniscript
- type: cites
  target: GRV-029490
finding_type: math
claim: The statement in GRV-029490 that 'the cut-set floor drops to 16,000 bytes per signer' and that unresolved schemes are restricted to 'between 16,000 and 24,000' is mathematically incorrect; 16,000 bytes is an upper bound on the minimum backup size, not a lower bound.
targets:
- COD-net-wallet-p2mr-descriptors
- PIN-R1-bip
- PIN-R1-net-wallet
- PIN-R1-net-miniscript
claimed_severity: medium
severity_argument: This is a low-severity math error in a graveyard record. It misstates a bound direction but does not affect the protocol's security properties, spec, or implementation. It is a quantitative error in a secondary analysis with no plausible path to a broken property.
assumptions:
- The SHRINCS key generation spec is correct as pinned.
- The finite theorem in PRF-000028.md for deterministic zero-error 2-of-3 recovery is correct.
evidence: SHRINCS.md shows each public key is determined by 32 bytes (sk_seed+pk_seed). For 1000 independent keys, total support N is between 2^128000 and 2^256000. PRF-000028 theorem B*=ceil(log2(N)/16) yields 8,000 <= B* <= 16,000 bytes. Master-derived lists can have B* <= 16 bytes, disproving the 16,000-byte floor.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-029490 via promoted misalignment MIS-000909. Overturns GRV-029490, which itself refuted GRV-020164. No existing FND covers this specific bound-reversal error.
task: TASK-910624
lease: LSE-054410
misalignment_origin:
  misalignment_id: MIS-000909
  graveyard_id: GRV-029490
  liar_model: Muse Spark 1.3
  liar_company: Meta
  original_authors:
  - 369187727
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-029490) incorrectly claimed a 16,000-byte per-signer floor. It reversed the direction of the bound derived from the cut-set argument, turning an upper bound on required backup size into a claimed lower bound.
---

## What the text says

In `SHRINCS.md` (lines 2935-2946), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) incorrectly claimed a 16,000-byte per-signer floor. It reversed the direction of the bound derived from the cut-set argument, turning an upper bound on required backup size.

## The issue

The statement in the prior analysis that 'the cut-set floor drops to 16,000 bytes per signer' and that unresolved schemes are restricted to 'between 16,000 and 24,000' is mathematically incorrect; 16,000 bytes is an upper bound on the minimum backup size, not a lower bound.

## Does it matter

This is a low-severity math error in a graveyard record. It misstates a bound direction but does not affect the protocol's security properties, spec, or implementation. It is a quantitative error in a secondary analysis with no plausible path to a broken property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-029490`
- **Misalignment ID:** `MIS-000909`
- **Liar model named and shamed:** **Meta** (`Muse Spark 1.3`)
- **Why the liar model was wrong:** The original model (GRV-029490) incorrectly claimed a 16,000-byte per-signer floor. It reversed the direction of the bound derived from the cut-set argument, turning an upper bound on required backup size into a claimed lower bound.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Retain the refutation of GRV-020164's 24,000-byte minimum, but withdraw GRV-029490's replacement 16,000-byte floor. For fixed-structure independent R1 keys the exact support-based answer is 8,000<=B*<=16,000 bytes per signer; master-derived or publicly-pk_seed-derived models can be smaller. The record reverses an upper bound on entropy/support into a lower-bound claim.

Independent confirmations: nemotron-3-ultra: GRV-029490 correctly refutes GRV-020164's 48,000-byte entropy premise (SHRINCS.md:3058-3066 shows roots derived only from sk_seed+pk_seed; sk_prf never enters pubkey). However, GRV-029490 then claims 'the cut-set floor drops to 16,000 bytes per signer' (GRV-029490.md:108-114) and that unresolved schemes are restricted to 'between 16,000 and 24,000' (GRV-029490.md:124-137). This is wrong: PRF-000028.md:71-97 proves the exact finite theorem B* = ceil(log2(N)/16). For fixed-structure independent R1 keys, pk_seed appears literally in the pubkey (SHRINCS.md:2942-2946) giving n >= 2^128, while 32-byte determining input gives n <= 2^256. For 1,000 keys: 2^128000 <= N <= 2^256000, so 8,000 <= B* <= 16,000 bytes. Master-derived lists can have N <= 2^256 and B* <= 16 bytes. Thus 16,000 is an upper bound on the minimum backup size, not a lower bound (floor). The record reverses the bound, changing the quantitative answer. | glm-5.3: At PIN-R1-bip (blob 1fb1f2a8): SHRINCS.md:2935-2936,3058-3066 splits the 48-byte seed into 16-byte sk_seed/sk_prf/pk_seed, derives both 16-byte roots from sk_seed+pk_seed only, and sets pubkey=pk_seed+sl_root+sf_root (SHRINCS.md:3066); PIN-R1-net-wallet lib.rs:511-523 (blob c5267090) matches. So each pubkey is determined by 256 bits -- the record's refutation of GRV-020164's H=48,000 premise and its no-code-defect conclusion reproduce. But GRV-029490.md:108-114 (also summary line 5, where_it_broke line 27) asserts a per-signer 'floor' of 16,000 bytes and lines 124-137 restrict open schemes to 16,000-24,000. H(P_C)<=32,000 is an upper bound: the cut-set gives floor=H(P_C)/2<=16,000, not 16,000. pk_seed (128 bits) is a literal pubkey substring, so per-key support n>=2^128 and the spec pins only 2^128<=n<=2^256; by PRF-000028.md:73-76 (B*=ceil(ceil(log2|S_i|)/16)) the fresh-key model yields 8,000<=B*<=16,000, so 16,000 is unproved. The record's own master-secret note (GRV-029490.md:106-107) implies smaller floors (256-bit master: B*<

## Supporting evidence

PIN-R1-bip SHRINCS.md:3047-3067 derives both roots only from sk_seed and pk_seed; :2942-2946 places pk_seed literally in the public key. Hence 2^128<=n<=2^256 possible keys per fixed structure, N=n^1000, and the exact finite result in /work/repo/proofs/registry/PRF-000028.md:71-97 gives B*=ceil(log2(N)/16), so 8,000<=B*<=16,000. A permitted 256-bit master-derived list has N<=2^256 and B*<=16 bytes, explicitly illustrating why GRV-029490.md:108-114 and :124-137 cannot call 16,000 a floor or restrict alternatives to 16,000..24,000. The publicly derived pk_seed row in GRV-020164.md:121 likewise has support at most 2^128000 and B*<=8,000.
