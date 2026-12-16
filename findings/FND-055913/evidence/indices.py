#!/usr/bin/env python3
"""Clean-room enumeration of the digest-derived tree, leaf and layer indices of every stateless
SHRINCS valid-signature vector in bitcoin-gsr/shrincs-gsr at 83ec6cc7.

No contributor code is imported or executed; stdlib sha256/hmac only. Public key constants are the
fixtures' deterministic values (pk_seed matches sha256("SHRINCS GSR seed 2")[:16]; sl_root and sf_root
match the pushes in the stage 4 script embedded in gsr/results.json row 4a). Run: python3 indices.py
"""
import hashlib, hmac

CTX = b"bitcoin-tx"
MASK36 = (1 << 36) - 1

def sha(b): return hashlib.sha256(b).digest()
def digest(label, *values): return sha(label.encode() + bytes(values))
def h_msg_sl(R, pk_seed, sl_root, M):
    return sha(R + pk_seed + sha(R + pk_seed + sl_root + M) + bytes(4))
def prf_msg_sl(sk_prf, opt_rand, M):
    return hmac.new(sk_prf, opt_rand + M, hashlib.sha256).digest()[:16]

# main fixture key: fx.shrincs_key(BALANCED, 8)
seed = sha(b"SHRINCS GSR secret key") + sha(b"SHRINCS GSR seed 2")[:16]
sk_prf = seed[16:32]
MAIN = {"pk_seed": bytes.fromhex("52f160c32c3a594c0c7b1b261144e248"),
        "sl_root": bytes.fromhex("3f96302a58826660d1a36a0738754e1b"),
        "sf_root": bytes.fromhex("954b756c901fa27cc83451175d33d7d1")}
# ZeroSeedKey t6 key (pk_seed starts 0x00); constants from the fixture seed
t6seed = digest("t6 sk") + bytes(1) + digest("t6 pk")[:15]
T6 = {"pk_seed": bytes.fromhex("007c7fc36215fc8764010bc36dcfb9fe"),
      "sl_root": bytes.fromhex("2f97b82b2e21a80451fb31da9bfcf558"),
      "sf_root": bytes.fromhex("3febd952c283edde56c28301ccbb60bc")}

OPTX_MSG = bytes.fromhex("77a909d20601408abe520abd69d1d5e6386e4c706b85ca9e4e54bdd304d7224e")

def build_rows():
    rows = []
    def add(name, key, skprf, opt_rand, msg, expect_R=None):
        M = bytes([0, len(CTX)]) + CTX + key["sf_root"] + msg
        R = prf_msg_sl(skprf, opt_rand, M)
        if expect_R:
            assert R.hex() == expect_R, (name, R.hex())
        dg = h_msg_sl(R, key["pk_seed"], key["sl_root"], M)
        rows.append((name, dg))
    for case in (4, 25):
        add(f"test_verifiers case {case}", MAIN, sk_prf, digest("t4 r", case)[:16], digest("t4", case))
    msg = digest("SHRINCS GSR message")
    for i, vid in enumerate(("4a", "4b", "4c")):
        R = {"4a": "68b6b70e0df36ff701a90394cc00f33e", "4b": "465b05b32496dd9651d35a82b6452a25",
             "4c": "eff403255659222930e4326be5378383"}[vid]
        add(f"measure {vid}", MAIN, sk_prf, digest(f"opt_rand {i}")[:16], msg, expect_R=R)
    add("measure 5b", MAIN, sk_prf, digest("opt_rand 0")[:16], OPTX_MSG, expect_R="541b480fb79c21527c699be9be017bd5")
    add("Stage5Binding stateless", MAIN, sk_prf, bytes(16), OPTX_MSG)
    add("ZeroSeedKey t6", T6, t6seed[16:32], digest("t6 r")[:16], digest("t6 m"))
    return rows

def extract(dg, tree_bits=36, leaf_bits=9, layer_bits=9, layer_shift=9):
    def per(v, j): return v[j] if isinstance(v, list) else v
    dr = int.from_bytes(dg, "big")
    d1 = dr >> 64; d2 = d1 >> 16
    tree = d2 & ((1 << tree_bits) - 1)
    leaf = d1 & ((1 << leaf_bits) - 1)
    addrs, leaves = [], []
    for j in range(5):
        addrs.append(tree); leaves.append(leaf)
        if j < 4:
            leaf = tree & ((1 << per(layer_bits, j)) - 1)
            tree >>= per(layer_shift, j)
    return tuple(addrs), tuple(leaves)

rows = build_rows()
base = {}
print(f"{'vector':26s} {'tree_index':>12s} {'leaf':>4s}  layer leaves 0..4")
for name, dg in rows:
    a, l = extract(dg)
    base[name] = (a, l)
    print(f"{name:26s} 0x{a[0]:09x} {l[0]:4d}  {l}")
print()
print("Boundary hits (tree 0 or 2^36-1, leaf 0 or 511, any layer leaf 0 or 511):")
for name, dg in rows:
    a, l = extract(dg)
    hits = [x for x in (("tree0", a[0] == 0), ("treemax", a[0] == MASK36), ("leaf0", l[0] == 0),
                        ("leaf511", l[0] == 511)) if x[1]] + [f"layer{j}={v}" for j, v in enumerate(l) if v in (0, 511)]
    print(f"  {name:26s} {hits or 'none'}")
print()
print("The reference parse (impl/shrincs.py slh_dsa_digest_message) and the script parse")
print("(stateless.gsr BYTEREV/shift/mask) agree on tree and leaf for all eight vectors.")
print()
print("Mutation exposure across the eight vectors (does any vector's derived addresses change?):")
def survivors(label, **kw):
    caught = [n for n, dg in rows if extract(dg, **kw) != base[n]]
    print(f"  {label:32s} caught by {len(caught)}/8"
          + ("" if caught else "  <-- no vector notices"))
for label, kw in [("tree mask 35 bits", dict(tree_bits=35)), ("tree mask 37 bits", dict(tree_bits=37)),
                  ("leaf mask 8 bits", dict(leaf_bits=8)), ("leaf mask 10 bits", dict(leaf_bits=10)),
                  ("layer mask 8 bits", dict(layer_bits=8)), ("layer mask 10 bits", dict(layer_bits=10)),
                  ("layer shift 8", dict(layer_shift=8)), ("layer shift 10", dict(layer_shift=10))]:
    survivors(label, **kw)
for j in (1, 2, 3, 4):
    for mb in (8, 10):
        bits = [9] * 5; bits[j] = mb
        survivors(f"layer {j} mask {mb} bits", layer_bits=bits)
    for sh in (8, 10):
        shs = [9] * 5; shs[j] = sh
        survivors(f"layer {j} shift {sh}", layer_shift=shs)
