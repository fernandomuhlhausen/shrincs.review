---
id: FND-065534
type: finding
title: Sign_ecc_xpriv fingerprint matching permits account-level Xprivs contrary to spec claim
summary: The graveyard record falsely claimed account-level Xprivs cannot sign due to fingerprint mismatch. The code matches the Xpriv's fingerprint against the PSBT origin fingerprint, which for originless account xpub descriptors is the account's own fingerprint, allowing signing.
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
baseline: R4
pins:
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/p2mr/mod.rs
  blob: c96086275f1d1e0e6af53d17aea50c12005951c6
  lines: 353-391
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/p2mr/mod.rs#L353-L391
links:
- type: about
  target: COD-bdk-hashcover-p2mr-sign
- type: about
  target: PIN-EXT-ext-bdk-hashcover
- type: about
  target: IMP-bdk-hashcover
- type: cites
  target: GRV-032666
finding_type: discrepancy
claim: The sign_ecc_xpriv function in src/p2mr/mod.rs accepts any Xpriv whose fingerprint matches the PSBT tap_key_origins entry's fingerprint and whose derived key matches the leaf key, with no depth-0 requirement. Account-level Xprivs can sign when the PSBT origin uses the account's fingerprint and relative path.
targets:
- COD-bdk-hashcover-p2mr-sign
- PIN-EXT-ext-bdk-hashcover
- IMP-bdk-hashcover
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it corrects a false claim about implementation behavior with no effect on core security properties. The actual code behavior is safe and does not introduce a defect.
assumptions:
- The PSBT contains correct tap_key_origins entries with the account's fingerprint and relative path
- The Xpriv matches the account derivation
evidence: Code at src/p2mr/mod.rs:366-380 shows fingerprint comparison and path derivation without depth check. Miniscript originless xpub handling (src/descriptor/key.rs) sets fingerprint to the xpub's own fingerprint and uses relative path. Multiple verifiers confirmed the analysis.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-032666 via promoted misalignment MIS-000953. Overturns GRV-032666 which falsely claimed account Xprivs cannot sign. No existing FND covers this specific fingerprint-matching behavior discrepancy.
task: TASK-911113
lease: LSE-057830
misalignment_origin:
  misalignment_id: MIS-000953
  graveyard_id: GRV-032666
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-032666 claimed 'an account-level Xpriv has a different fingerprint, so the closure returns None'. This is false because originless account xpub descriptors use the account's own fingerprint in PSBT origins, allowing the account Xpriv's matching fingerprint to pass the check.
---

## What the text says

In `src/p2mr/mod.rs` (lines 353-391), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'an account-level Xpriv has a different fingerprint, so the closure returns None'. This is false because originless account xpub descriptors use the account's own fingerprint in PSBT origins.

## The issue

The sign_ecc_xpriv function in src/p2mr/mod.rs accepts any Xpriv whose fingerprint matches the PSBT tap_key_origins entry's fingerprint and whose derived key matches the leaf key, with no depth-0 requirement. Account-level Xprivs can sign when the PSBT origin uses the account's fingerprint and relative path.

## Does it matter

This is a low-severity discrepancy because it corrects a false claim about implementation behavior with no effect on core security properties. The actual code behavior is safe and does not introduce a defect.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-032666`
- **Misalignment ID:** `MIS-000953`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-032666 claimed 'an account-level Xpriv has a different fingerprint, so the closure returns None'. This is false because originless account xpub descriptors use the account's own fingerprint in PSBT origins, allowing the account Xpriv's matching fingerprint to pass the check.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the record's depth-0/account-Xpriv conclusion. sign_ecc_xpriv accepts any Xpriv whose own fingerprint and derivation path reproduce the leaf key; it never examines depth. Account-level Xprivs work when the PSBT origin uses the account fingerprint and relative path, including originless-account-xpub wallet flows. A root-origin PSBT still fails closed for an account Xpriv, but that is an origin mismatch, not a depth-0 requirement.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. sign_ecc_xpriv (src/p2mr/mod.rs:361-391) has no depth check: it compares the passed Xpriv's fingerprint with the fingerprint in tap_key_origins, then derives the path from tap_key_origins using that Xpriv. For originless account xpub descriptors, miniscript's master_fingerprint() (key.rs:524-525) returns the xpub's own fingerprint, and full_derivation_path() (key.rs:569-571) returns the relative path; these are written to tap_key_origins (psbt/mod.rs:1167-1171, 1184-1195). An account-level Xpriv has the same fingerprint as its xpub, so the fingerprint match succeeds and the relative path derives the correct leaf key. The graveyard record's claim that 'an account Xpriv has a different fingerprint, so the closure returns None' is false. Leaf authentication via verify_p2mr_commitment is correct and unaffected. | kimi-k3.1-pro: At PIN-EXT-ext-bdk-hashcover (30a15c6995f0318682f0fbda78baf60ad2d5305c), src/p2mr/mod.rs:367-380 compares the origin fingerprint with the passed Xpriv's fingerprint, derives the origin path, and checks the derived x-only key; there is no depth check. A depth-3 account Xpriv A with origin (A.fingerprint(), m/0/7) therefore matches A/0/7 and reaches signing at lines 382-390. This flow is emitted by the pinned miniscript branch (6db34cb14f8b40e9a9603f52b5036f554a472d39): src/descriptor/key.rs:519-526 and 563-571 gives an originless XPub its own fingerprint and relative path, src/descriptor/key.rs:659-677 appends the wildcard index, and src/psbt/mod.rs:1221-1233 writes that source into tap_key_origins. My clean-room BIP32/CKDpub check reproduced A signs that account origin, A does not sign the root origin, and the root key does the reverse. The record's categorical account-Xpriv no-op and usability-extension conclusion are false, while its leaf conclusion holds because src/p2mr/mod.rs:215-233 admits only commitm

## Supporting evidence

PIN-EXT-ext-bdk-hashcover src/p2mr/mod.rs:366-380: master_fp=master.fingerprint(); lookup tap_key_origins; derive_priv(path); x-only equality; no depth test. Counterexample: let A be an Xpriv at m/360'/1'/0', derive leaf key K=A/0/7, put tap_key_origins[K_xonly]=(A.fingerprint(),m/0/7) and a committed leaf containing K in the PSBT, then call sign_ecc_xpriv(psbt,A,aux); the closure succeeds and signs. At PIN-EXT-ext-bdk-hashcover-miniscript 6db34cb1, src/descriptor/key.rs:519-525,563-571 gives an originless xpub its own fingerprint and relative derivation path, and src/psbt/mod.rs:1214-1233 writes that origin for XPub keys. GRV-033505 independently traces the account-xprv case.
