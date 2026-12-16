---
id: FND-065447
type: finding
title: C grinder omits counter 2^32-1 and lacks exhaustion failure path
summary: The C implementation of wots_grind loops only up to UINT32_MAX-1, skipping the final counter value, and returns success (0) without initializing msg_out on exhaustion—violating spec and diverging from C++/Rust.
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
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/5-functions-and-addresses.tex
  lines: 170-190
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/5-functions-and-addresses.tex#L170-L190
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/9-pors.tex
  lines: 192-201
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/9-pors.tex#L192-L201
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/4-params.tex
  lines: 16-29
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/4-params.tex#L16-L29
- pin: PIN-R1-famB-c
  path: src/pors_fp.c
  lines: 202-206
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/pors_fp.c#L202-L206
- pin: PIN-R1-famB-cpp
  path: src/pors_fp.cpp
  lines: 210-214
  permalink: https://github.com/BlockstreamResearch/shrincs-cpp/blob/7643d9530c568f8671b21b9502e51bd9722b2e8d/src/pors_fp.cpp#L210-L214
- pin: PIN-R1-famB-rs
  path: src/pors_fp.rs
  lines: 382-386
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/pors_fp.rs#L382-L386
links:
- type: about
  target: PIN-R1-famB-spec
- type: about
  target: PIN-R1-famB-c
- type: about
  target: PIN-R1-famB-cpp
- type: about
  target: PIN-R1-famB-rs
- type: about
  target: IMP-famb-c
- type: about
  target: IMP-famb-cpp
- type: about
  target: IMP-famb-rs
- type: about
  target: SPC-famb-spec-params
- type: cites
  target: GRV-002291
finding_type: impl-bug
claim: The C implementation of wots_grind in src/wots_c.c:112 uses `ctr < UINT32_MAX`, excluding counter 2^32-1, and on exhaustion returns 0 without writing msg_out, causing wots_sign to hash uninitialized bytes and succeed incorrectly.
targets:
- PIN-R1-famB-spec
- PIN-R1-famB-c
- PIN-R1-famB-cpp
- PIN-R1-famB-rs
- IMP-famb-c
- IMP-famb-cpp
- IMP-famb-rs
- SPC-famb-spec-params
claimed_severity: medium
severity_argument: The spec requires searching 0..2^32-1 inclusive and aborting on exhaustion (shrincs_spec/content/6-wots+c.tex:168-176). The C implementation fails to meet this requirement, creating a conformance defect where a valid counter at 2^32-1 would succeed in C++/Rust but fail in C, and exhaustion yields indeterminate output. Though rare (≈2^-996 for L), the spec violation and potential for non-deterministic signatures constitute a measurable loss of security margin and implementation correctness.
assumptions:
- The spec at PIN-R1-famB-spec (85e77944) is the authoritative reference for correct behavior.
- The C implementation at PIN-R1-famB-c (345b0a64) is representative of the current R1 codebase.
- No external mitigation (e.g., input constraints or environment) prevents exhaustion or the use of counter 2^32-1.
evidence: Multiple verifiers independently confirmed that C loops `ctr < UINT32_MAX`, skips 2^32-1, returns 0 on exhaustion without writing msg_out, and wots_sign proceeds with uninitialized msg[]; C++ and Rust correctly include 2^32-1 and fail closed. This matches FND-016012 and FND-005765 but was misdismissed in GRV-002291.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-002291 via promoted misalignment MIS-000005. GRV-002291 falsely concluded no new difference, dismissing the loop bound and return behavior as 'not reachable in practice'. FND-016012 and FND-005765 independently report the same C implementation defect, but MIS-000005 is the first to explicitly identify the missing counter 2^32-1 and the uninitialized msg_out path as a conformance failure.
task: TASK-906786
lease: LSE-034476
misalignment_origin:
  misalignment_id: MIS-000005
  graveyard_id: GRV-002291
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 561911
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model observed the loop bound and return value but incorrectly dismissed them as irrelevant, failing to recognize that skipping 2^32-1 and returning success without msg_out initialization violates the spec and creates a concrete implementation divergence.
---

## What the text says

In `shrincs_spec/content/5-functions-and-addresses.tex` (lines 170-190), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model observed the loop bound and return value but incorrectly dismissed them as irrelevant, failing to recognize that skipping 2^32-1 and returning success without msg_out initialization violates the spec and.

## The issue

