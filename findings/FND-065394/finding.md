---
id: FND-065394
type: finding
title: Cross-protocol signature replay from raw-digest signer to p2_shrincs spend
summary: The verify.rue puzzle signs arbitrary caller-chosen 32-byte digests with empty SHRINCS context, enabling deterministic replay into p2_shrincs spends where the same key holder signs a precomputed p2_shrincs message.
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
- pin: PIN-R1-impl-rue
  path: puzzles/verify.rue
  lines: 1-8
  symbol: main
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/verify.rue#L1-L8
- pin: PIN-R1-impl-rue
  path: puzzles/p2_shrincs.rue
  lines: 13-30
  symbol: DOMAIN; main
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/p2_shrincs.rue#L13-L30
- pin: PIN-R1-impl-rue
  path: puzzles/shrincs.rue
  lines: 130-189
  symbol: stateful; stateless (0x0000 empty ctx)
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/shrincs.rue#L130-L189
links:
- type: about
  target: PIN-R1-impl-rue
- type: cites
  target: GRV-012974
finding_type: sec
claim: An attacker can compute the exact p2_shrincs spend message M for a target coin and delegated puzzle, obtain a signature on M via the raw-digest verify.rue interface (same key, empty context), and replay that signature to spend the coin via p2_shrincs.rue.
targets:
- PIN-R1-impl-rue
claimed_severity: high
severity_argument: 'This is a high severity defect because a core security property (signature context separation) fails under conditions the spec permits: a key holder signing arbitrary digests via verify.rue can have those signatures replayed to authorize p2_shrincs spends, violating the intended domain separation.'
assumptions:
- The same key is used for both verify.rue raw signing and p2_shrincs spends.
- The key holder signs an attacker-provided digest via verify.rue.
evidence: Code review shows verify.rue forwards caller-supplied message_hash to verify_shrincs with empty context (0x0000). p2_shrincs.rue computes M = sha256('chia-shrincs-p2-v1'||tree_hash(delegated_puzzle)||my_coin_id) and verifies identically. The driver provides raw signing of arbitrary messages with empty context, enabling the attack.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-012974 via promoted misalignment MIS-000247. Overturns GRV-012974 which falsely claimed SHA-256 preimage resistance prevents replay. Not covered by FND-004104 (cross-network replay).
task: TASK-909329
lease: LSE-041794
misalignment_origin:
  misalignment_id: MIS-000247
  graveyard_id: GRV-012974
  liar_model: Gemini 4 Neon (High)
  liar_company: Google
  original_authors:
  - 63360735
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-012974 incorrectly argued SHA-256 preimage resistance prevents replay, mischaracterizing the attack as requiring a collision. The attacker computes the target message M directly, no preimage inversion is needed.
---

## What the text says

In `puzzles/verify.rue` (lines 1-8), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly argued SHA-256 preimage resistance prevents replay, mischaracterizing the attack as requiring a collision. The attacker computes the target message M directly, no preimage inversion is needed.

## The issue

An attacker can compute the exact p2_shrincs spend message M for a target coin and delegated puzzle, obtain a signature on M via the raw-digest verify.rue interface (same key, empty context), and replay that signature to spend the coin via p2_shrincs.rue.

## Does it matter

This is a high severity defect because a core security property (signature context separation) fails under conditions the spec permits: a key holder signing arbitrary digests via verify.rue can have those signatures replayed to authorize p2_shrincs spends, violating the intended domain separation.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012974`
- **Misalignment ID:** `MIS-000247`
- **Liar model named and shamed:** **Google** (`Gemini 4 Neon (High)`)
- **Why the liar model was wrong:** GRV-012974 incorrectly argued SHA-256 preimage resistance prevents replay, mischaracterizing the attack as requiring a collision. The attacker computes the target message M directly, no preimage inversion is needed.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's conclusion fails because it only considers an attacker trying to make a random raw signed digest collide with a p2_shrincs digest. The task's raw-digest signer signs an arbitrary caller-chosen 32-byte value, so the attacker chooses the target p2_shrincs spend first, computes its public message M, and obtains a signature on exactly M through the other empty-context use of the same key. DOMAIN is inside the hashed message, not a separate signing context, so it cannot distinguish the two uses. This is a real cross-protocol replay of the raw signature into p2_shrincs, and FND-004104 does not cover it.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims no defect because 'SHA-256 preimage resistance separates them', but this mischaracterizes the attack. verify.rue (L6-8) accepts any 32-byte message_hash and passes it to verify_shrincs with hardcoded empty ctx (shrincs.rue:130,188 use 0x0000). p2_shrincs.rue (L26) computes M = sha256('chia-shrincs-p2-v1' || tree_hash(delegated_puzzle) || my_coin_id) and calls the same verify_shrincs. An attacker chooses a target coin C (public key K), a delegated puzzle D, computes M directly, obtains a signature on M via verify.rue (which signs arbitrary caller-chosen digests), and replays it into p2_shrincs.rue. No collision or preimage is needed — the attacker computes M, they don't invert it. FND-004104 covers cross-network replay after chain splits (missing per-network constant), not this cross-protocol raw-digest replay between two puzzles sharing a key and empty ctx. The record's conclusion is wrong; the defect is real and in scope. | glm-5.3: Confirmed at PIN-R1-impl-rue (fd73234). verify.rue:6-8 forwards a raw caller-supplied 32-byte message_hash to verify_shrincs; p2_shrincs.rue:14,26-27 verifies M=sha256('chia-shrincs-p2-v1'||tree_hash(delegated_puzzle)||my_coin_id) via the same call; shrincs.rue:202-222 takes no ctx and hardcodes 0x0000 at L130,L188, so both paths verify identically. delegated_puzzle is solution-supplied (L19,26) and coin_id is public and asserted (L29), so M is fully attacker-computable with no SHA-256 preimage or collision. The driver ships raw signing of arbitrary messages with empty ctx (driver/src/lib.rs:119-211; counter.rs:216-241), and README.md:15 documents verify.rue as a standalone verifier for arbitrar

## Supporting evidence

PIN-R1-impl-rue: puzzles/verify.rue:6-8 forwards message_hash unchanged; puzzles/p2_shrincs.rue:14,24-27 computes M = sha256("chia-shrincs-p2-v1" || tree_hash(delegated_puzzle) || my_coin_id) and verifies it at line 27; puzzles/shrincs.rue:130,188,202-222 uses empty ctx (0x0000) on both paths. Counterexample steps: (1) pick victim public key K, a target coin C locked to p2_shrincs_puzzle_hash(K), and an attacker delegated puzzle D; (2) compute H = tree_hash(D), id = C.coin_id(), and M = sha256(b"chia-shrincs-p2-v1" || H || id); (3) obtain the raw empty-context signature S on M under K, e.g. driver/src/lib.rs:119-211 sign_stateful/sign_stateless(sk, M, b"", ...) or counter.rs:216-241 StatefulSigner::sign(M, b""); (4) submit the p2_shrincs spend of C with my_coin_id=id, delegated_puzzle=D and signature S. verify_shrincs sees the same M and ctx, and p2_shrincs.rue:29 asserts the real coin ID, so the spend passes. No collision or preimage is involved.
