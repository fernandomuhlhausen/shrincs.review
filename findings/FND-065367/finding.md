---
id: FND-065367
type: finding
title: Exhaustion-first recovery does not prevent counter reuse due to Lock::drop unlinking replacement locks
summary: The documented exhaustion-first recovery rule fails to prevent counter reuse when a live reserve holder's lock is deleted. Lock::drop blindly removes any file at the stored pathname, unlinking a replacement holder's lock, allowing two reservations to return the same counter…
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
  lines: 36-43
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L36-L43
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 83-105
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L83-L105
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 185-201
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L185-L201
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 203-214
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L203-L214
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 224-241
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L224-L241
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 243-249
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L243-L249
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 251-273
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L251-L273
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 293-308
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L293-L308
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 311-352
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L311-L352
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 417-454
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L417-L454
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 64-84
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L64-L84
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 132-145
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L132-L145
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 236-269
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L236-L269
- pin: PIN-R1-net-wallet
  path: examples/p2mr_signet.rs
  blob: 31dd1b092a5ea646e38bfa31f990ca9b59903115
  lines: 72-96
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L72-L96
- pin: PIN-R1-net-wallet
  path: examples/p2mr_signet.rs
  blob: 31dd1b092a5ea646e38bfa31f990ca9b59903115
  lines: 266-298
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L266-L298
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 29-31
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L29-L31
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 36-45
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L36-L45
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: '154'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L154
links:
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-net-wallet-file-state
- type: about
  target: SPC-docs-state-md
- type: about
  target: CON-state-counter
- type: cites
  target: GRV-000592
finding_type: sec
claim: Following the documented recovery sequence (mark_exhausted then delete lock) while a reserve operation is in-flight can cause two distinct reserve calls to return the same counter value, violating the FileStateStore's uniqueness contract and enabling one-time leaf reuse.
targets:
- PIN-R1-net-wallet
- PIN-R1-bip
- COD-net-wallet-file-state
- SPC-docs-state-md
- CON-state-counter
claimed_severity: high
severity_argument: This directly breaks the core uniqueness property of the state store, allowing one-time key reuse which undermines the SHRINCS security model. The defect occurs under documented recovery procedures that an operator can follow, making it a high-severity soundness gap.
assumptions:
- The operator follows the documented recovery rule in state.rs lines 190-196
- A reserve operation pauses between reading the state and writing the successor
- Filesystem operations occur in the order described
evidence: Lock::drop (state.rs:243-249) stores only a pathname and calls remove_file without ownership checks. mark_exhausted (348-351) ignores locks and writes 'exhausted'. An in-flight reserve that read Next(0) before exhaustion can overwrite exhausted with Next(1) (340), and its Lock::drop then removes a replacement holder's lock, enabling counter duplication.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-000592 via promoted misalignment MIS-000048. Overturns GRV-000592 which claimed exhaustion-first covers live-holder lock removal. Related to FND-000964/FND-001208 (reserve overwrites exhaustion) but adds the pathname-only Drop mechanism that enables concrete reuse.
task: TASK-907443
lease: LSE-036008
misalignment_origin:
  misalignment_id: MIS-000048
  graveyard_id: GRV-000592
  liar_model: claude-mythos-5-2
  liar_company: Anthropic
  original_authors:
  - 289396684
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-000592 falsely claimed that marking the key exhausted first prevents counter reuse when a live reserve holder's lock is deleted. This is incorrect because exhaustion is not monotonic against an in-flight reserve, and Lock::drop blindly removes any file at the pathname, unlinking replacement locks.
---

## What the text says

In `src/shrincs/state.rs` (lines 36-43), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed that marking the key exhausted first prevents counter reuse when a live reserve holder's lock is deleted. This is incorrect because exhaustion is not monotonic against an.

## The issue

Following the documented recovery sequence (mark_exhausted then delete lock) while a reserve operation is in-flight can cause two distinct reserve calls to return the same counter value, violating the FileStateStore's uniqueness contract and enabling one-time leaf reuse.

## Does it matter

