---
id: FND-065121
type: finding
title: Derived digest prefix >32 bytes silently truncates leaf index field
summary: When derived prefix size exceeds 32-byte hash output, Python slicing silently returns short/empty bytes for later fields, reducing effective leaf index space while signatures still verify.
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
  lines: 452-460
  symbol: FORS digest size, tree and leaf index widths, and the prefix total
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L452-L460
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2809-2817
  symbol: slh_dsa_digest_message splits the prefix and masks the indices
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2809-L2817
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1166-1177
  symbol: 'H_msg_sl: 32-byte output, only the first 24 bytes FIPS-205 compatible'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1166-L1177
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 204-221
  symbol: Parameter tuning trade-offs and the selection rationale
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L204-L221
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3424-3425
  symbol: 'Footnote: the parameter search invocation with the 2^40 budget and 128-bit target'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3424-L3425
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-stateless-parameters
- type: about
  target: SPC-fors
- type: about
  target: CON-fors
- type: cites
  target: GRV-009383
finding_type: discrepancy
claim: The specification's derived field parsing (SHRINCS.md:2807-2816) and reference implementation (impl/shrincs.py:1579-1589) silently truncates leaf/tree index fields when SPHX_DIGEST_PREFIX_SIZE > 32, because H_msg_sl returns exactly 32 bytes (SHRINCS.md:1169-1172) and Python slicing clamps past the end.
targets:
- PIN-R1-bip
- SPC-stateless-parameters
- SPC-fors
- CON-fors
claimed_severity: medium
severity_argument: 'This is a medium severity discrepancy: the spec and implementation permit parameters where the derived prefix exceeds the fixed 32-byte hash output, causing silent reduction of the leaf index space (e.g., from 512 to 256 leaves) while signatures still verify, violating the specified security model.'
assumptions:
- SHA-256 output is exactly 32 bytes per block
- Python list slicing returns empty/short sequence when end index exceeds length
- No runtime check enforces m <= 32
evidence: 'Counterexample: k=16, a=13, h=45 yields FORS_DIGEST_SIZE=26, prefix=33 bytes. H_msg_sl returns 32 bytes. digest[31:33] returns 1 byte, causing leaf_index_digest to cover only range [0,255] instead of specified 9-bit [0,511]. No assertion enforces m<=32 in module constants.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009383 via promoted misalignment MIS-000428. Overturns GRV-009383 which falsely claimed 'nothing overflows silently in the specification because every field size is derived'. Related to GRV-002566 (tabulates k=16 case) and GRV-010884 (silent-shortening rule).
task: TASK-909707
lease: LSE-044783
misalignment_origin:
  misalignment_id: MIS-000428
  graveyard_id: GRV-009383
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-009383 claimed the specification cannot silently truncate because field sizes are derived, but ignored that H_msg_sl returns fixed 32 bytes while derived offsets can exceed this, causing Python slicing to return truncated data.
---

## What the text says

In `SHRINCS.md` (lines 452-460), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed the specification cannot silently truncate because field sizes are derived, but ignored that H_msg_sl returns fixed 32 bytes while derived offsets can exceed this, causing Python slicing to.

## The issue

The specification's derived field parsing (SHRINCS.md:2807-2816) and reference implementation (impl/shrincs.py:1579-1589) silently truncates leaf/tree index fields when SPHX_DIGEST_PREFIX_SIZE > 32, because H_msg_sl returns exactly 32 bytes (SHRINCS.md:1169-1172) and Python slicing clamps past the end.

## Does it matter

This is a medium severity discrepancy: the spec and implementation permit parameters where the derived prefix exceeds the fixed 32-byte hash output, causing silent reduction of the leaf index space (e.g., from 512 to 256 leaves) while signatures still verify, violating the specified security model.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009383`
- **Misalignment ID:** `MIS-000428`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-009383 claimed the specification cannot silently truncate because field sizes are derived, but ignored that H_msg_sl returns fixed 32 bytes while derived offsets can exceed this, causing Python slicing to return truncated data.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record correctly derives the current layout and the need for a joint security search, but gives the wrong answer for oversized hypothetical parameters. Derived field widths do not prevent silent truncation: once the separately rounded prefix exceeds the one-block 32-byte output, index fields become short or empty. A correct conclusion must require m<=32 or define multi-block MGF1 expansion and field-length checks.

Independent confirmations: nemotron-3-ultra: The graveyard record claims derived offsets prevent silent truncation (line 122). First reviewer shows counterexample: k=16,a=13,h=45 makes FORS_DIGEST_SIZE=26, prefix=33 bytes. H_msg_sl returns 32 bytes (SHRINCS.md:1171-1172). In slh_dsa_digest_message (SHRINCS.md:2809-2817, impl/shrincs.py:1581-1589), leaf_index_digest = digest[31:33] returns only 1 byte (index 31). from_bytes(1_byte) % 512 yields [0,255] not [0,511], silently halving leaf space. No m<=32 assertion exists (impl/shrincs.py:138-150). Record's claim is false. | glm-5.3: Verified at PIN-R1-bip (blob 1fb1f2a8) and PIN-R1-bip-impl (414ed01c). The record's layout facts hold: prefix 17+5+2=24 (SHRINCS.md:452-460), H_msg_sl returns 32 bytes (L1162/L1172; impl/shrincs.py:533), and the k*a>200 threshold is right (recompute: ka=200 gives 32 bytes, ka=201 gives 33). But the record's decisive claim - 'Nothing overflows silently in the specification because every field size is derived' / 'the specification cannot silently truncate' (GRV-009383.md:38,104,122-124) - is false. slh_dsa_digest_message (SHRINCS.md:2804-2818; impl/shrincs.py:1579-1589) slices the fixed 32-byte digest with derived offsets; Python slicing clamps past the end, from_bytes (impl:48-52) asserts nothing, and the only module-level assert near the constants (impl:150) concerns signature sizes - no m<=32 check exists. Witness reproduced clean-room: k=16,a=13,h=45 (impl:102-105) gives 26+5+2=33; digest[31:33] returns 1 byte; from_bytes(...)%2**9 covers only [0,255], so leaves 256-511 are unreachable - a silent halving of the leaf-index space while signatures still verify, exactly what the record attributes only to hard-coded implementations. TASK-011582 asks whether changing (k,a) overflows th

## Supporting evidence

PIN-R1-bip SHRINCS.md:452-460 (derived widths), 1169-1177 (single 32-byte block), 2807-2816 (unchecked slices); PIN-R1-bip-impl impl/shrincs.py:48-52 (from_bytes), 138-150 (no prefix assertion), 1579-1588 (same parser). Witness: change only k from 10 to 16 with a=13,h=45. Then ceil(208/8)=26, m=26+5+2=33; digest[31:33] on 32 bytes has length 1, so int.from_bytes(...) % 512 is in [0,255], not the specified 9-bit range. GRV-002566:99-106 tabulates this exact k=16 case; GRV-010884:64-73 states the silent-shortening rule.
