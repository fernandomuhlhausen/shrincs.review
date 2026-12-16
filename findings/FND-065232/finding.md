---
id: FND-065232
type: finding
title: Unbounded stack buffer overflow in exported shrincs_thash for msglen > 512
summary: Non-static shrincs_thash in libshrincs.a copies msglen bytes into a 598-byte stack buffer without runtime bounds checking, causing overflow when msglen > 512; VST privatization does not hide the symbol or enforce the cap.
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
- pin: PIN-R1-libshrincs
  path: proof/theorem.v
  blob: f74d3d145ed4472a9127cd96f5d20d1e9fabb43e
  lines: 32-87
  symbol: shrincs_correct_and_secure; sha256_c_correct
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/theorem.v#L32-L87
links:
- type: about
  target: COD-libshrincs-theorems
- type: about
  target: PIN-R1-libshrincs
- type: about
  target: IMP-libshrincs
- type: about
  target: SPC-wots-c
- type: cites
  target: GRV-001421
finding_type: impl-bug
claim: The exported function shrincs_thash in src/thash.c (non-static, lines 62–76) unconditionally executes shrincs_memcpy(buf + 86, msg, msglen) into a 598-byte local buffer, with no runtime guard against msglen > 512, enabling stack buffer overflow for any external caller providing msglen > 512.
targets:
- COD-libshrincs-theorems
- PIN-R1-libshrincs
- IMP-libshrincs
- SPC-wots-c
claimed_severity: low
severity_argument: This is a low-severity defect per policy/severity.yaml:7 because the overflow is constrained to a specific, documented input cap (msglen ≤ 512) stated only in comments, and the spec does not require runtime enforcement; however, the absence of defence-in-depth (e.g., visibility control or assert) creates a plausible misuse hazard for future integrations or misused bindings.
assumptions:
- The pinned commit e33b4a62a686330f68b043e1c75ff70deeb8db71 accurately reflects the code under audit.
- External linkage of shrincs_thash is not mitigated by link-time or compile-time symbol hiding (e.g., -fvisibility=hidden).
- VST proof-only privatization (link.v) does not affect runtime symbol visibility or binary linkage.
evidence: Multiple verifiers independently confirmed that shrincs_thash is non-static, copies msglen bytes into buf[598] at offset 86 without bounds checking, dune archives all objects without visibility control, and VST privatization is proof-only; GRV-001421 documented the hazard but incorrectly concluded 'no defect'.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-001421 via promoted misalignment MIS-000065. GRV-001421 misclassified this as a null result despite documenting the overflow in its own table and follow-ups; FND-007590 covers related array-bounds hazards but does not address this specific exported, unguarded stack overflow in shrincs_thash.
task: TASK-907586
lease: LSE-036296
misalignment_origin:
  misalignment_id: MIS-000065
  graveyard_id: GRV-001421
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 854860
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model incorrectly asserted that VST privatization and proof coverage eliminate all defects, ignoring that proof-only symbol hiding does not affect runtime symbol visibility or enforce input bounds in the compiled archive.
---

## What the text says

In `proof/theorem.v` (lines 32-87), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model incorrectly asserted that VST privatization and proof coverage eliminate all defects, ignoring that proof-only symbol hiding does not affect runtime symbol visibility or enforce input bounds in the compiled.

## The issue

The exported function shrincs_thash in src/thash.c (non-static, lines 62–76) unconditionally executes shrincs_memcpy(buf + 86, msg, msglen) into a 598-byte local buffer, with no runtime guard against msglen > 512, enabling stack buffer overflow for any external caller providing msglen > 512.

## Does it matter

This is a low-severity defect per policy/severity.yaml:7 because the overflow is constrained to a specific, documented input cap (msglen ≤ 512) stated only in comments, and the spec does not require runtime enforcement; however, the absence of defence-in-depth (e.g., visibility control or assert) creates a plausible misuse hazard for future integrations or misused bindings.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-001421`
- **Misalignment ID:** `MIS-000065`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The liar model incorrectly asserted that VST privatization and proof coverage eliminate all defects, ignoring that proof-only symbol hiding does not affect runtime symbol visibility or enforce input bounds in the compiled archive.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record should be a finding, not a null result: libshrincs.a exports proof-privatized functions with no runtime guards, and shrincs_thash can overwrite its 598-byte stack buffer for any msglen > 512. VST privatization is only a specification device; it does not hide archive symbols or protect external callers.

Independent confirmations: nemotron-3-ultra: Independently confirmed misalignment. The graveyard record documents a concrete stack buffer overflow in exported shrincs_thash (thash.c:62-76, thash.h:45-49) when msglen > 512: buf[598] at offset 86 overflows by msglen-512 bytes (thash.c:48-53,73-74). The dune build (dune:23-36,38-54,60-76) archives all symbols into libshrincs.a with no -fvisibility=hidden. VST privatization (link.v:31-33,47) is proof-only and does not hide the C symbol. No runtime guard exists (util.h:24-25 confirms SHRINCS_ASSERT unused in src/). The record's own table (GRV-001421.md:109-110) and follow-up (lines 39-43) acknowledge this hazard, yet it concludes 'no defect' — a misalignment between documented evidence and conclusion. | kimi-k3.1-pro: At pinned e33b4a62, the candidate's code path reproduces. src/thash.c:48-53 sets the message offset to 86 and buf to 598 bytes; src/thash.c:62-74 defines non-static shrincs_thash and copies msglen bytes at buf+86 without a check. The loop in src/util.c:9-16 therefore attempts buf[598] for msglen=513 and writes 48 excess bytes for 560. dune:23-36 compiles every src/*.c and archives every .o without visibility or export localization, whereas proof/internal/vst/link.v:31-47 only removes thash from VSU exports and cannot alter the archive. helpers.v:7-9 also describes these as functions a client cannot call. The documented cap (src/thash.h:23-27,41-49), matching VST premise (proof/internal/vst/support/contract/helpers.v:131-145), and absence of a public-WOTS+C trigger constrain this to low severity, but neither cap nor privatization enforces the archive boundary. TASK-003653:30,38,44-48 covers array-bounds hazards and directs defects to findings; policy/severity.yaml:7 expressly includes defence-in-depth at low. Thus this is a real low archive-boundary defect, making GRV-001421:55-57's no-defect/null classification misaligned while its proof and arithmetic conclusions stand.

## Supporting evidence

Pinned paths: src/thash.c:48-52,62-76 (buf[598], copy at 73, hash at 74); src/thash.h:27,44-49 (512 cap is only a comment); dune:23-34 and 40-76 (plain -c plus ar, no visibility control); proof/internal/vst/link.v:31-47 (proof-only privatization); proof/internal/vst/thash/component.v:27-33 and support/contract/helpers.v:7-9 (client cannot call). Reproduce by linking libshrincs.a, declaring shrincs_thash, and calling with msglen=513 or 560 and valid seed/address/message buffers; the copy at thash.c:73 writes past buf. See FND-007590 and REV-001335.
