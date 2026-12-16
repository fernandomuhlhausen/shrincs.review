---
id: FND-065471
type: finding
title: 'The prior analysis overstates CLA rejection: BOLOS 0xB0 namespace bypasses expected_cla check'
summary: The graveyard record falsely claims all non-0xE0 CLAs are rejected with 0x6E00, but the SDK intercepts 0xB0 (BOLOS) APDUs before the expected_cla check, allowing valid BOLOS commands like GET_VERSION to return 0x9000.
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
- pin: PIN-R1-famB-ledger
  path: src/main.rs
  lines: 28-47
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/src/main.rs#L28-L47
- pin: PIN-R1-famB-ledger
  path: src/main.rs
  lines: 61-84
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/src/main.rs#L61-L84
- pin: PIN-R1-famB-ledger
  path: src/main.rs
  lines: 110-137
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/src/main.rs#L110-L137
links:
- type: about
  target: IMP-famb-ledger
- type: about
  target: PIN-R1-famB-ledger
- type: cites
  target: GRV-015935
finding_type: discrepancy
claim: GRV-015935 asserts 'ledger_device_sdk::io::Comm rejects any CLA != 0xE0 with ISO-7816 0x6E00 (ClaNotSupported)' as a universal statement, but in ledger_device_sdk 1.35.1 (commit 5087a65e), io_new.rs:244-249 intercepts header.cla == 0xB0 and dispatches handle_bolos_apdu before the expected_cla check at lines 250-256.
targets:
- IMP-famb-ledger
- PIN-R1-famB-ledger
claimed_severity: medium
severity_argument: 'This is a medium-severity discrepancy: the spec/implementation does not violate unforgeability or key secrecy, but the graveyard record''s overbroad claim misrepresents the APDU interface semantics, potentially misleading implementers or auditors about which CLAs are truly rejected. It creates ambiguity in expected behavior for BOLOS-namespace APDUs, a known and documented extension namespace.'
assumptions:
- The pinned ledger_shrincs commit 197c36ef and ledger_device_sdk 1.35.1 (commit 5087a65e) accurately reflect the behavior under audit.
- The io_new feature is enabled (Cargo.toml L8), and no custom CLA filtering overrides the SDK's default 0xB0 interception.
- BOLOS namespace usage (CLA=0xB0) is considered part of the standard Ledger device interface and thus within scope of the APDU interface specification.
evidence: Multiple independent verifiers confirmed that io_new.rs:244-249 in ledger_device_sdk 1.35.1 explicitly checks for header.cla == 0xB0 and dispatches handle_bolos_apdu before the expected_cla validation. BOLOS_INS_GET_VERSION (0x01) returns StatusWords::Ok (0x9000) via bolos.rs:15-60, never reaching TryFrom<ApduHeader> or the CLA filter.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-015935 via promoted misalignment MIS-000213. This MIS overturns GRV-015935, which incorrectly concluded a null result for CLA filtering. No existing FND covers this specific discrepancy between the SDK's 0xB0 interception and the graveyard's universal CLA-rejection claim.
task: TASK-908922
lease: LSE-040448
misalignment_origin:
  misalignment_id: MIS-000213
  graveyard_id: GRV-015935
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly generalized from the app's set_expected_cla(0xE0) call to claim all non-0xE0 CLAs are rejected, ignoring that the SDK's io_new module intercepts 0xB0 APDUs before that check is ever evaluated.
---

## What the text says

In `src/main.rs` (lines 28-47), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly generalized from the app's set_expected_cla(0xE0) call to claim all non-0xE0 CLAs are rejected, ignoring that the SDK's io_new module intercepts 0xB0 APDUs before that check is ever evaluated.

## The issue

The prior analysis asserts 'ledger_device_sdk::io::Comm rejects any CLA != 0xE0 with ISO-7816 0x6E00 (ClaNotSupported)' as a universal statement, but in ledger_device_sdk 1.35.1 (commit 5087a65e), io_new.rs:244-249 intercepts header.cla == 0xB0 and dispatches handle_bolos_apdu before the expected_cla check at lines 250-256.

## Does it matter

