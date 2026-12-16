---
id: FND-065318
type: finding
title: Fxmss_node lacks entry guards and permits u8 underflow in debug vs release builds
summary: The fxmss_node function performs unchecked u8 subtraction (node_height - 1) with no entry guards, causing debug panic and release wraparound on boundary calls—contradicting the claim that base_2b is the only debug/release divergence.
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
  lines: 482-628
  symbol: Value Types, Integer shifts, base_2b
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 63-96
  symbol: base_2b
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 157-381
  symbol: Nibbles, ShiftRight, fors_pubkey_from_sig, Verify
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/hash.rs
  blob: 12023b83558dad81d2de04f46b3ab829cfb35bd2
  lines: 279-294
  symbol: base_2b
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 202-327
  symbol: Structure::capacity, leaf_position, leaf_index_size, signature_kind
- pin: PIN-R1-impl-appliedpqc
  path: src/hash.rs
  lines: 252-267
  symbol: base_2b
- pin: PIN-R1-impl-yuvadm
  path: src/wire.rs
  lines: 40-71
  symbol: Signature::parse
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-yuvadm
- type: cites
  target: GRV-007841
finding_type: impl-bug
claim: 'The only debug-vs-release divergence in SHRINCS is calling #[doc(hidden)] bdk_shrincs::internals::base_2b with b > 24.'
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-node
- PIN-R1-net-wallet
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-yuvadm
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin: the spec permits direct calls to fxmss_node via the re-exported internals module, and the implementation omits entry guards that would prevent underflow. While public APIs avoid the boundary case, the defect enables divergent behavior under release vs debug builds for a reachable internal path, violating the principle of deterministic behavior across build profiles.'
assumptions:
- Cargo release profile uses overflow-checks=false by default (as stated in GRV-007841's own table)
- 'The #[doc(hidden)] pub mod internals re-exports fxmss_node and is accessible to callers who bypass public APIs'
- No other entry guards or preconditions are enforced before the u8 subtraction at fxmss.rs:38
evidence: Multiple verifiers independently confirmed that fxmss_node in fxmss.rs performs `let child_height = node_height - 1;` on u8 without entry guards. A direct call with node_height=0 causes debug panic (overflow-checks=true) and release wraparound (overflow-checks=false), leading to divergent recursion paths. This is a second debug/release UInt divergence alongside base_2b, falsifying the 'only' claim in GRV-007841.
finder_confidence: 0.96
prior_art: Overturns graveyard record GRV-007841 via promoted misalignment MIS-000381. Distinct from prior target record FND-000205. GRV-007841 incorrectly claimed base_2b(b>24) is the sole debug/release divergence. FND-022521 covers fxmss_node but does not explicitly address the u8 underflow under release flags or the entry-guard omission; this MIS reveals a distinct defect in the same function.
task: TASK-909646
lease: LSE-044059
misalignment_origin:
  misalignment_id: MIS-000381
  graveyard_id: GRV-007841
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 50266466
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'The model falsely asserted that base_2b is the only function-level debug/release divergence, ignoring that fxmss_node—also exported via the same #[doc(hidden)] internals module—performs unchecked u8 subtraction with no guards, causing divergent behavior on boundary inputs.'
---

## What the text says

In `SHRINCS.md` (lines 482-628), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model falsely asserted that base_2b is the only function-level debug/release divergence, ignoring that fxmss_node—also exported via the same #[doc(hidden)] internals module—performs unchecked u8 subtraction with no guards, causing divergent behavior on.

## The issue

The only debug-vs-release divergence in SHRINCS is calling #[doc(hidden)] bdk_shrincs::internals::base_2b with b > 24.

## Does it matter

This is a measurable loss of security margin: the spec permits direct calls to fxmss_node via the re-exported internals module, and the implementation omits entry guards that would prevent underflow. While public APIs avoid the boundary case, the defect enables divergent behavior under release vs debug builds for a reachable internal path, violating the principle.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007841`
- **Misalignment ID:** `MIS-000381`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The model falsely asserted that base_2b is the only function-level debug/release divergence, ignoring that fxmss_node—also exported via the same #[doc(hidden)] internals module—performs unchecked u8 subtraction with no guards, causing divergent behavior on boundary inputs.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The graveyard response must be narrowed to validated top-level calls and must not claim base_2b is the only function-level divergence. The real additional defect is that the equally exported internals::fxmss_node omits the reference entry guards and performs unchecked fixed-width arithmetic, so debug and release builds have different behavior on direct boundary calls.

Independent confirmations: nemotron-3-ultra: Independently confirmed the first reviewer's misalignment verdict. GRV-007841 states: 'The only debug-vs-release divergence is calling #[doc(hidden)] bdk_shrincs::internals::base_2b with b > 24.' This is false. PIN-R1-net-wallet crates/shrincs/src/lib.rs:47-54 publicly re-exports crate::fxmss::* through #[doc(hidden)] pub mod internals. In crates/shrincs/src/fxmss.rs:17-56, fxmss_node performs `let child_height = node_height - 1;` at line 38 on u8. Direct call internals::fxmss_node(h, sk_seed, node_index=0, node_height=0, tree_balanced=true, tree_depth=1): line 25 computes node_depth=255; line 27 (255==1 && false) is false; line 38 evaluates 0u8-1 — debug overflow-checks panic, release wraps to 255 (Cargo release profile has overflow-checks=false per GRV-007841 own table). Recursion reaches node_height=254 where node_depth=1==tree_depth, taking leaf case and returning WOTS+C pubkey. Public APIs (keygen_with_limit at lib.rs:516-523 with node_height=255; fxmss_sign at fxmss.rs:90-97 with sibling_height>=191) never pass node_height=0, so divergence is only reachable via internals::fxmss_node — a second exported function alongside base_2b with debug/release divergence. The record's 'on | glm-5.3: Verified at PIN-R1-net-wallet (88a2202a). The record's title, summary and where_it_broke claim the ONLY debug-vs-release divergence is internals::base_2b(b>24) (hash.rs:279-294) and that every UInt op in the wallet crate was audited. False: lib.rs:47-54 re-exports crate::fxmss::* via #[doc(hidden)] pub mod internals, and fxmss.rs:38 does unchecked `node_height - 1` (u8) with no entry guards. Clean-room model of internals::fxmss_node(node_index=0, node_height=0, balanced, tree_depth=1): node_depth=255 (L25; FXMSS_HEIGHT=255 per lib.rs:75), leaf test L27 false, so debug panics at 0u8-1 (overflow-checks=true) while release wraps to 255, recurses and terminates with h2 over WOTS+C leaves at height 254 (node_depth==tree_depth). A second independent debug/release UIn

## Supporting evidence

PIN-R1-net-wallet crates/shrincs/src/lib.rs:47-54 publicly re-exports crate::fxmss and crate::hash. In crates/shrincs/src/fxmss.rs:17-56, call internals::fxmss_node(h, sk_seed, node_index=0, node_height=0, tree_balanced=true, tree_depth=1). Line 25 gives node_depth=255; line 27 is false because tree_depth=1 and the tree is balanced. Line 38 evaluates 0u8-1: dev/debug overflow checks panic, whereas release wraps to 255 (the record itself identifies Cargo's release overflow-checks=false). Recursion then reaches height 254, where 255-254==tree_depth, so lines 27-35 return WOTS+C leaves and the release call returns hashes. This is a second direct UInt debug/release divergence alongside base_2b, with no need for unbounded recursion. FND-022521 covers fxmss_node, fxmss_sign, merkle_root_and_path and base_2b on the same lines.
