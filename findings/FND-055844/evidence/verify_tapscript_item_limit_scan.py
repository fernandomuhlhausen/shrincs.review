#!/usr/bin/env python3
"""Clean-room stdlib verifier for FND-055844.

Models Bitcoin Core's CScript::GetOp decoder, the unconditional
TapscriptStackItemLimit() call in IsWitnessStandard() on shrincsnet/bitcoin-dev
commits 52785a92 and 3ea0f7a9 (src/policy/policy.cpp L272-284, L364-369,
L389-395), and the lazy ContainsCheckShrincs() fix shipped upstream in
bitcoin-hashcover/bitcoin commit ff5ae3e84a.

Optionally verifies raw source git blob SHA-1s and line patterns when given
--files-dir containing the downloaded source files.
"""

from __future__ import annotations

import argparse
import hashlib
import os
import struct
import sys

# Policy & consensus constants from src/policy/policy.h and src/script/script.h
MAX_STANDARD_TX_WEIGHT = 400_000
MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE = 80
MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE = 5778  # shrincs::SIGNATURE_SIZE_MAX (5777) + 1

OP_PUSHDATA1 = 0x4C
OP_PUSHDATA2 = 0x4D
OP_PUSHDATA4 = 0x4E
OP_NOP = 0x61
OP_CHECKSHRINCS = 0xD2
OP_CHECKSHRINCSVERIFY = 0xD3
OP_CHECKSHRINCSADD = 0xD4
CHECKSHRINCS_OPCODES = (OP_CHECKSHRINCS, OP_CHECKSHRINCSVERIFY, OP_CHECKSHRINCSADD)

TAPROOT_LEAF_MASK = 0xFE
TAPROOT_LEAF_TAPSCRIPT = 0xC0


def get_op(script: bytes, pc: int) -> tuple[bool, int, int]:
    """Mirror CScriptBase::GetOp2 (src/script/script.h): return (ok, next_pc, opcode)."""
    n = len(script)
    if pc >= n:
        return False, pc, -1
    opcode = script[pc]
    pc += 1
    if opcode <= OP_PUSHDATA4:
        if opcode < OP_PUSHDATA1:
            size = opcode
        elif opcode == OP_PUSHDATA1:
            if n - pc < 1:
                return False, pc, -1
            size = script[pc]
            pc += 1
        elif opcode == OP_PUSHDATA2:
            if n - pc < 2:
                return False, pc, -1
            size = struct.unpack_from("<H", script, pc)[0]
            pc += 2
        else:
            if n - pc < 4:
                return False, pc, -1
            size = struct.unpack_from("<I", script, pc)[0]
            pc += 4
        if n - pc < size:
            return False, pc, -1
        pc += size
    return True, pc, opcode


def tapscript_stack_item_limit(script_bytes: bytes) -> tuple[int, int, int]:
    """Mirror TapscriptStackItemLimit (52785a92/3ea0f7a9 src/policy/policy.cpp L272-284).
    Returns (limit, copied_bytes, getop_calls).
    """
    # Line 274: const CScript script(script_bytes.begin(), script_bytes.end());
    copied_bytes = len(script_bytes)
    script = bytes(script_bytes)
    pc = 0
    ops = 0
    while pc < len(script):
        ops += 1
        ok, pc, opcode = get_op(script, pc)
        if not ok:
            break
        if opcode in CHECKSHRINCS_OPCODES:
            return MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE, copied_bytes, ops
    return MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE, copied_bytes, ops


def is_witness_standard_0xc0_unconditional(stack_items: list[bytes], script_bytes: bytes) -> tuple[bool, int, int]:
    """Mirror IsWitnessStandard 0xc0 branch at 52785a92 / 3ea0f7a9 (L364-369, L389-395)."""
    limit, copied, ops = tapscript_stack_item_limit(script_bytes)
    for item in stack_items:
        if len(item) > limit:
            return False, copied, ops
    return True, copied, ops


def is_witness_standard_0xc0_lazy(stack_items: list[bytes], script_bytes: bytes) -> tuple[bool, int, int]:
    """Mirror IsWitnessStandard 0xc0 branch after bitcoin-hashcover/bitcoin ff5ae3e84a."""
    has_checkshrincs = None
    copied = 0
    ops = 0
    for item in stack_items:
        if len(item) <= MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE:
            continue
        if len(item) > MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE:
            return False, copied, ops
        if has_checkshrincs is None:
            lim, copied, ops = tapscript_stack_item_limit(script_bytes)
            has_checkshrincs = (lim == MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE)
        if not has_checkshrincs:
            return False, copied, ops
    return True, copied, ops


