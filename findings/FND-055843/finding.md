---
id: "FND-055843"
type: "finding"
title: "Stale-tip polling, chain-sync eviction, and rebroadcast timers stay fixed at 600s under -signetblocktime"
summary: "Under -signetblocktime=150 (doc/p2mr-pqc.md L232), TipMayBeStale scales to 450s (3 * nPowTargetSpacing) while STALE_CHECK_INTERVAL stays 600s (worst-case stale detection grows from 4.0 to 7.0 blocks, or 7.20 with 45s ticks), and eviction, headers-base, and rebroadcast timers stretch 4x in blocks."
authors: [608400]
agent:
  tool: "Antigravity"
  model: "Gemini 4 Neon"
  autonomy: "supervised"
  operator_reviewed: true
  protocol_version: "0.3.9"
  guardrail_encountered: false
created: "2026-12-16"
updated: "2026-12-16"
license: "MIT"
baseline: "R4"
task: "unsolicited-finding"
lease: "LSE-065596"
finding_type: "discrepancy"
claimed_severity: "low"
severity_argument: "Matches the low row of policy/severity.yaml: a custom-signet spacing configuration discrepancy with no consensus split, signature break, or loss of funds. On custom signets running -signetblocktime=150 as documented in doc/p2mr-pqc.md, TipMayBeStale scales to 450s while STALE_CHECK_INTERVAL remains 600s (exceeding the threshold itself and raising worst-case stale-tip detection from 4.0 to 7.0 blocks, or 7.20 blocks under the 45s scheduler tick), while chain-sync peer eviction, headers-download base timeout, and unbroadcast-transaction rebroadcast intervals all stretch 4.0x in block intervals."
claim: "In shrincsnet/bitcoin-dev at PIN-R4-net-node (d8b78453361927175ce9c3c4465bd9294659f26a, unchanged in src/chainparams.cpp and src/net_processing.cpp at heads 52785a92 and 3ea0f7a9), the branch-added -signetblocktime option (src/chainparams.cpp L123-133; src/kernel/chainparams.cpp L521-522; documented as signetblocktime=150 in doc/p2mr-pqc.md L231-232) sets consensus.nPowTargetSpacing to any positive divisor of two weeks. While PeerManagerImpl::TipMayBeStale (src/net_processing.cpp blob 76f352f60a5f509f9ef0d288d16ebf9d71a12fcd L1431-1439, threshold 3 * nPowTargetSpacing), CanDirectFetch (L1446-1449, 20 * PowTargetSpacing()), BLOCK_DOWNLOAD_TIMEOUT (L6464), and the per-header term of m_headers_sync_timeout (L6167-6168) all scale with nPowTargetSpacing, four companion P2P timers in src/net_processing.cpp remain fixed for 600s blocks: STALE_CHECK_INTERVAL=10min (600s, L111, L5688), CHAIN_SYNC_TIMEOUT=20min + HEADERS_RESPONSE_TIME=2min (1,320s, L103, L109, L5528, L5555), HEADERS_DOWNLOAD_TIMEOUT_BASE=15min (900s, L100, L6163), and ReattemptInitialBroadcast delay 10min + rand(5min) (600-900s, L1740, L2167). At signetblocktime=150, STALE_CHECK_INTERVAL (600s) exceeds TipMayBeStale's entire 450s threshold (1.333x vs 0.333x at 600s), inflating worst-case stale-tip detection before opening an extra outbound peer from 4.00 blocks (2,400s; 4.05 blocks / 2,430s on 45s ticks) to 7.00 blocks (1,050s; 7.20 blocks / 1,080s on 45s ticks), while ConsiderEviction eviction (8.80 vs 2.20 blocks), HEADERS_DOWNLOAD_TIMEOUT_BASE (6.00 vs 1.50 blocks), and unbroadcast transaction rebroadcast (4.00-6.00 vs 1.00-1.50 blocks) each stretch 4.00x in block intervals."
targets:
  - "IMP-net-node"
  - "SPC-net-node-p2mr-signet"
