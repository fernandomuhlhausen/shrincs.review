---
id: FND-065378
type: finding
title: NFS/SMB stale cache allows counter reuse without server data loss under weak close-to-open coherency
summary: FileStateStore's exclusive lock does not guarantee cache coherency on NFS/SMB. A second host with stale cached state can read an old counter value, reserve and reuse it, violating the store-then-sign property without server crashes or lost acknowledgments.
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
  lines: 223-237
  symbol: 'FileStateStore doc: flushed, atomically renamed; not rollback-resistant storage'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L223-L237
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 245-273
  symbol: 'Lock drop and lock(): create_new on <key>.lock'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L245-L273
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 293-308
  symbol: 'FileStateStore::write: create tmp, write, sync_all, rename, directory sync_all'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L293-L308
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 314-351
  symbol: register, reserve (lock kept on a write error), mark_exhausted
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L314-L351
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-2998
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L2998
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 27-38
  symbol: Robust Storage (no sole standard filesystem) and Store-then-Sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L27-L38
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 149-171
  symbol: 'Redundancy (L156: at least one medium should be rollback-resistant) and Remote Media'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L149-L171
links:
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-docs-state-md
- type: about
  target: SPC-statefulness-safety
- type: about
  target: CON-bitcoin-state-reuse
- type: cites
  target: GRV-004094
finding_type: sec
claim: Under weak close-to-open cache coherency (NFS/SMB default), a second signing host can acquire the exclusive lock, read a stale cached state file containing an old counter value, reserve and reuse that counter, enabling two signatures with the same counter despite the first host's successful store-and-sign sequence.
targets:
- PIN-R1-net-wallet
- PIN-R1-bip
- SPC-docs-state-md
- SPC-statefulness-safety
- CON-bitcoin-state-reuse
claimed_severity: high
severity_argument: This breaks the core store-then-sign property under spec-permitted deployment conditions (NFS/SMB without strict coherency), allowing counter reuse that can lead to forgeries. The spec's redundancy requirement does not prevent this defect in a single-medium deployment.
assumptions:
- NFS/SMB deployment without strict close-to-open cache coherency
- Two signing hosts with shared state directory
- First host completes store-and-sign sequence successfully
evidence: TASK-022070 explicitly asks about stale cache reads. Code analysis shows lock acquisition (lines 264-273) precedes state file read (275-291). With weak coherency, host B can read cached old inode after host A's lock release. Parser evidence shows truncated 'next=10\n' → Next(1) not Corrupt.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004094 via promoted misalignment MIS-000149. Overturns GRV-004094 which falsely claimed counter reuse requires server data loss. Related to FND-001133 (parser rollback) and FND-000964 (mark_exhausted race) but distinct path.
task: TASK-908473
lease: LSE-038340
misalignment_origin:
  misalignment_id: MIS-000149
  graveyard_id: GRV-004094
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 26007343
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-004094 assumed single writer and claimed 'counter can come back only if server loses an acknowledged update'. This is false under the task's two-host weak-coherency scenario where stale cache reads enable reuse without server data loss.
---

## What the text says

In `src/shrincs/state.rs` (lines 223-237), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis assumed single writer and claimed 'counter can come back only if server loses an acknowledged update'. This is false under the task's two-host weak-coherency scenario where stale cache reads.

## The issue

Under weak close-to-open cache coherency (NFS/SMB default), a second signing host can acquire the exclusive lock, read a stale cached state file containing an old counter value, reserve and reuse that counter, enabling two signatures with the same counter despite the first host's successful store-and-sign sequence.

## Does it matter

This breaks the core store-then-sign property under spec-permitted deployment conditions (NFS/SMB without strict coherency), allowing counter reuse that can lead to forgeries. The spec's redundancy requirement does not prevent this defect in a single-medium deployment.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004094`
- **Misalignment ID:** `MIS-000149`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-004094 assumed single writer and claimed 'counter can come back only if server loses an acknowledged update'. This is false under the task's two-host weak-coherency scenario where stale cache reads enable reuse without server data loss.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Retain the one-writer crash results, but withdraw the claim that counter reuse requires loss of an acknowledged server update. Analyze the task's second-host stale-cache scenario: lock exclusivity does not make a later state-file read coherent. Classify the weak-network-filesystem deployment under the existing forbidden-media/file-store findings if appropriate, and correct the assertion that every partial record fails closed as Corrupt.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. GRV-004094 only analyzes single-writer crashes (record line 123: 'This record assumes one writer') but TASK-022070 explicitly asks about a second host with a stale cache reading Next(c) (task lines 43-45: 'another host reading a zero-byte <key>.state or stale cached Next(c)' and 'two signing hosts to read the same Next(c) counter concurrently'). The record's universal claim 'A counter can come back only if the server loses an update that it acknowledged' (line 115) is false under the task's weak-coherency premise: Host A can reserve k, commit k+1, release lock, and sign; Host B then acquires the server-exclusive lock but opens its stale cached inode with next=k, rewrites k+1, and returns the same k — no server data loss needed. GRV-004080:100-101 independently confirms 'Stale lookups... produced duplicate counters in about half of all reservations.' The crash table at record line 150 claims 'empty or partial record -> Corrupt; fail closed' but state.rs:283-290 parses truncated 'next=10\n' -> 'next=1' as Next(1), not Corrupt, as FND-001133 documents. The record does not answer the task's question and its conclusion rests on incor | glm-5.3: Independently confirmed at PIN-R1-net-wallet (state.rs blob f9e0144a recomputed via git hash-object). (1) Scope: TASK-022070.md:43-45 explicitly asks whether another host can read stale cached Next(c) under weak close-to-open coherency; GRV-004094 assumes one writer (L123) and L182 says it 'does not answer' the two-host case, leaving the task's central scenario unanswered. (2) The universal claim 'reuse only if the server loses an acknowledged update' (title L4, summary, L115) is false under that premise: host A commits next=k+1, unlocks, signs k (state.rs:326-346, Lock drop 245-249); host B then takes the exclusive create_new lock (264-273) but its read (275-291) can return its cached pre-re

## Supporting evidence

TASK-022070 explicitly asks about another host reading stale `Next(c)`. At `/work/pins/PIN-R1-net-wallet/src/shrincs/state.rs:264-290,326-346`, suppose host A's lock, read of k, write of k+1, unlock, and signature all complete and every server reply is durable. With the task's no strict close-to-open coherency, host B subsequently creates the lock but opens its cached old state inode containing `next=k`; its reservation writes k+1 and returns the same k, after which it signs a different message. No server crash or lost acknowledgment is needed; `/work/repo/graveyard/GRV-004080.md:93-110` gives the same stale-lookup mechanism. Independent parser witness: a damaged canonical `next=10\n` file truncated to `next=1` is parsed by `state.rs:283-290` as Next(1), disproving the record's 'empty or partial record -> Corrupt' row; see `/work/repo/findings/FND-001133/finding.md:96-102,131-137`.
