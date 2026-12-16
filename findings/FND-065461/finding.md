---
id: FND-065461
type: finding
title: Yuvadm/shrincs Signature struct inlines 5,777-byte array and returns by value, causing stack-copy path on…
summary: The yuvadm/shrincs implementation returns Result<Signature,Error> by value, where Signature contains an inline [u8;5777] plus usize; on thumbv7em this creates a 5,784-byte stack copy path omitted in GRV-006908, which incorrectly assumed all implementations use Vec<u8>.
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
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 265-340
  symbol: Shrincs::sign; Shrincs::sign_with_limit
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L265-L340
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 62-88
  symbol: Error; impl std::error::Error for Error
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L62-L88
- pin: PIN-R1-impl-appliedpqc
  path: src/stateless.rs
  lines: 261-282
  symbol: slh_dsa_sign_internal
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/stateless.rs#L261-L282
- pin: PIN-R1-impl-appliedpqc
  path: src/fxmss.rs
  lines: 86-114
  symbol: fxmss_sign
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/fxmss.rs#L86-L114
- pin: PIN-R1-impl-flockroot
  path: src/shrincs.rs
  lines: 85-89
  symbol: StatefulSignature
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/shrincs.rs#L85-L89
- pin: PIN-R1-impl-flockroot
  path: src/signer.rs
  lines: 84-145
  symbol: CachedStatefulSigner::sign
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/signer.rs#L84-L145
- pin: PIN-R1-impl-flockroot
  path: src/signer.rs
  lines: 345-358
  symbol: grind
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/signer.rs#L345-L358
- pin: PIN-R1-impl-flockroot
  path: Cargo.toml
  lines: 8-22
  symbol: dependencies
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/Cargo.toml#L8-L22
links:
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-flockroot
- type: about
  target: COD-apqc-sign
- type: about
  target: COD-flockroot-signer
- type: cites
  target: GRV-006908
finding_type: impl-bug
claim: In yuvadm/shrincs src/sign.rs at PIN-R1-impl-yuvadm (fa5eb85a), the Signature struct inlines a 5,777-byte array and a usize field, and both sign functions return Result<Signature,Error> by value; without NRVO, this allocates at least one 5,784-byte stack buffer per call on thumbv7em.
targets:
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-flockroot
- COD-apqc-sign
- COD-flockroot-signer
claimed_severity: medium
severity_argument: The spec permits no_std bare-metal use (e.g., embedded Bitcoin signers), and the implementation returns a large by-value struct that can exceed the typical 8 KiB stack frame budget on thumbv7em, risking stack overflow in constrained deployments. This is a core security property (availability under constrained resources) failure under realistic deployment conditions.
assumptions:
- The compiler does not apply NRVO or equivalent optimization to eliminate the stack copy.
- The target platform has a limited stack (e.g., embedded device) where 5.8 KiB per call is significant.
- The task explicitly named yuvadm/shrincs as the subject, and the implementation matches that target.
evidence: Multiple verifiers independently confirmed that yuvadm/shrincs src/sign.rs defines Signature with inline [u8;5777] + usize, returns Result<Signature,Error> by value, and allocates a local [0u8;5777] buffer before returning; measured size on thumbv7em is 5,784 bytes, matching GRV-006652 and FND-028010 frame estimates.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-006908 via promoted misalignment MIS-000162. GRV-006908 incorrectly concluded no such Signature exists, inspecting only AppliedPQC and flockroot (which use Vec<u8>) and omitting yuvadm/shrincs, which was explicitly named in TASK-026253. FND-028010 corroborates the stack-frame concern but does not cover the specific yuvadm by-value struct return defect.
task: TASK-908538
lease: LSE-038506
misalignment_origin:
  misalignment_id: MIS-000162
  graveyard_id: GRV-006908
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 52743971
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'The model falsely claimed ''No type named Signature with 5,784 inline bytes exists in either crate'' while the task explicitly targeted yuvadm/shrincs, which was omitted entirely from the audit scope despite being pinned and #![no_std].'
---

## What the text says

In `src/lib.rs` (lines 265-340), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model falsely claimed 'No type named Signature with 5,784 inline bytes exists in either crate' while the task explicitly targeted yuvadm/shrincs, which was omitted entirely from the audit scope despite being.

