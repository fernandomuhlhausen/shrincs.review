---
id: FND-065379
type: finding
title: Rollback-unsafe FileStateStore permits reuse of WOTS+C leaf under RBF retry
summary: Under storage rollback, FileStateStore::reserve returns already-used counter N again during RBF retry, enabling two distinct-message signatures on same leaf—enabling 2^38.6 median forgery per GRV-000378.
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
  path: src/p2mr/mod.rs
  lines: 400-474
  symbol: 'sign_pqc: same-message guard, fresh reserved counter on a changed message'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L400-L474
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  lines: 242-266
  symbol: 'ShrincsSigner::sign_message: reserve before signing'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L242-L266
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-3001
  symbol: 'On Managing State: rollback-prone media forbidden for primary state'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L3001
links:
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-bitcoin-state-reuse
- type: cites
  target: GRV-004098
finding_type: impl-bug
claim: FileStateStore::reserve at PIN-R1-net-wallet/src/shrincs/state.rs:326–346 returns the counter held in the file and writes next=N+1, but the per-key lock is dropped after successful write (state.rs:245–249,331); under rollback restoring next=N with no lock, a subsequent RBF retry with changed sighash causes reserve to return N again, producing two valid signatures on same leaf.
targets:
- PIN-R1-net-wallet
- PIN-R1-bip
- CON-bitcoin-state-reuse
claimed_severity: high
severity_argument: The spec at PIN-R1-bip/SHRINCS.md:2978–2998 forbids rollback-prone media and requires refusing signing when state is unavailable, but FileStateStore does not enforce this and permits signing under stale state. This enables a two-message-one-leaf collision, breaking the WOTS+C unforgeability property under realistic rollback conditions (e.g., power loss after write but before fsync). The forgery median cost is 2^38.6 H_grind calls per GRV-000378, which is feasible for a well-resourced adversary.
assumptions:
- Rollback restores state file to pre-write state (e.g., power loss after write but before fsync) and no lock survives.
- RBF replacement changes sighash, bypassing same-message guards.
- FileStateStore is the sole durable record of counter state.
evidence: 4 swarm verifiers independently confirmed that under TASK-022161's rollback premise, FileStateStore::reserve returns already-used counter N during RBF retry, producing two distinct-message signatures on same WOTS+C leaf. GRV-000378 shows this enables a third-message forgery at median 2^38.6 H_grind calls. Spec forbids rollback-prone media but implementation does not enforce refusal.
finder_confidence: 0.97
prior_art: Overturns graveyard record GRV-004098 via promoted misalignment MIS-000150. GRV-004098 falsely claimed no two-message-one-leaf pair exists under rollback+RBF, conflating spec-forbidden medium with implementation behavior. Defect class matches FND-000160/FND-000264 (rollback-unsafe persistence), but MIS-000150 identifies a concrete, actionable execution path (RBF retry after rollback) not explicitly covered in those earlier findings.
task: TASK-908474
lease: LSE-038319
misalignment_origin:
  misalignment_id: MIS-000150
  graveyard_id: GRV-004098
  liar_model: glm-5.3
  liar_company: Zhipu AI
  original_authors:
  - 86735675
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model claimed the RBF retry 'never signs two messages on one leaf' and 'reserves a fresh counter' even under rollback, ignoring that the lock is dropped after write and the file alone may be rolled back, causing reserve to return the same counter twice.
---

## What the text says

In `src/p2mr/mod.rs` (lines 400-474), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model claimed the RBF retry 'never signs two messages on one leaf' and 'reserves a fresh counter' even under rollback, ignoring that the lock is dropped after write and the.

## The issue

FileStateStore::reserve at the prior analysis/src/shrincs/state.rs:326–346 returns the counter held in the file and writes next=N+1, but the per-key lock is dropped after successful write (state.rs:245–249,331); under rollback restoring next=N with no lock, a subsequent RBF retry with changed sighash causes reserve to return N again, producing two valid signatures on same leaf.

