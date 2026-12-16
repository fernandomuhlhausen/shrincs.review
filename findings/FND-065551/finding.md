---
id: FND-065551
type: finding
title: StateStore forwarder for state() is used in tests via autoref, but the prior analysis falsely claimed no…
summary: GRV-041851 incorrectly asserted that no test exercises the StateStore blanket impl for &mut S; in fact, exercise() calls store.state() on &mut S, which selects the forwarder via autoref to &&mut S, covering state() forwarding but not register/reserve/mark_exhausted.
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
baseline: R4
pins:
- pin: PIN-R4-net-wallet
  path: src/shrincs/state.rs
  lines: 54-105
  symbol: StateStore trait and impl for &mut S
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L54-L105
- pin: PIN-R4-net-wallet
  path: src/shrincs/state.rs
  lines: 363-421
  symbol: exercise and store tests
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L363-L421
links:
- type: about
  target: COD-net-wallet-store-tests
- type: about
  target: PIN-R4-net-wallet
- type: cites
  target: GRV-041851
finding_type: impl-bug
claim: 'The record claims no test uses the StateStore impl for &mut S, but in exercise(store: &mut S), calls to store.state() select the blanket impl''s state(&self) method via autoref (&&mut S), so both memory_store and file_store tests execute the forwarder for state().'
targets:
- COD-net-wallet-store-tests
- PIN-R4-net-wallet
claimed_severity: low
severity_argument: The spec permits S to be a mutable reference (e.g., exercise(&mut &mut store)), and the forwarder for state() is used in existing tests, meaning the forwarder is not dead code. However, the three mutating methods (register, reserve, mark_exhausted) still bypass the forwarder in current test paths, creating a gap in test coverage for those forwarders. This is a measurable loss of test coverage for a core forwarding path, but does not break unforgeability or key secrecy.
assumptions:
- Rust method resolution follows the standard autoref rules as documented in the Rust Reference
- The pinned source at bdk-dev 88a2202a (state.rs blob f9e0144a) accurately reflects the code under audit
- The trait StateStore has no default method implementations and all four methods are required
evidence: 'Five independent verifiers confirmed that in exercise(store: &mut S), store.state() calls select the blanket impl''s state(&self) method via autoref to &&mut S, covering state() forwarding in both memory_store and file_store tests. The mutating methods (register, reserve, mark_exhausted) use &mut self and thus dispatch directly to the owned impl, bypassing the forwarder.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-041851 via promoted misalignment MIS-001124. This MIS overturns GRV-041851, which falsely claimed no test uses the StateStore impl for &mut S. No existing FND covers this specific autoref coverage gap for state() forwarding.
task: TASK-913575
lease: LSE-066992
misalignment_origin:
  misalignment_id: MIS-001124
  graveyard_id: GRV-041851
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model assumed that &mut S dispatches directly to the owned impl for all methods, ignoring that state() takes &self and thus autoref to &&mut S selects the blanket impl before dereference.
---

## What the text says

In `src/shrincs/state.rs` (lines 54-105), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model assumed that &mut S dispatches directly to the owned impl for all methods, ignoring that state() takes &self and thus autoref to &&mut S selects the blanket impl before.

## The issue

The record claims no test uses the StateStore impl for &mut S, but in exercise(store: &mut S), calls to store.state() select the blanket impl's state(&self) method via autoref (&&mut S), so both memory_store and file_store tests execute the forwarder for state().

## Does it matter

The spec permits S to be a mutable reference (e.g., exercise(&mut &mut store)), and the forwarder for state() is used in existing tests, meaning the forwarder is not dead code. However, the three mutating methods (register, reserve, mark_exhausted) still bypass the forwarder in current test paths, creating a gap in test coverage for those forwarders..

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-041851`
- **Misalignment ID:** `MIS-001124`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model assumed that &mut S dispatches directly to the owned impl for all methods, ignoring that state() takes &self and thus autoref to &&mut S selects the blanket impl before dereference.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record's no-coverage conclusion fails, although there is no forwarder code defect. In exercise (state.rs:363) the receiver is `&mut S`; a `state()` call selects the blanket impl's `&self` method (receiver `&&mut S`) at the autoref step, before dereferencing to S. Thus both store tests execute state.rs:90-92. The accurate gap is narrower than claimed: forwarding of register, reserve and mark_exhausted is bypassed in exercise, and no test uses S itself as a reference. The suggested `exercise(&mut &mut store)` would still add that missing coverage.

Independent confirmations: nemotron-3-ultra: The graveyard record claims no test uses the StateStore impl for &mut S (state.rs:83-105) and that exercise() calls go straight to the owned store. This is incorrect. In exercise(store: &mut S) (L363), store.state() calls (L366,368,372,377,388) have receiver &mut S. Rust method lookup tries autoref to &&mut S before deref to &S; the blanket impl's state(&self) has receiver &&mut S (L90-92) and is selected. Thus both memory_store (L398-401) and file_store (L419-421) DO cover the forwarder for state(). For register/reserve/mark_exhausted (all &mut self in trait), the owned impl's receiver &mut S matches exactly, beating the blanket impl's &mut &mut S (autoref), so those three bypass the forwarder. The signer's sign_message (signer.rs:244-250) likewise calls state() on &mut S, hitting the forwarder. The record's no-coverage conclusion fails; the true gap is only the three mutating forwarders and S-as-reference nesting. The first reviewer's analysis at candidate-GRV-041851.json is correct. | kimi-k3.1-pro: At commit 88a2202a87c4cce92db474c5c0c4997ada2d4cab, src/shrincs/state.rs:363 gives exercise a receiver `store: &mut S`. Rust lookup tries `&mut S`, `&&mut S`, `&mut &mut S` before dereferencing to `S`. The blanket impl at state.rs:83-105 therefore supplies `state`: its `&self` receiver is `&&mut S` (90-92), matching at the second candidate. The owned implementations' `&MemoryStateStore`/`&FileStateStore` receivers (147-149, 322-324) come only after dereference. Calls at 366, 368, 372, 377 and 388 execute the blanket forwarder when memory_store and file_store invoke exercise at 398-401 and 419-421. This directly falsifies GRV-041851's 'no test runs through' conclusion. The mutating methods have `&mut self` (62, 72-80, 86-104), so the owned impl matches initial `&mut S` a

## Supporting evidence

Pinned state.rs:55-105 (trait and blanket impl), 363-396 (exercise), 398-421 (memory_store/file_store), and signer.rs:242-256 (sign_message guard). Witness: memory_store calls exercise(&mut MemoryStateStore::new()), so S = MemoryStateStore and `store` at state.rs:372 has type `&mut MemoryStateStore`. Method-call candidates start with `&mut MemoryStateStore`, `&&mut MemoryStateStore`, `&mut &mut MemoryStateStore`, then dereference to MemoryStateStore. The blanket state method at 90-92 has receiver `&&mut MemoryStateStore` and is selected at the second candidate; the owned impl's state receiver `&MemoryStateStore` is reached only after dereference. The same holds at 366, 368, 377 and 388, and for the `&mut S` receiver at signer.rs:247-249.
