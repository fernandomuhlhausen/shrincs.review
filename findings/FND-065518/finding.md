---
id: FND-065518
type: finding
title: SIGHASH_DEFAULT (0x00) incorrectly parsed as valid in PQC leaf sighash analysis
summary: Graveyard record falsely claimed SIGHASH_DEFAULT (0x00) parses identically to SIGHASH_ALL (0x01) in PQC signatures. Actual node and explorer code explicitly reject 0x00 as an invalid hash type before length checks.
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
  lines: 3250-3266
  symbol: Indicator-byte dispatch and the accepted length per byte
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3250-L3266
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3303-3312
  symbol: 'The stateful branch: leaf height, index width, index bound'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3303-L3312
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 430-455
  symbol: The size constants that fix both frames
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L430-L455
- pin: PIN-R1-bip-vectors
  path: tools/gen_test_vectors.py
  blob: 2dfbbec79496aa958a73889410961f10d1c263a5
  lines: 169-202
  symbol: The signature-vector generator, which varies no sighash type
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/tools/gen_test_vectors.py
- pin: PIN-R1-net-explorer
  path: frontend/src/app/shared/p2mr.utils.ts
  blob: f8d71acfad38f67456efbc75f9d5498c43e27e4b
  lines: 350-353
  symbol: The last byte peeled as sighash before the SHRINCS decode
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/frontend/src/app/shared/p2mr.utils.ts#L350-L353
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-vectors
- type: about
  target: PIN-R1-net-explorer
- type: cites
  target: GRV-016587
finding_type: discrepancy
claim: The CheckP2MRSignature function in PIN-R1-net-node and the decodeShrincsSignature function in PIN-R1-net-explorer reject SIGHASH_DEFAULT (0x00) as an invalid hash type, contrary to the graveyard record's claim that 0x00 'parses exactly like 0x01'.
targets:
- PIN-R1-bip
- PIN-R1-bip-vectors
- PIN-R1-net-explorer
claimed_severity: medium
severity_argument: This is a low severity discrepancy because it concerns a specific, invalid sighash type (0x00) that is correctly rejected by the implementation. The core security property (signature validity) remains intact, and the defect is limited to an incorrect technical claim in documentation/analysis.
assumptions:
- Pinned code commits d8b7845 (node) and 8423dac (explorer) are correct.
- SIGHASH_DEFAULT (0x00) is defined as invalid for PQC signatures per spec doc/p2mr-pqc.md.
evidence: Node code (src/script/interpreter.cpp:1936-1939) returns SCRIPT_ERR_SCHNORR_SIG_HASHTYPE for hashtype 0x00 before any length check. Explorer code (p2mr.utils.ts:331,350-352) excludes 0x00 from VALID_SIGHASH_BYTES, marking signatures with it as malformed. Both accept 0x83 (SIGHASH_SINGLE|ANYONECANPAY).
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016587 via promoted misalignment MIS-000701. Distinct from prior target record FND-000205. Overturns GRV-016587. No existing FND covers this exact discrepancy.
task: TASK-910234
lease: LSE-049080
misalignment_origin:
  misalignment_id: MIS-000701
  graveyard_id: GRV-016587
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-016587 claimed '0x00 and 0x83 parse exactly like 0x01' and that SIGHASH_DEFAULT 'parses identically'. This is false for 0x00, which is explicitly rejected as an invalid hash type by both node and explorer implementations.
---

## What the text says

In `SHRINCS.md` (lines 3250-3266), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed '0x00 and 0x83 parse exactly like 0x01' and that SIGHASH_DEFAULT 'parses identically'. This is false for 0x00, which is explicitly rejected as an invalid hash type by both.

## The issue

The CheckP2MRSignature function in the prior analysis and the decodeShrincsSignature function in the prior analysis reject SIGHASH_DEFAULT (0x00) as an invalid hash type, contrary to the graveyard record's claim that 0x00 'parses exactly like 0x01'.

