---
id: FND-065454
type: finding
title: Race condition in FileStateStore allows counter burn on TreeTooLarge refusal
summary: An unlocked state read in sign_message allows a concurrent register to create a counter between pre-check and reservation, causing a TreeTooLarge refusal to consume counter 0, violating the documented guarantee.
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
  lines: 239-269
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L239-L269
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 151-171
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L151-L171
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 560-625
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L560-L625
links:
- type: about
  target: COD-net-wallet-state
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: COD-net-wallet-psbt
- type: cites
  target: GRV-004084
finding_type: sec
claim: In PIN-R1-net-wallet (commit 88a2202a), with a UXMSS depth-8 key, max_leaves=1, and no prior state file, a concurrent register() between ShrincsSigner::sign_message's unlocked state() call and its subsequent reserve() call can cause a TreeTooLarge refusal to consume counter 0, leaving the store at Next(1) with no signature produced.
targets:
- COD-net-wallet-state
- PIN-R1-net-wallet
- COD-net-wallet-psbt
claimed_severity: medium
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it is a spec discrepancy (the documented guarantee that oversized-tree refusal spends no counter is violated) and a misuse hazard the spec does not guard against. The race condition is reachable in multi-process/multi-threaded use, leading to unexpected state consumption.'
assumptions:
- The FileStateStore is used in a concurrent environment (multi-process or multi-threaded).
- A key is initially unregistered and two processes attempt to act on it concurrently.
evidence: Code review of signer.rs lines 246-256 and state.rs lines 322-346 shows an unlocked state() read separates the TreeTooLarge pre-check from the locked reserve(). A concurrent register() can write Next(0) in between, causing reserve() to consume counter 0 before sign_with_limit returns TreeTooLarge. Four independent verifiers confirmed the interleaving.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004084 via promoted misalignment MIS-000148. Overturns GRV-004084, which falsely claimed 'No burn on any reachable error' and 'Neither shipped store breaks this'. Linked to FND-019425 which independently records the same interleaving.
task: TASK-908472
lease: LSE-038324
misalignment_origin:
  misalignment_id: MIS-000148
  graveyard_id: GRV-004084
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 86735675
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-004084) tested only MemoryStateStore (single-threaded) and incorrectly generalized that the order of check and reserve always protects the state, missing the TOCTOU race in FileStateStore due to its unlocked state() read.
---

## What the text says

In `src/shrincs/signer.rs` (lines 239-269), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) tested only MemoryStateStore (single-threaded) and incorrectly generalized that the order of check and reserve always protects the state, missing the TOCTOU race in FileStateStore due to.

## The issue

In the prior analysis (commit 88a2202a), with a UXMSS depth-8 key, max_leaves=1, and no prior state file, a concurrent register() between ShrincsSigner::sign_message's unlocked state() call and its subsequent reserve() call can cause a TreeTooLarge refusal to consume counter 0, leaving the store at Next(1) with no signature produced.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it is a spec discrepancy (the documented guarantee that oversized-tree refusal spends no counter is violated) and a misuse hazard the spec does not guard against. The race condition is reachable in multi-process/multi-threaded use, leading to unexpected state consumption.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004084`
- **Misalignment ID:** `MIS-000148`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model (GRV-004084) tested only MemoryStateStore (single-threaded) and incorrectly generalized that the order of check and reserve always protects the state, missing the TOCTOU race in FileStateStore due to its unlocked state() read.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the null result to sequential operation with an unchanged registered store. Make the oversized-tree decision atomic with reservation (or re-check it while holding the same lock). An unregistered key can become registered between the unlocked pre-check and reserve, so the current code does not uphold the documented guarantee that an oversized-tree refusal spends no counter.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a race condition in FileStateStore that the graveyard record missed. sign_message (signer.rs:246-253) checks state() without a lock; if the key is unregistered, state() returns None and the early TreeTooLarge return is skipped. FileStateStore::state() (state.rs:322-324) reads unlocked. FileStateStore::reserve() (state.rs:326-346) acquires a lock and re-reads. A concurrent register() (state.rs:314-320) can create Next(0) between the unlocked state() and the locked reserve(), causing reserve() to consume counter 0. sign_with_limit then calls check_tree_size (lib.rs:598) which returns TreeTooLarge. Counter 0 is burned with no signature. The graveyard record only tested MemoryStateStore (single-threaded) and falsely claimed 'Neither shipped store breaks this' (line 87). The defect is real, in scope, and changes the record's conclusion. | glm-5.3: Independently traced at PIN-R1-net-wallet (88a2202). signer.rs:246-253: the TreeTooLarge pre-check fires only if store.state() reports a usable counter; FileStateStore::state() (state.rs:322-324) is an unlocked read, so an unregistered key returns Ok(None) (state.rs:275-291), the guard is skipped and reserve() runs (signer.rs:254-256). FileStateStore is explicitly multi-process (state.rs:190-196). A concurrent register() (state.rs:314-320) writes next=0 and drops the lock; reserve() (state.rs:326-346) then re-locks, reads Next(0), durably writes Next(1), returns Some(0). sign_with_limit takes the stateful path (lib.rs:579; leaf_position(0)=Some, lib.rs:235-236) and check_tree_size (lib.rs:598, 484-489) returns TreeTooLarge when leaf_count (9 for UXMSS depth 8, lib.rs:217) > max_leaves. Counter 0 burned, no signature. This falsifies the record's 'No burn on any reachable error' and its Boundary claim 'Neither shipped store breaks this': the unlocked state() means reserve can answer Some after state answered None. Preconditions are reachable: ShrincsSigner::new

## Supporting evidence

At `/work/pins/PIN-R1-net-wallet`, choose a UXMSS depth-8 key and `max_leaves=1`. Process A enters `ShrincsSigner::sign_message` with no state file. Its oversized-tree condition is true but `FileStateStore::state()` returns None, so `src/shrincs/signer.rs:246-253` does not return. Before A reaches line 254, process B calls `FileStateStore::register` (`src/shrincs/state.rs:314-320`), creating `next=0`. A then executes `reserve` (`state.rs:326-346`), which acquires the now-free lock, reads 0, renames `next=1` into place, and returns Some(0). Finally `crates/shrincs/src/lib.rs:560-598` rejects the tree, and `signer.rs:260-268` maps that to `SignError::Shrincs(TreeTooLarge)` with counter 0 consumed and no signature. `/work/repo/findings/FND-019425/finding.md:24-32,56-62` independently records the same interleaving.