## The issue

In yuvadm/shrincs src/sign.rs at the prior analysis (fa5eb85a), the Signature struct inlines a 5,777-byte array and a usize field, and both sign functions return Result<Signature,Error> by value; without NRVO, this allocates at least one 5,784-byte stack buffer per call on thumbv7em.

## Does it matter

The spec permits no_std bare-metal use (e.g., embedded Bitcoin signers), and the implementation returns a large by-value struct that can exceed the typical 8 KiB stack frame budget on thumbv7em, risking stack overflow in constrained deployments. This is a core security property (availability under constrained resources) failure under realistic deployment conditions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006908`
- **Misalignment ID:** `MIS-000162`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The model falsely claimed 'No type named Signature with 5,784 inline bytes exists in either crate' while the task explicitly targeted yuvadm/shrincs, which was omitted entirely from the audit scope despite being pinned and #![no_std].
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The GRV answers a different question by inspecting only AppliedPQC and flockroot. At PIN-R1-impl-yuvadm, Signature really does inline a 5,777-byte array plus usize and both sign functions return it by value; on thumbv7em its measured size is 5,784 bytes. Without NRVO, the delegation and local buffer provide the stack-copy path the task asked about. FND-028010 separately corroborates the availability concern with measured frame reservations exceeding 8 KiB, though the exact two/three-copy count still depends on compiler lowering.

Independent confirmations: nemotron-3-ultra: TASK-026253:42 explicitly names yuvadm/shrincs src/sign.rs as the subject. At PIN-R1-impl-yuvadm/src/sign.rs:21-24, Signature inlines [u8; STATELESS_SIGNATURE_SIZE] (5,777 bytes per params.rs:69) plus usize len (4 bytes on 32-bit ARM). GRV-006652:74-76 independently measured Signature as 5,784 bytes on thumbv7em (3-byte padding). Both sign functions (sign.rs:131-146, 172-219) return Result<Signature, Error> by value. A local [0u8; 5777] buffer is allocated on stack at sign.rs:190 and copied into the returned Signature at lines 197-200 and 218. Without NRVO, this creates the stack-copy path the task asked about. GRV-006908 only checked AppliedPQC and flockroot (which use Vec<u8>), omitting the yuvadm implementation the task explicitly named. The first reviewer's misalignment verdict is correct. | glm-5.3: Verified independently. TASK-026253:42 asks about yuvadm/shrincs src/sign.rs by name (inline 5,777-byte array + usize, sign -> sign_with_max_balanced_depth, Result<Signature,Error> by value on thumbv7em/riscv32); the GRV inspected only the front-matter pins (appliedpqc, flockroot) and declared the premise nonexistent. At PIN-R1-impl-yuvadm (fa5eb85) the premise is real: Signature { bytes: [u8; STATELESS_SIGNATURE_SIZE], len: usize } (src/sign.rs:20-24); STATELESS_SIGNATURE_SIZE = 1+N+FORS(2240)+HYPERTREE(3520) = 5777 (src/params.rs:49-69); sign delegates by value (src/sign.rs:131-146); callee allocates [0u8; 5777] at src/sign.rs:190 and returns Ok(Signature{bytes,len}) at 197-200 (stateless) and 218 (stateful). On thumbv7em, 5777+4 padded to align 4 = 5784, matching GRV-006652:74-78's measured 5,784. The task's no_std/thumbv7em framing only fits yuvadm (#![no_std], Cargo.toml no-std::no-alloc); the GRV itself noted its two crates need std, an internal contradiction it failed to chase. FND

## Supporting evidence

See /work/out/evidence/GRV-006908.md. Pinned yuvadm/shrincs fa5eb85a: src/sign.rs:15-24,131-146,172-219 and src/params.rs:49-69. Any valid key with state_ctr=None reaches sign.rs:192-200; a stateful counter reaches :203-218. GRV-006652:72-78 supplies the thumbv7em 5,784-byte layout observation; FND-028010:47-54,94-109 supplies the concrete 8,480-byte minimum frame sum on an ordinary stateless call.