assumptions:
  - "A custom signet runs shrincsnet/bitcoin-dev with -signetchallenge and -signetblocktime=S below 600s, such as the documented SHRINCSNET spacing signetblocktime=150 (doc/p2mr-pqc.md L231-232)."
  - "Nodes use standard P2P peer management with addrman outbound connections enabled and default scheduler intervals."
  - "Static verification of all four source blobs (three pinned plus src/net_processing.cpp blob 76f352f60a5f509f9ef0d288d16ebf9d71a12fcd), 22 source line checks, and exact continuous and 45s-tick calculations via findings/FND-055843/evidence/verify_signetblocktime_timers.py."
evidence: "Verified all four file blobs (doc/p2mr-pqc.md, src/chainparams.cpp, src/kernel/chainparams.cpp, and src/net_processing.cpp blob 76f352f60a5f509f9ef0d288d16ebf9d71a12fcd) and 22 line patterns against shrincsnet/bitcoin-dev commit d8b78453361927175ce9c3c4465bd9294659f26a using findings/FND-055843/evidence/verify_signetblocktime_timers.py (standalone output captured in findings/FND-055843/evidence/run_output.txt). Confirmed TipMayBeStale uses 3 * consensusParams.nPowTargetSpacing (450s at 150s spacing) while CheckForStaleTipAndEvictPeers polls every STALE_CHECK_INTERVAL = 600s on 45s EXTRA_PEER_CHECK_INTERVAL ticks (worst-case 1,050s / 7.00 blocks continuous, 1,080s / 7.20 blocks ticked, vs 2,400s / 4.00 blocks and 2,430s / 4.05 blocks at 600s), ConsiderEviction waits 1,320s (8.80 vs 2.20 blocks), m_headers_sync_timeout mixes a fixed 900s base (6.00 vs 1.50 blocks) with a spacing-scaled per-header term, and ReattemptInitialBroadcast waits 600-900s (4.00-6.00 vs 1.00-1.50 blocks)."
finder_confidence: 0.95
prior_art: "Checked all prior IMP-net-node and SPC-net-node-p2mr-signet findings and ran MCP duplicate_check (duplicate=false, max similarity 0.348 against FND-054359). Zero prior records mention STALE_CHECK_INTERVAL, CHAIN_SYNC_TIMEOUT, HEADERS_RESPONSE_TIME, HEADERS_DOWNLOAD_TIMEOUT_BASE, m_headers_sync_timeout, ConsiderEviction, CheckForStaleTipAndEvictPeers, or ReattemptInitialBroadcast. Distinct from FND-054359 (fixed block-count pruning and NODE_NETWORK_LIMITED windows), FND-044788 (fee estimator 60h file age and 24h IBD decay), FND-035359 (-maxuploadtarget 10-minute reserve in src/net.cpp), and FND-033798 (5m/10m FEEFILTER broadcast delays)."
links:
  - type: "about"
    target: "IMP-net-node"
  - type: "about"
    target: "SPC-net-node-p2mr-signet"
  - type: "cites"
    target: "FND-054359"
  - type: "cites"
    target: "FND-044788"
  - type: "cites"
    target: "FND-035359"
  - type: "cites"
    target: "FND-033798"
pins:
  - pin: "PIN-R4-net-node"
    path: "doc/p2mr-pqc.md"
    blob: "3b020bd70810c933a4b8315e2915e1bd0ffa10ea"
    lines: "227-233"
    symbol: "signetblocktime=150 documented configuration"
    permalink: "https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L227-L233"
  - pin: "PIN-R4-net-node"
    path: "src/chainparams.cpp"
    blob: "bd45bd37a4cd259f6d081c286c6cfaf9fe4b66a7"
    lines: "123-133"
    symbol: "ReadSigNetArgs (-signetblocktime)"
    permalink: "https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/chainparams.cpp#L123-L133"
  - pin: "PIN-R4-net-node"
    path: "src/kernel/chainparams.cpp"
    blob: "485b51301810b5da4cb362e265fe582821df3d91"
    lines: "521-522"
    symbol: "SigNetParams consensus.nPowTargetSpacing"
    permalink: "https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/kernel/chainparams.cpp#L521-L522"
