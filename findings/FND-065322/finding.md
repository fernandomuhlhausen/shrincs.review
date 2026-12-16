---
id: FND-065322
type: finding
title: ConnectTip marker read adds abort point for coinbase-only blocks when P2MR inactive
summary: GRV-023234 incorrectly claimed a marker-read DB error would abort on a later input read anyway. For a post-BIP34 coinbase-only block with P2MR inactive, ConnectTip's marker read is the only coin-DB read; its failure triggers an abort that would not otherwise occur.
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
baseline: R3
pins:
- pin: PIN-R3-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 3128-3145
  symbol: 'ConnectTip: marker check whenever a mempool exists'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L3128-L3145
- pin: PIN-R3-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2511-2518
  symbol: 'ConnectBlock: marker lookup gated on P2MR activation'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2511-L2518
links:
- type: about
  target: COD-net-node-tripwire-eviction
- type: about
  target: PIN-R3-net-node
- type: cites
  target: GRV-023234
finding_type: discrepancy
claim: The graveyard record GRV-023234's claim 'A database read failure there would abort on the next input read anyway, so the marker check adds no new failure mode' is false for the specific case of a post-BIP34 coinbase-only block when P2MR is not active.
targets:
- COD-net-node-tripwire-eviction
- PIN-R3-net-node
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it corrects a false statement in a graveyard record about failure modes, but the actual defect is narrow (affects only coinbase-only blocks) and does not create a new security property break. It is a discrepancy between documented behavior and actual code paths.
assumptions:
- P2MRHeight is at default INT_MAX (P2MR inactive)
- A valid post-BIP34 coinbase-only block is being connected
- m_mempool is set
- The UTXO database fails specifically on the marker read
evidence: Code analysis shows ConnectTip reads the marker whenever m_mempool is set, with no P2MR activation gate. For a coinbase-only block, ConnectBlock performs no other coin fetches. The absent marker is not negatively cached, so AccessCoin reaches the database. A DB error on this read triggers std::abort via ExecuteBackedWrapper, an abort that would not occur without this read.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-023234 via promoted misalignment MIS-000443. Overturns GRV-023234. No existing FND covers this specific discrepancy.
task: TASK-909722
lease: LSE-045008
misalignment_origin:
  misalignment_id: MIS-000443
  graveyard_id: GRV-023234
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 112592947
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed a marker-read DB error 'would abort on the next input read anyway', but for coinbase-only blocks with P2MR inactive, there is no 'next input read' after ConnectTip's marker access. The activation gate the record called cost-free would remove this read.
---

## What the text says

In `src/validation.cpp` (lines 3128-3145), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed a marker-read DB error 'would abort on the next input read anyway', but for coinbase-only blocks with P2MR inactive, there is no 'next input read' after ConnectTip's marker.

## The issue

The Prior graveyard analysis's claim 'A database read failure there would abort on the next input read anyway, so the marker check adds no new failure mode' is false for the specific case of a post-BIP34 coinbase-only block when P2MR is not active.

## Does it matter

This is a low-severity discrepancy because it corrects a false statement in a graveyard record about failure modes, but the actual defect is narrow (affects only coinbase-only blocks) and does not create a new security property break. It is a discrepancy between documented behavior and actual code paths.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023234`
- **Misalignment ID:** `MIS-000443`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed a marker-read DB error 'would abort on the next input read anyway', but for coinbase-only blocks with P2MR inactive, there is no 'next input read' after ConnectTip's marker access. The activation gate the record called cost-free would remove this read.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-023234 overlooks the path introduced by its own unconditional pre-activation marker read. A coinbase-only post-BIP34 block with P2MR inactive has no transaction inputs whose coins must be read, yet ConnectTip reads the synthetic marker and can abort through the error catcher. Therefore the assertion that a marker-read failure adds no otherwise avoidable abort, or would necessarily recur on input reads, is false. The narrow defect is the graveyard's failure analysis; this does not by itself make fail-stop database handling unsafe.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that the graveyard record's failure-mode claim is false. ConnectTip's marker read (validation.cpp:3135) runs whenever m_mempool is set, with no P2MR activation gate. ConnectBlock's marker check (validation.cpp:2516) is gated by p2mr_active. For a post-BIP34 coinbase-only block with P2MR inactive, ConnectBlock makes UTXO reads (BIP30 check on outputs, coinbase dummy input) but does NOT read the marker. ConnectTip then reads the absent marker AFTER FlushStateToDisk (which may empty the cache). The absent marker is not negatively cached (coins.cpp:61-75 erases placeholder on miss), so AccessCoin (coins.cpp:171) reaches CCoinsViewErrorCatcher::GetCoin (coins.cpp:447) and CCoinsViewDB::GetCoin (txdb.cpp:88). A DB error on this specific read triggers std::abort via ExecuteBackedWrapper (coins.cpp:428-444). Without the marker check, no such abort occurs for this block — the block is already fully connected. The graveyard record's claim that 'a database read failure there would abort on the next input read anyway' is incorrect: there is no next input read after ConnectTip's marker access. This is a real (if narrow) defect in the graveyard record's an | glm-5.3: Confirmed at d8b78453. ConnectTip reads the marker whenever m_mempool is set, no activation gate (validation.cpp:3130-3135); ConnectBlock's lookup is gated (2514-2516); P2MRHeight defaults to INT_MAX (consensus/params.h:116). A post-BIP34 coinbase-only block does no other coin fetch: CheckTxInputs/prevheights/tripwire checks sit behind !IsCoinBase (validation.cpp:2563, 2586, 2628-2635), GetTransactionSigOpCost returns early for coinbase (tx_verify.cpp:153-154), BIP30 loop off with BIP34 active below height 1,983,702 (validation.cpp:2486, 2491). Absent marker not negatively cached (coins.cpp:59-7

## Supporting evidence

At d8b78453, use a valid coinbase-only block after BIP34 activation, P2MRHeight left at its default int maximum, an untripped marker, and m_mempool non-null. Instrument txdb.cpp:88-107 so GetCoin returns its DatabaseError path only when outpoint == GetP2MRTripwireMarker(). ConnectBlock's other marker check is skipped by p2mr_active=false at validation.cpp:2514-2518, and the block has no non-coinbase inputs. ConnectTip nevertheless calls CoinsTip().AccessCoin(marker) at validation.cpp:3130-3135. The absent marker is not negatively cached (coins.cpp:59-72), so AccessCoin (:170-177) reaches txdb. The resulting dbwrapper_error is caught by ExecuteBackedWrapper, which executes callbacks and calls std::abort at coins.cpp:429-450. Repeating without the marker read makes this failing function unreachable for that block, so no subsequent input read is required to produce the same abort.
