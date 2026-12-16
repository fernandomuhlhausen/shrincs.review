---
id: FND-065130
type: finding
title: 'Spec/impl discrepancy: 32-byte sk_seed does not shift first hash block, contrary to graveyard claim'
summary: A graveyard record incorrectly claimed a 32-byte sk_seed shifts the first hash block and changes HMAC key handling in PRF. The spec and reference implementation show PRF uses plain SHA-256, not HMAC, and sk_seed is trailing data, not part of the first block.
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
  lines: 482-520
  symbol: The value types, including the 16-byte seed fields
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L482-L520
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 922-923
  symbol: Exactly 48 zero bytes after the seed
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L922-L923
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1097-1098
  symbol: The HMAC whose key length changes handling
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1097-L1098
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 896-946
  symbol: The input widths the constants assume
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L896-L946
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3367-3377
  symbol: The reference performs no defensive checking
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3367-L3377
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-r1-value-types
- type: about
  target: COD-bip-impl-r1-tweaked-hashes
- type: cites
  target: GRV-010670
finding_type: discrepancy
claim: The graveyard record GRV-010670 falsely states that a 32-byte sk_seed causes the same first-block shift and HMAC key-prehashing effect as a 32-byte pk_seed. The spec and reference implementation show PRF uses plain SHA-256(pk_seed||zeros(48)||ADRS||sk_seed), where sk_seed is trailing data after ADRS, not altering the first 64-byte block. HMAC functions PRF_msg_sl/sf use sk_prf as key, not sk_seed.
targets:
- PIN-R1-bip
- COD-bip-impl-r1-value-types
- COD-bip-impl-r1-tweaked-hashes
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it corrects a factual error in a graveyard analysis with no direct effect on protocol security properties. The underlying issue (off-spec seed lengths causing silent nonconformance) remains, but the specific technical claim about sk_seed's effect was wrong.
assumptions:
- The pinned SHRINCS.md and impl/shrincs.py at commit 4a01ad55578d83931ffa4b29f6a8931691725a12 are correct.
- The analysis focuses on the spec and reference implementation, not runtime execution.
evidence: PRF definition in impl/shrincs.py:497-513 shows SHA-256(pk_seed+zeros(48)+ADRS+sk_seed). With 16-byte pk_seed, first block is pk_seed||zeros(48) regardless of sk_seed length. HMAC functions at lines 563-606 use sk_prf as key, not sk_seed. SHRINCS.md sections 1066-1090 and 1097-1129 confirm the separation.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010670 via promoted misalignment MIS-000469. Overturns GRV-010670. No existing FND covers this specific sk_seed/hash-block discrepancy.
task: TASK-909786
lease: LSE-045306
misalignment_origin:
  misalignment_id: MIS-000469
  graveyard_id: GRV-010670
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
  false_claim: The original model falsely claimed a 32-byte sk_seed shifts the first hash block and triggers HMAC key-prehashing in PRF. It was wrong because PRF uses plain SHA-256 with sk_seed as trailing message data, and HMAC functions use sk_prf, not sk_seed.
---

## What the text says

In `SHRINCS.md` (lines 482-520), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed a 32-byte sk_seed shifts the first hash block and triggers HMAC key-prehashing in PRF. It was wrong because PRF uses plain SHA-256 with sk_seed as trailing message.

## The issue

The Prior graveyard analysis falsely states that a 32-byte sk_seed causes the same first-block shift and HMAC key-prehashing effect as a 32-byte pk_seed. The spec and reference implementation show PRF uses plain SHA-256(pk_seed||zeros(48)||ADRS||sk_seed), where sk_seed is trailing data after ADRS, not altering the first 64-byte block. HMAC functions PRF_msg_sl/sf use sk_prf as key, not sk_seed.

## Does it matter

This is a low-severity discrepancy because it corrects a factual error in a graveyard analysis with no direct effect on protocol security properties. The underlying issue (off-spec seed lengths causing silent nonconformance) remains, but the specific technical claim about sk_seed's effect was wrong.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010670`
- **Misalignment ID:** `MIS-000469`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model falsely claimed a 32-byte sk_seed shifts the first hash block and triggers HMAC key-prehashing in PRF. It was wrong because PRF uses plain SHA-256 with sk_seed as trailing message data, and HMAC functions use sk_prf, not sk_seed.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the null result to distinguish the two arguments. A 32-byte pk_seed really does shift the fixed-48-zero padding and ADRS into the next block silently. A 32-byte sk_seed supplied to PRF does not: it is trailing message data after ADRS, and PRF is not HMAC. The reference HMAC functions use sk_prf and pad keys of at most 64 bytes with zeros; they do not hash a 32-byte key. No runtime length enforcement still means off-spec, non-R1 outputs, but the claimed common block/randomizer mechanism is false.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record correctly describes the block shift for a 32-byte pk_seed in tweaked hashes (F, H, etc. at SHRINCS.md:966,988,1012: pk_seed + zeros(48) puts ADRS at byte 64; a 32-byte pk_seed moves ADRS to byte 80, shifting all subsequent blocks). However, it falsely applies the same shift to sk_seed in PRF. PRF at SHRINCS.md:1069 and impl/shrincs.py:513 concatenates pk_seed + zeros(48) + ADRS + sk_seed. With 16-byte pk_seed, bytes 0-63 are pk_seed+zeros(48) regardless of sk_seed length; sk_seed starts at byte 80 (after 32-byte ADRS). A 32-byte sk_seed only changes the tail/total length, not the first block. The record's HMAC claim is also wrong: PRF is plain SHA-256, not HMAC; the HMAC functions PRF_msg_sl/sf (SHRINCS.md:1097-1130, impl/shrincs.py:581,606) use sk_prf (16 bytes) as key, never sk_seed. The reference's lack of defensive checking (SHRINCS.md:3373-3377) is correctly noted but doesn't salvage the sk_seed/HMAC errors. | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, the candidate's distinction reproduces. F hashes pk_seed||zeros(48)||ADRS||M_1 (impl/shrincs.py:448-462): a 32-byte pk_seed puts ADRS at offset 80, block 0 is seed32||zeros32, and total input is 118 bytes. PRF instead hashes pk_seed||zeros(48)||ADRS||sk_seed (:497-513). With a 16-byte pk_seed and 32-byte sk_seed, block 0 remains pk_seed||zeros48; ADRS starts at 64 and sk_seed at 86, so only the tail and total-length encoding change. PRF is plain SHA-256, while PRF_msg_sl/sf use HMAC keyed by sk_prf, not sk_seed (:563-606). hmac_sha256 accepts at most 64 bytes and zero-pads its key, with no long-key prehash path (:383-395); a 32-byte key is not prehashed. SHRINCS.md:1027-1028,1066-1069,1097-1129 confirms the separation. Thus the record's common framing claim

## Supporting evidence

Pinned impl/shrincs.py:497-513 defines PRF(pk_seed,sk_seed,ADRS)=sha256(pk_seed+zeros(48)+ADRS.serialize()+sk_seed)[:16]. With pk_seed=00^16, sk_seed=11^32 and any valid ADRS, input bytes 0..63 are still 00^64; sk_seed starts at byte 86 and total input is 118 bytes. F at :448-462 has no sk_seed parameter; with pk_seed=22^32 its input is 22^32||00^32 in block 0, remaining 00^16||ADRS in block 1, total 118 bytes. HMAC at :383-395 uses key+zeros(64-len(key)); PRF_msg_sl/PRF_msg_sf at :563-606 key it with sk_prf (the latter as sk_prf||ff^48), never sk_seed. SHRINCS.md:1066-1090 and :1097-1129 state the same separation.