## Does it matter

This is a low severity discrepancy because it concerns a specific, invalid sighash type (0x00) that is correctly rejected by the implementation. The core security property (signature validity) remains intact, and the defect is limited to an incorrect technical claim in documentation/analysis.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016587`
- **Misalignment ID:** `MIS-000701`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-016587 claimed '0x00 and 0x83 parse exactly like 0x01' and that SIGHASH_DEFAULT 'parses identically'. This is false for 0x00, which is explicitly rejected as an invalid hash type by both node and explorer implementations.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null-result conclusion fails for one of the question's two example sighash types. In a PQC leaf the sighash byte is mandatory, but 0x00 is an invalid explicit encoding: the node rejects it and the explorer labels it malformed. The record must distinguish this from 0x83, for which the sighash-independent length dispatch does hold.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'the decoder peels the final sighash byte whatever its value, so 0x00 and 0x83 parse exactly like 0x01'. This is false for 0x00 (SIGHASH_DEFAULT). In PIN-R1-net-node src/script/interpreter.cpp:1938-1939, CheckP2MRSignature pops the last byte as hashtype and explicitly rejects SIGHASH_DEFAULT (0x00) with SCRIPT_ERR_SCHNORR_SIG_HASHTYPE before any length checks. In PIN-R1-net-explorer frontend/src/app/shared/p2mr.utils.ts:331,352, VALID_SIGHASH_BYTES = [0x01,0x02,0x03,0x81,0x82,0x83] excludes 0x00, so decodeP2mrSignature returns wellFormed=false for 0x00. Both components accept 0x83 (SIGHASH_SINGLE|ANYONECANPAY), so the record's claim holds only for 0x83, not 0x00. The record's conclusion that 'what the vector set does not do is exercise them, which is a coverage gap rather than a decoding fault' is wrong for 0x00 — it is a decoding rejection, not a coverage gap. The candidate reviewer's 'misalignment' verdict is correct. | kimi-k3.1-pro: Agree. At PIN-R1-net-node d8b7845, the PQC branch pops the last byte, immediately returns SCRIPT_ERR_SCHNORR_SIG_HASHTYPE for 0x00, and only then checks size (src/script/interpreter.cpp:1936-1943). The documented rule likewise requires a mandatory, nonzero byte from 01-03/81-83 (doc/p2mr-pqc.md:101-103). At PIN-R1-net-explorer 8423dac, frontend/src/app/shared/p2mr.utils.ts:331 omits 0x00 from VALID_SIGHASH_BYTES; :339-352 sets sighash but makes wellFormed false, with the same allow-list in the hybrid branches :354-366 and :383-397. Clean-room checks on 548- and 5777-byte frames reproduced: 00 gives the node hash-type error and explorer wellFormed=false; 01 and 83 pass those node prechecks and explorer checks. SignatureHashSchnorr accepts 83 (interpreter.cpp:1641-1644), and committed vectors mark hash type 0 invalid (src/test/data/p2mr_script_vectors.json:115-120) and SINGLE|ANYONECANPAY valid (:35-40). Thus the record's '0x00 parses exactly like 0x01' and its 'yes for the decode' conclusion for that scoped example are false

## Supporting evidence

Take any structurally valid 548-byte stateful or 5777-byte stateless SHRINCS signature S and form the PQC witness item S || 00. In PIN-R1-net-node src/script/interpreter.cpp:1936-1939, SpanPopBack yields hashtype 0 and CheckP2MRSignature returns SCRIPT_ERR_SCHNORR_SIG_HASHTYPE before IsShrincsSignatureSize at 1941-1943. In PIN-R1-net-explorer frontend/src/app/shared/p2mr.utils.ts:331,350-352, decodeShrincsSignature sees S after removing the last byte, but wellFormed is false because 0x00 is absent from VALID_SIGHASH_BYTES. Replacing 00 with 83 passes both checks.
