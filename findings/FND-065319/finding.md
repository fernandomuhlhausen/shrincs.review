---
id: FND-065319
type: finding
title: RecentRejectsFilter rollover permits multiple downloads of same invalid 0xc4 spend per tip
summary: 'GRV-008371''s unconditional ''once per tip'' bound is false: the CRollingBloomFilter evicts entries after 120k-180k later insertions, allowing the same invalid 0xc4 spend to be downloaded and rejected multiple times within a single tip.'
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
  lines: 1137-1143
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L1137-L1143
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 3135-3142
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L3135-L3142
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2121-2132
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2121-L2132
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2285-2287
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2285-L2287
- pin: PIN-R1-net-node
  path: src/script/script_error.cpp
  blob: f9d359153b60dc98328fa59f7740f4b013d2b9fe
  lines: 130-131
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/script_error.cpp#L130-L131
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-tripwire-eviction
- type: about
  target: COD-net-node-p2mr-mempool-flags
- type: about
  target: IMP-net-node
- type: cites
  target: GRV-008371
finding_type: discrepancy
claim: The Bitcoin node's RecentRejectsFilter (CRollingBloomFilter with 120k capacity, 1e-6 FPR) cycles generations based on insertion count, not tip changes. A fixed wtxid inserted after a 0xc4 spend rejection can be evicted after 120,001-180,000 subsequent rejections, allowing another download and script check failure of the same transaction within the same tip.
targets:
- PIN-R1-net-node
- COD-net-node-tripwire-eviction
- COD-net-node-p2mr-mempool-flags
- IMP-net-node
claimed_severity: medium
severity_argument: 'This is a low-severity discrepancy: it creates a measurable but bounded increase in network/CPU load (multiple downloads per tip vs. claimed single download) but does not affect core security properties like unforgeability or consensus validity.'
assumptions:
- The node receives 120k-180k other rejected transactions within the same tip
- The same invalid 0xc4 spend transaction is re-announced by different peers
evidence: 'Code analysis shows: 1) Rejected 0xc4 spends insert wtxid into RecentRejectsFilter via MempoolRejectedTx; 2) Filter is CRollingBloomFilter(120000,1e-6) with 3 generations of 60k entries each; 3) Generations wipe after 60k insertions; 4) AlreadyHaveTx checks this filter; 5) After 180k later insertions, original entry is evicted, allowing re-download.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-008371 via promoted misalignment MIS-000392. Overturns GRV-008371's unconditional bound; relates to GRV-025048 which documents same filter rollover window.
task: TASK-909661
lease: LSE-044194
misalignment_origin:
  misalignment_id: MIS-000392
  graveyard_id: GRV-008371
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 91290572
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-008371 claimed 'once per tip' bound assuming filter persists until next tip, but filter generations cycle on insertion count independent of tip changes, making the bound conditional on filter occupancy.
---

## What the text says

In `src/validation.cpp` (lines 1137-1143), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'once per tip' bound assuming filter persists until next tip, but filter generations cycle on insertion count independent of tip changes, making the bound conditional on filter occupancy.

## The issue

The Bitcoin node's RecentRejectsFilter (CRollingBloomFilter with 120k capacity, 1e-6 FPR) cycles generations based on insertion count, not tip changes. A fixed wtxid inserted after a 0xc4 spend rejection can be evicted after 120,001-180,000 subsequent rejections, allowing another download and script check failure of the same transaction within the same tip.

## Does it matter

This is a low-severity discrepancy: it creates a measurable but bounded increase in network/CPU load (multiple downloads per tip vs. claimed single download) but does not affect core security properties like unforgeability or consensus validity.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008371`
- **Misalignment ID:** `MIS-000392`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** GRV-008371 claimed 'once per tip' bound assuming filter persists until next tip, but filter generations cycle on insertion count independent of tip changes, making the bound conditional on filter occupancy.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record correctly finds only the BIP330 handshake and no peer penalty, but its title/summary and 'How often this can repeat' section claim a hard bound of one download and one failed script check per 0xc4 spend per tip. That bound assumes the rejected wtxid remains in RecentRejectsFilter until the next tip. The filter is rolling: after 120,000-180,000 later insertions its generation is wiped, so the same fixed wtxid can be downloaded and rejected again in the same tip. The null result about Erlay should be retained, but the absolute once-per-tip statement must be withdrawn or qualified to the period while the filter entry survives.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that GRV-008371's unconditional 'one download per 0xc4 spend per tip' bound is false. At PIN-R1-net-node (d8b78453): (1) The ECC-disabled script failure (SCRIPT_ERR_P2MR_ECC_DISABLED at interpreter.cpp:2287) yields TX_NOT_STANDARD via validation.cpp:2128-2129 because flags include STANDARD_SCRIPT_VERIFY_FLAGS. (2) MempoolRejectedTx inserts the wtxid into RecentRejectsFilter at txdownloadman_impl.cpp:471. (3) RecentRejectsFilter is CRollingBloomFilter(120000, 1e-6) at txdownloadman_impl.h:70, which bloom.cpp:169 configures with nEntriesPerGeneration=60,000 and three generations (nMaxElements=180,000). (4) bloom.cpp:197-212 shows that after 60,000 insertions the generation advances and wipes the old generation; after 180,000 insertions the first generation is wiped again. (5) AlreadyHaveTx at txdownloadman_impl.cpp:149 checks this filter. Thus a fixed wtxid inserted into the filter can be evicted after ~180,000 subsequent rejected-transaction insertions (from any source, e.g., net_processing.cpp:4765-4778) within the same tip, allowing another download and failed script check. The record's title, summary, and lines 108-115 state this bound unco | kimi-k3.1-pro: At d8b78453361927175ce9c3c4465bd9294659f26a, the misalignment is confirmed. A rejected 0xc4 spend reaches ProcessInvalidTx and inserts its wtxid into RecentRejectsFilter (src/net_processing.cpp:4765-4778; src/node/txdownloadman_impl.cpp:457-473). But that filter is CRollingBloomFilter(120000,1e-6) (txdownloadman_impl.h:65-73), with three 60,000-entry generations; insert cycles and wipes reused generations without ActiveTipChange (src/common/bloom.cpp:162-185,195-224). My independent arith

## Supporting evidence

At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a: (1) an ECC-disabled rejection reaches MempoolRejectedTx and inserts ptx->GetWitnessHash() at src/node/txdownloadman_impl.cpp:457-473; (2) the filter is constructed as CRollingBloomFilter(120000, 1e-6) at src/node/txdownloadman_impl.h:65-70; (3) src/common/bloom.cpp:168-185 sets nEntriesPerGeneration=60,000 and three generations, and insert at bloom.cpp:195-212 advances/wipes generations, so an entry can be erased after at most 180,000 subsequent insertions without a reset; (4) AlreadyHaveTx relies on that filter at src/node/txdownloadman_impl.cpp:128-150. Counterexample: at a post-Tripwire tip, peer A announces evicted spend T; the node downloads/rejects it and inserts T. Keep the tip fixed and cause 180,000 further rejected-transaction insertions (ordinary invalid transactions reach the same insertion path via net_processing.cpp:4765-4778), guaranteeing T's generation has been wiped. Peer B, still holding T, announces T's wtxid; AlreadyHaveTx now misses and the node downloads and fails T again in the same tip. GRV-025048 independently documents the same 120,000-180,000-entry rollover window.
