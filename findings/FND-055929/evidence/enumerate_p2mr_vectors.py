#!/usr/bin/env python3
"""Enumerate P2MR vector rows: leaf-script opcodes, key sizes/types and empty signatures.

Usage:
  python3 enumerate_p2mr_vectors.py [BITCOIN_DEV_ROOT]
Defaults to the current directory, expecting src/test/data/p2mr_*.json.
Reads only the two JSON files; runs no node code or contributor script.
"""
import json
import os
import sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else "."
HYBRID = os.path.join(ROOT, "src/test/data/p2mr_hybrid_secp256k1_vectors.json")
SCRIPT = os.path.join(ROOT, "src/test/data/p2mr_script_vectors.json")

OP = {
    0x00: "OP_0", 0x4f: "OP_1NEGATE", 0x51: "OP_1", 0x52: "OP_2", 0x53: "OP_3",
    0x75: "OP_DROP", 0x87: "OP_EQUAL", 0x88: "OP_EQUALVERIFY", 0x91: "OP_NOT",
    0x9c: "OP_NUMEQUAL", 0xac: "OP_CHECKSIG", 0xad: "OP_CHECKSIGVERIFY",
    0xba: "OP_CHECKSIGADD", 0xae: "OP_CHECKMULTISIG", 0xb1: "OP_CLTV", 0xb2: "OP_CSV",
}


def read_leaf(hexleaf):
    b = bytes.fromhex(hexleaf)
    ops = []
    i = 0
    while i < len(b):
        c = b[i]
        if c == 0:
            ops.append(("OP_0", b"")); i += 1
        elif 1 <= c <= 75:
            n = c; ops.append((f"push{n}", b[i + 1:i + 1 + n])); i += 1 + n
        elif c == 0x4c:
            n = b[i + 1]; ops.append((f"push{n}", b[i + 2:i + 2 + n])); i += 2 + n
        elif c == 0x4d:
            n = int.from_bytes(b[i + 1:i + 3], "little"); ops.append((f"push{n}", b[i + 3:i + 3 + n])); i += 3 + n
        elif c == 0x4e:
            n = int.from_bytes(b[i + 1:i + 5], "little"); ops.append((f"push{n}", b[i + 5:i + 5 + n])); i += 5 + n
        else:
            ops.append((OP.get(c, f"op_0x{c:02x}"), None)); i += 1
    return ops


def key_kind(pub):
    if len(pub) == 147 and pub[0] == 0x07:
        return "hybrid0x07"
    if len(pub) == 98 and pub[0] == 0x01:
        return "hybrid98"
    if len(pub) == 49 and pub[0] == 0x01:
        return "shrincs49"
    if len(pub) == 115 and pub[0] == 0x03:
        return "hybrid0x03_115"
    if len(pub) == 66 and pub[0] == 0x01:
        return "p521_66"
    return f"other_len{len(pub)}"


def parse_tx_witness(txhex):
    """Return the first input's witness stack (a list of bytes) from a serialized tx."""
    b = bytes.fromhex(txhex); p = 0
    p += 4  # version
    if b[p:p + 2] == b"\x00\x01":
        p += 2
    def varint():
        nonlocal p
        c = b[p]
        if c < 0xfd:
            p += 1; return c
        if c == 0xfd:
            v = int.from_bytes(b[p + 1:p + 3], "little"); p += 3; return v
        if c == 0xfe:
            v = int.from_bytes(b[p + 1:p + 5], "little"); p += 5; return v
        v = int.from_bytes(b[p + 1:p + 9], "little"); p += 9; return v
    def blob():
        nonlocal p
        n = varint(); out = b[p:p + n]; p += n; return out
    nin = varint()
    for _ in range(nin):
        p += 32 + 4
        blob()
        p += 4
    nout = varint()
    for _ in range(nout):
        p += 8
        blob()
    nstack = varint()
    return [blob() for _ in range(nstack)]


def summarize(leaf):
    pks = []
    names = []
    for name, data in leaf:
        if data is not None and name.startswith("push") and len(data) > 20:
            pks.append(data)
            names.append("<" + key_kind(data) + ">")
        elif data is not None and name.startswith("push"):
            names.append("<" + str(len(data)) + "B>")
        else:
            names.append(name)
    return " ".join(names), [key_kind(x) for x in pks]


def main():
    h = json.load(open(HYBRID))
    print("hybrid file:", len(h["vectors"]), "rows")
    for i, v in enumerate(h["vectors"]):
        ops, kinds = summarize(read_leaf(v["leaf_script"]))
        sig = bytes.fromhex(v["signature"])
        print(f"  hybrid[{i}] kinds={kinds} sig_empty={len(sig) == 0} ops={ops} error={v.get('error')!r}")

    s = json.load(open(SCRIPT))
    print("script file:", len(s), "rows")
    for i, v in enumerate(s):
        stack = parse_tx_witness(v["tx"])
        leaf = stack[-2] if len(stack) >= 2 else b""
        ops, kinds = summarize(read_leaf(leaf.hex()))
        sigs = [len(x) for x in stack[:-2]]
        if any(k in ("hybrid0x07", "hybrid98") for k in kinds) or "OP_CHECKSIGVERIFY" in ops:
            print(f"  script[{i}] kinds={kinds} sig_lens={sigs} ops={ops} error={v.get('error')!r}")

    verify_rows = []
    hybrid_sig_rows = []
    empty_rows = []
    for i, v in enumerate(s):
        stack = parse_tx_witness(v["tx"])
        leaf = stack[-2] if len(stack) >= 2 else b""
        ops, kinds = summarize(read_leaf(leaf.hex()))
        if "OP_CHECKSIGVERIFY" in ops:
            verify_rows.append((i, kinds))
        if any(k in ("hybrid0x07", "hybrid98") for k in kinds):
            hybrid_sig_rows.append(i)
            if any(len(x) == 0 for x in stack[:-2]):
                empty_rows.append(i)
    print("script rows with hybrid keys:", hybrid_sig_rows)
    print("script rows with hybrid keys and an empty signature:", empty_rows)
    print("script rows with OP_CHECKSIGVERIFY:", verify_rows)
    print("hybrid ops any key type:", sum(1 for x in verify_rows if any(k in ("hybrid0x07", "hybrid98") for k in x[1])))


if __name__ == "__main__":
    main()