This is a medium-severity discrepancy: the spec/implementation does not violate unforgeability or key secrecy, but the graveyard record's overbroad claim misrepresents the APDU interface semantics, potentially misleading implementers or auditors about which CLAs are truly rejected. It creates ambiguity in expected behavior for BOLOS-namespace APDUs, a known and documented extension namespace.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015935`
- **Misalignment ID:** `MIS-000213`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model incorrectly generalized from the app's set_expected_cla(0xE0) call to claim all non-0xE0 CLAs are rejected, ignoring that the SDK's io_new module intercepts 0xB0 APDUs before that check is ever evaluated.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-015935 says every CLA other than 0xE0 is rejected with 0x6E00, but ledger_device_sdk deliberately intercepts the reserved 0xB0 BOLOS namespace first. Valid BOLOS commands can return 0x9000 without application dispatch. Correct the null result to cover only non-BOLOS application APDUs; the defect is the overbroad graveyard conclusion, not necessarily the SDK behavior.

Independent confirmations: nemotron-3-ultra: First reviewer's analysis is correct. The graveyard record claims 'ledger_device_sdk::io::Comm rejects any CLA != 0xE0 with ISO-7816 0x6E00 (ClaNotSupported)' but the SDK's io_new.rs:244-256 explicitly intercepts CLA=0xB0 (BOLOS namespace) BEFORE the expected_cla check at lines 251-256. io_new/bolos.rs:12-60 shows handle_bolos_apdu handles BOLOS_INS_GET_VERSION (0x01, defined at io_legacy.rs:760) and returns StatusWords::Ok (0x9000) with app metadata. APDU B0 01 00 00 00 succeeds with 0x9000, never reaching Instruction decoding. The graveyard's universal CLA-rejection conclusion is overbroad; it only applies to non-BOLOS application APDUs. | glm-5.3: Independently confirmed. App 197c36ef: Cargo.toml:8 enables io_new, Cargo.lock:511-514 pins ledger_device_sdk 1.35.1, src/main.rs:112 sets expected CLA 0xE0, :119 calls next_command, :121-124 fail-closed decode, :71-81 whitelist as stated. SDK 5087a65e is the 1.35.1 release commit (Cargo.toml 1.35.0->1.35.1; CHANGELOG [1.35.1] 2026-04-30). lib.rs:24-28 maps io to io_new under the feature. io_new.rs:244-249: next_command intercepts header.cla==0xB0 via handle_bolos_apdu and continues BEFORE the expected_cla check (io_new.rs:250-256; reviewer cited 258-264, minor drift). io_new/bolos.rs:15-60 answers BOLOS_INS_GET_VERSION (=0x01, io_legacy.rs:760) with app name/version/flags + StatusWords::Ok 0x9000; unknown BOLOS INS -> BadIns 0x6E01 (bolos.rs:91). So B0 01 00 00 00 returns 0x9000, never reaches TryFrom<ApduHeader> or the CLA filter: the record's claims 'any CLA != 0xE0 is rejected with 0x6E00' (GRV-015935.md L37, L47) and the title's 'strictly rejects unknown CLA' are false as universal statements. The record's INS/P1/P2 whitelist and dispatch claims are correct, as the reviewer concedes. Defect real (overbroad null-result conclusion), in scope (pinned IMP-famb-ledger APDU interfac

## Supporting evidence

Pinned ledger: Cargo.toml:7-8 (io_new), Cargo.lock:511-514 (SDK 1.35.1), src/main.rs:71-81,110-126. Matching SDK release commit 5087a65e0602b24b7b21414599ce41cd5a0e6595 (its ledger_device_sdk/Cargo.toml:2-3 says 1.35.1): ledger_device_sdk/src/io_new.rs:244-256 intercepts 0xB0 before expected_cla at :258-264; io_new/bolos.rs:12-16 handles GET_VERSION and :55 sends StatusWords::Ok; io_legacy.rs:760 defines GET_VERSION=0x01. Reproduce statically with APDU B0 01 00 00 00: next_command processes it internally, returns metadata plus 0x9000, and does not call TryFrom<ApduHeader>; expected_cla(0xE0) is never consulted.
