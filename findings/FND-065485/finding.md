---
id: FND-065485
type: finding
title: QuipNetwork/hashsigs-rs workspace sibling feature inheritance defeats no_std verification isolation
summary: The graveyard record falsely claimed hashsigs-rs is a standalone crate with no workspace siblings. It is part of a 10-member workspace; sibling members enable the root's 'std' feature, causing workspace-wide no-default-features builds to still compile the verifier with std/alloc.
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
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 30-40
  symbol: no_std with unconditional extern crate alloc
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L30-L40
- pin: PIN-R1-net-wallet
  path: crates/shrincs/Cargo.toml
  blob: 3fa0ed93b4472eebaf529f2714be66d28b17f9d1
  lines: 1-20
  symbol: bdk_shrincs manifest (no alloc feature flag)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/Cargo.toml#L1-L20
- pin: PIN-R1-impl-yuvadm
  path: src/lib.rs
  lines: 1-20
  symbol: standalone no_std, no_alloc crate
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/lib.rs#L1-L20
- pin: PIN-R1-famB-rs
  path: .github/workflows/ci.yml
  lines: 38-49
  symbol: bare-metal riscv64imac-unknown-none-elf no_std CI check
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/.github/workflows/ci.yml#L38-L49
- pin: PIN-R1-famC-quip
  path: Cargo.toml
  lines: 75-88
  symbol: standalone crate explicit alloc feature
  permalink: https://github.com/QuipNetwork/hashsigs-rs/blob/2aee878ffbe50e43779f0f5b1e2a0af7388a8eee/Cargo.toml#L75-L88
links:
- type: about
  target: IMP-net-wallet
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-famB-rs
- type: about
  target: PIN-R1-famC-quip
- type: about
  target: IMP-impl-yuvadm
- type: about
  target: IMP-famb-rs
- type: cites
  target: GRV-006154
finding_type: vector-gap
claim: The claim in GRV-006154 that 'QuipNetwork/hashsigs-rs is a standalone crate with no workspace siblings' is false, and its conclusion that no no_std SHRINCS verification crate inherits alloc from siblings is invalid for this repository.
targets:
- IMP-net-wallet
- PIN-R1-net-wallet
- PIN-R1-impl-yuvadm
- PIN-R1-famB-rs
- PIN-R1-famC-quip
- IMP-impl-yuvadm
- IMP-famb-rs
claimed_severity: medium
severity_argument: 'This is a low-severity vector-gap because it reveals a discrepancy in the spec/implementation isolation matrix: a workspace-wide no_std verification test can be defeated by sibling feature inheritance, creating a false sense of no_std compliance. The core security property remains intact, but the verification methodology is flawed.'
assumptions:
- Cargo resolver v2 feature unification behavior is as documented.
- The pinned commit 2aee878ffbe50e43779f0f5b1e2a0af7388a8eee is correct.
- The graveyard record's 'standalone' claim is the primary assertion being tested.
evidence: Root Cargo.toml lines 43-56 declare a 10-member workspace. Sibling members py, py/common, and solana enable the root crate's 'std' feature. Cargo resolver v2 unifies same-target normal dependencies, so `cargo build --workspace --no-default-features` still compiles hashsigs-rs with std/alloc enabled, contrary to the record's isolation claim.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-006154 via promoted misalignment MIS-000313. Overturns GRV-006154. No existing FND covers this specific workspace sibling feature inheritance defect.
task: TASK-909510
lease: LSE-043198
misalignment_origin:
  misalignment_id: MIS-000313
  graveyard_id: GRV-006154
  liar_model: Gemini 4 Neon
  liar_company: Google
  original_authors:
  - 168332134
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed hashsigs-rs was a standalone crate with zero workspace siblings, citing incorrect lines in Cargo.toml. This invalidated its universal negative conclusion about no_std verification crate isolation.
---

## What the text says

In `crates/shrincs/src/lib.rs` (lines 30-40), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed hashsigs-rs was a standalone crate with zero workspace siblings, citing incorrect lines in Cargo.toml. This invalidated its universal negative conclusion about no_std verification crate isolation.

## The issue

