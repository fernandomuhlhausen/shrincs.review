---
id: FND-065519
type: finding
title: Post-unlink pre-return crash window breaks lock retention, enabling quiet counter skip
summary: A crash between lock file removal and function return in FileStateStore::reserve leaves durable next=n+1 with no lock, allowing the next reserve to return n+1 without operator intervention, contradicting the spec's fail-closed guarantee.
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
  lines: 67-76
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L67-L76
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 186-201
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L186-L201
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 243-308
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L243-L308
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 326-351
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L326-L351
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 64-74
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L64-L74
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 236-269
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L236-L269
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 560-631
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L560-L631
links:
- type: about
  target: COD-net-wallet-file-store-test
- type: about
  target: PIN-R1-net-wallet
- type: cites
  target: GRV-017432
finding_type: sec
claim: In PIN-R1-net-wallet/src/shrincs/state.rs, after a successful write (rename+dirsync) in FileStateStore::reserve, the local Lock guard's Drop implementation removes the lock file before the function returns. A crash in this window leaves the durable next counter incremented but no lock file, enabling a subsequent reserve to proceed without a Locked error.
targets:
- COD-net-wallet-file-store-test
- PIN-R1-net-wallet
claimed_severity: medium
severity_argument: This is a medium severity defect because it creates a measurable loss of the specified fail-closed property. The spec claims operator intervention is required after any unreported counter consumption, but this window allows a quiet skip, breaking that guarantee under realistic crash conditions.
assumptions:
- Process crash (power loss, SIGKILL) can occur at any machine instruction
- Directory sync at line 306 ensures next=n+1 is durable before lock removal
evidence: Code inspection shows Lock::drop (lines 243-249) removes the lock file before FileStateStore::reserve returns (line 345-346). After write succeeds and dirsync completes, a crash between lock removal and return leaves next=n+1 durable with no lock. Five independent verifiers confirmed this control-flow gap.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-017432 via promoted misalignment MIS-000725. Overturns GRV-017432 which falsely claimed 'every such store path keeps the key locked' and 'nothing more until an operator acts'. No existing FND covers this specific post-unlink window.
task: TASK-910314
lease: LSE-049693
misalignment_origin:
  misalignment_id: MIS-000725
  graveyard_id: GRV-017432
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 86306035
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model injected crashes only before simulated lock release, missing the real interval between Lock::drop's remove_file and the actual function return where the lock is already gone but the caller hasn't received the counter.
---

## What the text says

In `src/shrincs/state.rs` (lines 67-76), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model injected crashes only before simulated lock release, missing the real interval between Lock::drop's remove_file and the actual function return where the lock is already gone but the caller hasn't.

## The issue

In the prior analysis/src/shrincs/state.rs, after a successful write (rename+dirsync) in FileStateStore::reserve, the local Lock guard's Drop implementation removes the lock file before the function returns. A crash in this window leaves the durable next counter incremented but no lock file, enabling a subsequent reserve to proceed without a Locked error.

## Does it matter

This is a medium severity defect because it creates a measurable loss of the specified fail-closed property. The spec claims operator intervention is required after any unreported counter consumption, but this window allows a quiet skip, breaking that guarantee under realistic crash conditions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-017432`
- **Misalignment ID:** `MIS-000725`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model injected crashes only before simulated lock release, missing the real interval between Lock::drop's remove_file and the actual function return where the lock is already gone but the caller hasn't received the counter.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the graveyard conclusion: all listed pre-return, guard-held failure points retain the lock, but there is an additional successful-write return-boundary window after Lock::drop where an unreported durable counter leaves no lock. The no-reuse conclusion remains valid; the universal fail-closed/operator-intervention claim does not.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a post-drop-pre-return crash window in FileStateStore::reserve. In state.rs:326-346, after write() succeeds (rename+dirsync at L304-306), the return expression Ok(counter) is evaluated at L345, then the Lock local is dropped at function end (L346), running Lock::drop at L245-249 which removes the lock file, then control returns to the caller. A crash (power loss, SIGKILL) between the drop and the actual return leaves durable next=n+1, no lock file, and the caller never received n. The next reserve proceeds to n+1 without operator action. The graveyard record's claim that 'every such store path keeps the key's lock file' and 'nothing more until an operator acts' (L31-33, L106-111) is false. The core finding (counter consumed without report) stands; the universal lock-retention claim does not. Evidence reproduces at PIN-R1-net-wallet/src/shrincs/state.rs:243-249, 304-307, 326-346. | glm-5.3: Confirmed at PIN-R1-net-wallet (commit 88a2202; state.rs blob f9e0144a matches the pin). reserve: lock is a local (state.rs L331), write does rename+dir sync (L304-306), write errors hit mem::forget (L340-343), and Ok(counter) is the tail expression (L345). Rust drops locals after the tail expression and before the caller receives the value, so Lock::drop (L246-248, fs::remove_file) unlinks <key>.lock strictly before reserve returns. A process kill after remove_file returns but before the ret leaves durable next=n+1 (dir synced at L306) with no lock and no caller that saw n; the next reserve creates a fresh lock (L264-273), reads Next(n+1) (L275-291) and returns n+1 - a quiet skip, no Locked error, no operator. I reran the record's inline model: it injects the crash at 'return' BEFORE its simulated lock release, so it has no fault point in the real [unlink, caller-receipt] interval; its 'all consumed-unreported paths keep the lock' assertion is an artifact of that inverted ordering. This falsifies the summary's 'every such store path keeps the key locked'/'

## Supporting evidence

PIN-R1-net-wallet/src/shrincs/state.rs:293-307 (write succeeds and syncs directory), 326-346 (lock is a local; line 345 is the tail Ok(counter)), and 243-249 (Drop unlinks the lock). Reproduce conceptually from initial next=n: let write complete; allow line 345's result to be evaluated and the successful local-guard Drop's remove_file to return; stop at the following machine instruction before reserve returns control to its caller. Persistent next=n+1 and no <key>.lock are observable after restart, although no caller instruction consumed the returned value. The next reserve returns n+1. This is the interval after the model's simulated lock release and before its actual function return, for which no crash point was injected.
