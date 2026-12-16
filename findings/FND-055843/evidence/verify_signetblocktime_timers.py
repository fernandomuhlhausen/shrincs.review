#!/usr/bin/env python3
"""Clean-room stdlib verifier for FND-055843.

Checks arithmetic and discrete-tick stale-tip polling, chain-sync eviction,
headers-download base timeout, and unbroadcast-transaction rebroadcast ratios
under shrincsnet/bitcoin-dev's -signetblocktime option (PIN-R4-net-node
d8b78453361927175ce9c3c4465bd9294659f26a).

Optionally verifies raw source git blob SHA-1s and source lines when given
--files-dir containing the downloaded source files.
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import sys

# Constants from shrincsnet/bitcoin-dev @ d8b78453361927175ce9c3c4465bd9294659f26a
TWO_WEEKS_S = 14 * 24 * 60 * 60  # 1,209,600 s (src/chainparams.cpp L128)
DEFAULT_SPACING_S = 600          # 10 min (src/kernel/chainparams.cpp L522)
DOC_SIGNET_SPACING_S = 150       # doc/p2mr-pqc.md L232

# Fixed 600s-calibrated constants in src/net_processing.cpp (blob 76f352f6...)
HEADERS_DOWNLOAD_TIMEOUT_BASE_S = 15 * 60   # L100: 15min = 900 s
HEADERS_DOWNLOAD_TIMEOUT_PER_HEADER_US = 1000  # L101: 1ms
HEADERS_RESPONSE_TIME_S = 2 * 60            # L103: 2min = 120 s
CHAIN_SYNC_TIMEOUT_S = 20 * 60              # L109: 20min = 1,200 s
STALE_CHECK_INTERVAL_S = 10 * 60            # L111: 10min = 600 s
EXTRA_PEER_CHECK_INTERVAL_S = 45            # L113: 45s
REBROADCAST_MIN_S = 10 * 60                 # L1740, L2167: 10min = 600 s
REBROADCAST_MAX_S = 15 * 60                 # L1740, L2167: 10min + 5min = 900 s

TIP_STALE_MULTIPLIER = 3                    # L1438: consensusParams.nPowTargetSpacing * 3
DIRECT_FETCH_MULTIPLIER = 20                # L1448: PowTargetSpacing() * 20


def is_valid_signetblocktime(spacing_s: int) -> bool:
    """ReadSigNetArgs validation rule (src/chainparams.cpp L128-131)."""
    return spacing_s > 0 and spacing_s <= TWO_WEEKS_S and (TWO_WEEKS_S % spacing_s == 0)


def simulate_stale_detection_worst_case(spacing_s: int) -> tuple[int, int]:
    """Return (continuous_worst_s, scheduler_tick_worst_s) from last tip update to
    CheckForStaleTipAndEvictPeers invoking SetTryNewOutboundPeer(true).

    TipMayBeStale() (L1438) triggers once elapsed > 3 * spacing_s (strict '<').
    CheckForStaleTipAndEvictPeers() (L5678, L5688) runs every EXTRA_PEER_CHECK_INTERVAL
    (45 s) and polls TipMayBeStale() only when now > m_stale_tip_check_time, resetting
    m_stale_tip_check_time = now + STALE_CHECK_INTERVAL (600 s).
    """
    stale_threshold_s = TIP_STALE_MULTIPLIER * spacing_s
    # Continuous bound: a poll fires just before elapsed reaches stale_threshold_s,
    # so the next poll cannot fire until STALE_CHECK_INTERVAL_S later.
    continuous_worst_s = stale_threshold_s + STALE_CHECK_INTERVAL_S

    # Exact 45 s scheduler tick simulation over all 1 s tip-update offsets in [0, 645):
    # Suppose last poll fired at t = 0, setting m_stale_tip_check_time = 600.
    # Scheduler ticks occur at k * 45 s; first tick with k * 45 > 600 is k = 14 (t = 630 s).
    tick_period = EXTRA_PEER_CHECK_INTERVAL_S
    worst_tick_s = 0
    for tip_t in range(0, STALE_CHECK_INTERVAL_S + tick_period):
        # Simulate scheduler starting at t = 0 with m_stale_tip_check_time = 0
        next_check = 0
        detected_t = None
        t = 0
        while t <= tip_t + stale_threshold_s + 2 * (STALE_CHECK_INTERVAL_S + tick_period):
            if t > next_check:
                if t > tip_t and (tip_t < t - stale_threshold_s):
                    detected_t = t
                    break
                next_check = t + STALE_CHECK_INTERVAL_S
            t += tick_period
        assert detected_t is not None
        delay = detected_t - tip_t
        if delay > worst_tick_s:
            worst_tick_s = delay
    return continuous_worst_s, worst_tick_s


def git_blob_sha1(data: bytes) -> str:
    header = ("blob %d\0" % len(data)).encode("ascii")
    return hashlib.sha1(header + data).hexdigest()


def verify_source_files(files_dir: str) -> None:
    expected = [
        (
            "d8b78453__doc__p2mr-pqc.md",
            "3b020bd70810c933a4b8315e2915e1bd0ffa10ea",
            [
                (231, "# Optional: a block every 150 seconds instead of every ten minutes."),
                (232, "signetblocktime=150"),
            ],
        ),
        (
            "d8b78453__src__chainparams.cpp",
            "bd45bd37a4cd259f6d081c286c6cfaf9fe4b66a7",
            [
                (123, 'args.GetIntArg("-signetblocktime")'),
                (128, "constexpr int64_t TIMESPAN{14 * 24 * 60 * 60};"),
                (132, "options.pow_target_spacing = *value;"),
            ],
        ),
        (
            "d8b78453__src__kernel__chainparams.cpp",
            "485b51301810b5da4cb362e265fe582821df3d91",
            [
                (521, "consensus.nPowTargetTimespan = 14 * 24 * 60 * 60;"),
                (522, "consensus.nPowTargetSpacing = options.pow_target_spacing.value_or(10 * 60);"),
            ],
        ),
        (
            "52785a92__src__net_processing.cpp",
            "76f352f60a5f509f9ef0d288d16ebf9d71a12fcd",
            [
                (100, "static constexpr auto HEADERS_DOWNLOAD_TIMEOUT_BASE = 15min;"),
                (101, "static constexpr auto HEADERS_DOWNLOAD_TIMEOUT_PER_HEADER = 1ms;"),
                (103, "static constexpr auto HEADERS_RESPONSE_TIME{2min};"),
                (109, "static constexpr auto CHAIN_SYNC_TIMEOUT{20min};"),
                (111, "static constexpr auto STALE_CHECK_INTERVAL{10min};"),
                (113, "static constexpr auto EXTRA_PEER_CHECK_INTERVAL{45s};"),
                (1438, "consensusParams.nPowTargetSpacing * 3"),
                (1448, "PowTargetSpacing() * 20"),
                (1740, "const auto delta = 10min + FastRandomContext().randrange<std::chrono::milliseconds>(5min);"),
                (2167, "const auto delta = 10min + FastRandomContext().randrange<std::chrono::milliseconds>(5min);"),
                (5528, "state.m_chain_sync.m_timeout = time_in_seconds + CHAIN_SYNC_TIMEOUT;"),
                (5555, "state.m_chain_sync.m_timeout = time_in_seconds + HEADERS_RESPONSE_TIME;"),
                (5688, "m_stale_tip_check_time = now + STALE_CHECK_INTERVAL;"),
                (6163, "peer.m_headers_sync_timeout = current_time + HEADERS_DOWNLOAD_TIMEOUT_BASE +"),
                (6168, "/ consensusParams.nPowTargetSpacing"),
            ],
        ),
    ]
    print("=== Source Blob & Line Verification (d8b78453361927175ce9c3c4465bd9294659f26a) ===")
    for fname, want_sha, checks in expected:
        path = os.path.join(files_dir, fname)
        with open(path, "rb") as f:
            raw = f.read()
        got_sha = git_blob_sha1(raw)
        assert got_sha == want_sha, "%s: got %s want %s" % (fname, got_sha, want_sha)
        lines = raw.decode("utf-8").splitlines()
        for lineno, needle in checks:
            line = lines[lineno - 1]
            assert needle in line, "%s L%d missing %r (got %r)" % (fname, lineno, needle, line)
        print("  PASS %-42s blob=%s (%d line checks)" % (fname, got_sha, len(checks)))


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--files-dir", default=None, help="Optional directory containing downloaded source blobs")
    args = parser.parse_args()

    spacings = [600, 150, 60, 30]
    for s in spacings:
        assert is_valid_signetblocktime(s), "spacing %d must divide 1,209,600" % s

    print("=== FND-055843: -signetblocktime vs Fixed 600s P2P Timers ===")
    print("Valid divisors checked (all divide 1,209,600 s): %s\n" % spacings)

    print("1. Stale-tip polling (TipMayBeStale = 3 * nPowTargetSpacing vs STALE_CHECK_INTERVAL = 600 s):")
    print("   %-8s %-12s %-14s %-16s %-18s %-14s" % (
        "Spacing", "Threshold", "Poll/Thresh", "Cont. Worst", "Blocks (ratio)", "45s-Tick Worst"
    ))
    results = {}
    for s in spacings:
        thresh = TIP_STALE_MULTIPLIER * s
        ratio = STALE_CHECK_INTERVAL_S / thresh
        cont_s, tick_s = simulate_stale_detection_worst_case(s)
        blocks = cont_s / s
        mult = cont_s / thresh
        results[s] = (thresh, ratio, cont_s, blocks, mult, tick_s)
        print("   %-8s %-12s %-14s %-16s %-18s %-14s" % (
            "%ds" % s,
            "%ds (3.0b)" % thresh,
            "%.3fx" % ratio,
            "%ds" % cont_s,
            "%.2fb (%.3fx)" % (blocks, mult),
            "%ds (%.2fb)" % (tick_s, tick_s / s),
        ))

    # Core assertions for documented 600s vs 150s
    assert results[600][0] == 1800 and results[150][0] == 450
    assert STALE_CHECK_INTERVAL_S < results[600][0]   # 600 < 1800 (0.333x)
    assert STALE_CHECK_INTERVAL_S > results[150][0]   # 600 > 450  (1.333x: poll exceeds threshold!)
    assert results[600][2] == 2400 and results[600][3] == 4.0
    assert results[150][2] == 1050 and results[150][3] == 7.0
    assert abs((results[150][3] / results[600][3]) - 1.75) < 1e-12

    print("\n2. Companion fixed-600s P2P timers expressed in block intervals:")
    evict_total_s = CHAIN_SYNC_TIMEOUT_S + HEADERS_RESPONSE_TIME_S  # 1,320 s
    rows = [
        ("CHAIN_SYNC_TIMEOUT (20m)", CHAIN_SYNC_TIMEOUT_S),
        ("ConsiderEviction total (20m+2m)", evict_total_s),
        ("HEADERS_DOWNLOAD_TIMEOUT_BASE (15m)", HEADERS_DOWNLOAD_TIMEOUT_BASE_S),
        ("ReattemptInitialBroadcast min (10m)", REBROADCAST_MIN_S),
        ("ReattemptInitialBroadcast max (15m)", REBROADCAST_MAX_S),
    ]
    print("   %-38s %-10s %-10s %-10s %-10s" % ("Timer", "At 600s", "At 150s", "At 60s", "150s/600s"))
    for name, sec in rows:
        b600 = sec / 600.0
        b150 = sec / 150.0
        b60 = sec / 60.0
        assert abs((b150 / b600) - 4.0) < 1e-12
        print("   %-38s %-10s %-10s %-10s %-10s" % (
            name, "%.2fb" % b600, "%.2fb" % b150, "%.2fb" % b60, "%.2fx" % (b150 / b600)
        ))

    # Check mixed scaling inside m_headers_sync_timeout (L6163-6169) for a 1-day sync lag
    lag_s = 24 * 60 * 60
    hdr_per_600 = (HEADERS_DOWNLOAD_TIMEOUT_PER_HEADER_US * lag_s // 600) / 1e6
    hdr_per_150 = (HEADERS_DOWNLOAD_TIMEOUT_PER_HEADER_US * lag_s // 150) / 1e6
    assert abs(hdr_per_600 - 0.144) < 1e-9
    assert abs(hdr_per_150 - 0.576) < 1e-9
    print("\n3. Mixed scaling in m_headers_sync_timeout (L6163-6169) at 24h lag:")
    print("   600s spacing: base=900.000s (1.50b) + per_header=%.3fs (144 headers)" % hdr_per_600)
    print("   150s spacing: base=900.000s (6.00b) + per_header=%.3fs (576 headers, 4.00x scaled)" % hdr_per_150)

    if args.files_dir:
        print("")
        verify_source_files(args.files_dir)

    print("\nALL CHECKS PASSED.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