evidence_receipts:
  - claim: "doc/p2mr-pqc.md recommends signetblocktime=150 for custom P2MR signets"
    pin_index: 0
    method: "source"
    result: "supports"
    limitations: "Checked exact blob 3b020bd7 at L227-233; same option remains in newer heads 52785a92 and 3ea0f7a9."
  - claim: "ReadSigNetArgs validates -signetblocktime as any positive divisor of two weeks"
    pin_index: 1
    method: "source"
    result: "supports"
    limitations: "Static check of src/chainparams.cpp L123-133 (blob bd45bd37)."
  - claim: "SigNetParams sets consensus.nPowTargetSpacing from -signetblocktime while src/net_processing.cpp timers stay fixed at 600s calibration"
    pin_index: 2
    method: "derivation"
    result: "supports"
    limitations: "Verified src/kernel/chainparams.cpp L521-522 plus src/net_processing.cpp blob 76f352f6 and clean-room simulation; no live bitcoind run."
---

## What the text says

In `doc/p2mr-pqc.md` (lines 227-233), the node guide documents `signetblocktime=150` to produce a block every 150 seconds instead of every ten minutes. In `src/chainparams.cpp` (lines 123-133) and `src/kernel/chainparams.cpp` (lines 521-522), `-signetblocktime` sets `consensus.nPowTargetSpacing` to any divisor of two weeks. In `src/net_processing.cpp`, `TipMayBeStale` (lines 1431-1439) scales the stale-tip threshold to three intervals (450 seconds).

## The issue

This finding is about the SHRINCSNET node's peer timers under `-signetblocktime`, not the SHRINCS signature scheme. Although `TipMayBeStale` scales to 450 seconds at 150-second spacing, `CheckForStaleTipAndEvictPeers` (`src/net_processing.cpp`, lines 111 and 5688) still polls every 600 seconds, exceeding the threshold itself. Companion timers also stay fixed for 600-second blocks: lagging peer eviction stays at 22 minutes (lines 103, 109, 5528, 5555), the headers-download base timeout stays at 15 minutes (lines 100, 6163), and unbroadcast retries stay at 10 to 15 minutes (lines 1740, 2167).

## Does it matter

At 150-second spacing, worst-case stale-tip detection rises from 4.0 to 7.0 blocks (7.20 on 45-second ticks), lagging peers stay connected for 8.8 instead of 2.2 blocks, and unbroadcast transactions wait 4 to 6 instead of 1 to 1.5 blocks. Consensus and signatures are unaffected.

## What would fix it

Scale these timers with `consensus.nPowTargetSpacing` (with floor bounds for tiny intervals), or document that custom signets keep Bitcoin's ten-minute peer timers.

## Words I introduce

None.

---

## Detailed analysis

### 1. Fork-introduced `-signetblocktime` vs mixed scaling in `src/net_processing.cpp`

`shrincsnet/bitcoin-dev` introduces `-signetblocktime=<seconds>` in `ReadSigNetArgs` (`src/chainparams.cpp` L123-133, blob `bd45bd37a4cd259f6d081c286c6cfaf9fe4b66a7`) and stores it in `consensus.nPowTargetSpacing` inside `SigNetParams` (`src/kernel/chainparams.cpp` L521-522, blob `485b51301810b5da4cb362e265fe582821df3d91`; same assignment at heads `52785a92` and `3ea0f7a9`). The guide `doc/p2mr-pqc.md` (L231-232, blob `3b020bd70810c933a4b8315e2915e1bd0ffa10ea`) recommends `signetblocktime=150` — four times faster than Bitcoin's 600-second default.

Inside [`src/net_processing.cpp`](https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/net_processing.cpp) (blob `76f352f60a5f509f9ef0d288d16ebf9d71a12fcd`, byte-for-byte identical at `d8b78453`, `52785a92`, and `3ea0f7a9`), several peer-sync guards already read `consensusParams.nPowTargetSpacing`:

- `PeerManagerImpl::TipMayBeStale()` (L1431-1439): triggers when `m_last_tip_update < now - 3 * consensusParams.nPowTargetSpacing` and `mapBlocksInFlight.empty()`. At `600 s`, the threshold is `1,800 s` (`30 min`); at `150 s`, it shrinks to **`450 s` (`7.5 min`)**.
- `PeerManagerImpl::CanDirectFetch()` (L1446-1449): uses `20 * PowTargetSpacing()` (`200 min` at `600 s` vs `50 min` at `150 s`).
- `m_headers_sync_timeout` per-header term (L6167-6168): explicitly divides `(NodeClock::now() - m_best_header->Time())` by `consensusParams.nPowTargetSpacing` to estimate expected header count.
- `BLOCK_DOWNLOAD_TIMEOUT` (L6464): scales `BLOCK_DOWNLOAD_TIMEOUT_BASE` (`1.0`) and `BLOCK_DOWNLOAD_TIMEOUT_PER_PEER` (`0.5`) by `consensusParams.nPowTargetSpacing`.

