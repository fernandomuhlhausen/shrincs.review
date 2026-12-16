---
id: FND-065308
type: finding
title: Option B un-trip sweep cost is O(N log N), not O(N) as claimed in the prior analysis
summary: GRV-024463 incorrectly claimed the un-trip sweep adds one linear mapTx walk. Option B's prescribed batched GetDescendantsUnion sorts candidates (O(M log M)) and removeUnchecked performs logarithmic map erases (O(D log N)), making total cost O(N log N) for N singleton hybrids.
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
- pin: PIN-R4-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 304-397
  symbol: Chainstate::MaybeUpdateMempoolForReorg and its filter_final_and_mature predicate
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L304-L397
- pin: PIN-R4-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2241-2266
  symbol: Chainstate::DisconnectBlock marker removal and IsP2MRTripwireTripped
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2241-L2266
- pin: PIN-R4-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 3132-3143
  symbol: 'Chainstate::ConnectTip trip-on eviction: entryAll scan, then removeRecursive per ECC-leaf spend'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L3132-L3143
- pin: PIN-R4-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 184-210
  symbol: 'The Tripwire: trip rule, UTXO-set record, and what the mempool drops on a trip'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L184-L210
links:
- type: about
  target: COD-net-node-tripwire-eviction
- type: about
  target: PIN-R4-net-node
- type: cites
  target: GRV-024463
finding_type: math
claim: 'The computational cost characterization in GRV-024463 for Option B''s un-trip sweep is incorrect: it is O(N log N) in the witness scenario (N singleton 0x03/0x07 hybrids), not the claimed O(N).'
targets:
- COD-net-node-tripwire-eviction
- PIN-R4-net-node
claimed_severity: medium
severity_argument: 'This is a low-severity math discrepancy: it corrects a claimed asymptotic bound but does not affect core security properties or create a plausible path to a broken property. The corrected cost remains within acceptable operational margins.'
assumptions:
- The witness scenario involves N singleton hybrid spends with invalid P-521 slices accepted while tripped.
- Option B remediation is implemented as prescribed in FND-032950.
- mapNextTx and mapTx are implemented as std::map-backed structures.
evidence: FND-032950:336-338 prescribes Option B sweep via batched GetDescendantsUnion + DoWork. Code inspection shows GetDescendantsUnion sorts M candidates (O(M log M)) and removeUnchecked performs O(log N) map erases per input. For N singleton hybrids (M=D=N), total cost is O(N log N), contradicting GRV-024463's linear claim.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-024463 via promoted misalignment MIS-000330. Overturns GRV-024463. Not covered by any existing FND.
task: TASK-909540
lease: LSE-043313
misalignment_origin:
  misalignment_id: MIS-000330
  graveyard_id: GRV-024463
  liar_model: deepseek-v4.1-flash-weightless
  liar_company: DeepSeek
  original_authors:
  - 46291310
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-024463 falsely claimed the un-trip sweep 'adds one more mapTx walk' with 'cost linear in pool size per un-trip'. It incorrectly analyzed only a simple linear scan, ignoring the logarithmic sorting and map erase operations prescribed by Option B.
---

## What the text says

In `src/validation.cpp` (lines 304-397), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the un-trip sweep 'adds one more mapTx walk' with 'cost linear in pool size per un-trip'. It incorrectly analyzed only a simple linear scan, ignoring the logarithmic.

## The issue

The computational cost characterization in the prior analysis for Option B's un-trip sweep is incorrect: it is O(N log N) in the witness scenario (N singleton 0x03/0x07 hybrids), not the claimed O(N).

## Does it matter

This is a low-severity math discrepancy: it corrects a claimed asymptotic bound but does not affect core security properties or create a plausible path to a broken property. The corrected cost remains within acceptable operational margins.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-024463`
- **Misalignment ID:** `MIS-000330`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-weightless`)
- **Why the liar model was wrong:** GRV-024463 falsely claimed the un-trip sweep 'adds one more mapTx walk' with 'cost linear in pool size per un-trip'. It incorrectly analyzed only a simple linear scan, ignoring the logarithmic sorting and map erase operations prescribed by Option B.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-024463 conflates the candidate-enumeration pass with the complete re-verify-and-evict remediation. A separate linear scan is real, but Option B also sorts rejected candidates and performs logarithmic map erases for descendants. With N invalid singleton hybrids, both sets have size N and the total is O(N log N). The correct answer should replace the claimed C*O(N) cycle bound by C*O(N+M log M+D log N) (O(C*N log N) in this witness), while retaining the no-reorg-depth-multiplier and no-quadratic conclusions.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. GRV-024463 analyzes a simple linear-scan sweep (one extra mapTx walk over the existing two in removeForReorg), but Option B in FND-032950:336-338 explicitly prescribes 'sweep/re-verify all 0x03/0x07 mempool transactions (via batched GetDescendantsUnion + DoWork)'. GetDescendantsUnion at txgraph.cpp:2526 sorts M candidate clusters in O(M log M). removeUnchecked at txmempool.cpp:285 erases from mapNextTx (indirectmap backed by std::map, indirectmap.h:26,42) at O(log N) per input, and at :304 erases from mapTx at O(log N). For N singleton 0x03/0x07 hybrids (M=D=N), the sweep costs O(N + N log N + N log N) = O(N log N), not the claimed strict O(N). The graveyard record's 'three walks where there are two' model describes a different (simpler) sweep than Option B prescribes. The anti-quadratic and no-prerequisite conclusions survive, but the specific O(N) cost claim and 'one more mapTx walk' characterization are wrong for Option B. | glm-5.3: Confirmed at d8b78453 (/work/pins/PIN-R1-net-node, HEAD verified). GRV-024463's load-bearing claim - sweep 'adds one more mapTx walk', 'cost is linear in pool size per un-trip', 'cycles times O(|M|)' - analyzes only the scan. But TASK-909275 conditions on Option B, which FND-032950 finding.md:336-338 prescribes as sweep/re-verify 'via batched GetDescendantsUnion + DoWork' (evicting failures), with cost model O(N+M log M+D log N) already at :327. Code: GetDescendantsUnion sorts the M matches (txgraph.cpp:2526, O(M log M)); removeUnchecked erases mapNextTx per input and mapTx.erase (txmempool.cpp:284-285,304); mapNextTx is a std::map-backed indirectmap (txmempool.h:296, indirectmap.h:24-27), so O(D log N); removeForReorg shape txmempool.cpp:360-386 as described. Witness reproduces: while tripped, admission sets SCRIPT_VER

## Supporting evidence

At d8b78453, Option B is specified in findings/FND-032950/finding.md:336-338 as sweep/re-verify plus batched GetDescendantsUnion and DoWork; its existing cost model is :327. Source paths: src/txgraph.cpp:2503-2532 (candidate translation and sort, especially :2525-2531), src/txmempool.cpp:263-305 (removeUnchecked and mapNextTx erases), :360-385 (batched removeForReorg shape), src/indirectmap.h:24-43 (std::map implementation). Counterexample sequence: fill the tripped mempool with N singleton hybrid spends having e=0^132 (accepted only while the proposed P-521 skip is active); disconnect the unique tripping block H (validation.cpp:2253-2256 removes its marker); re-verification now rejects all N. Then M=D=N, forcing an N-element candidate sort and N logarithmic removals before any surviving-entry pass. This does not create a nested mempool scan and does not invoke ConnectTip's trip-on loop (validation.cpp:3135-3142).