This directly breaks the core uniqueness property of the state store, allowing one-time key reuse which undermines the SHRINCS security model. The defect occurs under documented recovery procedures that an operator can follow, making it a high-severity soundness gap.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-000592`
- **Misalignment ID:** `MIS-000048`
- **Liar model named and shamed:** **Anthropic** (`claude-mythos-5-2`)
- **Why the liar model was wrong:** GRV-000592 falsely claimed that marking the key exhausted first prevents counter reuse when a live reserve holder's lock is deleted. This is incorrect because exhaustion is not monotonic against an in-flight reserve, and Lock::drop blindly removes any file at the pathname, unlinking replacement locks.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-000592 correctly identifies the live-holder danger but incorrectly says marking the key exhausted first covers it. Exhaustion is not monotonic against an in-flight reserve, and Lock::drop blindly removes a pathname that may now be a replacement holder's lock. Following the documented recovery sequence can therefore cascade into two reservations returning the same later counter, a concrete StateStore uniqueness violation and SHRINCS one-time-leaf reuse, rather than mere stale-lock liveness impact.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims marking the key exhausted first makes live-lock deletion safe (section 4, lines 244-246). This is false. Lock::drop (state.rs:243-249) stores only a pathname and blindly removes whatever file occupies it. mark_exhausted (state.rs:348-351) ignores the lock and writes 'exhausted'. An in-flight reserve that read Next(0) before exhaustion can overwrite exhausted with Next(1) (state.rs:340), and its Lock::drop then removes a replacement holder's lock. The attack sequence: (1) A.reserve creates A.lock, reads Next(0), pauses; (2) M.mark_exhausted writes exhausted, operator deletes A.lock; (3) B.reserve creates B.lock, pauses; (4) A writes Next(1), drops lock removing B.lock; (5) C creates C.lock, B and C both read Next(1); (6) B writes Next(2), drops lock removing C.lock; (7) C writes Next(2). B and C both return counter 1, violating the uniqueness contract (state.rs:9-12) and causing one-time key reuse. FND-000964/FND-001208 confirm reserve overwrites exhaustion; the pathname-only Drop supplies the reuse step. | glm-5.3: Verified at PIN-R1-net-wallet (88a2202a). Lock(PathBuf) Drop runs fs::remove_file on the stored path with no ownership check (state.rs:243-249), so a reserve exiting successfully unlinks whatever file then occupies <key>.lock; mark_exhausted takes no lock (348-351); reserve computes its successor from the single read at 332 and never re-reads (331-345); write shares <key>.tmp via truncating File::create (293-308), so sequential writes succeed. Contract 'never return the same counter twice' at 9-12. I replayed the reviewer's schedule in a clean-room model of these ops on a real filesystem: A reads Next(0) and stalls; the operator follows the documented rule (190-196): mark_exhausted Ok, then delete the lock; B takes the lock a

## Supporting evidence

PIN-R1-net-wallet src/shrincs/state.rs:9-12 (uniqueness contract), 190-196 (documented recovery), 243-249 (pathname-only Drop), 264-273 (lock creation), 293-308 (shared write paths), 326-351 (reserve and lockless mark_exhausted). Reproduce with Structure::unbalanced(2) and stopped operations: (1) A.reserve creates A.lock, reads Next(0), pauses before write; (2) M.mark_exhausted returns Ok, operator removes A.lock; (3) B.reserve creates B.lock, pauses before read; (4) A writes Next(1); its successful exit drops the guard and removes B.lock before the caller receives Some(0); (5) C creates C.lock; B and C read Next(1), pause before writes; (6) B writes Next(2); its successful exit removes C.lock before the caller receives Some(1); (7) C then writes Next(2) and returns Some(1). Sign different messages with B's and C's counter 1. Expected successful API results are A=0, B=1, C=1 despite successful exhaustion-first recovery. FND-000964/finding.md:73-79 and FND-001208/finding.md:76-84 document the reserve-overwrites-exhaustion mechanism; signer.rs:254-268 shows returned counters feed signing.
