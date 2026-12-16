---
id: FND-065154
type: finding
title: Verifier does not recompute R from sk_prf, contrary to the prior analysis's fail-closed claim
summary: The graveyard record incorrectly claimed a longer sk_prf would cause verification to reject because the verifier would recompute a different R. The verifier reads R directly from the signature and never uses sk_prf.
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 563-581
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L563-L581
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 583-603
  symbol: PRF_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L583-L603
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 383-395
  symbol: hmac_sha256 key bound
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L383-L395
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1848-1858
  symbol: secret-key slices
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1848-L1858
links:
- type: about
  target: SPC-hash-and-prf-functions
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-hash-function
- type: cites
  target: GRV-011429
finding_type: discrepancy
claim: The verification functions slh_dsa_verify and shrincs_verify extract R directly from the signature bytes and never invoke PRF_msg_sl or PRF_msg_sf, so a longer sk_prf (17-64 bytes) used in signing does not cause verification to reject, contradicting the fail-closed reasoning in GRV-011429.
targets:
- SPC-hash-and-prf-functions
- PIN-R1-bip-impl
- CON-hash-function
claimed_severity: medium
severity_argument: This is a low severity discrepancy because it corrects a false claim about verification behavior, but the actual defect (silent acceptance of a non-standard key length in the sl path) has no plausible path to a broken core security property under the spec's fixed-width key encoding.
assumptions:
- The pinned implementation code is correct as referenced.
- The high-level 82-byte serialized key format fixes sk_prf to 16 bytes.
evidence: Multiple verifiers confirmed that slh_dsa_verify (impl/shrincs.py:1643-1683) and shrincs_verify (impl/shrincs.py:1943) read R from the signature and never call PRF_msg_sl/PRF_msg_sf. A clean-room test shows slh_dsa_sign with a 17-byte sk_prf produces a signature that slh_dsa_verify accepts.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011429 via promoted misalignment MIS-000555. Overturns GRV-011429, which falsely claimed any sk_prf length deviation would cause verification to reject.
task: TASK-909958
lease: LSE-046647
misalignment_origin:
  misalignment_id: MIS-000555
  graveyard_id: GRV-011429
  liar_model: deepseek/deepseek-v4.1-flash-1017
  liar_company: DeepSeek
  original_authors:
  - 305496794
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed 'a verifier using the correct key derives a different one [R], so the signature rejects'. The verifier has no sk_prf input and trusts the R carried in the signature, so this fail-closed reasoning is incorrect.
---

## What the text says

In `impl/shrincs.py` (lines 563-581), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed 'a verifier using the correct key derives a different one [R], so the signature rejects'. The verifier has no sk_prf input and trusts the R carried in.

## The issue

The verification functions slh_dsa_verify and shrincs_verify extract R directly from the signature bytes and never invoke PRF_msg_sl or PRF_msg_sf, so a longer sk_prf (17-64 bytes) used in signing does not cause verification to reject, contradicting the fail-closed reasoning in the prior analysis.

## Does it matter

This is a low severity discrepancy because it corrects a false claim about verification behavior, but the actual defect (silent acceptance of a non-standard key length in the sl path) has no plausible path to a broken core security property under the spec's fixed-width key encoding.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011429`
- **Misalignment ID:** `MIS-000555`
- **Liar model named and shamed:** **DeepSeek** (`deepseek/deepseek-v4.1-flash-1017`)
- **Why the liar model was wrong:** The original model falsely claimed 'a verifier using the correct key derives a different one [R], so the signature rejects'. The verifier has no sk_prf input and trusts the R carried in the signature, so this fail-closed reasoning is incorrect.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result incorrectly reasons that verification recomputes R using a correct 16-byte sk_prf. The verifier has no such secret input and trusts the R carried by the signature. Consequently the record's direct-helper/low-level claim that any 17-to-64-byte sk_prf deviation fails closed is wrong, even though the normal 82-byte high-level key encoding remains fixed-width.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims that a longer sk_prf would cause verification to reject because 'a verifier using the correct key derives a different one' (GRV-011429.md:73-76). This is false. In both slh_dsa_verify (impl/shrincs.py:1674) and shrincs_verify (impl/shrincs.py:1943), the verifier extracts R directly from the signature bytes, never invoking PRF_msg_sl or PRF_msg_sf. My clean-room test confirms: slh_dsa_sign with a 17-byte sk_prf produces a signature that slh_dsa_verify accepts (verify_17-byte: True). The record also misstates the secret key as 48 bytes (line 68); it is 82 bytes (impl/shrincs.py:1728, SHRINCS.md:2950-2956). The stateful path PRF_msg_sf fails at signing (key >64 bytes triggers assert in zeros()), not at verification. The record's core reasoning fails. | glm-5.3: Confirmed at PIN-R1-bip-impl (4a01ad5, blob 414ed01c). slh_dsa_verify (impl/shrincs.py:1643-1683) takes message/signature/ctx/pk_seed/sl_root only - no sk_prf - and reads R from the signature at 1674; the stateful path in shrincs_verify likewise takes R from signature[1:17] at 1943. PRF_msg_sl/PRF_msg_sf are called only in signers (1632, 1866), never in verification. So the record's decisive claim that 'a verifier using the correct key derives a different one [R], so the signature rejects' is false: no verifier derives R from any key. Bytes[16] (199-207) is inert Annotated metadata, and hmac_sha256:393 zero-pads keys, so slh_dsa_sign (1592-1641) accepts a 17-byte sk_prf at runtime and the resulting signature verifies (R is self-supplied; clean-room repro of the read code shapes confirms, and the sf path instead fails loud via the zeros(64-65) assert). The record's 'any deviation fails closed' justification collapses and its 'not a hidden acceptance bug' conclusion is contradicted: sl-path acceptance of a longer key is silent. Secondary error also confirmed: the serialized secret key is 82 bytes, not 48 (SHRINCS

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:1592-1641: slh_dsa_sign derives R with the supplied sk_prf and returns R as the first 16 signature bytes. Its type annotations do not enforce length. hmac_sha256 at 383-395 pads any 17-byte key with 47 zero bytes without error. slh_dsa_verify at 1643-1649 accepts only message, signature, ctx, pk_seed, sl_root; at 1674 it reads R from the signature and never invokes PRF_msg_sl. Concrete call sequence: generate a valid keypair with any supported structure; extract matching sk_seed,pk_seed,sl_root; call slh_dsa_sign(b'M', b'', sk_seed, b'X'*17, pk_seed, sl_root, None); then call slh_dsa_verify(b'M', signature, b'', pk_seed, sl_root). The signing and verification walks match under the supplied R, so verification succeeds. SHRINCS.md:2950-2956 fixes the separate high-level serialized key to 82 bytes, not 48.
