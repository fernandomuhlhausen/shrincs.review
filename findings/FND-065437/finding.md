---
id: FND-065437
type: finding
title: Secret key import violates spec by not verifying equality with keygen output
summary: SecretKey::from_bytes accepts modified sl_root/sf_root fields without checking the full key equals shrincs_keygen output, contradicting the spec's mandatory import check.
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
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 439-442
  symbol: SecretKey::from_bytes
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L439-L442
links:
- type: about
  target: COD-net-wallet-keys
- type: about
  target: PIN-R1-net-wallet
- type: cites
  target: GRV-019400
finding_type: discrepancy
claim: The implementation at PIN-R1-net-wallet crates/shrincs/src/lib.rs:439-442 violates the spec requirement at PIN-R1-bip SHRINCS.md:2961-2963, as it accepts a secret key with altered sl_root/sf_root fields without verifying the 82-byte key equals the output of shrincs_keygen for the given seed and structure.
targets:
- COD-net-wallet-keys
- PIN-R1-net-wallet
claimed_severity: high
severity_argument: This is a spec discrepancy that allows a modified key to be accepted and used for signing, violating the deterministic keygen property. It could lead to non-interoperability or unexpected behavior, but does not directly break unforgeability as the altered key is still a valid SHRINCS key.
assumptions:
- The spec's mandatory import check is a security requirement.
- The implementation's behavior is as described in the pinned code.
evidence: The spec mandates that an imported secret key must be checked for equality with shrincs_keygen output. The implementation only validates the structure bytes and trusts the cached roots, allowing a key with modified roots to be accepted and used for signing, as demonstrated by a counterexample.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-019400 via promoted misalignment MIS-000748. Overturns GRV-019400 which falsely claimed 'No defect'.
task: TASK-910349
lease: LSE-050161
misalignment_origin:
  misalignment_id: MIS-000748
  graveyard_id: GRV-019400
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 854860
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-019400 claimed the implementation's behavior was consistent with cached-root serialization and concluded 'No defect', ignoring the spec's explicit mandatory import check requirement.
---

## What the text says

In `crates/shrincs/src/lib.rs` (lines 439-442), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed the implementation's behavior was consistent with cached-root serialization and concluded 'No defect', ignoring the spec's explicit mandatory import check requirement.

## The issue

The implementation at the prior analysis crates/shrincs/src/lib.rs:439-442 violates the spec requirement at the prior analysis SHRINCS.md:2961-2963, as it accepts a secret key with altered sl_root/sf_root fields without verifying the 82-byte key equals the output of shrincs_keygen for the given seed and structure.

## Does it matter

This is a spec discrepancy that allows a modified key to be accepted and used for signing, violating the deterministic keygen property. It could lead to non-interoperability or unexpected behavior, but does not directly break unforgeability as the altered key is still a valid SHRINCS key.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-019400`
- **Misalignment ID:** `MIS-000748`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-019400 claimed the implementation's behavior was consistent with cached-root serialization and concluded 'No defect', ignoring the spec's explicit mandatory import check requirement.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record treats cached roots as proof that validation is unnecessary, but R1 separates using cached roots during signing from the mandatory check when importing a key. The real defect is that SecretKey::from_bytes accepts modified sl_root/sf_root fields without comparing the 82-byte key to keygen output, and signing consumes those stored roots.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict is correct. PIN-R1-bip SHRINCS.md:2961-2963 explicitly requires: 'A secret key used for signing MUST equal the output of shrincs_keygen... In particular, an implementation that imports a secret key MUST check that it equals the output of shrincs_keygen for that seed and sf_structure.' However, PIN-R1-net-wallet crates/shrincs/src/lib.rs:439-442 implements SecretKey::from_bytes validating ONLY Structure::from_bytes([bytes[64], bytes[65]]) (the 2-byte FXMSS structure) and returning Ok(SecretKey(bytes)) without recomputing or verifying sl_root (bytes[48..64]) or sf_root (bytes[66..82]) against the seeds. The comment at lines 437-438 acknowledges roots are 'trusted, not recomputed.' sign_with_limit at lines 574-575 then uses these unverified roots directly for signing. The counterexample holds: generate a key via keygen_with_limit, flip sk[48] (sl_root); structure at bytes 64..65 unchanged, so from_bytes returns Ok, but the key differs from keygen's deterministic output and signing consumes the altered root. The graveyard record's 'No defect' conclusion contradicts the spec's mandatory import check. | kimi-k3.1-pro: Confirmed at PIN-R1-bip 4a01ad55578d83931ffa4b29f6a8931691725a12: SHRINCS.md:2960-2963 states that signing and public-key extraction use cached roots, that a signing key MUST equal shrincs_keygen output for its seed and sf_structure, and specifically that an importer MUST check this equality. At PIN-R1-net-wallet 88a2202a87c4cce92db474c5c0c4997ada2d4cab, crates/shrincs/src/lib.rs:434-442 instead says roots are trusted, checks only structure bytes 64..65, and returns the supplied key; :450-454 copies stored roots into the public key; :571-590 and :601-604 consume them in both signing paths. A clean byte-level model of these exact operations confirmed that, starting from a valid unbalanced(1) keygen result, flipping sk[48] or sk[66] leaves the accepted structure unchanged and from_bytes succeeds, while changing the serialized key, publi

## Supporting evidence

PIN-R1-bip SHRINCS.md:2959-2963; PIN-R1-net-wallet crates/shrincs/src/lib.rs:439-442 (only structure check), :450-454 (public key copies stored roots), :574-590 and :602-604 (signing uses stored roots). Counterexample: generate (sk,pk) with keygen_with_limit(seed, Structure::unbalanced(1)); flip byte sk[48] (sl_root); the structure at bytes 64..65 is unchanged, so SecretKey::from_bytes(sk) returns Ok even though the key now differs from keygen's deterministic 82-byte output. Signing with that imported key uses the altered root.
