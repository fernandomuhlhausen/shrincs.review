#!/usr/bin/env python3
"""Enumerate P2MR control-block first bytes in the hybrid and script vectors.

Standard library only. Does not import or run any code from the pinned tree.

Usage:
    python3 enumerate_control_bytes.py <hybrid_vectors.json> [<script_vectors.json>]
"""
import json
import sys
from pathlib import Path


def compact_size(data, pos):
    first = data[pos]
    pos += 1
    if first < 253:
        return first, pos
    width = {253: 2, 254: 4, 255: 8}[first]
    return int.from_bytes(data[pos:pos + width], "little"), pos + width


def witness_stack(tx_hex):
    data = bytes.fromhex(tx_hex)
    pos = 4
    has_witness = data[pos:pos + 2] == b"\x00\x01"
    if has_witness:
        pos += 2
    vin_count, pos = compact_size(data, pos)
    for _ in range(vin_count):
        pos += 36
        script_len, pos = compact_size(data, pos)
        pos += script_len + 4
    vout_count, pos = compact_size(data, pos)
    for _ in range(vout_count):
        pos += 8
        script_len, pos = compact_size(data, pos)
        pos += script_len
    stacks = []
    if has_witness:
        for _ in range(vin_count):
            item_count, pos = compact_size(data, pos)
            stack = []
            for _ in range(item_count):
                item_len, pos = compact_size(data, pos)
                stack.append(data[pos:pos + item_len])
                pos += item_len
            stacks.append(stack)
    return stacks[0] if stacks else []


def control_first_byte(row):
    cb = row.get("control_block")
    if cb:
        return int(cb[:2], 16) if len(cb) >= 2 else None, len(cb) // 2, "control_block"
    tx = row.get("tx")
    if tx:
        stack = witness_stack(tx)
        if stack:
            last = stack[-1]
            return last[0] if last else None, len(last), "tx witness last item"
    return None, None, "none"


def summarize(label, rows):
    print(f"{label}: {len(rows)} rows")
    counts = {}
    out = []
    for i, row in enumerate(rows):
        first, length, source = control_first_byte(row)
        err = row.get("error")
        low_set = bool(first & 1) if first is not None else None
        if first is not None:
            counts[first] = counts.get(first, 0) + 1
        print(f"  [{i}] leaf_version={row.get('leaf_version')} control[0]="
              f"{('0x%02x' % first) if first is not None else 'none'} "
              f"low_bit_set={low_set} len={length} source={source} error={err!r}")
        out.append((i, first, err, source))
    print("  first-byte counts:", {f"0x{k:02x}": v for k, v in sorted(counts.items())})
    return out


def main():
    hybrid = json.loads(Path(sys.argv[1]).read_text())["vectors"]
    hy = summarize("hybrid vectors", hybrid)
    print("  hybrid rows with control[0] low bit clear:",
          [i for i, first, err, _ in hy if first is not None and not (first & 1)])
    print("  hybrid rows whose expected error mentions a control bit:",
          [i for i, first, err, _ in hy if err and "control" in err.lower()])
    if len(sys.argv) > 2:
        print()
        script = json.loads(Path(sys.argv[2]).read_text())
        sc = summarize("script vectors", script)
        bit_rows = [i for i, first, err, _ in sc
                    if err and "lowest bit" in err.lower()]
        print("  script rows whose expected error is the control-bit rule:", bit_rows)
        for i in bit_rows:
            first, length, source = control_first_byte(script[i])
            print(f"    row {i}: control[0]={'0x%02x' % first} len={length} source={source}")


if __name__ == "__main__":
    main()
