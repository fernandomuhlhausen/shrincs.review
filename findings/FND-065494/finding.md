---
id: FND-065494
type: finding
title: Mark_exhausted leaves leaked lock file blocking all signing for key, not just stateful
summary: FileStateStore::mark_exhausted writes exhausted state but does not clear a leaked lock file from a prior failed reserve. This blocks all subsequent signing (including stateless fallback) for that key until manual lock removal, contradicting spec claims.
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
  lines: 243-273
  symbol: Lock and FileStateStore::lock
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L243-L273
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 326-351
  symbol: reserve and mark_exhausted
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L326-L351
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2959-2963
  symbol: secret key integrity rules
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2959-L2963
links:
- type: about
  target: SPC-docs-state-md
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-bitcoin-state-reuse
- type: cites
  target: GRV-010822
finding_type: impl-bug
claim: In PIN-R1-net-wallet commit 88a2202a, FileStateStore::mark_exhausted writes KeyState::Exhausted to the .state file but does not remove a leaked .lock file from a prior failed reserve. Since reserve acquires the lock before reading state, all subsequent sign_message calls return Locked error before reaching the stateless path, halting all signing for that key.
targets:
- SPC-docs-state-md
- PIN-R1-net-wallet
- PIN-R1-bip
- CON-bitcoin-state-reuse
claimed_severity: medium
severity_argument: This is a medium severity defect because it creates a denial-of-signing condition for a specific key under a plausible failure scenario (write error). The spec/documentation incorrectly claims mark_exhausted enables stateless fallback, leading to operational confusion and potential unavailability.
assumptions:
- The pinned code at commit 88a2202a is correct.
- A prior reserve call failed and leaked a lock file.
- The same key is used for subsequent signing operations.
evidence: Code inspection shows reserve acquires lock before reading state (state.rs:331-332). On write failure, mem::forget leaves lock file (340-344). mark_exhausted only writes state file (348-351). signer.rs propagates reserve error before stateless path (242-268). Multiple independent verifiers confirmed this behavior.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010822 via promoted misalignment MIS-000488. Overturns GRV-010822 which falsely claimed mark_exhausted enables stateless fallback and that impact is limited to stateful signing only.
task: TASK-909863
lease: LSE-045542
misalignment_origin:
  misalignment_id: MIS-000488
  graveyard_id: GRV-010822
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265171537
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-010822 incorrectly stated that mark_exhausted moves the key to stateless signing and that the blast radius is limited to stateful signing. In reality, mark_exhausted does not clear leaked locks, blocking all signing until manual intervention.
---

## What the text says

In `src/shrincs/state.rs` (lines 243-273), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly stated that mark_exhausted moves the key to stateless signing and that the blast radius is limited to stateful signing. In reality, mark_exhausted does not clear leaked locks, blocking.

## The issue

In the prior analysis commit 88a2202a, FileStateStore::mark_exhausted writes KeyState::Exhausted to the .state file but does not remove a leaked .lock file from a prior failed reserve. Since reserve acquires the lock before reading state, all subsequent sign_message calls return Locked error before reaching the stateless path, halting all signing for that key.

## Does it matter

This is a medium severity defect because it creates a denial-of-signing condition for a specific key under a plausible failure scenario (write error). The spec/documentation incorrectly claims mark_exhausted enables stateless fallback, leading to operational confusion and potential unavailability.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010822`
- **Misalignment ID:** `MIS-000488`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-010822 incorrectly stated that mark_exhausted moves the key to stateless signing and that the blast radius is limited to stateful signing. In reality, mark_exhausted does not clear leaked locks, blocking all signing until manual intervention.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-010822 says recovery is manual or via mark_exhausted and describes the blast radius as that key's stateful signing only. Both statements are wrong for the pinned code. mark_exhausted writes the exhausted state but leaves the leaked lock file untouched; reserve acquires the lock before inspecting that state, so every later sign_message still returns Locked and cannot use the stateless path. After the lock is deliberately removed, an Exhausted (or unknown) state makes reserve return None and stateless signing can proceed. The actual impact is therefore all signing for the affected key until manual lock recovery; no counter reuse is implied.

Independent confirmations: nemotron-3-ultra: Independently verified against PIN-R1-net-wallet (f9e0144). FileStateStore::reserve (state.rs:331) acquires the lock before reading state. On write failure it forgets the lock guard (340-344), leaving <key>.lock. mark_exhausted (348-351) writes only <key>.state (exhausted) and never touches the lock file. signer.rs:254-256 calls reserve first; a Locked error is propagated via SignError::State before sign_with_limit (stateless path) is reached. The graveyard record's claim that mark_exhausted enables stateless fallback is false — the leaked lock blocks reserve, so all signing for that key halts until the lock is manually removed. Other keys are unaffected (separate lock files per key, state.rs:260-273). | kimi-k3.1-pro: At pinned wallet commit 88a2202a, lock() uses create_new and maps an existing per-key file to Locked (src/shrincs/state.rs:260-273). reserve acquires that lock before reading state (326-337), while mark_exhausted only writes KeyState::Exhausted and deliberately neither takes nor removes the lock (348-351). Thus a lock retained after a write error via mem::forget (340-344) remains after mark_exhausted. sign_message propagates reserve's error with `?` before sign_with_limit (src/shrincs/signer.rs:242-268), so all signing calls using that store and key stop; even the stateless path is unreachable until lock removal. After safe removal, `exhausted` yields Ok(None) at state.rs:337 and stateless signing proceeds. The initial failed reserve never reaches signing, so the no-reuse conclusion stands. The record's 'stateful signing only' title/summary and alternative recovery via mark_exhausted (record lines 52,65) are therefore materially false. A clean-room filesystem

## Supporting evidence

PIN-R1-net-wallet src/shrincs/state.rs:243-273 (Lock drop removes only its own file; lock() create_new fails if <key>.lock exists), 326-346 (reserve calls lock() at 331 before read() at 332; failed write forgets the guard at 340-344), 348-351 (mark_exhausted calls write() only, with no lock-file removal); src/shrincs/signer.rs:242-268 (reserve error is returned before sign_with_limit). Reproduction: leave <pk>.lock from a failed reserve; call mark_exhausted(pk), observe .state becomes 'exhausted' while .lock remains; call sign_message and observe FileStateStoreError::Locked. Delete .lock only after the documented safety checks; then reserve reads Exhausted, returns None, and signing uses the stateless path.