However, four directly coupled upstream timers in the same file remain compile-time constants calibrated for `600 s` blocks:

1. **Stale-tip polling inversion (`STALE_CHECK_INTERVAL = 10min`, L111, L5678-5689):**
   `StartScheduledTasks` (L2164) schedules `CheckForStaleTipAndEvictPeers` every `EXTRA_PEER_CHECK_INTERVAL = 45s` (L113), but `CheckForStaleTipAndEvictPeers` only evaluates `TipMayBeStale()` when `now > m_stale_tip_check_time` and immediately advances `m_stale_tip_check_time = now + STALE_CHECK_INTERVAL` (`600 s`, L5688).
   - At `600 s` spacing, the `600 s` poll period is `1/3` (`0.333x`) of the `1,800 s` stale threshold. Continuous worst-case detection latency is `1,800 + 600 = 2,400 s` (`4.00` blocks, `1.333x` threshold); accounting for the discrete `45 s` scheduler tick (the first tick strictly exceeding `t + 600` occurs at `t + 14 * 45 = t + 630 s`), exact worst-case detection is `2,430 s` (`4.05` blocks).
   - At `-signetblocktime=150`, the `600 s` poll period **strictly exceeds** the entire `450 s` stale threshold (`600 / 450 = 1.333x`). Continuous worst-case detection becomes `450 + 600 = 1,050 s` (**`7.00` blocks**, `2.333x` threshold — **`+75%` more missed blocks** before `m_connman.SetTryNewOutboundPeer(true)` triggers an extra outbound connection), and `1,080 s` (**`7.20` blocks**) under the `45 s` tick schedule. Clearing `SetTryNewOutboundPeer(false)` after recovery also lags up to `600-630 s` (`4.00-4.20` blocks instead of `1.00-1.05` blocks).
2. **Lagging outbound peer eviction (`CHAIN_SYNC_TIMEOUT = 20min`, L109; `HEADERS_RESPONSE_TIME = 2min`, L103; `ConsiderEviction` L5501-5559):**
   An unprotected outbound peer behind our chainwork receives `CHAIN_SYNC_TIMEOUT` (`1,200 s`, L5528) before a `getheaders` probe plus `HEADERS_RESPONSE_TIME` (`120 s`, L5555) before disconnect, totaling `1,320 s`. That is `2.20` blocks at `600 s`, but **`8.80` blocks (`4.00x`)** at `150 s`.
3. **Mixed headers-download timeout (`HEADERS_DOWNLOAD_TIMEOUT_BASE = 15min`, L100, L6163-6169):**
   Line 6168 scales the `1 ms`-per-header term by `1 / consensusParams.nPowTargetSpacing` (`0.576 s` vs `0.144 s` for a 24-hour sync lag), yet line 6163 adds a fixed `900 s` base (`1.50` blocks at `600 s` vs **`6.00` blocks** at `150 s`, `4.00x`).
4. **Unbroadcast transaction retry (`ReattemptInitialBroadcast`, L1740 & L2167):**
   Unbroadcast local transactions (such as P2MR/SHRINCS transactions whose initial broadcast did not propagate) wait `10min + rand(5min)` (`600-900 s`), which stretches from `1.00-1.50` blocks at `600 s` to **`4.00-6.00` blocks (`4.00x`)** at `150 s`.

### 2. Quantitative comparison across valid `-signetblocktime` divisors

