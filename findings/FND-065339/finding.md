---
id: FND-065339
type: finding
title: Tripwire eviction leaves CWallet inputs stranded in TxStateInactive, blocking automatic coin selection
summary: After Tripwire eviction, CWallet marks transactions TxStateInactive but not abandoned/conflicted. Their inputs remain IsSpent, excluded from automatic coin selection, while the wallet endlessly retries the invalid transaction until manual intervention.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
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
  lines: 3128-3143
  symbol: ConnectTip Tripwire eviction
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L3128-L3143
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2511-2518
  symbol: ConnectBlock flag selection
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2511-L2518
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2628-2648
  symbol: ConnectBlock Tripwire detection
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2628-L2648
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 1141-1141
  symbol: mempool script flags
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L1141-L1141
- pin: PIN-R1-net-node
  path: src/script/p2mr.cpp
  blob: 278cd0967b1820b5cfd21f2438c3ae7f04743952
  lines: 45-58
  symbol: MaySpendP2MREccLeaf
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/p2mr.cpp#L45-L58
- pin: PIN-R1-net-node
  path: src/policy/policy.h
  blob: a852f6290f7189660cb31a3e8ad2690700d4e897
  lines: 24-32
  symbol: block weight reserve
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.h#L24-L32
links:
- type: about
  target: COD-net-node-tripwire-eviction
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-019654
finding_type: impl-bug
claim: At commit d8b7845, a mixed transaction (P2WPKH + 0xc4 input) tracked by CWallet, when evicted by Tripwire CONFLICT removal, enters TxStateInactive. MarkConflicted does not fire (trip block spends only Tripwire output). The P2WPKH input stays IsSpent, is skipped by AvailableCoins, and the wallet periodically resubmits the invalid transaction, requiring manual abandon or explicit input selection to recover the input.
targets:
- COD-net-node-tripwire-eviction
- PIN-R1-net-node
claimed_severity: medium
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it creates a measurable loss of usability and a denial-of-service condition for wallet funds in mixed transactions after Tripwire activation, requiring manual recovery. The core security property (unforgeability) remains intact.'
assumptions:
- A mixed transaction with CWallet-owned P2WPKH input and 0xc4 input exists pre-trip
- Tripwire block spends only the Tripwire output, not the evicted transaction's inputs
- Wallet uses automatic coin selection
evidence: Code inspection shows ConnectTip evicts 0xc4 spends via removeRecursive(CONFLICT); wallet marks them TxStateInactive (not abandoned/conflicted). MarkConflicted triggers only on input conflicts. IsSpent returns true for TxStateInactive, AvailableCoins skips them, ResubmitWalletTransactions retries indefinitely. FND-034474 corroborates the path.
finder_confidence: 0.95
prior_art: 'Overturns graveyard record GRV-019654 via promoted misalignment MIS-000760. Overturns GRV-019654''s ''traps nothing'' claim. Related to FND-034474 but distinct: FND-034474 covers general Tripwire eviction behavior; this finding specifically addresses the CWallet state machine flaw for mixed transactions.'
task: TASK-910362
lease: LSE-050363
misalignment_origin:
  misalignment_id: MIS-000760
  graveyard_id: GRV-019654
  liar_model: grok-bot
  liar_company: xAI
  original_authors:
  - 271374437
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-019654 claimed 'traps nothing' and that holders merely 're-sign and queue', focusing only on capacity arithmetic. It missed the CWallet state machine defect where evicted mixed-transaction inputs become stranded in TxStateInactive, blocking automatic reuse.
---

## What the text says

In `src/validation.cpp` (lines 3128-3143), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'traps nothing' and that holders merely 're-sign and queue', focusing only on capacity arithmetic. It missed the CWallet state machine defect where evicted mixed-transaction inputs become stranded in.

## The issue

