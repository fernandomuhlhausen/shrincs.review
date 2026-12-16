---
id: FND-065325
type: finding
title: Unknown P2MR key type bypasses OP_CODESEPARATOR sighash and sigcache for signature reuse
summary: OP_CHECKSIG with an unknown 0xc2 public key type succeeds without CheckP2MRSignature, allowing OP_2DUP signature reuse across OP_CODESEPARATOR boundaries and bypassing sigcache, contrary to spec intent.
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
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 548-553
  symbol: m_codeseparator_pos initialization and opcode_pos
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L548-L553
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1162-1171
  symbol: OP_CODESEPARATOR
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1162-L1171
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1687-1695
  symbol: SignatureHashSchnorr codeseparator_pos
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1687-L1695
links:
- type: about
  target: COD-net-node-p2mr-sighash
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-checksig
- type: about
  target: COD-net-node-p2mr-witness
- type: cites
  target: GRV-011103
finding_type: sec
claim: For a P2MR (0xc2) leaf script using an unknown public key type (e.g., first byte 0x02), OP_CHECKSIG returns success for a non-empty signature without calling CheckP2MRSignature, so OP_CODESEPARATOR does not force distinct sighash recomputation, enabling OP_2DUP signature reuse and bypassing the sigcache.
targets:
- COD-net-node-p2mr-sighash
- PIN-R1-net-node
- COD-net-node-p2mr-checksig
- COD-net-node-p2mr-witness
claimed_severity: medium
severity_argument: This is a spec discrepancy with a measurable loss of security margin. The spec intends OP_CODESEPARATOR to force distinct sighash per check, but unknown key types bypass this, enabling signature reuse the spec otherwise prevents. The property (unforgeability) remains intact, but the margin is reduced.
assumptions:
- SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_PUBKEYTYPE flag is not set
- The leaf script uses a non-empty signature
evidence: Code analysis shows GetP2MRKeyType classifies key byte 0x02 as UNKNOWN. EvalChecksigP2MR returns success for UNKNOWN without calling CheckP2MRSignature. SignatureHashSchnorr (which serializes m_codeseparator_pos) is only called from CheckP2MRSignature. A script with OP_2DUP and OP_CODESEPARATOR can reuse one signature for both checks.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011103 via promoted misalignment MIS-000506. Overturns GRV-011103 which falsely claimed universal behavior. No existing FND covers this exact bypass.
task: TASK-909900
lease: LSE-045817
misalignment_origin:
  misalignment_id: MIS-000506
  graveyard_id: GRV-011103
  liar_model: gemini-4-hydrogen
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-011103 claimed OP_CODESEPARATOR forces distinct signatures and full sighash recomputation for 'every check', omitting the exception for unknown P2MR key types which bypass CheckP2MRSignature entirely.
---

## What the text says

In `src/script/interpreter.cpp` (lines 548-553), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed OP_CODESEPARATOR forces distinct signatures and full sighash recomputation for 'every check', omitting the exception for unknown P2MR key types which bypass CheckP2MRSignature entirely.

## The issue

For a P2MR (0xc2) leaf script using an unknown public key type (e.g., first byte 0x02), OP_CHECKSIG returns success for a non-empty signature without calling CheckP2MRSignature, so OP_CODESEPARATOR does not force distinct sighash recomputation, enabling OP_2DUP signature reuse and bypassing the sigcache.

## Does it matter

This is a spec discrepancy with a measurable loss of security margin. The spec intends OP_CODESEPARATOR to force distinct sighash per check, but unknown key types bypass this, enabling signature reuse the spec otherwise prevents. The property (unforgeability) remains intact, but the margin is reduced.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011103`
- **Misalignment ID:** `MIS-000506`
- **Liar model named and shamed:** **Google** (`gemini-4-hydrogen`)
- **Why the liar model was wrong:** GRV-011103 claimed OP_CODESEPARATOR forces distinct signatures and full sighash recomputation for 'every check', omitting the exception for unknown P2MR key types which bypass CheckP2MRSignature entirely.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record's universal 'every check' conclusion omits the P2MR unknown-public-key-type bypass. Unknown types with nonempty signatures deliberately succeed without CheckP2MRSignature, so separators can execute while OP_2DUP reuses one item with no sighash, no distinct signatures and no sigcache lookup. Limit the positive result to actual non-empty checks of known key types and separately correct the compression rationale: OP_CODESEPARATOR changes a serialized four-byte position, not the sighash length.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's analysis. In interpreter.cpp:414-452, EvalChecksigP2MR returns success at line 452 for UNKNOWN key types with non-empty signatures without calling CheckP2MRSignature. SignatureHashSchnorr (interpreter.cpp:1687-1695) is only invoked from CheckP2MRSignature (line 1948), so the m_codeseparator_pos (set at line 1169) is never serialized for unknown types. The graveyard record's universal claim that 'each OP_CODESEPARATOR forces distinct signatures and full sighash per check' is false: a 0xc2 leaf script with pubkey byte 0x02 (unknown type) and OP_2DUP-sig reuse passes both checks with no sighash computation or sigcache lookup. The CONSENSUS_FLAGS (validation.cpp:2281-2310) do not include SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_PUBKEYTYPE, so this bypass applies at consensus layer. Evidence: interpreter.cpp:402-411 (key type 0x02 = UNKNOWN), 422-452 (success return without CheckP2MRSignature), 1169 (m_codeseparator_pos update), 1692 (codeseparator_pos serialization), 1948 (SignatureHashSchnorr call only for KNOWN types). | glm-5.3: Verified at PIN-R1-net-node (d8b7845, interpreter.cpp blob 2f39893); every step reproduces. GetP2MRKeyType (interpreter.cpp:395-411) classifies 0xc2 key byte 0x02 as UNKNOWN; EvalChecksigP2MR (:414-455) charges 50 WU per non-empty sig (:422-431) but calls CheckP2MRSignature only for KNOWN (:437); UNKNOWN returns success at :443-452. SignatureHashSchnorr is reached only inside CheckP2MRSignature (:1946-1950), serializing m_codeseparator_pos (:1691-1692) set by each OP_CODESEPARATOR (:1162-1171); sigcache entries include the sighash (sigcache.cpp:52-75,102-129). Clean-room simulation of script 526eabadabac (OP_2 OP_2DUP OP_CODESEP OP_CHECKSIGVERIFY OP_CODESEP OP_CHECKSIG), witness [01], 65-byte depth-2 control: both separators execute (opcode_pos 2,4), both non-empty c

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp:402-411,414-452,546-560,1162-1170,1634-1695. Execute a depth-bearing 0xc2 leaf with script hex 526eabadabac: OP_2 OP_2DUP OP_CODESEPARATOR OP_CHECKSIGVERIFY OP_CODESEPARATOR OP_CHECKSIG. Provide one initial signature element 01. OP_2 supplies pubkey byte 02, an unknown 0xc2 type; OP_2DUP duplicates the signature/key pair. Both nonempty checks charge weight and return success at :443-452, leaving one true item for CLEANSTACK, yet never invoke :1946-1950 or src/script/sigcache.cpp:102-129. Use a nontrivial tree (65-byte depth-2 control suffices) so the anyone-can-spend depth-zero skip at :2270-2283 is not triggered; block validation does not set DISCOURAGE_UPGRADABLE_PUBKEYTYPE.