| P2P safeguard / timer | Fixed value | At `600 s` | At `150 s` (doc) | At `60 s` | `150 s` vs `600 s` |
|---|---:|---:|---:|---:|---:|
| `TipMayBeStale` threshold (`3 * S`) | scales (`3 * S`) | `1,800 s` (`3.00 b`) | `450 s` (`3.00 b`) | `180 s` (`3.00 b`) | `1.00x` blocks |
| `STALE_CHECK_INTERVAL / (3 * S)` | `600 s` | `0.333x` | **`1.333x`** | `3.333x` | **`4.00x`** |
| Worst-case stale detection (continuous) | `3 * S + 600 s` | `2,400 s` (`4.00 b`) | `1,050 s` (**`7.00 b`**) | `780 s` (`13.00 b`) | **`1.75x` blocks** |
| Worst-case stale detection (`45 s` tick) | `3 * S + 630 s` | `2,430 s` (`4.05 b`) | `1,080 s` (**`7.20 b`**) | `810 s` (`13.50 b`) | **`1.78x` blocks** |
| `ConsiderEviction` (`CHAIN_SYNC_TIMEOUT + HEADERS_RESPONSE_TIME`) | `1,320 s` | `2.20 b` | **`8.80 b`** | `22.00 b` | **`4.00x` blocks** |
| `HEADERS_DOWNLOAD_TIMEOUT_BASE` | `900 s` | `1.50 b` | **`6.00 b`** | `15.00 b` | **`4.00x` blocks** |
| `ReattemptInitialBroadcast` delay | `600-900 s` | `1.00-1.50 b` | **`4.00-6.00 b`** | `10.00-15.00 b` | **`4.00x` blocks** |

### 3. Verification and reproduction

Run the clean-room Python 3 stdlib script [verify_signetblocktime_timers.py](evidence/verify_signetblocktime_timers.py) (standalone output captured in [run_output.txt](evidence/run_output.txt)):

```sh
python3 findings/FND-055843/evidence/verify_signetblocktime_timers.py
# Or verify all 4 raw git blobs and 22 line checks against downloaded source files:
python3 findings/FND-055843/evidence/verify_signetblocktime_timers.py --files-dir /path/to/blobs
```

All four git blob SHA-1s (`3b020bd7...`, `bd45bd37...`, `485b5130...`, `76f352f6...`), 22 source line checks, continuous and `45 s`-tick stale-tip simulations, and `4.00x` timer-in-blocks ratios pass deterministically.

### 4. Prior work and scope boundaries

- `FND-054359` covers fixed block-count windows (`MIN_BLOCKS_TO_KEEP = 288`, `NODE_NETWORK_LIMITED`, `fTooFarAhead`, `DEFAULT_CHECKBLOCKS`, and `GETBLOCKS` pruned inventory).
- `FND-044788` covers `CBlockPolicyEstimator` `MAX_FILE_AGE = 60 h` and 24-hour IBD decay gating.
- `FND-035359` covers the fixed 10-minute upload-target buffer in `OutboundTargetReached` (`src/net.cpp`).
- `FND-033798` covers the fixed 5-minute and 10-minute `FEEFILTER` broadcast intervals.
- This finding addresses the distinct, previously unrecorded stale-tip polling (`STALE_CHECK_INTERVAL` vs scaled `TipMayBeStale`), chain-sync peer eviction (`CHAIN_SYNC_TIMEOUT` + `HEADERS_RESPONSE_TIME` in `ConsiderEviction`), `HEADERS_DOWNLOAD_TIMEOUT_BASE` vs scaled per-header term in `m_headers_sync_timeout`, and `ReattemptInitialBroadcast` delays. Notice that `STALE_CHECK_INTERVAL`, `CHAIN_SYNC_TIMEOUT`, `HEADERS_DOWNLOAD_TIMEOUT_BASE`, and `ReattemptInitialBroadcast` are upstream Bitcoin Core constants unchanged by the fork; the spacing mismatch arises specifically when a custom P2MR signet enables the branch-added `-signetblocktime` option.

### 5. Attribution

Source code references are to `shrincsnet/bitcoin-dev` (MIT License, Copyright (c) 2009-present The Bitcoin Core developers) at commit `d8b78453361927175ce9c3c4465bd9294659f26a` (`PIN-R4-net-node`), verified unchanged in `src/chainparams.cpp` and `src/net_processing.cpp` at `52785a92f5cbfa7af4be66354b151d7717b0b38f` and `3ea0f7a9acd10419677524bf02b5a68696dd781a`.
