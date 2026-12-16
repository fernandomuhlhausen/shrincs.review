---
id: FND-065330
type: finding
title: Public low-level SLH-DSA signer in bdk-dev silently truncates 256-byte context length in release builds
summary: bdk_shrincs::internals::slh_dsa_sign is publicly reachable and uses only a debug_assert to guard context length. In release builds, a 256-byte context is truncated to length byte 0, causing a framing mismatch while signing proceeds, contradicting the spec's fail-closed…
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
  lines: 39-47
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L39-L47
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1592-1670
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1592-L1670
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1836-1840
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1836-L1840
- pin: PIN-R1-impl-appliedpqc
  path: src/stateless.rs
  lines: 240-300
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/stateless.rs#L240-L300
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 335-349
  permalink: https://github.com/SHRINCS/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L335-L349
links:
- type: about
  target: COD-bip-impl-slh-dsa
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-bip-impl-r1-value-types
- type: about
  target: COD-bip-impl-r1-utilities
- type: cites
  target: GRV-011427
finding_type: impl-bug
claim: The function `bdk_shrincs::internals::slh_dsa_sign` (publicly exported via `pub mod internals`) will, in release builds, accept a 256-byte context, encode its length as 0, and produce a signature without error, violating the specification that contexts >255 bytes must be rejected.
targets:
- COD-bip-impl-slh-dsa
- PIN-R1-bip-impl
- PIN-R1-impl-appliedpqc
- PIN-R1-net-node
- COD-bip-impl-r1-value-types
- COD-bip-impl-r1-utilities
claimed_severity: medium
severity_argument: This is a spec discrepancy and implementation flaw where a public API silently deviates from the required fail-closed behavior. It creates a measurable loss of security margin (incorrect framing) and could cause interoperability issues, fitting the 'medium' severity.
assumptions:
- The caller uses the `bdk_shrincs::internals::slh_dsa_sign` function directly.
- The code is compiled in release mode (debug_asserts stripped).
evidence: Code inspection shows `crates/shrincs/src/lib.rs:47-54` re-exports `stateless::*` via a public `internals` module. `stateless.rs:233-234` guards context length only with `debug_assert!(ctx.len() <= 255)` then casts to `u8`. In release, a 256-byte ctx becomes length 0, while the full context is hashed, producing a malformed signature.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011427 via promoted misalignment MIS-000553. Overturns GRV-011427, which falsely claimed all public entry points reject overlong contexts and that this low-level signer was externally unreachable.
task: TASK-909956
lease: LSE-046531
misalignment_origin:
  misalignment_id: MIS-000553
  graveyard_id: GRV-011427
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011427 incorrectly stated the low-level signer was unreachable and that all public APIs reject overlong contexts. The `internals` module makes it public, and its only guard is a debug assertion, leading to silent truncation in release builds.
---

## What the text says

In `impl/shrincs.py` (lines 39-47), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly stated the low-level signer was unreachable and that all public APIs reject overlong contexts. The `internals` module makes it public, and its only guard is a debug assertion.

## The issue

The function `bdk_shrincs::internals::slh_dsa_sign` (publicly exported via `pub mod internals`) will, in release builds, accept a 256-byte context, encode its length as 0, and produce a signature without error, violating the specification that contexts >255 bytes must be rejected.

## Does it matter

This is a spec discrepancy and implementation flaw where a public API silently deviates from the required fail-closed behavior. It creates a measurable loss of security margin (incorrect framing) and could cause interoperability issues, fitting the 'medium' severity.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011427`
- **Misalignment ID:** `MIS-000553`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-011427 incorrectly stated the low-level signer was unreachable and that all public APIs reject overlong contexts. The `internals` module makes it public, and its only guard is a debug assertion, leading to silent truncation in release builds.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record incorrectly says every pinned public entry point rejects overlong contexts and that bdk-dev's low-level signer is externally unreachable. bdk_shrincs::internals::slh_dsa_sign is public; without debug assertions it silently converts 256 to 0 and produces output instead of rejecting the input.

Independent confirmations: nemotron-3-ultra: Confirmed misalignment. PIN-R1-net-wallet crates/shrincs/src/lib.rs:47-54 publicly re-exports stateless::* via `pub mod internals`. stateless.rs:223-234 defines `pub fn slh_dsa_sign` with only `debug_assert!(ctx.len() <= 255)` (L233) then `ctx.len() as u8` (L234). In release builds the debug_assert is stripped; a 256-byte ctx becomes length 0 and signing continues. The graveyard record claims every public entry point rejects overlong ctx (returns error/false or panics), but this public low-level signer silently truncates modulo 256. Note: slh_dsa_verify (L249-258) correctly checks `ctx.len() > 255` at runtime, so only sign is affected. | glm-5.3: Confirmed at the pinned commits. The record's Python analysis is right: PIN-R1-bip-impl impl/shrincs.py:39-46 to_bytes asserts 0<=x<2**(8n), so slh_dsa_sign L1627 / slh_dsa_verify L1669 raise AssertionError (OverflowError under -O) for len(ctx)>255; shrincs_sign L1834-1835 returns Err(ContextTooLong). But the record's universal claim fails for PIN-R1-net-wallet (88a2202). crates/shrincs/src/lib.rs:49-54 declares #[doc(hidden)] pub mod internals { pub use crate::stateless::*; }, so stateless.rs:223 pub fn slh_dsa_sign is externally callable as bdk_shrincs::internals::slh_dsa_sign - the record's 'unreachable externally' (it cites only private 'mod stateless' at lib.rs:44) is false. Its only guard is debug_assert!(ctx.len() <= 255) at stateless.rs:233, compiled out in release (no [profile] override in the workspace Cargo.toml); line 234 does ctx.len() as u8, so a 256-byte ctx is framed with length byte 0 while the full ctx is hashed (line 237) and a signature is appended to out - silent mod-256 misframing with no error, panic or false, contradicting the record's claim that every public entry point fails closed. Stable wrappers do guard (lib.rs:568-570 Err; lib.rs:632-634 false), as th

## Supporting evidence

PIN-R1-net-wallet crates/shrincs/src/lib.rs:47-54 publicly re-exports crate::stateless::* under pub mod internals. crates/shrincs/src/stateless.rs:223-245 defines pub fn slh_dsa_sign; lines 233-234 use only debug_assert!(ctx.len() <= 255), then ctx.len() as u8. Call bdk_shrincs::internals::slh_dsa_sign with a 256-byte ctx, 16-byte node arrays for key material, Hasher::new(&node), message b"m", opt_rand None, and a Vec output. Debug builds panic; release builds encode the length byte as 0 and continue. By contrast lib.rs:568-570 guards only the stable sign_with_limit wrapper. PIN-R1-bip-impl impl/shrincs.py:39-46 and 1592-1627 supports the record's narrower Python conclusion.