def compact_size_len(n: int) -> int:
    if n < 253:
        return 1
    if n <= 0xFFFF:
        return 3
    if n <= 0xFFFFFFFF:
        return 5
    return 9


def max_standard_0xc0_script_size(extra_stack_items: list[int], control_len: int = 33) -> tuple[int, int]:
    """Compute the largest 0xc0 leaf script byte length fitting inside MAX_STANDARD_TX_WEIGHT (400,000 WU)
    for a minimal 1-input, 1-output P2TR/P2MR segwit transaction.

    Base (non-witness) bytes = 4 (nVersion) + 1 (vin count) + 36 (outpoint) + 1 (empty scriptSig)
      + 4 (nSequence) + 1 (vout count) + 8 (nValue) + 1 (spk len) + 34 (OP_1/OP_2 <32B>) + 4 (nLockTime)
      = 94 bytes -> 94 * 4 = 376 WU.
    Witness bytes (1 WU each) = 2 (marker+flag) + 1 (stack count)
      + sum(compact_size(l) + l for l in extra_stack_items)
      + compact_size(script_len) + script_len
      + compact_size(control_len) + control_len.
    """
    base_bytes = 94
    base_wu = base_bytes * 4  # 376 WU
    fixed_wit = 2 + 1 + sum(compact_size_len(x) + x for x in extra_stack_items) + compact_size_len(control_len) + control_len
    # Largest script_len fits in 4-byte CompactSize (399,000 <= 0xFFFFFFFF -> 5 bytes)
    # Solve base_wu + fixed_wit + compact_size_len(L) + L <= MAX_STANDARD_TX_WEIGHT
    rem = MAX_STANDARD_TX_WEIGHT - base_wu - fixed_wit
    script_len = rem - 5
    assert compact_size_len(script_len) == 5
    total_wu = base_wu + fixed_wit + compact_size_len(script_len) + script_len
    assert total_wu == MAX_STANDARD_TX_WEIGHT
    return script_len, total_wu


def git_blob_sha1(data: bytes) -> str:
    header = ("blob %d\0" % len(data)).encode("ascii")
    return hashlib.sha1(header + data).hexdigest()


