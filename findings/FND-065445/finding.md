---
id: FND-065445
type: finding
title: Depth-zero SHRINCS keys cannot sign; sign_with_limit rejects them before stateless fallback
summary: The library accepts depth-zero keys (structure bytes [0,0] or [1,0]) but sign_with_limit rejects them with InvalidFxmssStructure before reaching the stateless fallback path, preventing any signature production.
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
  path: crates/shrincs/src/lib.rs
  blob: 1a254b48903249262a0626039f0dc5ef31979941
  lines: 224-263
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/crates/shrincs/src/lib.rs#L224-L263
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/shrincs/state.rs
  blob: 783e56d97bda13495722319a70db2b6bd71c3b44
  lines: 64-69
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/shrincs/state.rs#L64-L69
- pin: PIN-EXT-ext-bdk-hashcover
  path: src/shrincs/signer.rs
  blob: ddd13dd77816c4d6c32c3c3f2e3673d2ff87fc94
  lines: 125-160
  permalink: https://github.com/SatoshiPortal/bdk-hashcover/blob/30a15c6995f0318682f0fbda78baf60ad2d5305c/src/shrincs/signer.rs#L125-L160
links:
- type: about
  target: COD-bdk-hashcover-wallet-integration
- type: about
  target: PIN-EXT-ext-bdk-hashcover
- type: about
  target: COD-bdk-hashcover-p2mr-sign
- type: cites
  target: GRV-033464
finding_type: impl-bug
claim: For a depth-zero SHRINCS key (structure bytes [0,0] or [1,0]), next_signature_sizes predicts 5777 bytes, but sign_with_limit returns InvalidFxmssStructure at lib.rs:582-585 before the stateless branch, so no signature is produced.
targets:
- COD-bdk-hashcover-wallet-integration
- PIN-EXT-ext-bdk-hashcover
- COD-bdk-hashcover-p2mr-sign
claimed_severity: high
severity_argument: The spec permits depth-zero trees, but the implementation rejects them entirely, breaking the signer's core function. This is a spec-implementation discrepancy that prevents valid keys from signing.
assumptions:
- The pinned code at commit 30a15c6995f0318682f0fbda78baf60ad2d5305c is correct.
- Depth-zero trees are valid per the SHRINCS specification.
evidence: Structure::from_bytes accepts depth-zero keys; leaf_position returns None; signature_size returns 5777; sign_with_limit checks structure.depth == 0 and returns InvalidFxmssStructure before the stateless dispatch.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-033464 via promoted misalignment MIS-000978. Overturns GRV-033464 which claimed depth-zero trees would fall back to stateless signing.
task: TASK-911195
lease: LSE-059029
misalignment_origin:
  misalignment_id: MIS-000978
  graveyard_id: GRV-033464
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 23396902
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-033464 falsely claimed depth-zero trees would follow the same stateless fallback as exhausted counters, but sign_with_limit rejects depth-zero keys before that branch.
---

## What the text says

In `crates/shrincs/src/lib.rs` (lines 224-263), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed depth-zero trees would follow the same stateless fallback as exhausted counters, but sign_with_limit rejects depth-zero keys before that branch.

## The issue

For a depth-zero SHRINCS key (structure bytes [0,0] or [1,0]), next_signature_sizes predicts 5777 bytes, but sign_with_limit returns InvalidFxmssStructure at lib.rs:582-585 before the stateless branch, so no signature is produced.

## Does it matter

The spec permits depth-zero trees, but the implementation rejects them entirely, breaking the signer's core function. This is a spec-implementation discrepancy that prevents valid keys from signing.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-033464`
- **Misalignment ID:** `MIS-000978`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-033464 falsely claimed depth-zero trees would follow the same stateless fallback as exhausted counters, but sign_with_limit rejects depth-zero keys before that branch.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV's fallback conclusion holds for valid positive-depth keys after counter exhaustion, but its explicit depth-zero case is false. Prediction returns 5777 while the signing call fails before producing either a stateful or stateless signature; with registered state it can also persist Exhausted first.

Independent confirmations: nemotron-3-ultra: Confirmed: Structure::signature_size returns 5777 for depth-zero (leaf_position returns None at lib.rs:229-231), and next_signature_sizes predicts 5777 (signer.rs:132-149). But sign_with_limit rejects structure.depth == 0 at lib.rs:582-585 before the stateless branch at 588-603. sign_message (signer.rs:168-199) calls reserve (which marks Exhausted for depth-zero at state.rs:197-210) then sign_with_limit, which errors with InvalidFxmssStructure. No signature or P2mrSigned.size is produced. The GRV's explicit depth-zero claim is false. | glm-5.3: Verified at 30a15c6 (all cited blobs match PIN-EXT-ext-bdk-hashcover). Every step reproduces: (1) SecretKey::from_bytes (crates/shrincs/src/lib.rs:440-443) validates only via Structure::from_bytes (lib.rs:169-175), which accepts [0,0] and [1,0] (balanced(0), 0<=BXMSS_MAX_DEPTH), so an imported depth-zero key parses. (2) leaf_position returns None at depth 0 (lib.rs:228-231) and signature_size returns 5777 (lib.rs:253-262, assert :88), so next_signature_sizes (src/shrincs/signer.rs:132-150) predicts 5777. (3) sign_with_limit rejects structure.depth==0 with InvalidFxmssStructure at lib.rs:582-585, BEFORE the stateless dispatch at lib.rs:588-603, and it is the only sign entry point; sign_message (signer.rs:168-199) therefore errors, and sign_matching_keys propagates it at src/p2mr/mod.rs:307 before pushing any P2mrSigned (mod.rs:311-317): no signature, no size. (4) With registered state, reserve marks the key Exhausted first (src/shrincs/state.rs:205-207, 401-404). GRV-033532:211-218 records the same ordering. The record's summary, reusable_parts and body explicitly include depth-zero trees in 'the signer predicts with the same test signing uses' and 'prediction and witness agree'; th

## Supporting evidence

At SatoshiPortal/bdk-hashcover 30a15c6995f0318682f0fbda78baf60ad2d5305c: import an 82-byte SecretKey with structure bytes 00 00 (accepted by crates/shrincs/src/lib.rs:435-443 and Structure::from_bytes at 168-175). Call next_signature_sizes(1): signer.rs:132-149 obtains no usable counter and lib.rs:227-261 yields 5777. Then call sign_message: signer.rs:173-197 reaches sign_with_limit with counter=None (or reserve first marks registered state Exhausted), and lib.rs:582-585 returns InvalidFxmssStructure before the stateless branch at 588-603. Therefore no 5777-byte signature or P2mrSigned entry results.
