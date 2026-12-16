#!/usr/bin/env python3
"""Clean-room verification of the libshrincs tutorial VST ADRS contract vs wots.h.

Models the 12-constructor `adrs` inductive type from proof/model/address.v
(SHRINCS/libshrincs@0c572e74, L61-74, L94-106, L140-246) and `clean_anchor`
from proof/vst/contract/public.v (L250-251) using Python 3 stdlib only.
Does not execute any upstream code.
"""
from fractions import Fraction

# (constructor, type_byte, anchor_tag_bound, pa_bound, pb_bound, pc_bound)
ADRS_CONSTRUCTORS = [
    ("Wc_hash",    16, 256, 1,   32, 15),
    ("Wc_prf",     21, 256, 1,   32, 1),
    ("Wc_pk",      17, 256, 1,   1,  1),
    ("Wc_grind",   22, 256, 1,   1,  1),
    ("Fxmss",      18, 256, 1,   1,  1),
    ("Tw_hash",     0,   6, 512, 35, 15),
    ("Tw_prf",      5,   6, 512, 35, 1),
    ("Tw_pk",       1,   6, 512, 1,  1),
    ("Fors_roots",  4,   6, 512, 1,  1),
    ("Xmss_tree",   2,   6, 1,   10, 512),
    ("Fors_tree",   3,   6, 512, 14, 81920),
    ("Fors_prf",    6,   6, 512, 1,  81920),
]

BY_TYPE = {tb: (name, tm, pam, pbm, pcm) for name, tb, tm, pam, pbm, pcm in ADRS_CONSTRUCTORS}

# Exact 8 ADRS values from test/wots/vectors/wotsc.kat (blob e28272b3, L11/22/33/44/55/66/77/88)
WOTSC_KAT_ADRS = [
    (0, 11, "000102030405060708090a0b0c0d0e0f101112131415"),
    (1, 22, "00000000000000000000000000000000000000000000"),
    (2, 33, "00000000000000000000000000000000000000000000"),
    (3, 44, "2a001122334455667700000000000000000000000000"),
    (4, 55, "14194b7259ac025d886600133d17c79e2dcf7949ead4"),
    (5, 66, "1429b8e958f39bc2857d93dbe825081355dcb6337eb8"),
    (6, 77, "488ec0ba73f94845edec57c4a91f6e2f50dd00bfa558"),
    (7, 88, "24b699ad3b851c0c32b8f8234663a8a82ee4c0f8149b"),
]


def check_adrs_buffer(raw: bytes) -> tuple[bool, bool, str]:
    assert len(raw) == 22
    tag = raw[0]
    t = raw[9]
    pa = int.from_bytes(raw[10:14], "big")
    pb = int.from_bytes(raw[14:18], "big")
    pc = int.from_bytes(raw[18:22], "big")
    if t not in BY_TYPE:
        return False, False, f"type 0x{t:02x} ({t}) not in 12 ADRS tags"
    name, tm, pam, pbm, pcm = BY_TYPE[t]
    in_adrs = (tag < tm) and (pa < pam) and (pb < pbm) and (pc < pcm)
    in_clean = in_adrs and (pa == 0 and pb == 0 and pc == 0)
    return in_adrs, in_clean, f"{name}(tag={tag}<{tm}, pa={pa}<{pam}, pb={pb}<{pbm}, pc={pc}<{pcm})"


def main() -> None:
    adrs_over_2_64 = sum(tm * pam * pbm * pcm for _, _, tm, pam, pbm, pcm in ADRS_CONSTRUCTORS)
    clean_over_2_64 = sum(tm for _, _, tm, _, _, _ in ADRS_CONSTRUCTORS)
    p_adrs = Fraction(adrs_over_2_64, 2**112)
    p_clean = Fraction(clean_over_2_64, 2**112)

    assert adrs_over_2_64 == 3_776_762_624
    assert clean_over_2_64 == 1_322
    print(f"adrs representable fraction : {p_adrs} (~{float(p_adrs):.6e})")
    print(f"adrs & clean_anchor fraction: {p_clean} (~{float(p_clean):.6e})")

    # Zero-initialized buffer with addr[0] = leaf_height (addr[9] == 0 == SL_WOTS_TW_HASH)
    zero_buf_ok = [h for h in range(256) if check_adrs_buffer(bytes([h]) + bytes(21))[0]]
    zero_buf_fail = [h for h in range(256) if not check_adrs_buffer(bytes([h]) + bytes(21))[0]]
    assert zero_buf_ok == list(range(6))
    assert zero_buf_fail == list(range(6, 256))
    print(f"zero-init buffer addr[0]=h  : {len(zero_buf_ok)}/256 ok (0..5), {len(zero_buf_fail)}/256 rejected (6..255)")

    # Classify all 8 wotsc.kat vectors
    kat_fail = 0
    for idx, lineno, hx in WOTSC_KAT_ADRS:
        in_adrs, in_clean, detail = check_adrs_buffer(bytes.fromhex(hx))
        if not in_adrs:
            kat_fail += 1
        print(f"  wotsc.kat[{idx}] L{lineno}: adrs={in_adrs} clean_anchor={in_clean} ({detail})")
    assert kat_fail == 6
    print(f"wotsc.kat summary           : {kat_fail}/8 rejected by adrs_to_vals (including case 3 with all-zero payload)")

    # Post-sign addr state (src/wots.c L206-209 leaves i=31 -> ADRS_CHAIN = 31)
    post_sign = bytes([254]) + bytes(8) + bytes([16]) + (0).to_bytes(4, "big") + (31).to_bytes(4, "big") + (0).to_bytes(4, "big")
    in_adrs, in_clean, detail = check_adrs_buffer(post_sign)
    assert in_adrs is True and in_clean is False
    print(f"post-sign addr (i=31)       : adrs={in_adrs} clean_anchor={in_clean} ({detail})")


if __name__ == "__main__":
    main()
