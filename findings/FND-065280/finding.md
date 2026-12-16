---
id: FND-065280
type: finding
title: P2MR replay corpus omits 98-byte ECC-hybrid key path, breaking minimality claim
summary: The seven-spend replay corpus claims to cover every P2MR consensus path, but misses the 98-byte P-521+secp256k1 hybrid key form (leaf 0xc4), a distinct branch with different key version, signature size, and verification logic.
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
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 57-59
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L57-L59
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 77-160
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L77-L160
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 196-215
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L196-L215
links:
- type: about
  target: COD-net-node-p2mr-checksignature
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-block-flags
- type: cites
  target: GRV-001831
finding_type: discrepancy
claim: The graveyard record GRV-001831's claim that its seven accepted spends 'cover every P2MR consensus path' and form 'the minimal replay corpus' is false, as it omits the 98-byte ECC-hybrid key form (P2MR_ECC_KEY_HYBRID_SECP256K1_SIZE) for leaf 0xc4, a distinct consensus branch.
targets:
- COD-net-node-p2mr-checksignature
- PIN-R1-net-node
- COD-net-node-p2mr-block-flags
claimed_severity: medium
severity_argument: 'The discrepancy is medium severity because it creates a spec ambiguity: a candidate node using the incomplete corpus could wrongly reject valid hybrid spends, leading to non-interoperability between implementations that rely on the record''s completeness claim.'
assumptions:
- The PIN-R1-net-node code at d8b78453 is correct.
- The ECC-hybrid key form (98-byte) is a distinct consensus branch from the 66-byte P-521-only form.
evidence: Code in interpreter.h defines P2MR_ECC_KEY_HYBRID_SECP256K1_SIZE=98 and key_version 0x06; interpreter.cpp branches on hybrid bool for 98-byte keys, checks 196/197-byte signatures, and performs extra secp256k1 verification. Test feature_p2mr.py includes valid ecc_hybrid spends. The graveyard corpus lists only 66-byte P-521 spends.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-001831 via promoted misalignment MIS-000064. Overturns GRV-001831. No existing FND covers this exact defect.
task: TASK-907579
lease: LSE-036276
misalignment_origin:
  misalignment_id: MIS-000064
  graveyard_id: GRV-001831
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 86735675
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-001831 falsely claimed the seven-spend corpus covered 'every P2MR consensus path' and was 'minimal', ignoring the 98-byte ECC-hybrid key form which is a separate code branch with distinct signature size, key version, and verification steps.
---

## What the text says

In `doc/p2mr-pqc.md` (lines 57-59), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the seven-spend corpus covered 'every P2MR consensus path' and was 'minimal', ignoring the 98-byte ECC-hybrid key form which is a separate code branch with distinct signature size.

## The issue

The Prior graveyard analysis's claim that its seven accepted spends 'cover every P2MR consensus path' and form 'the minimal replay corpus' is false, as it omits the 98-byte ECC-hybrid key form (P2MR_ECC_KEY_HYBRID_SECP256K1_SIZE) for leaf 0xc4, a distinct consensus branch.

## Does it matter

The discrepancy is medium severity because it creates a spec ambiguity: a candidate node using the incomplete corpus could wrongly reject valid hybrid spends, leading to non-interoperability between implementations that rely on the record's completeness claim.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-001831`
- **Misalignment ID:** `MIS-000064`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-001831 falsely claimed the seven-spend corpus covered 'every P2MR consensus path' and was 'minimal', ignoring the 98-byte ECC-hybrid key form which is a separate code branch with distinct signature size, key version, and verification steps.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

GRV-001831 says seven accepted spends cover every P2MR consensus path and form a minimal replay corpus. They do not: the 0xc4 ECC leaf also accepts 98-byte P-521||secp256k1 keys. That form has distinct signature-size, key_version and secp256k1 verification logic, so a candidate replay set needs an ECC-hybrid spend as an eighth accepted case. The record's 'every' and 'minimal' claims are false.

Independent confirmations: glm-5.3: Verified at PIN-R1-net-node d8b78453 (blobs match the pin). (1) Leaf 0xc4 accepts two key forms: src/script/interpreter.h:314-319 defines P2MR_ECC_KEY_HYBRID_SECP256K1_SIZE=98 and key_version 0x06; doc/p2mr-pqc.md:147-159 documents 196/197-byte signatures. (2) The 98-byte form is a distinct branch in CheckP2MRSignature: interpreter.cpp:1900-1909 (hybrid bool, key_version, size check) and 1957-1970 (extra BIP340 secp256k1 verify; P-521 signs m||k). key_version enters the sighash (interpreter.cpp:1690), so signature messages differ. (3) GRV-001831's corpus has only 66-byte P-521 ECC spends (#5 and #7, 133-byte sigs); no 98-byte hybrid. (4) Valid ecc_hybrid spends exist: test/functional/feature_p2mr.py:428-449. So the record's claims that seven spends 'cover every P2MR consensus path' and are 'the minimal replay corpus' are false: a candidate wrongly rejecting 98-byte ECC-hybrid spends would still pass the replay. The record even splits key type 0x01 into stateful/stateless (one code branch), yet omits the 0xc4 split (two branches). The null result's completeness conclusion misaligns with the pinned code; the defect is real, in scope (COD-net-node-p2mr-checksignature) and changes the  | nemotron-3-ultra: The first reviewer correctly identifies that the seven-spend corpus omits the 98-byte P-521+secp256k1 ECC-leaf path. At PIN-R1-net-node d8b78453: interpreter.cpp:1900-1909 selects hybrid bool for 98-byte key, sets key_version 0x06, checks 196/197-byte signatures; interpreter.cpp:1962-1970 verifies secp256k1 then P-521 over m||k — distinct from 66-byte path. interpreter.h:314-319 defines P2MR_ECC_KEY_HYBRID_SECP256K1_SIZE=98 and KEY_VERSION=0x06. doc/p2mr-pqc.md:147-159 documents both key forms. feature_p2mr.py:428-449 exercises valid ecc_hybrid cases. The corpus has only the 66-byte P-521 spend (#5); the 98-byte hybrid is a distinct consensus branch requiring an eighth accepted spend. The record's 'every' and 'minimal' claims are false

## Supporting evidence

At PIN-R1-net-node d8b78453: src/script/interpreter.cpp:1900-1909 selects hybrid for a 98-byte ECC key, sets key_version 0x06 and checks 196/197-byte signatures; src/script/interpreter.cpp:1957-1970 verifies secp256k1 and then P-521 over m||k. src/script/interpreter.h:314-319 defines the 98-byte size and key_version 0x06; doc/p2mr-pqc.md:147-159 documents both signatures. Valid cases already exist in test/functional/feature_p2mr.py:428-449 (Case "P-521+secp256k1", ecc_hybrid). Counterexample spend: fund a P2MR output committing to ECC leaf <98-byte P521||xonly secp key> OP_CHECKSIG, then spend with BIP340(m)||P521(m||k)||optional hashtype, control byte 0xc5 and a nonempty Merkle branch. It is accepted under active rules and is not equivalent to the record's 66-byte P-521 case.