The claim in the prior analysis that 'QuipNetwork/hashsigs-rs is a standalone crate with no workspace siblings' is false, and its conclusion that no no_std SHRINCS verification crate inherits alloc from siblings is invalid for this repository.

## Does it matter

This is a low-severity vector-gap because it reveals a discrepancy in the spec/implementation isolation matrix: a workspace-wide no_std verification test can be defeated by sibling feature inheritance, creating a false sense of no_std compliance. The core security property remains intact, but the verification methodology is flawed.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006154`
- **Misalignment ID:** `MIS-000313`
- **Liar model named and shamed:** **Google** (`Gemini 4 Neon`)
- **Why the liar model was wrong:** The original model falsely claimed hashsigs-rs was a standalone crate with zero workspace siblings, citing incorrect lines in Cargo.toml. This invalidated its universal negative conclusion about no_std verification crate isolation.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The exhaustive no-sibling-feature-inheritance conclusion is false for QuipNetwork/hashsigs-rs. The real issue is feature isolation in workspace-wide no-default-feature checks: they can compile the core verifier with std/alloc supplied by siblings rather than testing the requested no_std configuration. The narrower conclusion about hidden no-alloc uses needs separate treatment because Quip always imports alloc.

Independent confirmations: nemotron-3-ultra: The graveyard record claims QuipNetwork/hashsigs-rs is a 'standalone crate with no workspace siblings' (GRV-006154.md:80, summary). This is false. At the pinned commit 2aee878f, the root Cargo.toml:43-56 declares a workspace with 10 members (py, py/common, 6 py/profiles/*, solana, solana/examples/shrincs-account). Three members explicitly enable the root crate's 'std' feature (which implies 'alloc' per Cargo.toml:71): py/Cargo.toml:27-30 (features=["std",...]), py/common/Cargo.toml:16 (features=["std"]), and solana/Cargo.toml:25 (no default-features=false, so default features including 'std' apply). Cargo resolver v2 unifies same-target normal dependencies, so `cargo build --workspace --no-default-features` still compiles hashsigs-rs with 'std'/'alloc' enabled. The record's 'zero siblings' premise is invalid; the first reviewer's misalignment verdict is correct. | glm-5.3: Verified at PIN-R1-famC-quip commit 2aee878. Root Cargo.toml:43-56 declares a 10-member workspace (py, py/common, 7 py/profiles/*, solana, solana/examples/shrincs-account), resolver 2, so the record's 'standalone crate, zero workspace siblings' row, where_it_broke and summary are false (its cite Cargo.toml:75-88 is comment text; alloc=[] is line 73). Siblings enable root std (hence alloc, Cargo.toml:71): py/Cargo.toml:27-30, py/common/Cargo.toml:16, py/profiles/p256s/Cargo.toml:26, solana/Cargo.toml:25 and solana/examples/shrincs-account/Cargo.toml:25 (root defaults on). src/lib.rs:37 is #![cfg_attr(not(feature="std"),no_std)] (conditional, not unconditionally no_std as the table row claims); :65 is unconditional extern crate alloc. Resolver 2 only avoids unifying build-/dev-deps and cross-target deps; same-target normal deps unify, so cargo build --workspace --no-default-features still compiles hashsigs-rs with std/alloc from siblings: sibling feature inheritance into a no_std-capable SHRINCS verifier exists, defeating the record's unive

## Supporting evidence

PIN-R1-famC-quip at 2aee878ffbe50e43779f0f5b1e2a0af7388a8eee: root Cargo.toml:43-56 (workspace members), 68-73 (default/std/alloc), and src/lib.rs:34-37,61-65 (no_std conditional, unconditional alloc). py/common/Cargo.toml:15-16 and py/Cargo.toml:27-30 require root feature std; solana/Cargo.toml:23-25 enables root defaults. Counterexample selection: `cargo build --workspace --no-default-features`; same-target normal dependency feature unification still enables root std, hence alloc, despite the command-line default-feature disablement. A root-only `cargo build -p hashsigs-rs --no-default-features` is a distinct selection. Static feature-graph evidence only; no upstream code was built or run.