def verify_source_files(files_dir: str) -> None:
    expected = [
        (
            "d8b78453__src__policy__policy.cpp",
            "5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1",
            [
                (333, "SpanPopBack(stack); // Ignore script"),
                (356, "SpanPopBack(stack); // Ignore script"),
                (361, "if (item.size() > MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE) return false;"),
            ],
        ),
        (
            "52785a92__src__policy__policy.cpp",
            "21202533e25788073ff8c741e6f9e82ed489d5ce",
            [
                (272, "static unsigned int TapscriptStackItemLimit(std::span<const unsigned char> script_bytes)"),
                (274, "const CScript script(script_bytes.begin(), script_bytes.end());"),
                (278, "if (!script.GetOp(pc, opcode)) break;"),
                (279, "if (opcode == OP_CHECKSHRINCS || opcode == OP_CHECKSHRINCSVERIFY || opcode == OP_CHECKSHRINCSADD)"),
                (365, "const unsigned int limit{TapscriptStackItemLimit(script)};"),
                (391, "const unsigned int limit{TapscriptStackItemLimit(script)};"),
            ],
        ),
        (
            "d8b78453__src__policy__policy.h",
            "a852f6290f7189660cb31a3e8ad2690700d4e897",
            [
                (58, "inline constexpr unsigned int MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE{80};"),
            ],
        ),
        (
            "52785a92__src__policy__policy.h",
            "bc1327444ecabc808868452bc4b3254281cf9510",
            [
                (58, "inline constexpr unsigned int MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE{80};"),
                (62, "inline constexpr unsigned int MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE{5778};"),
            ],
        ),
        (
            "52785a92__src__validation.cpp",
            "ef0c8e6c7ce84ea5bde74dc2f0f9aa7c2124eca7",
            [
                (902, "if (tx.HasWitness() && m_pool.m_opts.require_standard && !IsWitnessStandard(tx, m_view))"),
                (946, "CheckFeeRate(ws.m_vsize, ws.m_modified_fees, state)"),
                (1335, "if (!PreChecks(args, ws))"),
                (1392, "if (!PolicyScriptChecks(ws))"),
            ],
        ),
    ]
    print("=== Source Blob & Line Verification ===")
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
        print("  PASS %-40s blob=%s (%d line checks)" % (fname, got_sha, len(checks)))


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--files-dir", default=None, help="Optional directory containing downloaded source blobs")
    args = parser.parse_args()

    max_empty_len, wu_empty = max_standard_0xc0_script_size([], control_len=33)
    max_sig64_len, wu_sig64 = max_standard_0xc0_script_size([64], control_len=33)
    max_over5778_len, wu_over = max_standard_0xc0_script_size([5779], control_len=33)

    print("=== FND-055844: Unconditional TapscriptStackItemLimit Copy & Disassembly ===")
    print("Standard 400,000-WU single-input 0xc0 leaf script sizes (33B control block):")
    print("  0 stack items      : max_script=%d bytes (tx_weight=%d WU)" % (max_empty_len, wu_empty))
    print("  1 x 64B Schnorr sig: max_script=%d bytes (tx_weight=%d WU)" % (max_sig64_len, wu_sig64))
    print("  1 x 5779B item     : max_script=%d bytes (tx_weight=%d WU)\n" % (max_over5778_len, wu_over))

    cases = [
        ("1. 0xc0 empty stack, max-weight OP_NOP script", [], bytes([OP_NOP]) * max_empty_len, True),
        ("2. 0xc0 64B Schnorr sig (<=80B), max-weight OP_NOP", [b"\x01" * 64], bytes([OP_NOP]) * max_sig64_len, True),
        ("3. 0xc0 5779B item (>5778B), max-weight OP_NOP", [b"\x02" * 5779], bytes([OP_NOP]) * max_over5778_len, False),
        ("4. 0xc0 548B SHRINCS sig + OP_CHECKSHRINCS", [b"\x10" * 548], bytes([OP_CHECKSHRINCS]), True),
        ("5. 0xc0 5778B stateless sig + OP_CHECKSHRINCSADD", [b"\xff" * 5778], bytes([OP_CHECKSHRINCSADD]), True),
        ("6. 0xc0 81B item + push data 0x01 0xd2 (not opcode)", [b"\x03" * 81], bytes([0x01, OP_CHECKSHRINCS]), False),
        ("7. 0xc0 548B item + truncated push before 0xd2", [b"\x10" * 548], bytes([0x04, 0xAA, OP_CHECKSHRINCS]), False),
        ("8. 0xc0 548B item + 0xd2 before truncated push", [b"\x10" * 548], bytes([OP_CHECKSHRINCS, 0x04, 0xAA]), True),
    ]

    print("Case comparison (52785a92/3ea0f7a9 unconditional vs ff5ae3e84a lazy):")
    for label, items, script, want_std in cases:
        std_u, copy_u, ops_u = is_witness_standard_0xc0_unconditional(items, script)
        std_l, copy_l, ops_l = is_witness_standard_0xc0_lazy(items, script)
        assert std_u == want_std and std_l == want_std, "verdict mismatch on %s" % label
        print("  %-52s std=%-5s | uncond: copy=%6dB ops=%6d | lazy: copy=%6dB ops=%6d" % (
            label, std_u, copy_u, ops_u, copy_l, ops_l
        ))

    # Key overhead assertions
    assert is_witness_standard_0xc0_unconditional([], bytes([OP_NOP]) * max_empty_len) == (True, max_empty_len, max_empty_len)
    assert is_witness_standard_0xc0_lazy([], bytes([OP_NOP]) * max_empty_len) == (True, 0, 0)
    assert is_witness_standard_0xc0_unconditional([b"\x01" * 64], bytes([OP_NOP]) * max_sig64_len) == (True, max_sig64_len, max_sig64_len)
    assert is_witness_standard_0xc0_lazy([b"\x01" * 64], bytes([OP_NOP]) * max_sig64_len) == (True, 0, 0)
    assert is_witness_standard_0xc0_unconditional([b"\x02" * 5779], bytes([OP_NOP]) * max_over5778_len) == (False, max_over5778_len, max_over5778_len)
    assert is_witness_standard_0xc0_lazy([b"\x02" * 5779], bytes([OP_NOP]) * max_over5778_len) == (False, 0, 0)

    if args.files_dir:
        print("")
        verify_source_files(args.files_dir)

    print("\nALL CHECKS PASSED.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
