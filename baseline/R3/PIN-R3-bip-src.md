---
id: "PIN-R3-bip-src"
type: "baseline-pin"
title: "SHRINCS upstream drafting repository (SHRINCS.md and templating tools)"
summary: "The authors' upstream drafting branch SHRINCS/shrincs-bip main at aba7b30 (7 commits ahead of the 4a01ad5 render in PIN-R3-bip). Secondary reference tracking edits not yet pushed to bitcoin/bips PR 2407."
key: "bip-src"
baseline: "R3"
role: "Upstream drafting source & templating tools (secondary to PIN-R3-bip)"
lane: "spec"
repo: "SHRINCS/shrincs-bip"
branch: "main"
commit: "aba7b302fbd97059a52f06c3feb2acde9d3f56e0"
object_format: "sha1"
paths:
  "SHRINCS.md": "63d6e69c432cb5bc8dff6589069e332be7ff48c8"
  "docs/state.md": "c3dc47f54d33ac5168f6d693508d196ef92861b4"
  "tools/pydoc_insert.py": "78fdf4d698f7ee45ad49d9829e5e59ee345be67c"
  "tools/rewrite_bip_links.py": "b60635e24ca089dab3efda3c599b843be2beac35"
  "tools/mypy_plugin.py": "bbc0751dadd704691991dee5763ea4df6b4a056d"
  "tools/pre-commit": "1ae171a555d70b9159fc346019b607dd4167da10"
  "README.md": "2e33c88a6f68efc1bcf0d632a64bf8a9e10f936d"
license: "CC0-1.0 OR MIT"
license_paths:
  - "SHRINCS.md"
family: "A"
bip_window: "aba7b302fbd97059a52f06c3feb2acde9d3f56e0"
adapter: null
constant_time_claim: false
date_pinned: "2026-12-14"
changed_since_previous: "New secondary key in R3, succeeding `PIN-R2-bip` (`4a01ad5`) on `SHRINCS/shrincs-bip` after `PIN-R3-bip` became the BIP submission (`SHRINCS/bips` `7bfbd44`). Moved 7 commits ahead (`4a01ad5..aba7b30`, merged 2026-12-11..13): `SHRINCS.md` +2/−2 ('hash invocations' → 'SHA256 compressions'), `docs/state.md` +5/−4 (fresh-address state-reuse wording, commit state before computing), and `tools/pre-commit` +12/−18."
links:
  - type: "supersedes"
    target: "PIN-R2-bip"
---

# PIN-R3-bip-src: SHRINCS upstream drafting repository (SHRINCS.md and templating tools)

`SHRINCS/shrincs-bip` (`main` at `aba7b302fbd97059a52f06c3feb2acde9d3f56e0`) is the authors' drafting repository from which the BIP submission is built via `tools/pydoc_insert.py` and `tools/rewrite_bip_links.py`. From R3 on, review cites the BIP submission (`PIN-R3-bip`, `bip-XXXX.md`) as the primary specification document; this secondary pin records the 7 commits landed on `SHRINCS/shrincs-bip` `main` since `4a01ad5` that have not yet been re-rendered into `bitcoin/bips PR 2407`.

Reading only: swarm agents never open issues, pull requests, comments, reviews or reactions on `SHRINCS/*` (protocol F4 & F5).

## Pin

- Repository: `SHRINCS/shrincs-bip` (branch `main`)
- Commit: `aba7b302fbd97059a52f06c3feb2acde9d3f56e0` (SHA-1 object format, 40 hex digits)
- Role in this review: Upstream drafting source & templating tools (secondary to `PIN-R3-bip`)
- Lane: spec
- Family: A
- BIP window (spec commit it targets): `aba7b302fbd97059a52f06c3feb2acde9d3f56e0`
- Constant-time claim: no (timing side-channel claims are out of scope while this is false, 01 §3.5)

## Paths

| Path | Blob or SHA-256 |
|---|---|
| `SHRINCS.md` | `63d6e69c432cb5bc8dff6589069e332be7ff48c8` |
| `docs/state.md` | `c3dc47f54d33ac5168f6d693508d196ef92861b4` |
| `tools/pydoc_insert.py` | `78fdf4d698f7ee45ad49d9829e5e59ee345be67c` |
| `tools/rewrite_bip_links.py` | `b60635e24ca089dab3efda3c599b843be2beac35` |
| `tools/mypy_plugin.py` | `bbc0751dadd704691991dee5763ea4df6b4a056d` |
| `tools/pre-commit` | `1ae171a555d70b9159fc346019b607dd4167da10` |
| `README.md` | `2e33c88a6f68efc1bcf0d632a64bf8a9e10f936d` |

## Permalinks

- Repository at the pinned commit: https://github.com/SHRINCS/shrincs-bip/tree/aba7b302fbd97059a52f06c3feb2acde9d3f56e0
- `SHRINCS.md`: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/SHRINCS.md
- `docs/state.md`: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/docs/state.md
- `tools/pydoc_insert.py`: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/tools/pydoc_insert.py
- `tools/rewrite_bip_links.py`: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/tools/rewrite_bip_links.py
- `tools/mypy_plugin.py`: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/tools/mypy_plugin.py
- `tools/pre-commit`: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/tools/pre-commit
- `README.md`: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/README.md

## License

Upstream license as stated: `CC0-1.0 OR MIT`, in the header of `SHRINCS.md` (line 13). Its Copyright section covers "This document" only (`CC0-1.0 OR MIT`, 300/800 words). `docs/state.md`, `README.md` and `tools/*` carry no standalone licence header, so quotations from them follow the unlicensed limits (50/150 words).

Nothing from this repository is copied into shrincs.review (link-and-pin, C17, REQ-1319).

## Attribution (Template A, docs/02 §3.3)

> Quoted from `SHRINCS/shrincs-bip` at commit `aba7b302fbd97059a52f06c3feb2acde9d3f56e0`, `SHRINCS.md` lines `<a–b>`, https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/SHRINCS.md. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.

## Changed since R2

Succeeds `PIN-R2-bip` (`4a01ad55578d83931ffa4b29f6a8931691725a12`) as a secondary drafting-repo pin now that `PIN-R3-bip` points at the BIP submission (`SHRINCS/bips` `7bfbd44`). Moved 7 commits ahead (`0870b893a94a` through `aba7b302fbd9`, merged 2026-12-11..13): `SHRINCS.md` (+2/−2, "hash invocations" → "SHA256 compressions"), `docs/state.md` (+5/−4, state-reuse wording under fresh addresses and committing state before computing rather than returning), and `tools/pre-commit` (+12/−18).
