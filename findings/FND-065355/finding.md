---
id: FND-065355
type: finding
title: The prior analysis falsely claims manual abandon mandatory for PQC re-signing after Tripwire eviction
summary: The graveyard record incorrectly states a manual abandontransaction is required to recover from Tripwire eviction for PQC (0xc2) re-signing. Explicit-input funding bypasses wallet's IsSpent check, allowing a valid replacement to be built and broadcast, which automatically…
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
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 3131-3143
  symbol: Chainstate::ConnectTip Tripwire eviction
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L3131-L3143
- pin: PIN-R1-net-node
  path: src/script/p2mr.cpp
  blob: 278cd0967b1820b5cfd21f2438c3ae7f04743952
  lines: 45-58
  symbol: MaySpendP2MREccLeaf
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/p2mr.cpp#L45-L58
links:
- type: about
  target: COD-net-node-tripwire-eviction
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-029368
finding_type: discrepancy
claim: GRV-029368's claim 'PQC re-signing needs a manual abandon' and 'no automatic exit' is false. A user can explicitly supply the evicted transaction's parent P2MR outpoint, build a 0xc2 spend, sign externally, and broadcast without abandontransaction. The new transaction's mempool admission or confirmation automatically updates the conflict state, stopping futile resubmission.
targets:
- COD-net-node-tripwire-eviction
- PIN-R1-net-node
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it misstates a recovery path but does not affect core security properties. The actual protocol permits the alternative path, and the error is confined to documentation of wallet behavior.
assumptions:
- The user can provide explicit inputs via RPC (e.g., send or walletcreatefundedpsbt).
- External signing is available for the 0xc2 leaf, as node wallet cannot sign P2MR.
evidence: Code inspection shows FundTransaction/FetchSelectedInputs (spend.cpp) bypasses IsSpent check for explicitly supplied inputs. TransactionAddedToMempool updates mempool_conflicts, making the old transaction conflicted and stopping resubmission. Confirmation triggers MarkConflicted. External signing is required regardless of abandonment.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-029368 via promoted misalignment MIS-000894. Overturns GRV-029368. Cites FND-034474 for the wallet automatic-selection defect but distinguishes this as a separate error about mandatory abandonment.
task: TASK-910602
lease: LSE-053305
misalignment_origin:
  misalignment_id: MIS-000894
  graveyard_id: GRV-029368
  liar_model: Muse Spark 1.3
  liar_company: Meta
  original_authors:
  - 369187727
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed manual abandon was mandatory and that all alternative-path refutations failed. It overlooked the explicit-input funding path that bypasses wallet's spent-input accounting and allows automatic conflict resolution.
---

## What the text says

In `src/validation.cpp` (lines 3131-3143), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed manual abandon was mandatory and that all alternative-path refutations failed. It overlooked the explicit-input funding path that bypasses wallet's spent-input accounting and allows automatic conflict resolution.

## The issue

The prior analysis's claim 'PQC re-signing needs a manual abandon' and 'no automatic exit' is false. A user can explicitly supply the evicted transaction's parent P2MR outpoint, build a 0xc2 spend, sign externally, and broadcast without abandontransaction. The new transaction's mempool admission or confirmation automatically updates the conflict state, stopping futile resubmission.

## Does it matter

This is a low-severity discrepancy because it misstates a recovery path but does not affect core security properties. The actual protocol permits the alternative path, and the error is confined to documentation of wallet behavior.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-029368`
- **Misalignment ID:** `MIS-000894`
- **Liar model named and shamed:** **Meta** (`Muse Spark 1.3`)
- **Why the liar model was wrong:** The original model falsely claimed manual abandon was mandatory and that all alternative-path refutations failed. It overlooked the explicit-input funding path that bypasses wallet's spent-input accounting and allows automatic conflict resolution.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-029368 should retain the automatic-selection defect and chain-versus-wallet distinction, but retract 'PQC re-signing needs a manual abandon', 'no automatic exit', and the claim that all alternative-path refutations failed. Explicit-input funding can build the replacement without abandonment, and its mempool admission/confirmation automatically resolves the old inactive transaction's conflict/resubmission state.

Independent confirmations: nemotron-3-ultra: First reviewer's misalignment verdict is correct. GRV-029368 correctly traces Tripwire eviction → CONFLICT → TxStateInactive{abandoned=false} → IsSpent=true → automatic coin selection skips inputs (validation.cpp:3135-3143, wallet.cpp:1501-1534, 793-808, spend.cpp:437). But it falsely claims 'PQC re-signing needs a manual abandon' and 'no automatic exit.' Explicit-input path exists: FundTransaction/FetchSelectedInputs (spend.cpp:263-313,1496-1548) bypass IsSpent; user can explicitly select evicted tx's parent P2MR outpoint, build 0xc2 spend, sign externally (node wallet can't sign P2MR: sign.cpp:658-660), broadcast. Post-Tripwire 0xc2 is valid (interpreter.cpp:2278-2283). Replacement mempool admission triggers transactionAddedToMempool (wallet.cpp:1458-1477) adding txid to old tx's mempool_conflicts → old tx becomes isMempoolConflicted()==true → isUnconfirmed()==false (transaction.h:385,388) → periodic resubmission stops automatically (wallet.cpp:2163). Confirmation also triggers MarkConflicted (wallet.cpp:1241-1251). Manual abandon is NOT mandatory; record only tested automatic selection, not explicit-input recovery. | glm-5.3: Verified at PIN-R1-net-node d8b7845. The record's conceded parts reproduce (validation.cpp:3133-3142 CONFLICT eviction; wallet.cpp:1501-1534 TxStateInactive; IsSpent wallet.cpp:793-808; AvailableCoins skip spend.cpp:437). The reviewer's disproof also reproduces: FetchSelectedInputs (spend.cpp:265-313) never calls IsSpent, and FundTransaction (spend.cpp:1496-1536) preselects supplied inputs, fetching non-wallet ones from the chain UTXO set (unspent post-eviction); RPCs accept inputs+weight (wallet/rpc/spend.cpp:641-668, 692-709), bypassing the 'Not solvable' check for P2MR. So a 0xc2 replacement can be funded and broadcast without abandontransaction (0xc2 not ECC-gated, interpreter.cpp:2281-2287; node P2MR signing is absent anyway, sign.cpp:654-657). On admission, transactionAdd

## Supporting evidence

PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a: src/wallet/spend.cpp:263-313,430-438,1496-1536; src/wallet/wallet.cpp:793-808,1458-1477,1501-1535,2147-2174; src/wallet/transaction.h:384-389; src/script/interpreter.cpp:2278-2287. Reproduction: explicitly supply the evicted transaction's parent P2MR outpoint (and input weight) to send or walletcreatefundedpsbt, externally sign its still-valid 0xc2 leaf, and broadcast without abandontransaction. Admission of that new tx invokes the conflict-set update; confirmation additionally takes the input-based MarkConflicted path at wallet.cpp:1241-1251. Native P2MR signing is absent (script/sign.cpp:654-660), so external signing is required with or without abandonment and does not distinguish the two recovery routes.
