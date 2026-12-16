---
id: FND-065389
type: finding
title: FileStateStore lock guarantee fails on filesystems lacking atomic O_CREAT|O_EXCL
summary: FileStateStore's documentation unqualifiedly promises a per-key lock excludes concurrent signers, but the lock relies solely on create_new (O_CREAT|O_EXCL) atomicity. On filesystems like NFSv2 or non-atomic FUSE mounts, concurrent reserve() calls can succeed, returning the same…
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
  lines: 224-309
  symbol: FileStateStore; Lock (create_new lock file)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L224-L309
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 311-352
  symbol: StateStore for FileStateStore (register/reserve under lock)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L311-L352
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 27-45
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L27-L45
links:
- type: about
  target: COD-net-wallet-file-state
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-net-wallet-state
- type: cites
  target: GRV-004518
finding_type: discrepancy
claim: The documented guarantee at src/shrincs/state.rs:227-228 ('a lock file per key excludes concurrent signers') is false on any filesystem where O_CREAT|O_EXCL is not atomic, such as NFSv2 or certain FUSE daemons, allowing two concurrent reserve() calls to return the same counter, breaking the StateStore contract at L9-12.
targets:
- COD-net-wallet-file-state
- PIN-R1-net-wallet
- PIN-R1-bip
- COD-net-wallet-state
claimed_severity: high
severity_argument: This is a spec/implementation discrepancy where the documented guarantee fails under permitted deployment conditions (network mounts), violating the core StateStore contract and SHRINCS.md's prohibition on concurrent signing. It creates a plausible path to state reuse, a medium-severity defect per policy.
assumptions:
- The filesystem does not provide atomic O_CREAT|O_EXCL semantics.
- Two processes concurrently call reserve() on the same key.
evidence: Code inspection shows lock() uses create_new (L264-273). The adjacent warning covers only rollback, not mount coherence. On NFSv2 (no atomic CREATE) or non-atomic FUSE, both calls can acquire lock, read same counter, and return same value, violating reserve uniqueness.
finder_confidence: 0.9
prior_art: Overturns graveyard record GRV-004518 via promoted misalignment MIS-000227. Overturns GRV-004518, which incorrectly dismissed the issue. No existing FND covers this specific lock guarantee defect.
task: TASK-909033
lease: LSE-041762
misalignment_origin:
  misalignment_id: MIS-000227
  graveyard_id: GRV-004518
  liar_model: muse-ember-1.1-free
  liar_company: Meta
  original_authors:
  - 86735675
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-004518 claimed the issue was out of scope because 'docs already restrict it to controlled storage', but the pinned documentation does not qualify the lock guarantee or forbid shared mounts lacking atomic exclusive create.
---

## What the text says

In `src/shrincs/state.rs` (lines 224-309), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed the issue was out of scope because 'docs already restrict it to controlled storage', but the pinned documentation does not qualify the lock guarantee or forbid shared mounts.

## The issue

The documented guarantee at src/shrincs/state.rs:227-228 ('a lock file per key excludes concurrent signers') is false on any filesystem where O_CREAT|O_EXCL is not atomic, such as NFSv2 or certain FUSE daemons, allowing two concurrent reserve() calls to return the same counter, breaking the StateStore contract at L9-12.

## Does it matter

This is a spec/implementation discrepancy where the documented guarantee fails under permitted deployment conditions (network mounts), violating the core StateStore contract and SHRINCS.md's prohibition on concurrent signing. It creates a plausible path to state reuse, a medium-severity defect per policy.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004518`
- **Misalignment ID:** `MIS-000227`
- **Liar model named and shamed:** **Meta** (`muse-ember-1.1-free`)
- **Why the liar model was wrong:** GRV-004518 claimed the issue was out of scope because 'docs already restrict it to controlled storage', but the pinned documentation does not qualify the lock guarantee or forbid shared mounts lacking atomic exclusive create.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Reopen as a finding rather than a null result. The unqualified promise that the per-key lock excludes concurrent signers is false on any filesystem without atomic O_CREAT|O_EXCL, and the adjacent warning does not tell integrators about shared/network mounts. The documentation should scope the lock to one coherent filesystem with atomic exclusive create and forbid shared mounts, or the implementation should enforce that precondition. The record's stated reason for dismissing the bug (that the docs already restrict the store to controlled/local storage) is not in the pinned text.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. FileStateStore's docs at PIN-R1-net-wallet src/shrincs/state.rs:227-228 unqualifiedly state 'a lock file per key excludes concurrent signers' but the lock at L264-273 relies solely on create_new (O_CREAT|O_EXCL) atomicity. The adjacent warning at L230-237 covers only rollback (snapshots/backups/copies/cloud sync), not filesystems lacking atomic exclusive create. NFSv2's CREATE has no exclusive mode (NFSv3 added it); FUSE atomicity depends on the daemon. On such mounts two reserve() calls can both acquire the lock (L326-346), read the same Next(c), write through the shared <key>.tmp path (L293-308), and both return Some(c) — violating the StateStore contract at L9-12 ('must never return the same counter twice') and SHRINCS.md L2991 ('Implementations must not allow concurrent signing'). docs/state.md L29-31's 'standard filesystems' ban doesn't qualify the lock sentence. This is a real in-scope documentation/API defect; the null result is not justified. | kimi-k3.1-pro: Agree with the misalignment. At PIN-R1-net-wallet (88a2202a87c4cce92db474c5c0c4997ada2d4cab), src/shrincs/state.rs:9-12 makes uniqueness part of StateStore, and :227-228 unconditionally says the per-key lock excludes concurrent signers. The adjacent warning :230-237 addresses rollback/copy/cloud sync, not mount coherence or exclusive-create atomicity. The lock is only create_new :264-273. Linux open(2) documents O_EXCL locking races on NFS without support; independently, the conditional FUSE case needs only the stated non-atomic daemon, not all FUSE implementations. Thus A and B can both acquire and read Next(c), then sequentially complete :293-308 writes and :326-346 returns Some(c); sequential writes avoid any shared-.tmp

## Supporting evidence

PIN-R1-net-wallet src/shrincs/state.rs: L9-12 (reserve must never return a counter twice), L227-228 (unqualified lock guarantee), L230-237 (rollback-only warning), L264-273 (create_new lock), L293-308 (shared .tmp write), L326-346 (reserve read/modify/write). Witness: place the store on NFSv2 (whose CREATE has no exclusive mode) or a FUSE daemon that emulates/ignores O_EXCL; initialize next=c; have A and B call reserve concurrently; both lock acquisitions can succeed, both read next=c, both write next=c+1, and both return Some(c), so distinct messages are signed at one WOTS+C leaf. R1 SHRINCS.md L2988-2995 forbids the resulting state reuse and concurrent signing.
