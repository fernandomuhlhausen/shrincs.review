---
id: FND-065273
type: finding
title: Non-miner can atomically combine Tripwire spend and victim spend in a single multi-input transaction
summary: The graveyard record incorrectly claimed atomic steal-and-trip is impossible for non-miners, overlooking that a single transaction with both a Tripwire input and a victim 0xc4 input validates atomically under pre-trip flags, preventing miner reordering.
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
  path: doc/p2mr-pqc.md
  lines: 196-210
  symbol: The Tripwire
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L196-L210
links:
- type: about
  target: SPC-net-node-p2mr-tripwire
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-020468
finding_type: sec
claim: A non-miner can construct a single transaction containing both an input spending the fixed Tripwire output and an input spending a victim output via 0xc4 scripts; this transaction validates atomically under pre-trip script flags, and a miner cannot split or reorder its inputs across blocks.
targets:
- SPC-net-node-p2mr-tripwire
- PIN-R1-net-node
claimed_severity: high
severity_argument: This is a medium severity defect because it represents a spec/implementation discrepancy where a claimed security property (non-miner inability to atomically combine actions) is incorrect, creating a measurable difference in adversarial capability under the protocol's normal use.
assumptions:
- The adversary controls a valid signature for the Tripwire output's 0xc4 leaf.
- The adversary controls a valid signature for a victim output's 0xc4 leaf.
- The transaction is submitted before any Tripwire marker exists in the UTXO set.
evidence: Code inspection shows ConnectBlock fixes script flags per block based on pre-block UTXO state. SCRIPT_VERIFY_P2MR_ECC_DISABLED is only added if the Tripwire is already tripped. A transaction with both inputs validates under the same enabled flags, and the Tripwire marker is added only after the entire block's validation. Singleton transaction acceptance is explicitly supported.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-020468 via promoted misalignment MIS-000774. Overturns GRV-020468, which falsely claimed atomicity was impossible due to package topology restrictions.
task: TASK-910382
lease: LSE-050619
misalignment_origin:
  misalignment_id: MIS-000774
  graveyard_id: GRV-020468
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-020468 incorrectly assumed the only path was multi-transaction packages requiring child-with-parents topology, missing the single-transaction multi-input path where all inputs are validated atomically under a single set of script flags.
---

## What the text says

In `doc/p2mr-pqc.md` (lines 196-210), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed the only path was multi-transaction packages requiring child-with-parents topology, missing the single-transaction multi-input path where all inputs are validated atomically under a single set of script flags.

## The issue

A non-miner can construct a single transaction containing both an input spending the fixed Tripwire output and an input spending a victim output via 0xc4 scripts; this transaction validates atomically under pre-trip script flags, and a miner cannot split or reorder its inputs across blocks.

## Does it matter

This is a medium severity defect because it represents a spec/implementation discrepancy where a claimed security property (non-miner inability to atomically combine actions) is incorrect, creating a measurable difference in adversarial capability under the protocol's normal use.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020468`
- **Misalignment ID:** `MIS-000774`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** GRV-020468 incorrectly assumed the only path was multi-transaction packages requiring child-with-parents topology, missing the single-transaction multi-input path where all inputs are validated atomically under a single set of script flags.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-020468 considered only separate parent/child transactions. A non-miner can instead put the Tripwire spend and one or more 0xc4 spends in the same transaction, signed for their respective input indices. The defect is the graveyard record's omitted singleton/multi-input path: it should distinguish miner-controlled inclusion (still not guaranteed) from atomic execution (available in one transaction).

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. In ConnectBlock (validation.cpp:2508-2648 @ d8b7845), script flags are fixed at block start (L2509). SCRIPT_VERIFY_P2MR_ECC_DISABLED is only added if the Tripwire was ALREADY tripped before this block (L2516-2518, IsP2MRTripwireTripped checks pre-block UTXO). All transactions in the tripping block validate under pre-trip flags (L2606-2626). The Tripwire spend is detected only AFTER validation (L2628-2635), and the marker is added AFTER the block (L2643-2648). interpreter.cpp:2285-2291 rejects 0xc4 spends only under ECC_DISABLED flag. Therefore a single transaction with both a Tripwire input and a victim 0xc4 input validates atomically: both inputs run under enabled flags, and the miner cannot split a single transaction's inputs across blocks. AcceptPackage explicitly supports singleton packages (L1635-1637), and ProcessTransaction accepts single transactions (L4523-4534). The graveyard record's claim that 'AcceptPackage requires IsChildWithParents' and 'miners can split parent thefts into H-1 and Tripwire into H' only applies to multi-transaction packages, not the overlooked singleton/multi-input path. | glm-5.3: Reproduced at PIN-R1-net-node d8b7845. ConnectBlock fixes script flags once per block from pre-trip state: validation.cpp:2509, 2516 (IsP2MRTripwireTripped(view)=HaveCoin(marker), 2264-2267), 2518 (ECC_DISABLED only if already tripped). Script checks run at 2606-2626 under those fixed flags; a Tripwire prevout only sets local bool trips_tripwire (2628-2635) and the marker is added after the whole block loop (2643-2644). interpreter.cpp:2285-2291 fails 0xc4 only under SCRIPT_VERIFY_P2MR_ECC_DISABLED. So one pre-trip transaction with both a Tripwire input and victim 0xc4 inputs is atomic: all inputs validate under the same enabled flags, it confirms in full or not at all, and no miner can split or reorder its inputs. doc/p2mr-pqc.md:196-199 ('the block tha

## Supporting evidence

At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a: src/validation.cpp:2508-2518,2606-2644 and src/script/interpreter.cpp:2285-2291. Reproduction under the question's CRQC assumption: before any trip, construct T with (1) an input spending the fixed Tripwire output through its 0xc4 leaf and (2) an input spending a target through another 0xc4 leaf; create valid signatures for each input under the normal transaction sighash and pay the proceeds to the submitter. Submit T as a single transaction, not a package, and place T in block H. Both input scripts execute before the Tripwire marker exists; the detector finds the Tripwire prevout and adds the marker only afterward. If T is omitted, neither effect occurs; if included, both occur, so it cannot be split across H-1/H or reordered against itself. Singleton acceptance is also explicit at src/validation.cpp:1635-1650,4523-4534.
