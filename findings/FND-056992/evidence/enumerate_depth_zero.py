#!/usr/bin/env python3
"""Summarize control-block sizes in p2mr_hybrid_secp256k1_vectors.json.

Read-only JSON parsing with the Python standard library. Does not execute any
upstream code or transaction. Usage: enumerate_depth_zero.py PATH
"""
import json
import sys

path = sys.argv[1]
with open(path, "r", encoding="utf-8") as fh:
    data = json.load(fh)
vectors = data["vectors"]
print(f"vectors: {len(vectors)}")
depth_zero = 0
for i, vec in enumerate(vectors):
    cb = bytes.fromhex(vec["control_block"])
    if len(cb) == 1:
        depth_zero += 1
    print(
        f"row {i}: control_len={len(cb)} first=0x{cb[0]:02x} "
        f"leaf_version=0x{vec['leaf_version']:02x} error={vec['error']!r}"
    )
print(f"depth-zero (1-byte control block) rows: {depth_zero}")
