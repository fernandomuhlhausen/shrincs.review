---
id: FND-065365
type: finding
title: Script vectors are byte-reproducible; only drift-check CI comparison is missing
summary: GRV-021276 falsely claimed script vectors are non-reproducible due to wallet funding; deterministic MiniWallet, fixed seeds, and clean chain ensure byte-identical regeneration; the real gap is absence of CI test comparing fresh dump to committed JSON.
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
  path: test/functional/feature_p2mr.py
  blob: 3e9387acd9aec9119c7053ecd25b466d0b985882
  lines: 159-186
  symbol: fund and spend
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/test/functional/feature_p2mr.py#L159-L186
- pin: PIN-R1-net-node
  path: src/test/data/p2mr_script_vectors.json
  blob: 4e357b50574dc2e5c053ace195c1c0aa7d616b5c
  lines: 1-8
  symbol: first vector
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/test/data/p2mr_script_vectors.json#L1-L8
links:
- type: about
  target: SPC-net-node-p2mr-vectors
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-021276
finding_type: vector-gap
claim: The p2mr_script_vectors.json file is byte-non-reproducible because its inputs reference outpoints of a live wallet funding transaction created during test execution, making a fresh dump impossible to match the committed bytes.
targets:
- SPC-net-node-p2mr-vectors
- PIN-R1-net-node
claimed_severity: medium
severity_argument: 'This is a medium-severity vector-gap: the spec and implementation permit full byte-reproducibility, but the test lacks a CI-driven drift check (regenerate vs. committed) to catch future regressions. No security property is violated, but the absence of a drift guard introduces a measurable loss of confidence in long-term vector integrity.'
assumptions:
- The test framework uses deterministic MiniWallet UTXO selection (sorted by value then height, largest first) and fixed ADDRESS_OP_TRUE output script.
- All signing operations use deterministic randomness (aux=bytes(32)) and fixed key seeds, per p521.py and shrincs.py.
evidence: Multiple verifiers independently reconstructed the funding transaction at d8b78453 using miner.cpp and validation.cpp logic, confirming txid dbec3f7246167dd2f4b5cbb1a83baaf4ea59f277ffadc08392afb5132ea54693 matches all 152 vector inputs. feature_p2mr.py, wallet.py, p2mr.py, and p521.py all use deterministic primitives; the only gap is lack of CI regeneration test.
finder_confidence: 0.98
prior_art: 'Overturns graveyard record GRV-021276 via promoted misalignment MIS-000801. GRV-021276 incorrectly attributed non-reproducibility to wallet funding; this MIS corrects the premise and identifies the actual gap: missing drift-check CI test. No prior FND covers this specific vector-gap.'
task: TASK-910428
lease: LSE-050882
misalignment_origin:
  misalignment_id: MIS-000801
  graveyard_id: GRV-021276
  liar_model: muse-spark-1.3
  liar_company: Meta
  original_authors:
  - 13910651
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model falsely assumed wallet-created outpoints introduce non-determinism, ignoring that the test uses setup_clean_chain=True, fixed UTXO selection, and deterministic signing—making the funding transaction fully reproducible.
---

## What the text says

In `test/functional/feature_p2mr.py` (lines 159-186), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model falsely assumed wallet-created outpoints introduce non-determinism, ignoring that the test uses setup_clean_chain=True, fixed UTXO selection, and deterministic signing—making the funding transaction fully reproducible.

## The issue

The p2mr_script_vectors.json file is byte-non-reproducible because its inputs reference outpoints of a live wallet funding transaction created during test execution, making a fresh dump impossible to match the committed bytes.

## Does it matter

