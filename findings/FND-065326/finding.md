---
id: FND-065326
type: finding
title: Incorrect lower bound for altstack pair-swapping cost in Bitcoin script
summary: A graveyard record claimed swapping (sig, pk) pairs via OP_TOALTSTACK/OP_FROMALTSTACK requires >=4-5 extra opcode bytes per check. A concrete counterexample shows it requires only 2 altstack bytes per check (4 total bytes/check).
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
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 791-806
  symbol: OP_TOALTSTACK and OP_FROMALTSTACK
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L791-L806
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 870-878
  symbol: OP_2SWAP
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L870-L878
links:
- type: about
  target: COD-net-node-p2mr-checksig
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-checksignature
- type: about
  target: SPC-checksigmux-0xc2
- type: cites
  target: GRV-011359
finding_type: discrepancy
claim: The lower bound for the extra opcode-byte cost per check when alternating two distinct (sig, pk) pairs using OP_TOALTSTACK/OP_FROMALTSTACK is 2 bytes (for altstack moves), not >=4-5 bytes as claimed in GRV-011359.
targets:
- COD-net-node-p2mr-checksig
- PIN-R1-net-node
- COD-net-node-p2mr-checksignature
- SPC-checksigmux-0xc2
claimed_severity: medium
severity_argument: This is a low-severity discrepancy. It is a measurable error in a claimed script cost bound, but the error is small (2-3 bytes) and does not affect any core security property, consensus, or interoperability.
assumptions:
- The Bitcoin script interpreter semantics are as defined in the pinned code.
- The script pattern for alternating checks of two distinct key pairs is as described.
evidence: 'The counterexample script cycle: OP_2DUP OP_CHECKSIGVERIFY OP_TOALTSTACK OP_TOALTSTACK OP_2DUP OP_CHECKSIGVERIFY OP_FROMALTSTACK OP_FROMALTSTACK. This performs two checks using 8 total script bytes (4 for altstack moves), falsifying the >=8-10 extra byte claim. The semantics of the involved opcodes are verified in the pinned interpreter code.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011359 via promoted misalignment MIS-000509. Overturns GRV-011359. No existing FND covers this specific cost-bound error.
task: TASK-909903
lease: LSE-045899
misalignment_origin:
  misalignment_id: MIS-000509
  graveyard_id: GRV-011359
  liar_model: gemini-4-hydrogen
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011359 falsely claimed that using the LIFO altstack to swap pairs inherently requires >=4-5 extra opcode bytes per check due to order handling. It was wrong because a simple cycle of two TOALTSTACK and two FROMALTSTACK operations, without extra moves, correctly preserves order and achieves the swap.
---

## What the text says

In `src/script/interpreter.cpp` (lines 791-806), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed that using the LIFO altstack to swap pairs inherently requires >=4-5 extra opcode bytes per check due to order handling. It was wrong because a simple cycle.

## The issue

The lower bound for the extra opcode-byte cost per check when alternating two distinct (sig, pk) pairs using OP_TOALTSTACK/OP_FROMALTSTACK is 2 bytes (for altstack moves), not >=4-5 bytes as claimed in the prior analysis.

## Does it matter

This is a low-severity discrepancy. It is a measurable error in a claimed script cost bound, but the error is small (2-3 bytes) and does not affect any core security property, consensus, or interoperability.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011359`
- **Misalignment ID:** `MIS-000509`
- **Liar model named and shamed:** **Google** (`gemini-4-hydrogen`)
- **Why the liar model was wrong:** GRV-011359 falsely claimed that using the LIFO altstack to swap pairs inherently requires >=4-5 extra opcode bytes per check due to order handling. It was wrong because a simple cycle of two TOALTSTACK and two FROMALTSTACK operations, without extra moves, correctly preserves order and achieves the swap.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record answers the requested minimum with a false lower bound. A concrete two-check cycle alternates the pairs using only OP_TOALTSTACK OP_TOALTSTACK after one check and OP_FROMALTSTACK OP_FROMALTSTACK after the other: 2 altstack bytes per check (4 bytes/check including OP_2DUP OP_CHECKSIGVERIFY). The qualitative preference for OP_2SWAP survives, but the claimed >=4-5 extra-byte minimum and its LIFO justification do not.

Independent confirmations: nemotron-3-ultra: The graveyard record claims altstack pair-swapping requires >=4-5 extra opcodes/check vs OP_2SWAP's 1 byte. The first reviewer's counterexample shows a 2-check cycle using only 2 altstack bytes/check (4 bytes/check total including OP_2DUP OP_CHECKSIGVERIFY). Trace at PIN-R1-net-node src/script/interpreter.cpp:791-806 (OP_TOALTSTACK/OP_FROMALTSTACK move one item each), :819-829 (OP_2DUP duplicates top pair), :1173-1195 (OP_CHECKSIGVERIFY consumes duplicated pair), :870-878 (OP_2SWAP). Starting main=[S2,K2,S1,K1] alt=[]: 2DUP CSV (check 1); TOALTSTACK TOALTSTACK -> main=[S2,K2] alt=[K1,S1]; 2DUP CSV (check 2); FROMALTSTACK FROMALTSTACK -> restored. Two checks cost 8 bytes total (4 altstack), not >=8-10 extra. The record's LIFO justification ("plus order/swap handling") is wrong: LIFO naturally restores order with no extra ops. Defect is real, in scope, and changes the null-result conclusion. | kimi-k3.1-pro: At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, OP_2DUP copies the top pair (src/script/interpreter.cpp:819-829), and successful OP_CHECKSIGVERIFY pops the copied sig/pubkey and its true result (:1173-1195). From main [S2,K2,S1,K1], the cycle `2DUP CHECKSIGVERIFY; TOALTSTACK TOALTSTACK; 2DUP CHECKSIGVERIFY; FROMALTSTACK FROMALTSTACK` checks K1 then K2 and restores the initial main stack with an empty altstack. TOALTSTACK twice leaves main [S2,K2], alt [K1,S1]; pair 2 stays on main, so no extra moves or reordering of it are needed; FROMALTSTACK twice restores pair 1 in order. This follows the one-item move semantics at :791-806. Each opcode is one byte (src/script/script.h:115-122,191-192): 8 bytes for 2 checks = 4 B/check total, including 2 B/check of altstack movement, falsifying the record's central >=4-5 extra B/check answer. A repeated `2DUP CHECKSIGVERIFY 2SWAP` checks alternating pairs for 3 B/check because 2SWAP exchanges the top pairs (:870-878), so only the relative-co

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp: OP_TOALTSTACK/OP_FROMALTSTACK at :791-806 each move one item; OP_2DUP at :819-829 copies the top pair; OP_CHECKSIGVERIFY at :1173-1195 consumes the duplicated pair. Counterexample cycle, main bottom-to-top [S2,K2,S1,K1], alt []: 2DUP CSV -> [S2,K2,S1,K1]; TOALT TOALT -> main [S2,K2], alt [K1,S1]; 2DUP CSV -> main [S2,K2], alt [K1,S1]; FROMALT FROMALT -> main [S2,K2,S1,K1], alt []. Two checks cost 8 script bytes total, including 4 altstack bytes. OP_2SWAP at :870-878 is a separate 1-byte-per-check alternative.
