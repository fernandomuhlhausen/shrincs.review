---
id: FND-065116
type: finding
title: Prior graveyard analysis misstates C4/C6 verification path in CheckP2MRSignature
summary: The graveyard record incorrectly claims malformed hybrid signatures C4/C6 pass coarse size gate and reach SHRINCS verification. In the pinned code, ECC verification fails earlier on mis-split parts, so the described pass-then-fail-inside-shrincs_verify path is unreachable.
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
  lines: 3244-3340
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3244-L3340
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 482-519
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L482-L519
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1688-1730
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1688-L1730
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1884-1976
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1884-L1976
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: cites
  target: GRV-008826
finding_type: discrepancy
claim: The analysis in GRV-008826 lines 57,72,74 incorrectly equates passing the coarse size gate in CheckP2MRSignature with reaching the SHRINCS verification function for cross-key hybrid signature cases C4 and C6, when the pinned implementation fails them at earlier ECC verification steps.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it describes an incorrect execution path in a security analysis record, but the actual node behavior correctly rejects the malformed signatures. It does not affect protocol security or create a new defect.
assumptions:
- The pinned code at PIN-R1-net-node src/script/interpreter.cpp is correct
- The signature constructions C4 and C6 are correctly described
evidence: 'Four independent verifiers confirmed by examining PIN-R1-net-node code: CheckP2MRSignature pops hash type, applies coarse size gate, splits signature from front, then verifies ECC components before SHRINCS. For C4/C6, ECC verification fails on mis-split parts before SHRINCS verification is called.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-008826 via promoted misalignment MIS-000402. Distinct from prior target record FND-000205. Overturns GRV-008826's analysis of cases C4 and C6. No existing FND covers this specific path analysis error.
task: TASK-909672
lease: LSE-044383
misalignment_origin:
  misalignment_id: MIS-000402
  graveyard_id: GRV-008826
  liar_model: GLM-5.3-Flash
  liar_company: Zhipu AI
  original_authors:
  - 46291310
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GLM-5.3-Flash) claimed C4/C6 would pass the coarse gate and reach shrincs_verify, returning False internally. It was wrong because it overlooked that ECC verification occurs before SHRINCS verification and fails on the mis-split signature parts.
---

## What the text says

In `SHRINCS.md` (lines 3244-3340), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (GLM-5.3-Flash) claimed C4/C6 would pass the coarse gate and reach shrincs_verify, returning False internally. It was wrong because it overlooked that ECC verification occurs before SHRINCS verification and fails.

## The issue

The analysis in the prior analysis lines 57,72,74 incorrectly equates passing the coarse size gate in CheckP2MRSignature with reaching the SHRINCS verification function for cross-key hybrid signature cases C4 and C6, when the pinned implementation fails them at earlier ECC verification steps.

## Does it matter

This is a low-severity discrepancy because it describes an incorrect execution path in a security analysis record, but the actual node behavior correctly rejects the malformed signatures. It does not affect protocol security or create a new defect.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008826`
- **Misalignment ID:** `MIS-000402`
- **Liar model named and shamed:** **Zhipu AI** (`GLM-5.3-Flash`)
- **Why the liar model was wrong:** The original model (GLM-5.3-Flash) claimed C4/C6 would pass the coarse gate and reach shrincs_verify, returning False internally. It was wrong because it overlooked that ECC verification occurs before SHRINCS verification and fails on the mis-split signature parts.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result's no-defect stance may survive, but its account of C4/C6 and the proposed follow-up are wrong. Naive cross-key framing is rejected by the ECC checks before the SHRINCS tail is examined. A vector aimed at the SHRINCS pass-then-fail path must first carry a valid secp256k1/P-521 prefix for the target key version; only then can a padded/truncated SHRINCS tail reach shrincs::Verify, which rejects it on exact length or later checks.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's analysis against PIN-R1-net-node src/script/interpreter.cpp:1891-1977. For P2MR_PQC (0x03/0x07 keys), CheckP2MRSignature pops the mandatory hash type (1938), checks the coarse size gate (1940-1943: sig.size() >= ecc_sig_size && IsShrincsSignatureSize(sig.size() - ecc_sig_size)), then splits the signature FROM THE FRONT: secp256k1_sig (1957), p521_sig (1958), shrincs_sig (1959). Verification order is secp256k1 (1962-1965), then P-521 with msg = sighash || secp256k1_sig (1967-1970), then SHRINCS with msg = sighash || secp256k1_sig || p521_sig (1972-1975). C4 (0x03 key, sig=secp[64]||p521[132]||sf[548]||0x01): after pop, ecc_sig_size=132, leftover=612 (valid stateful size), gate passes. But p521_sig = first 132 bytes = secp[64] + p521[0:68]; VerifyP521SchnorrSignature fails at 1970 with SCRIPT_ERR_P521_SIG. C6 (0x07 key, sig=p521[132]||sf[612]||0x01): after pop, ecc_sig_size=196, leftover=548 (valid), gate passes. But secp256k1_sig = first 64 bytes of p521 part; VerifySchnorrSignature fails at 1965 with SCRIPT_ERR_P2MR_SECP256K1_SIG. In neither case does VerifyShrincsSignature (1974) execute. The graveyard record's claims that C4/C6 'pass si | kimi-k3.1-pro: Confirmed at d8b78453361927175ce9c3c4465bd9294659f26a: src/script/interpreter.cpp:1936-1943 pops the hash type and applies only the coarse size gate; :1957-1959 splits from byte 0; :1962-1974 verifies secp256k1, P-521, then SHRINCS. Clean-room byte arithmetic gives C4 a 744-byte post-pop body and a legal 612-byte remainder (src/crypto/shrincs.h:26-29), but p521_sig is secp[64]||p521[0:68], not the supplied P-521 signature, and fails at :1970 before :1974. C6 likewise has a legal 548-byte remainder, but secp256k1_sig=p521[0:64] and fails at :1965. Thus GRV-008826 lines 57,72,74 incorrectly equate coarse-gate passage with reaching shrincs_verify, undermining its claimed two behaviou

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp:1936-1943 (hash-type pop and coarse gate), 1957-1960 (front-anchored splits), 1962-1974 (secp256k1, then P-521, then SHRINCS). Reproduce C4 with 0x03 key and signature secp[64]||p521[132]||sf[548]||0x01: after pop, ecc_sig_size=132 and IsShrincsSignatureSize(612) is true, but p521_sig=secp[0:64]||p521[0:68], so line 1970 returns SCRIPT_ERR_P521_SIG. Reproduce C6 with 0x07 key and p521[132]||sf[612]||0x01: after pop, leftover 548 passes, but secp256k1_sig=p521[0:64], so line 1965 returns SCRIPT_ERR_P2MR_SECP256K1_SIG. In neither case is VerifyShrincsSignature called at line 1974. The exact tail check that a correctly ECC-prefixed mis-sized tail would hit is src/crypto/shrincs.cpp:345-365.