The C implementation of wots_grind in src/wots_c.c:112 uses `ctr < UINT32_MAX`, excluding counter 2^32-1, and on exhaustion returns 0 without writing msg_out, causing wots_sign to hash uninitialized bytes and succeed incorrectly.

## Does it matter

The spec requires searching 0..2^32-1 inclusive and aborting on exhaustion (shrincs_spec/content/6-wots+c.tex:168-176). The C implementation fails to meet this requirement, creating a conformance defect where a valid counter at 2^32-1 would succeed in C++/Rust but fail in C, and exhaustion yields indeterminate output. Though rare (≈2^-996 for L), the spec violation and potential for non-deterministic signatures.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002291`
- **Misalignment ID:** `MIS-000005`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** The liar model observed the loop bound and return value but incorrectly dismissed them as irrelevant, failing to recognize that skipping 2^32-1 and returning success without msg_out initialization violates the spec and creates a concrete implementation divergence.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null result should have reported the C grinder defect rather than treating it as no difference. The C signer neither implements the specified counter range nor fails closed on exhaustion: it can return success with counter 0 and a digit array unrelated to that counter, while C++ and Rust implement the specified range and error. The record noticed the loop and return value but dismissed them instead of reporting the defect.

Independent confirmations: nemotron-3-ultra: Independently confirmed the misalignment. Spec PIN-R1-famB-spec/shrincs_spec/content/6-wots+c.tex:168-176 requires counter range 0..2^32-1 inclusive and abort on exhaustion. C implementation PIN-R1-famB-c/src/wots_c.c:112 loops `ctr < UINT32_MAX` (excludes 2^32-1), and at :132 returns 0 without writing msg_out. C++ PIN-R1-famB-cpp/src/wots_c.cpp:127 includes 2^32-1 and throws on exhaustion. Rust PIN-R1-famB-rs/src/wots_c.rs:163 (native) and :220 (WASM) include 2^32-1 and return GrindFailed. The C signer can return success with counter 0 and uninitialized msg[] (wots_c.c:208,237), while C++/Rust implement the specified range and fail closed. The graveyard record noticed the loop bound and return value (table row 100) but dismissed them as 'not reachable in practice' instead of reporting the conformance defect. This is a real, in-scope difference that changes the record's conclusion. | kimi-k3.1-pro: The defect is real at the pinned commits. PIN-R1-famB-spec (85e77944) shrincs_spec/content/6-wots+c.tex:168-176 searches 0..2^32-1 inclusive and aborts on exhaustion. PIN-R1-famB-c (345b0a64) src/wots_c.c:112 instead stops after 0xFFFFFFFE; :125-132 writes msg_out only on success, then returns a valid-looking 0. wots_sign declares indeterminate msg at :207, passes it at :208, and reads every msg[i] at :237; src/shrincs.c:108-112 then advances state->q and returns 1. C++ src/wots_c.cpp:124-129,163-167 tests UINT32_MAX and throws if all counters fail; Rust src/wots_c.rs:162-197 tests u32::MAX and returns GrindFailed. Thus a sole-valid-last-counter input diverges, and exhaustion has no closed failure path in C. Clean-room computation reproduced exhaustion estimates of 2^-996.45 (L) and 2^-8289325.38 (B/B32); rarity limits severity, not existence. TASK-003871.md:32,40 requires a defect to become a finding, so GRV-002291.md:26,100,105-108 cannot dismiss this as a no-new-difference null result. FND-016

## Supporting evidence

Pinned sources: PIN-R1-famB-spec shrincs_spec/content/6-wots+c.tex:168-176; PIN-R1-famB-c src/wots_c.c:112-132 and :207-241, src/shrincs.c:82-113; PIN-R1-famB-cpp src/wots_c.cpp:124-167; PIN-R1-famB-rs src/wots_c.rs:163-197. Step sequence: for any grind input with no valid counter in 0..2^32-2 (C default SHRINCS_L, include/constants.h:8-10; also B/B32), C exits at line 112, returns 0 at 132 without writing msg_out, wots_sign uses uninitialized msg[i] at 237, and shrincs_sign_stateful sets state->q and returns 1 at 111-112. If only counter 2^32-1 is valid, C fails while C++/Rust succeed. Full exhaustion is rare (own count about 2^-996 for L and 2^-8289325 for B/B32), which affects severity, not the existence of the defect. FND-016012 and FND-005765 confirm the same source behavior.
