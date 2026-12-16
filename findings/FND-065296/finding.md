---
id: FND-065296
type: finding
title: Wallet crate's public internals expose fxmss_node without R1's root-index assertion
summary: The pinned wallet crate publicly re-exports fxmss::* via a hidden module, allowing dependent crates to call fxmss_node with inputs (height 255, index 1) that R1's reference asserts against, returning an off-tree value.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2346-2381
  symbol: fxmss_node
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2346-L2381
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '3063'
  symbol: shrincs_keygen (sf_root)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3063
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1206-1258
  symbol: fxmss_node
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1206-L1258
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1308-1314
  symbol: fxmss_sign (sibling loop)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1308-L1314
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: '1726'
  symbol: shrincs_keygen (sf_root)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1726
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/fxmss.rs
  blob: 70de6a3649260fe929f92c6db19471be0de6dc6c
  lines: 17-56
  symbol: fxmss_node (no range check)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/fxmss.rs#L17-L56
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/fxmss.rs
  blob: 70de6a3649260fe929f92c6db19471be0de6dc6c
  lines: 86-96
  symbol: fxmss_sign (sibling loop)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/fxmss.rs#L86-L96
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: '318'
  symbol: fxmss_pubkey_from_sig (the only FXMSS tree code)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L318
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-bip-impl-r1-fxmss-node
- type: about
  target: CON-merkle-tree
- type: about
  target: SPC-fxmss
- type: cites
  target: GRV-003867
finding_type: discrepancy
claim: The pinned implementation PIN-R1-net-wallet (shrincsnet/bdk-dev) exposes a public function `internals::fxmss_node` that lacks the R1 assertion `node_index < 2**(255 - node_height)`, allowing a dependent crate to call it with parameters (height=255, index=1) and receive a WOTS+C key, contradicting the graveyard record's claim that 'no pinned caller can pass that pair'.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-wallet
- PIN-R1-net-node
- COD-bip-impl-r1-fxmss-node
- CON-merkle-tree
- SPC-fxmss
claimed_severity: medium
severity_argument: 'This is a low-severity discrepancy: the spec and reference implementation define a security-relevant assertion, but a pinned implementation omits it in a publicly accessible function. While no in-tree callers violate it, the exposure creates a spec-implementation mismatch with no direct path to a broken core property.'
assumptions:
- The dependent crate uses the `internals` module as documented.
- The caller provides valid seed material.
evidence: PIN-R1-net-wallet lib.rs:47-54 re-exports fxmss::* via a `#[doc(hidden)] pub mod internals`. fxmss.rs:17-56 defines `pub fn fxmss_node` without the R1 range assertion. TVS-000013 vectors confirm the exact input (255,1) returns specific WOTS+C keys in debug/release builds, while R1's impl/shrincs.py:1233 asserts and rejects.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003867 via promoted misalignment MIS-000229. Overturns GRV-003867. GRV-000327 scoped to 'first-party' callers; this record dropped the qualifier.
task: TASK-909114
lease: LSE-041173
misalignment_origin:
  misalignment_id: MIS-000229
  graveyard_id: GRV-003867
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 2301075
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003867 falsely claimed 'no pinned caller can pass' the pair (255,1) to fxmss_node, ignoring that the pinned wallet crate's public internals module allows any dependent crate to be a caller, which can pass the exact parameters.
---

## What the text says

In `SHRINCS.md` (lines 2346-2381), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'no pinned caller can pass' the pair (255,1) to fxmss_node, ignoring that the pinned wallet crate's public internals module allows any dependent crate to be a caller.

## The issue

The pinned implementation the prior analysis (shrincsnet/bdk-dev) exposes a public function `internals::fxmss_node` that lacks the R1 assertion `node_index < 2**(255 - node_height)`, allowing a dependent crate to call it with parameters (height=255, index=1) and receive a WOTS+C key, contradicting the graveyard record's claim that 'no pinned caller can pass that pair'.