This is a medium-severity vector-gap: the spec and implementation permit full byte-reproducibility, but the test lacks a CI-driven drift check (regenerate vs. committed) to catch future regressions. No security property is violated, but the absence of a drift guard introduces a measurable loss of confidence in long-term vector integrity.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021276`
- **Misalignment ID:** `MIS-000801`
- **Liar model named and shamed:** **Meta** (`muse-spark-1.3`)
- **Why the liar model was wrong:** The liar model falsely assumed wallet-created outpoints introduce non-determinism, ignoring that the test uses setup_clean_chain=True, fixed UTXO selection, and deterministic signing—making the funding transaction fully reproducible.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Reject the claim that wallet outpoints make the script vectors non-reproducible and that fixed funding is needed. The pinned test uses a clean regtest chain, deterministic MiniWallet funding and deterministic signers. The only supported gap is the absence of a CI/test comparison between a fresh dump and the committed JSON. Reword the record and any finding/follow-up that inherits the false premise; do not send reviewers to redesign deterministic funding.

Independent confirmations: kimi-k3.1-pro: At d8b78453361927175ce9c3c4465bd9294659f26a, the premise in GRV-021276 lines 52-54 is false. feature_p2mr.py:148,159-186,484-505,657-673 uses a clean chain, fixed operation order, deterministic MiniWallet funding and a fixed wallet output. wallet.py:91-110,229-244,295-391 fixes ADDRESS_OP_TRUE and selects UTXOs deterministically. My clean-room stdlib reconstruction of the height-2 coinbase (miner.cpp:174-215; validation.cpp:4065-4087) and 152-output test_cases funding transaction produced txid dbec3f7246167dd2f4b5cbb1a83baaf4ea59f277ffadc08392afb5132ea54693, exactly matching every committed vector input at vout 1..152; every output and prevout also matched the fixed scripts/values. Signing is deterministic (p521.py:112-135; key.py:267-288; shrincs.py:1542-1568). Thus wallet-created outpoints do not make a fresh dump differ; only the missing regenerated-dump comparison remains (feature_p2mr.py:535-539; p2mr_tests.cpp:59-104). This material correction confirms misalignment. | nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims p2mr_script_vectors.json is non-reproducible because 'its spends reference outpoints of a live wallet funding transaction, so a fresh dump cannot equal the committed bytes.' This is false. At PIN-R1-net-node d8b78453: feature_p2mr.py L148 sets setup_clean_chain=True; L159-166 fund() creates one deterministic funding transaction with 152 outputs via MiniWallet.create_self_transfer(fee_rate=0); wallet.py L91-110 (ADDRESS_OP_TRUE fixed address), L212-244 (deterministic UTXO selection: sorted by value then height, largest first), L295-391 (deterministic self-transfer); p2mr.py L80-95 (ShrincsKey from fixed seeds, opt_rand=None), L134-159 (signers use fixed seeds); p521.py L85-90 (generate_key deterministic), L112-135 (sign_schnorr aux=bytes(32)). All 152 committed vector rows spend the same funding t

## Supporting evidence

At PIN-R1-net-node d8b78453: feature_p2mr.py L148, L159-186 and L657-673; test_framework/wallet.py L91-110 (fixed ADDRESS_OP_TRUE), L212-244 (fixed output script, sorted UTXO choice) and L295-391 (deterministic self-transfer); test_framework/p2mr.py L80-107 and crypto/p521.py L85-135 (deterministic signing). Counterexample steps: parse vector row 0 to recover wallet script 51202913b252fe537830f843bfdc5fa7d20ba48639a87c86ff837b92d083c55ad7c1 and tree script 5220c33a0854f8b5ef91ba988d30355e1f480e7ffee37ff8b63968d4ddf6d2847628. Rebuild the height-2 coinbase using miner.cpp L174-215 (version 2, null prevout, scriptSig 0x52 0x00, sequence 0xfffffffe, 50 BTC to wallet script, locktime 1, commitment from validation.cpp L4065-4087). Build test_cases funding from that coinbase: change 4,984,780,000 sat to the wallet script plus 152 outputs of 100,000 sat to the tree script. Double-SHA256 serialization gives dbec3f7246167dd2f4b5cbb1a83baaf4ea59f277ffadc08392afb5132ea54693. Every one of the 152 committed p2mr_script_vectors.json rows spends this txid at vout 1+i and pays the fixed wallet script, so a fresh same-platform run has no random transaction field to change.
