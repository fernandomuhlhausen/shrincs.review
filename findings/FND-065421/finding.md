---
id: FND-065421
type: finding
title: Unlocked size estimation enables oversized TRUC v3 children via TOCTOU race
summary: next_signature_sizes/max_next_signature_size perform unlocked reads and project counters locally without reserving them, allowing another PSBT to exhaust the key between estimation and signing, resulting in a 5,778-byte stateless signature that exceeds the 1,000-vB TRUC child…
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
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 200-234
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L200-L234
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 271-285
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L271-L285
links:
- type: about
  target: CON-p2mr
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: CON-bitcoin-state-reuse
- type: about
  target: SPC-stateless-parameters
- type: cites
  target: GRV-012704
finding_type: sec
claim: The claim that next_signature_sizes/max_next_signature_size provides an exact pre-flight guarantee preventing construction of unrelayable TRUC v3 children is false; a TOCTOU race exists between unlocked estimation and atomic reservation at signing time.
targets:
- CON-p2mr
- PIN-R1-net-wallet
- CON-bitcoin-state-reuse
- SPC-stateless-parameters
claimed_severity: high
severity_argument: 'The core security property of TRUC v3 child size compliance fails under realistic concurrency: a wallet may estimate a safe size (e.g., 549 B), then sign a child that exceeds the 1,000-vB cap (5,778 B witness item ≈1,445 vB), violating BIP 431 relay policy. This occurs without any protocol-level safeguard, and the spec permits interleaved PSBT signing.'
assumptions:
- 'The wallet uses the documented workflow: calls max_next_signature_size before signing, then signs multiple children using the same key.'
- Another PSBT (e.g., from concurrent wallet operation or external signer) can interleave between estimation and signing and exhaust the key counter.
- The TRUC child cap of 1,000 vB is enforced by Bitcoin Core relay policy (truc_policy.h:33-34).
evidence: 'Multiple independent verifiers confirmed that FileStateStore::state performs an unlocked read (state.rs:322-324), next_signature_sizes projects counters locally without reservation (signer.rs:206-224), and sign_message later reserves under lock (state.rs:326-346). A balanced-depth-1 key at Next(1) with two children A and B demonstrates the race: A consumes the counter, B signs stateless (5,777+1=5,778 B witness item > 1,000 vB).'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-012704 via promoted misalignment MIS-000568. GRV-012704 falsely claimed the pre-flight API prevents unrelayable TRUC v3 children. MIS-000568 overturns this by exposing a TOCTOU defect. The evidence summary notes the same unlocked-estimate flaw is recorded in FND-021996, but that finding does not explicitly cover the TRUC v3 child cap violation scenario described here.
task: TASK-909975
lease: LSE-046677
misalignment_origin:
  misalignment_id: MIS-000568
  graveyard_id: GRV-012704
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly asserted that next_signature_sizes/max_next_signature_size provides an exact pre-flight guarantee because it assumed the read operation reserves state or binds the estimate to the signing time, whereas the code performs a bare unlocked read with no reservation.
---

## What the text says

In `src/shrincs/signer.rs` (lines 200-234), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly asserted that next_signature_sizes/max_next_signature_size provides an exact pre-flight guarantee because it assumed the read operation reserves state or binds the estimate to the signing time, whereas the code performs.

## The issue

The claim that next_signature_sizes/max_next_signature_size provides an exact pre-flight guarantee preventing construction of unrelayable TRUC v3 children is false; a TOCTOU race exists between unlocked estimation and atomic reservation at signing time.

## Does it matter

The core security property of TRUC v3 child size compliance fails under realistic concurrency: a wallet may estimate a safe size (e.g., 549 B), then sign a child that exceeds the 1,000-vB cap (5,778 B witness item ≈1,445 vB), violating BIP 431 relay policy. This occurs without any protocol-level safeguard, and the spec permits interleaved.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012704`
- **Misalignment ID:** `MIS-000568`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model incorrectly asserted that next_signature_sizes/max_next_signature_size provides an exact pre-flight guarantee because it assumed the read operation reserves state or binds the estimate to the signing time, whereas the code performs a bare unlocked read with no reservation.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null result treats next_signature_sizes/max_next_signature_size as an exact pre-flight guarantee that prevents construction of an unrelayable TRUC child before signing. The helper reserves nothing and its state read is not tied to the later reservation, so another PSBT can advance or exhaust the same key between estimation and signing. The later child is then signed at a larger size than estimated, including the stateless 5,778-byte form that exceeds the 1,000-vB child cap.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims next_signature_sizes/max_next_signature_size provides an exact pre-flight guarantee that prevents unrelayable TRUC v3 children, but a TOCTOU race exists. next_signature_sizes (signer.rs:206-224) reads store.state() without locking (FileStateStore::state at state.rs:322-324 is an unlocked read) and projects locally. sign_message (signer.rs:242-269) later calls store.reserve (state.rs:326-346) which atomically consumes the counter under a lock. Between estimation and signing, another PSBT can exhaust the key. Reproducer: balanced-depth-1 key (capacity 2) in state Next(1). max_next_signature_size(1) returns 549 for both children A and B. Sign A: reserve consumes counter 1, store becomes Exhausted. Sign B with stale 549 estimate: reserve returns None, sign_with_limit (lib.rs:579-594) emits 5,777-byte stateless signature, witness item 5,778 bytes = ~1,445 vB > TRUC_CHILD_MAX_VSIZE=1,000 (truc_policy.h:33). The record's prevention claim is false; the defect is real and in scope. | glm-5.3: Independently confirmed at PIN-R1-net-wallet (88a2202). (1) next_signature_sizes (src/shrincs/signer.rs:206-224) reads store.state() - a bare unlocked read in FileStateStore (src/shrincs/state.rs:322-324) - projects counters locally and reserves nothing. (2) sign_message reserves the then-current counter at signing time (signer.rs:254-256 -> state.rs:326-346, lock held only there), so the estimate can go stale. (3) Reproduced the evidence's scenario by arithmetic from the pinned constants: balanced depth-1 key at Next(1) -> max_next_signature_size(1)=549 (548+1, lib.rs:67,88-90, wots.rs:24); signing A consumes counter 1 and KeyState::after -> Exhausted (state.rs:38-43; leaf_position(2)=None, lib.rs:241-247); signing B then gets reserve()=None (state.rs:337) and sign_with_limit

## Supporting evidence

Pinned sources: src/shrincs/signer.rs:154-160,200-234,242-268; src/shrincs/state.rs:38-51,322-346; crates/shrincs/src/lib.rs:202-210,226-260; src/policy/truc_policy.h:29-34 at PIN-R1-net-node. Reproducer: use a balanced-depth-1 key (capacity 2) in registered state Next(1). Before signing either of two distinct v3 children A and B, call max_next_signature_size(1) for each: signer.rs:206-234 returns 549 for both, and no state is reserved. Sign A: reserve consumes counter 1 and KeyState::after makes the store Exhausted. Sign B with its unchanged 549-byte estimate: reserve now returns None, sign_message emits 5,777 raw bytes, and the witness item is 5,778 bytes. B therefore passes the record's documented pre-build workflow yet is over the 1,000-vB TRUC child cap. The same unlocked-estimate defect is independently recorded in FND-021996.
