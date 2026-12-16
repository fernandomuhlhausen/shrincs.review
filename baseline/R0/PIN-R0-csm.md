---
id: "PIN-R0-csm"
type: "baseline-pin"
title: "CHECKSIGMUX tapscript integration draft (leaf version 0xc2)"
summary: "The Bitcoin integration draft that adds a tapscript leaf version dispatching on a scheme flag byte. In launch review scope."
key: "csm"
baseline: "R0"
role: "Bitcoin integration draft"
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
date_pinned: "2026-12-10"
unverified: []
---

# PIN-R0-csm: CHECKSIGMUX tapscript integration draft (leaf version 0xc2)

The CHECKSIGMUX draft defines tapscript leaf version `0xc2`, which dispatches signature checks on a scheme flag byte. No SHRINCS flag is assigned yet. This repository uses the SHA-256 git object format, so its commit ID has 64 hex digits (REQ-1104).

## Pin

- Repository: `pqc-workgroup/CHECKSIGMUX`
- Commit: `81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6` (SHA-256 object format, 64 hex digits)
- Role in this review: Bitcoin integration draft
- Family: not an implementation family
- BIP window: n/a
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

No fields are marked unverified.

## Correction (2026-12-11)

Blob ids for `leaf-version-0xc2.mediawiki`, `schnorr-bip340.mediawiki` were `unverified` at the R0 cut. They are filled in from the operator's verified audit of this same commit (`/work/inputs/r1/AUDIT.md` F6 and `facts.json`, fetched for the R1 cut). This is a correction of facts about R0's own commit, not a rebaseline: the commit, role and every other field are unchanged. Records that already cited these blobs now check against the pin instead of being flagged `pin.blob-unverified`.