## Does it matter

This is a low-severity discrepancy: the spec and reference implementation define a security-relevant assertion, but a pinned implementation omits it in a publicly accessible function. While no in-tree callers violate it, the exposure creates a spec-implementation mismatch with no direct path to a broken core property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003867`
- **Misalignment ID:** `MIS-000229`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-003867 falsely claimed 'no pinned caller can pass' the pair (255,1) to fxmss_node, ignoring that the pinned wallet crate's public internals module allows any dependent crate to be a caller, which can pass the exact parameters.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the null result to the R1 reference and shipped top-level keygen/sign paths. The assertion analysis is sound, but the pinned wallet exposes its unchecked node builder to arbitrary dependent crates. The exact rejected reference input therefore does reach the pinned wallet function and returns an off-tree value, contrary to the record's central 'no pinned caller can pass it' conclusion.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'no pinned caller can pass' (height 255, index 1) to fxmss_node. The first reviewer correctly identifies that PIN-R1-net-wallet (a pinned implementation) publicly re-exports fxmss::* via `#[doc(hidden)] pub mod internals` at lib.rs:47-54, and its fxmss_node at fxmss.rs:17-56 lacks the R1 index-range assertion. TVS-000013 vectors 443-u3-h255-i1 and 443-b3-h255-i1 (lines 102-103) confirm: R1 asserts at impl/shrincs.py:1233, while both wallet debug/release builds return WOTS+C keys (499f7f55... and 56792968...) for the exact (255, 1) input. A downstream crate can call internals::fxmss_node with this pair and receive an off-tree value, contradicting the record's categorical 'no pinned caller' claim. The assertion analysis in the record is sound for the R1 reference, but the wider conclusion fails on the pinned wallet crate. | glm-5.3: Every step reproduces. R1 analysis sound: impl/shrincs.py:1233 asserts node_index < 2**(255-node_height) before the leaf test (:1242), so (255,1) is rejected; keygen (~:1726) passes index 0; sibling loop :1308-1314 stays at height <=254. But the categorical claim is false: at PIN-R1-net-wallet (88a2202) lib.rs:47-54 re-exports fxmss::* through pub mod internals, and fxmss.rs:17-56 is pub with no check; its !tree_balanced && node_index==1 branch (fxmss.rs:27) returns a WOTS+C key, and fxmss_node carries no assert/debug_assert, so a dependent crate can invoke internals::fxmss_node(h,sk,1,255,false,3) in debug and release. My clean-room reimplementation from SHRINCS.md reproduces TVS-000013 exactly (vectors.jsonl:11-12: 499f7f555c0020f766a0ff36990ed032 U3, 567929681c29f38dea5de0b88b0fceb5 B3, after matching 10 in-range vectors). Cited prior coverage GRV-000327 scoped its claim to 'first-party' callers and left internals exposure as an open follow-up; GRV-003867 drops the qualifier and asserts 'no caller can pass an out-of-range pair, that is safe'. No pinned code calls inter

## Supporting evidence

At PIN-R1-net-wallet, crates/shrincs/src/lib.rs:47-54 declares public internals and re-exports fxmss::*, while fxmss.rs:17-35 declares pub fxmss_node without the R1 range assertion. With sk_seed=000102030405060708090a0b0c0d0e0f and pk_seed=202122232425262728292a2b2c2d2e2f, a dependent crate can call internals::fxmss_node(&Hasher::new(&pk_seed), &sk_seed, 1, 255, false, 3). At lines 25-35, !tree_balanced && node_index==1 immediately returns a WOTS+C key. /work/repo/crosstest/vectors/TVS-000013.md:102-103 and vectors.jsonl:11-12 record this exact U3/B3 input returning 499f7f555c0020f766a0ff36990ed032 and 567929681c29f38dea5de0b88b0fceb5 respectively in debug and release; R1 instead asserts at impl/shrincs.py:1233.
