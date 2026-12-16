---
id: FND-065334
type: finding
title: AppliedPQC WOTS-TW wrapper panics on short input while WOTS+C returns None
summary: The WOTS-TW public wrapper unwraps a None return from the generic helper, causing a panic for inputs <560 bytes, whereas WOTS+C propagates None; the graveyard record falsely claimed both return None for short input.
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
  lines: 961-997
  symbol: 'R1 wots_c_pubkey_from_sig: slices, no length statement'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L961-L997
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 174-176
  symbol: 'node WOTS-TW: exact size assertion'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L174-L176
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 295-297
  symbol: 'node WOTS+C: exact size assertion'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L295-L297
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/wots.rs
  blob: 3b0d213eefd015cb38d0e433f6d4969aacf0a25b
  lines: 95-108
  symbol: 'bdk-dev WOTS-TW: debug assertion, slices'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/wots.rs#L95-L108
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/wots.rs
  blob: 3b0d213eefd015cb38d0e433f6d4969aacf0a25b
  lines: 221-234
  symbol: 'bdk-dev WOTS+C: debug assertion, slices'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/wots.rs#L221-L234
- pin: PIN-R1-impl-appliedpqc
  path: src/wots.rs
  lines: 137-146
  symbol: 'shrincs-rs: None when short, split at the prefix'
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/wots.rs#L137-L146
- pin: PIN-R1-impl-mpc
  path: shrincs/src/wots_c.rs
  lines: 85-88
  symbol: 'SHRINCS-MPC: None unless exactly 514 bytes'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/wots_c.rs#L85-L88
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-014453
finding_type: impl-bug
claim: In AppliedPQC/shrincs-rs at PIN-R1-impl-appliedpqc, wots_tw_pubkey_from_sig panics on short input (<560 bytes) due to .expect() on None, while wots_c_pubkey_from_sig returns None; GRV-014453 incorrectly stated both return None.
targets:
- PIN-R1-bip-impl
- PIN-R1-net-node
- PIN-R1-net-wallet
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-mpc
claimed_severity: medium
severity_argument: This is a medium-severity defect because it introduces inconsistent error behavior between two public functions in the same crate, creating a misuse hazard where callers relying on None-handling for WOTS+C would panic on WOTS-TW short inputs. The spec does not explicitly forbid panics, but the inconsistency violates the principle of uniform error semantics for equivalent functions and could lead to unexpected crashes in wallet or node code that calls these directly without pre-validation.
assumptions:
- Callers may invoke wots_tw_pubkey_from_sig directly with unvalidated input length
- The .expect() in wots_tw_pubkey_from_sig is intentional but undocumented and inconsistent with wots_c_pubkey_from_sig
evidence: Static analysis of src/wots.rs shows generic pubkey_from_sig returns None for short input; WOTS+C wrapper propagates Option (returns None), WOTS-TW wrapper uses .expect() (panics). Four swarm verifiers independently confirmed this discrepancy. FND-003948 independently documents the same panic behavior.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-014453 via promoted misalignment MIS-000634. Distinct from prior target record FND-000205. GRV-014453 made a blanket claim that 'shrincs-rs returns None when the input is shorter' for both WOTS variants, which is false for WOTS-TW. No existing FND covers this specific inconsistency between the two WOTS public wrappers.
task: TASK-910069
lease: LSE-047816
misalignment_origin:
  misalignment_id: MIS-000634
  graveyard_id: GRV-014453
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 300223672
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly generalized the behavior of the generic helper to both public wrappers, ignoring that wots_tw_pubkey_from_sig explicitly unwraps the Option with .expect(), causing a panic instead of returning None.
---

## What the text says

In `impl/shrincs.py` (lines 961-997), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly generalized the behavior of the generic helper to both public wrappers, ignoring that wots_tw_pubkey_from_sig explicitly unwraps the Option with .expect(), causing a panic instead of returning None.

## The issue

In AppliedPQC/shrincs-rs at the prior analysis, wots_tw_pubkey_from_sig panics on short input (<560 bytes) due to .expect() on None, while wots_c_pubkey_from_sig returns None; the prior analysis incorrectly stated both return None.

## Does it matter

This is a medium-severity defect because it introduces inconsistent error behavior between two public functions in the same crate, creating a misuse hazard where callers relying on None-handling for WOTS+C would panic on WOTS-TW short inputs. The spec does not explicitly forbid panics, but the inconsistency violates the principle of uniform error semantics for equivalent.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014453`
- **Misalignment ID:** `MIS-000634`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** The original model incorrectly generalized the behavior of the generic helper to both public wrappers, ignoring that wots_tw_pubkey_from_sig explicitly unwraps the Option with .expect(), causing a panic instead of returning None.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the per-function behavior: AppliedPQC wots_c_pubkey_from_sig returns None below 514 bytes, but wots_tw_pubkey_from_sig panics below 560 bytes because its wrapper unwraps the generic helper's None. Both ignore trailing bytes. The record's blanket 'shrincs-rs returns None when the input is shorter' is false for one of the two functions under review; top-level verifiers remain guarded.

Independent confirmations: nemotron-3-ultra: Confirmed: AppliedPQC's wots.rs generic pubkey_from_sig (L137-159) returns None for short input. wots_c_pubkey_from_sig (L349-355) preserves this Option → returns None. But wots_tw_pubkey_from_sig (L229-236) unwraps with .expect("WOTS-TW encoding cannot fail") → panics on sig.len() < 560. The graveyard record (L38-39, table L104) states 'shrincs-rs returns None when the input is shorter' as a blanket claim for both functions; this is false for WOTS-TW. First reviewer's misalignment verdict is correct. | kimi-k3.1-pro: At AppliedPQC/shrincs-rs e4b37e8c7536ae54f616f55d7e5f73970ad18918, src/wots.rs:137-145 returns None before slicing when sig.len() < PREFIX + chains_size. WotsTw has PREFIX=0 (src/wots.rs:179-185) and 35*16=560 bytes (src/params.rs:38-46). Its public wrapper calls .expect on that Option (src/wots.rs:229-235), so every 0..559-byte input panics in debug and release, not None as GRV-014453.md:38-39,99-106 states. WOTS+C instead has PREFIX=2 and 32*16=512 chain bytes (src/wots.rs:280-287; src/params.rs:8-13), and src/wots.rs:349-355 propagates Option, hence None below 514. The fixed-count loop at src/wots.rs:150-155 ignores trailing bytes in both variants. Public reachability is explicit at src/lib.rs:44-49. Full-verifier guards remain intact (src/stateless.rs:303-315; src/fxmss.rs:124-132), but TASK-029148.md:44-48 expressly concerns direct public-helper calls and Rust short-input panics, so the correction materially changes the record's per-function direct-call answer and its no-defect classification for this helper. A clean-room boundary check reproduced 560/514 and the short/long outcomes without running upstream code.

## Supporting evidence

PIN-R1-impl-appliedpqc src/wots.rs: generic check at L137-146 returns None; WOTS-TW wrapper at L229-236 calls pubkey_from_sig::<S,WotsTw>(...).expect(...) at L235; WOTS+C wrapper at L349-355 returns the Option unchanged. Reproduce statically by calling wots_tw_pubkey_from_sig with any sig.len()<560 (e.g. empty): L143 returns None and L235 panics. FND-003948 independently documents the same wrapper behavior.