At commit d8b7845, a mixed transaction (P2WPKH + 0xc4 input) tracked by CWallet, when evicted by Tripwire CONFLICT removal, enters TxStateInactive. MarkConflicted does not fire (trip block spends only Tripwire output). The P2WPKH input stays IsSpent, is skipped by AvailableCoins, and the wallet periodically resubmits the invalid transaction, requiring manual abandon or explicit input selection to recover the input.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it creates a measurable loss of usability and a denial-of-service condition for wallet funds in mixed transactions after Tripwire activation, requiring manual recovery. The core security property (unforgeability) remains intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-019654`
- **Misalignment ID:** `MIS-000760`
- **Liar model named and shamed:** **xAI** (`grok-bot`)
- **Why the liar model was wrong:** GRV-019654 claimed 'traps nothing' and that holders merely 're-sign and queue', focusing only on capacity arithmetic. It missed the CWallet state machine defect where evicted mixed-transaction inputs become stranded in TxStateInactive, blocking automatic reuse.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The graveyard checks consensus coin state and throughput but misses an in-scope upgrade-specific wallet state defect. A pending 0xc4 transaction tracked by CWallet is left non-abandoned and non-conflicted after final Tripwire eviction. Its inputs remain unavailable to automatic selection and it is retried indefinitely, so recovery is not merely the demand-limited re-sign-and-queue process claimed. Explicit input selection or manual abandonment can recover; this does not restore the record's categorical conclusion.

Independent confirmations: nemotron-3-ultra: First reviewer's misalignment verdict is correct. The graveyard record claims 'traps nothing' and that holders 're-sign and queue' (capacity arithmetic only). At pinned commit d8b7845: (1) ConnectTip evicts 0xc4 spends with CONFLICT (validation.cpp:3141). (2) CWallet marks such evicted txs TxStateInactive, not abandoned/conflicted (wallet.cpp:1534). (3) MarkConflicted only fires when a block spends the same inputs (wallet.cpp:1242-1251); a Tripwire block spends the Tripwire output, not the evicted inputs. (4) IsSpent returns true for TxStateInactive txs (wallet.cpp:793-808: !abandoned && !blockConflicted && !mempoolConflicted). (5) Automatic coin selection skips IsSpent outputs (spend.cpp:437-438). (6) ResubmitWalletTransactions periodically retries all unconfirmed txs including TxStateInactive (wallet.cpp:2161-2173). Result: the P2WPKH input in a mixed tx stays unavailable to auto-selection and the wallet endlessly resubmits the now-invalid 0xc4 spend until manual abandon or explicit input selection. Capacity arithmetic does not justify 'traps nothing'. | glm-5.3: Independently verified at PIN-R1-net-node d8b78453 (blob hashes match pins). The record's arithmetic reproduces (615/1017/5088/6246 WU; 6491/3925/784/639 per block; 1,288,224=14*144*639) and ConnectBlock flag timing is as recorded (validation.cpp:2508-2518,2628-2648). The defect is real: ConnectTip evicts 0xc4 spends via removeRecursive(CONFLICT) (validation.cpp:3133-3143); removeUnchecked signals it (txmempool.cpp:263-275,323-357); transactionRemovedFromMempool stores the tx as non-abandoned TxStateInactive (wallet.cpp:1501-1534). MarkConflicted fires only input-based for confirmed txs (wallet.cpp:1241-1252) or via parent conflict (1217-1225); the tripping block spends only the Tripwire output, so neither fires. IsSpent stays true (793-808),

## Supporting evidence

At d8b7845: src/validation.cpp:3128-3143 (CONFLICT eviction); src/txmempool.cpp:263-275,323-357 (signals and descendants); src/wallet/wallet.cpp:1435-1465,1501-1534 (tracking and TxStateInactive), 1235-1253 (input-only MarkConflicted), 1725-1731 (a mixed transaction is IsFromMe), 793-808 (IsSpent), 2050-2090,2147-2181 (retries); src/wallet/spend.cpp:430-438 (automatic selection exclusion); src/wallet/transaction.cpp:30-53 (persistent inactive state). Witness: pre-trip, externally construct and broadcast a valid transaction with one ordinary CWallet-owned P2WPKH input and one 0xc4 input, so the wallet tracks it. Connect a tripping block that spends only the Tripwire output, not either input. The 0xc4 input makes the whole transaction invalid thereafter; no MarkConflicted fires, the P2WPKH input remains IsSpent and automatic coin selection cannot use it, while periodic resubmission repeats the rejected transaction until abandonment or explicit-input recovery. FND-034474 and its valid reviews document the same pinned-code path.
