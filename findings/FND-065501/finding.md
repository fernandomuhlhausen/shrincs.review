---
id: FND-065501
type: finding
title: Stale signature-size estimate after .state corruption causes late signing failure
summary: Lock-free state() estimation caches a valid size before .state corruption; reserve() later re-reads corrupted state and fails, aborting signing after coin selection with a stale estimate.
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
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 275-346
  symbol: FileStateStore::read; state; reserve
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L275-L346
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 206-234
  symbol: ShrincsSigner::next_signature_sizes; max_next_signature_size
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L206-L234
links:
- type: about
  target: PIN-R1-net-wallet
- type: cites
  target: GRV-012886
finding_type: sec
claim: ShrincsSigner::next_signature_sizes reads state lock-free via FileStateStore::state (state.rs:322-324 -> read:275-291), caches the result in TxBuilder, and later sign_psbt calls reserve() (signer.rs:254-256) which re-reads state under lock; if .state corrupts between these calls, the transaction proceeds with a stale estimate and reserve() returns Err(Corrupt) before any counter write.
targets:
- PIN-R1-net-wallet
claimed_severity: medium
severity_argument: 'The core security property of atomic signature-size estimation fails: the protocol permits a valid estimate to be cached before .state corruption, leading to late signing failure after coin selection. This violates the expected invariant that fee estimation and signing use a consistent state view, and the spec does not guard against this race.'
assumptions:
- The .state file is readable at estimation time but becomes unreadable before reserve() is called.
- No other state mutation occurs between estimation and signing that would invalidate the cached estimate.
evidence: Multiple verifiers independently confirmed that state() is lock-free and reserve() takes a lock and re-reads; signer.rs:206-234 estimates and caches size, tx_builder.rs:735-751 stores it, and signer.rs:254-256 calls reserve() which fails with Corrupt if .state is unreadable at that later time.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-012886 via promoted misalignment MIS-000577. Distinct from prior target record FND-000160. GRV-012886 misanswered TASK-025312 by conflating shared read() with atomicity; FND-021996 covers the broader unlocked estimate/reserve interval but does not explicitly describe this late-corruption scenario.
task: TASK-909985
lease: LSE-046813
misalignment_origin:
  misalignment_id: MIS-000577
  graveyard_id: GRV-012886
  liar_model: Gemini 4 Neon (High)
  liar_company: Google
  original_authors:
  - 63360735
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed state() and reserve() diverge 'only' on stale .lock, ignoring that separate reads allow .state to corrupt between them, causing a stale estimate to be used until reserve() fails.
---

## What the text says

In `src/shrincs/state.rs` (lines 275-346), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed state() and reserve() diverge 'only' on stale .lock, ignoring that separate reads allow .state to corrupt between them, causing a stale estimate to be used until reserve() fails.

## The issue

ShrincsSigner::next_signature_sizes reads state lock-free via FileStateStore::state (state.rs:322-324 -> read:275-291), caches the result in TxBuilder, and later sign_psbt calls reserve() (signer.rs:254-256) which re-reads state under lock; if .state corrupts between these calls, the transaction proceeds with a stale estimate and reserve() returns Err(Corrupt) before any counter write.

## Does it matter

The core security property of atomic signature-size estimation fails: the protocol permits a valid estimate to be cached before .state corruption, leading to late signing failure after coin selection. This violates the expected invariant that fee estimation and signing use a consistent state view, and the spec does not guard against this race.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012886`
- **Misalignment ID:** `MIS-000577`
- **Liar model named and shamed:** **Google** (`Gemini 4 Neon (High)`)
- **Why the liar model was wrong:** The original model claimed state() and reserve() diverge 'only' on stale .lock, ignoring that separate reads allow .state to corrupt between them, causing a stale estimate to be used until reserve() fails.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-012886 proves parser reuse, not atomicity. It misses the actual time sequence: estimation succeeds and is cached in the transaction builder before .state becomes unreadable; reserve's later independent read fails. The result is late signing failure after coin selection, and intervening valid reservations can additionally make the eventual signature larger than the stale estimate.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'No for .state corruption (both share FileStateStore::read)' but this confuses parser reuse with atomicity. state() (L322-324) calls read() unlocked; reserve() (L326-346) locks then calls read() again. ShrincsSigner::next_signature_sizes (signer.rs:206-224) uses state() for fee estimation; TxBuilder::shrincs_signature_size (tx_builder.rs:735-751) caches that estimate. If .state is valid at estimation time but corrupts before sign_message() calls reserve() (signer.rs:254-256), the builder proceeds with a stale size and reserve() fails with Corrupt. The record's 'No' answer is wrong; the first reviewer's misalignment verdict is correct. | glm-5.3: Independently confirmed at PIN-R1-net-wallet (88a2202). signer.rs:206-234 next_signature_sizes/max_next_signature_size read state lock-free via FileStateStore::state (state.rs:322-324 -> read 275-291) and reserve nothing. tx_builder.rs:735-751 caches the size in params.shrincs_sig_size and updates satisfaction weights, feeding coin selection (tx_builder.rs:418-422, wallet/mod.rs:1941). Signing later reaches reserve (signer.rs:254-256), which locks (state.rs:331) and re-reads (332); corrupt content returns Err(Corrupt) at state.rs:290 before the counter write at 340. So with a valid next=0 at estimation (549 = 548 stateful min per crates/shrincs/src/lib.rs:89 + sighash byte) and .state corrupted afterward, the transaction is built and coin-selected on the stale stateful estimate and signing aborts late with Corrupt -- exactly TASK-025312's corruption-between-max_next_signature_size-and-sign_message scenario, whose literal answer is 'yes, tx_builder proceeds with a stale stateful estimate until reserve aborts'. The record answers a different question (same corrupt content at both calls) and its claim that state()/reserve() diverge 'only' on a stale .lock is false: the between-calls c

## Supporting evidence

PIN-R1-net-wallet src/shrincs/signer.rs:200-234 (unlocked estimate, no reservation), src/wallet/tx_builder.rs:718-750 (cached signature-size assumption), src/shrincs/signer.rs:242-268 and287-362 (later signing), and src/shrincs/state.rs:275-291,322-345 (separate reads and Corrupt propagation). Witness: start from depth 1 and valid next=0; call max_next_signature_size(1), pass 549 to TxBuilder::shrincs_signature_size and finish building; then replace .state with garbage; call sign_psbt. reserve returns Corrupt before any counter write. No second estimate occurs. FND-021996 covers the broader unlocked estimate/reserve interval.
