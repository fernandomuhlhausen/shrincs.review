---
id: FND-065315
type: finding
title: Stateful test vectors never exercise high 7 bytes of 8-byte leaf index in H_grind
summary: All valid stateful test vectors have leaf indices ≤7, so bytes 1-7 of the 8-byte index are always zero in H_grind input. Mutations truncating or corrupting those high bytes survive verification.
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
  lines: 144-153
  symbol: Hasher::Grind
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L144-L153
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 295-316
  symbol: wots_c_pubkey_from_sig
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L295-L316
- pin: PIN-R1-net-node
  path: src/test/shrincs_tests.cpp
  blob: bc8be2776216150bb0bb89a104c2d6bdd895706e
  lines: 23-76
  symbol: reference_vectors
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/test/shrincs_tests.cpp#L23-L76
- pin: PIN-R1-net-node
  path: test/functional/test_framework/crypto/shrincs.py
  blob: 7077d4e78af987a3c97d4c58acf4e73be20c3ff8
  lines: 458-473
  symbol: H_grind
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/test/functional/test_framework/crypto/shrincs.py#L458-L473
links:
- type: about
  target: COD-net-node-shrincs-hasher
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-shrincs-stateful
- type: about
  target: COD-net-node-shrincs-tests
- type: cites
  target: GRV-007353
finding_type: vector-gap
claim: The 22 valid stateful vectors in shrincs_vectors.json have leaf indices {0,1,2,5,7}, all <256, so bytes 1-7 of the 8-byte BE index are zero. A mutant zeroing packed[1..7] in Grind's input yields identical H_grind preimages, passing all tests.
targets:
- COD-net-node-shrincs-hasher
- PIN-R1-net-node
- COD-net-node-shrincs-stateful
- COD-net-node-shrincs-tests
claimed_severity: medium
severity_argument: 'Low severity per policy: The gap does not break unforgeability or key secrecy, but reveals incomplete test coverage for a core hashing function''s input layout. No plausible path to property break exists, but independent implementations could disagree on Grind''s index parsing.'
assumptions:
- The Grind function's only caller is wots_c_pubkey_from_sig in stateful path.
- The test vectors' max counter 207 does not exceed 255, so high-byte-ignored mutant also survives.
evidence: Code inspection shows Adrs::Pack writes height||BE64(index)||type; Grind hashes first 10 bytes. All 22 valid stateful vectors have indices ≤7; wide-index rows (16-20) encode only 0 or 1. Mutant zeroing packed[1..7] yields unchanged Grind preimage.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-007353 via promoted misalignment MIS-000367. Overturns GRV-007353 which claimed 'yes in effect' for multi-byte index coverage. No existing FND covers this exact gap.
task: TASK-909577
lease: LSE-043713
misalignment_origin:
  misalignment_id: MIS-000367
  graveyard_id: GRV-007353
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 80006453
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-007353 concluded layout was 'pinned in effect' because 12 mutants were killed, but it missed that high index bytes 1-7 are never non-zero in valid vectors, so truncation/reordering mutants confined to those bytes survive.
---

## What the text says

In `src/crypto/shrincs.cpp` (lines 144-153), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis concluded layout was 'pinned in effect' because 12 mutants were killed, but it missed that high index bytes 1-7 are never non-zero in valid vectors, so truncation/reordering mutants confined.

## The issue

The 22 valid stateful vectors in shrincs_vectors.json have leaf indices {0,1,2,5,7}, all <256, so bytes 1-7 of the 8-byte BE index are zero. A mutant zeroing packed[1..7] in Grind's input yields identical H_grind preimages, passing all tests.

## Does it matter

Low severity per policy: The gap does not break unforgeability or key secrecy, but reveals incomplete test coverage for a core hashing function's input layout. No plausible path to property break exists, but independent implementations could disagree on Grind's index parsing.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007353`
- **Misalignment ID:** `MIS-000367`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** GRV-007353 concluded layout was 'pinned in effect' because 12 mutants were killed, but it missed that high index bytes 1-7 are never non-zero in valid vectors, so truncation/reordering mutants confined to those bytes survive.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-007353 tests global/index-zeroing changes but not truncation or reordering confined to the high seven bytes of the 8-byte Grind index. Its 'layout is pinned in effect' conclusion does not answer the requested multi-byte-index coverage. Correct the answer to no for bytes 1-7 and add valid stateful vectors at indices above 255 exercising each index width/endian boundary.

Independent confirmations: nemotron-3-ultra: Independently confirmed the first reviewer's verdict. At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a: shrincs.cpp:83-91 packs Adrs as height(1) || index(8, BE) || type(1) || words(12); shrincs.cpp:148-151 Grind hashes first 10 bytes (height + 8-byte index + type). Parsing all 22 valid stateful vectors in src/test/data/shrincs_vectors.json shows max leaf_index = 7 (0x7) — vectors at rows 16-20 have leaf_index_size=8 but index values only 0 or 1 (index_bytes = 0000000000000000 or 0000000000000001). Thus bytes 1-7 of the 8-byte index are zero in every valid vector. A mutant zeroing packed[1..7] (the high 7 index bytes) before Grind's Write produces byte-identical H_grind input for all valid vectors, so all 22 still verify. This mutant is NOT killed by valid stateful vectors (unlike G8 which forces entire index to 0). The graveyard record's 'yes in effect' conclusion is wrong for bytes 1-7 of the index. The task TASK-024765 asked about multi-byte index coverage; the answer is no for bytes 1-7. | glm-5.3: Confirmed at PIN-R1-net-node d8b7845 (blobs match the record). Grind hashes the first 10 Adrs bytes (src/crypto/shrincs.cpp:144-152); Pack writes height||BE64(index)||type (:83-91); stateful parsing (:345-365) gives index width (min(255-indicator,64)+7)/8, BE index; Grind's only caller is wots_c_pubkey_from_sig:300 (stateless path never uses Grind). Clean-room parse of src/test/data/shrincs_vectors.json: 22 valid stateful vectors, leaf indices {0,1,2,5,7}; the five 8-byte-index rows (16-20, JSON lines 136-168) encode only 0 or 1; max grinding counter 207. The record's own data reproduces too (G8: index-0 rows 5,9,10,11,20,27; G11: max counter 207). I reimplemented the stateful verify path in clean-room Python: all 22 valid vectors verify, and under the reviewer's counter-mutant (zero packed[1..7] in Grind, truncating the index to its low byte) all 22 STILL verify - the Grind preimage is byte-identical since every index < 256. Flipping

## Supporting evidence

At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a: src/crypto/shrincs.cpp:83-91 packs height || BE64(index) || type; 144-152 hashes the first 10 bytes in Grind; 345-365 defines signature indicator, index width and big-endian index parsing; src/test/shrincs_tests.cpp:27-48 checks vectors and bit flips. In src/test/data/shrincs_vectors.json, the 22 valid stateful rows have indices {0,1,2,5,7}; wide rows 16-20 (comments at lines 136-168) contain only index 0 or 1. Reproduce by applying 345-365 to each sig: max(index)=7. Counter-mutant for reviewers: in a copy of Grind, set packed[1] through packed[7] to zero just before line 151. Every original valid vector has those bytes zero already, so its Grind preimage is unchanged and verification remains valid, unlike G8 (forcing the entire index zero) and unlike any of the twelve listed mutants.
