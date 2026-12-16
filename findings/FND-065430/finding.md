---
id: FND-065430
type: finding
title: State_tag cannot detect stateless-only rollback when Agreement::slot is bypassed
summary: state_tag depends only on pk and used.len(); a RAM-snapshot rollback after /sign_stateless leaves both unchanged, evading ECHO divergence detection when Agreement::slot is bypassed per TASK-027400.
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
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 167-192
  symbol: Node::sign_stateless
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L167-L192
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 75-105
  symbol: Agreement::progress (state_tag echo)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L75-L105
links:
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-015494
finding_type: vector-gap
claim: The null result claimed '/sign_stateless cannot mask rollback' because state_tag echoes pk||used.len() and Agreement::progress aborts on divergence; however, TASK-027400 specifically asks whether a stateless-only rollback (where Agreement::slot is bypassed) goes undetected, and in that case state_tag remains identical because /sign_stateless does not modify used or journal.
targets:
- PIN-R1-impl-mpc
claimed_severity: high
severity_argument: This is a high-severity defect because it enables a single-node rollback across stateless signing operations to evade detection by the core agreement mechanism (ECHO digest) when Agreement::slot is bypassed, directly threatening the Agreement::progress invariant that all honest nodes must agree on the same state_tag and proposal encodings.
assumptions:
- Agreement::slot check and Party::verify are bypassed or misaligned as specified in TASK-027400
- Node performs a RAM-snapshot rollback (not disk restart) after /sign_stateless, preserving pk and used.len.
- All peers execute identical /sign_stateless calls but one node has a stale Party stream cursor due to rollback.
evidence: 'Code inspection at PIN-R1-impl-mpc 431a0145 confirms: (1) sign_stateless (service.rs:167-192) does not modify self.used or journal; (2) state_tag (service.rs:232-235) = sha256(pk||LE64(used.len())) with no stream cursor; (3) ff4::sign_sl consumes Party stream state (ff4/src/sign.rs:109-148); (4) Agreement::progress (agreement.rs:80-105) compares state_tag and proposals in ECHO, but cannot detect identical tags with stale stream cursors when slot check is bypassed.'
finder_confidence: 0.96
prior_art: Overturns graveyard record GRV-015494 via promoted misalignment MIS-000676. GRV-015494 incorrectly concluded '/sign_stateless cannot mask rollback' by addressing disk-restart and stale-used.len() cases instead of the equal-tag stream rollback asked in TASK-027400. No existing FND covers this specific vector-gap.
task: TASK-910142
lease: LSE-048608
misalignment_origin:
  misalignment_id: MIS-000676
  graveyard_id: GRV-015494
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed state_tag detects all rollback scenarios by citing process-restart and stale-counter cases, but TASK-027400 explicitly asked about a stateless-only rollback where Agreement::slot is bypassed and used.len() remains unchanged—exactly the case where state_tag cannot detect the rollback.
---

## What the text says

In `node/src/service.rs` (lines 167-192), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed state_tag detects all rollback scenarios by citing process-restart and stale-counter cases, but the prior analysis explicitly asked about a stateless-only rollback where Agreement::slot is bypassed and used.len().

## The issue

The null result claimed '/sign_stateless cannot mask rollback' because state_tag echoes pk||used.len() and Agreement::progress aborts on divergence; however, the prior analysis specifically asks whether a stateless-only rollback (where Agreement::slot is bypassed) goes undetected, and in that case state_tag remains identical because /sign_stateless does not modify used or journal.

## Does it matter

This is a high-severity defect because it enables a single-node rollback across stateless signing operations to evade detection by the core agreement mechanism (ECHO digest) when Agreement::slot is bypassed, directly threatening the Agreement::progress invariant that all honest nodes must agree on the same state_tag and proposal encodings.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015494`
- **Misalignment ID:** `MIS-000676`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** The original model falsely claimed state_tag detects all rollback scenarios by citing process-restart and stale-counter cases, but TASK-027400 explicitly asked about a stateless-only rollback where Agreement::slot is bypassed and used.len() remains unchanged—exactly the case where state_tag cannot detect the rollback.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null result's central statement that /sign_stateless cannot mask rollback is false for the exact conditional case asked: stateless operations advance MPC stream state without changing either input to state_tag. The record substitutes process-restart and stale-counter cases and never tests the equal-tag stream rollback. The actual limitation is that state_tag detects pk/stateful-count divergence only, not stateless invocation or stream-cursor rollback when slot alignment is bypassed.

Independent confirmations: nemotron-3-ultra: The candidate reviewer's misalignment verdict is correct. The graveyard record claims /sign_stateless cannot mask rollback because (3) Agreement::progress echoes state_tag=sha256(pk||used.len()) and aborts on divergence (agreement.rs:80-105). However, TASK-027400 asks specifically about a stateless-only rollback where Agreement::slot is bypassed. sign_stateless (service.rs:167-192) does not modify used or journal. state_tag (service.rs:232-235) depends only on pk and used.len(). But sign_sl (ff4/src/sign.rs:109-148) advances Party stream state via random_secret/open/tweak_layer/verify. If a node snapshots RAM at (pk=P, used.len()=N), runs /sign_stateless, restores the snapshot, and Agreement::slot is bypassed per the task's premise, all 4 peers compute identical state_tag and identical proposal encodings, so the ECHO digest matches despite the rolled-back node's stale MPC stream cursor. The graveyard record never tests this case; it substitutes disk-restart and stale-counter scenarios. The slot check (agreement.rs:47-57) and p.verify() are separate mechanisms the task expressly supposes bypassed. | glm-5.3: Independently confirmed at PIN-R1-impl-mpc commit 431a0145. TASK-027400 asks whether a single-node rollback across STATELESS requests goes undetected by state_tag when Agreement::slot is bypassed/misaligned. Verified: node/src/service.rs:167-192 (sign_stateless) updates neither self.used nor the journal; service.rs:232-235 makes state_tag = sha256(pk||LE64(used.len())) with no stream cursor or stateless counter; ff4/src/sign.rs:110,135-148 consumes Party ChaCha12 stream state in every mode (coin->random_secret, party.rs:421-431; tweak_layer->eval next_u64, party.rs:244-245). Restoring a RAM snapshot (pk=P, used.len()=N) therefore reproduces the identical tag, and the ECHO digest/divergence check at node/src/agreement.rs:80-105

## Supporting evidence

PIN-R1-impl-mpc node/src/service.rs:167-192 (stateless signing leaves used/journal unchanged), :232-235 (tag inputs), ff4/src/sign.rs:109-148 (stateless MPC consumes Party randomness), and node/src/agreement.rs:80-105 (echo compares tag plus proposals). Witness: snapshot one live RAM node at (pk=P, used.len()=N); execute /sign_stateless; restore that snapshot and align/bypass Agreement::slot as TASK-027400 specifies. All tags remain SHA256(P||LE64(N)), so the echo cannot identify the rolled-back node despite its old stream cursor. FND-007955 independently records the unchanged state_tag, and FND-007561 distinguishes memory-snapshot rollback from a plain restart.
