---
id: "PIN-R1-csm"
type: "baseline-pin"
title: "CHECKSIGMUX tapscript integration draft (leaf version 0xc2)"
summary: "The CHECKSIGMUX draft: tapscript leaf version 0xc2 dispatching on a public-key flag byte. The deployed SHRINCSNET node also uses 0xc2, for P2MR; whether the rules agree is open."
key: "csm"
baseline: "R1"
role: "Bitcoin integration draft (CHECKSIGMUX leaf 0xc2; compare with the as-deployed P2MR 0xc2 leaf of PIN-R1-net-node)"
repo: "pqc-workgroup/CHECKSIGMUX"
commit: "81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6"
object_format: "sha256"
paths:
  "leaf-version-0xc2.mediawiki": "701b3eb5335dc2b1be1ab1397e676b8cb4a7bc3aa54e2603c859f1963c4a8ebb"
  "schnorr-bip340.mediawiki": "72bbfa07f77cc2fe78606b89ebe1ceaf16c27c5c51196e39798d5a2c3951350c"
license: "BSD-3-Clause"
license_paths:
  - "leaf-version-0xc2.mediawiki"
  - "schnorr-bip340.mediawiki"
family: "-"
bip_window: "n/a"
adapter: null
constant_time_claim: false
date_pinned: "2026-12-11"
changed_since_previous: "From `PIN-R0-csm`. Same commit as R0. Both path blobs filled in from the audit (SHA-256 object format; recomputed for `leaf-version-0xc2.mediawiki` from the verified copy). Role clarified against the deployed 0xc2 leaf (audit F5); see the section below."
---

# PIN-R1-csm: CHECKSIGMUX tapscript integration draft (leaf version 0xc2)

The CHECKSIGMUX draft defines tapscript leaf version `0xc2`, which dispatches signature checks on a scheme flag byte. No SHRINCS flag is assigned yet. This repository uses the SHA-256 git object format, so its commit ID has 64 hex digits (REQ-1104).

## Pin

- Repository: `pqc-workgroup/CHECKSIGMUX`
- Commit: `81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6` (SHA-256 object format, 64 hex digits)
- Role in this review: Bitcoin integration draft (CHECKSIGMUX leaf 0xc2; compare with the as-deployed P2MR 0xc2 leaf of PIN-R1-net-node)
- Family: not an implementation family
- BIP window (spec commit it targets): n/a
- Constant-time claim: no (timing side-channel claims are out of scope while this is false, 01 §3.5)

## Paths

| Path | Blob or SHA-256 |
|---|---|
| `leaf-version-0xc2.mediawiki` | `701b3eb5335dc2b1be1ab1397e676b8cb4a7bc3aa54e2603c859f1963c4a8ebb` |
| `schnorr-bip340.mediawiki` | `72bbfa07f77cc2fe78606b89ebe1ceaf16c27c5c51196e39798d5a2c3951350c` |

## Permalinks

- Repository at the pinned commit: https://github.com/pqc-workgroup/CHECKSIGMUX/tree/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6
- `leaf-version-0xc2.mediawiki`: https://github.com/pqc-workgroup/CHECKSIGMUX/blob/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6/leaf-version-0xc2.mediawiki
- `schnorr-bip340.mediawiki`: https://github.com/pqc-workgroup/CHECKSIGMUX/blob/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6/schnorr-bip340.mediawiki

## License

Upstream license as stated: `BSD-3-Clause`. In-document BSD-3-Clause; the repository has no LICENSE file. Do not imply endorsement by the authors (clause 3).

Nothing from this repository is copied into shrincs.review (link-and-pin, C17, REQ-1319).

## Attribution (Template A, docs/02 §3.3)

> Quoted from `pqc-workgroup/CHECKSIGMUX` at commit `81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6`, `leaf-version-0xc2.mediawiki` lines `<a–b>`, https://github.com/pqc-workgroup/CHECKSIGMUX/blob/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6/leaf-version-0xc2.mediawiki. Licensed as stated in that document: `BSD-3-Clause`. Not copied into this repository.

## Relation to the deployed 0xc2 leaf (open question)

Facts, from the audit (F5) and the pinned files:

- CHECKSIGMUX (this pin) defines leaf version `0xc2` as a tapscript dialect on any SegWit output that supports tapscript, **including P2TR**, with the signature scheme chosen by a public-key flag byte.
- The deployed node (`PIN-R1-net-node`, `doc/p2mr-pqc.md`) uses `0xc2` (control byte `0xc3`) as the "PQC leaf version" of **P2MR** (witness v2) only, with a bitmask key type (`0x01` SHRINCS, `0x03` and `0x07` hybrids), and adds `0xc4` for P-521 and a Tripwire.
- The deployed descriptor library (`PIN-R1-net-miniscript`, `src/descriptor/mux.rs`) implements the CHECKSIGMUX flag-byte form (flag `0x01` SHRINCS, `0x02` BIP340).

Open, not resolved here: whether the node's `0xc2` rules equal CHECKSIGMUX's, and whether they also apply under P2TR. LEAD-C carries the question. Until it is answered, a finding must say which of the two `0xc2` definitions it is about.

## Changed since R0

Same commit as R0. Both path blobs filled in from the audit (SHA-256 object format; recomputed for `leaf-version-0xc2.mediawiki` from the verified copy). Role clarified against the deployed 0xc2 leaf (audit F5); see the section below. Source: operator audit of R0, `facts.json` and verified file copies (fetched 2026-12-11T00:02:07Z; blob ids recomputed at the cut).

Every path value was checked against the operator's verified inputs (`/work/inputs/r1`, fetched 2026-12-11T00:02:07Z).