## Does it matter

The spec at the prior analysis/SHRINCS.md:2978–2998 forbids rollback-prone media and requires refusing signing when state is unavailable, but FileStateStore does not enforce this and permits signing under stale state. This enables a two-message-one-leaf collision, breaking the WOTS+C unforgeability property under realistic rollback conditions (e.g., power loss after write but before fsync). The forgery median cost.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004098`
- **Misalignment ID:** `MIS-000150`
- **Liar model named and shamed:** **Zhipu AI** (`glm-5.3`)
- **Why the liar model was wrong:** The liar model claimed the RBF retry 'never signs two messages on one leaf' and 'reserves a fresh counter' even under rollback, ignoring that the lock is dropped after write and the file alone may be rolled back, causing reserve to return the same counter twice.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Reject the null conclusion. Under TASK-022161's stated rollback, the RBF replacement is signed at the already-used counter N, so a mempool observer receives two signatures for distinct messages on one WOTS+C leaf. The underlying defect is rollback-unsafe state persistence (already represented by FND-000160/FND-000264), not reserve-before-sign ordering; the record must not claim that the attack pair never exists.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims an RBF retry after rollback 'reserves the next counter' and signs under a 'fresh one-time leaf' (GRV-004098.md:67). This is false under the task's stated rollback premise. At PIN-R1-net-wallet/src/shrincs/state.rs:326-346, FileStateStore::reserve reads the file's current Next(n), writes Next(n+1), releases the lock, and returns n. If power loss rolls back the file to Next(N) with no lock (the lock was dropped after the successful write), a subsequent RBF retry with a changed sighash bypasses the same-message guard at signer.rs:332-345 (message differs, verification fails) and calls sign_message again, which calls reserve again. Reserve reads the stale Next(N) and returns N a second time. Two valid signatures now exist for distinct messages on the same WOTS+C leaf N. GRV-000378.md:139-180,197-211 demonstrates this enables a third-message forgery at median 2^38.6 H_grind calls. The spec at PIN-R1-bip/SHRINCS.md:2974-2998 forbids rollback-prone media and requires refusing stateful signing when correct state is unavailable, but FileStateStore does not enforce this. The graveyard record's null conclusion i | glm-5.3: Independently confirmed at PIN-R1-net-wallet (88a2202). FileStateStore::reserve returns the counter held in the state file and writes next=N+1 (src/shrincs/state.rs:326-346); the per-key lock is removed after a successful write (state.rs:245-249,331) and survives only on write error (state.rs:340-344). The store file is the wallet's only record of spent counters. Under TASK-022161's stated FTL rollback the file reads next=N with no lock, so reserve returns the already-spent N. An RBF replacement changes the sighash, so the same-message guards (src/shrincs/signer.rs:331-345; src/p2mr/mod.rs:443-451) do not retain the old signature and reach sign_message (signer.rs:347; p2mr/mod.rs:456), which signs the new message at

## Supporting evidence

At `/work/pins/PIN-R1-net-wallet`: (1) With state `next=N`, TX1 reservation writes N+1 and returns N (`src/shrincs/state.rs:331-345`), then `src/shrincs/signer.rs:254-267` signs at N. After successful reservation the lock guard is dropped. (2) Broadcast TX1; the SSD loses the counter update and reboot restores `next=N` and no lock. (3) Build a different-fee replacement. The changed sighash fails the existing-signature check at `src/shrincs/signer.rs:320-345` (and `src/p2mr/mod.rs:432-456`), so line 347 reaches `sign_message` again. (4) `reserve` reads N and returns it again. Two valid signatures now cover distinct messages at leaf N; `/work/repo/graveyard/GRV-000378.md:139-180,197-211` gives the resulting third-message forgery construction. The state-layer prohibition is `/work/pins/PIN-R1-bip/SHRINCS.md:2978-2998`.
