---
id: "PIN-R0-bip"
type: "baseline-pin"
title: "SHRINCS BIP draft (canonical specification and state guidance)"
summary: "The draft BIP text SHRINCS.md plus its companion state-management note and templating scripts, pinned at the R0 commit."
key: "bip"
baseline: "R0"
role: "Canonical spec & state guidance (BIP draft)"
repo: "SHRINCS/shrincs-bip"
commit: "5a6878a03bb9e7be713b310f3d7ca31d8a05ec14"
object_format: "sha1"
paths:
  "SHRINCS.md": "0aa1d997043ebfba4ab4db665eab65dbdb66bee3"
  "docs/state.md": "f6d04a55a5ac84b30b375ad69a4ae695de3d8194"
  "pydoc_insert.py": "a1e8af1d1a918c24ee2cdd86403a1f7ea97ba67b"
  "impl/meta/__init__.py": "eb2ec2cc94b333d84eb7ec0bffa072390adb47b3"
  "impl/meta/common.py": "3f459567217102c53b6778f91086ca083ec665f6"
  "impl/meta/stateful_params.py": "e068dca0460b7ecc8f4a23d71c2a31e3a3c92747"
  "impl/meta/stateless_params.py": "6e3d4d0cd8d97ebdbac76b4baa942e643c795673"
license: "CC0-1.0 OR MIT"
license_paths:
  - "SHRINCS.md"
  - "impl/meta/__init__.py"
  - "impl/meta/common.py"
  - "impl/meta/stateful_params.py"
  - "impl/meta/stateless_params.py"
family: "A"
bip_window: "5a6878a03bb9e7be713b310f3d7ca31d8a05ec14"
adapter: null
constant_time_claim: false
date_pinned: "2026-12-10"
citation:
  kind: "external-paper"
  title: "ePrint 2025/2203 (academic paper the BIP derives from)"
  url: "https://eprint.iacr.org/2025/2203"
  revision: "unverified (not pinned in docs/02; one third-party implementation cites revision 2025-12-05)"
  archive_url: "unverified (timestamped archive copy to be recorded at Phase 1 bootstrap)"
  pdf_sha256: "unverified (to be computed at Phase 1 bootstrap)"
  license: "not checked"
unverified: ["citation.revision", "citation.archive_url", "citation.pdf_sha256"]
---

# PIN-R0-bip: SHRINCS BIP draft (canonical specification and state guidance)

SHRINCS.md is the draft Bitcoin Improvement Proposal for the SHRINCS hash-based signature scheme (3,310 lines at R0). It is the primary review target. `docs/state.md` holds the caller-side state-management guidance that is in launch review scope (Bitcoin RBF, PSBT retries, backup split-brain). `pydoc_insert.py` is the script that copies Python functions and constants from `impl/shrincs.py` into the Markdown.

## Pin

- Repository: `SHRINCS/shrincs-bip` (branch `main`)
- Commit: `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14` (SHA-1 object format, 40 hex digits)
- Role in this review: Canonical spec & state guidance (BIP draft)
- Family: A
- BIP window: 5a6878a03bb9e7be713b310f3d7ca31d8a05ec14
- Constant-time claim: no (timing side-channel claims are out of scope while this is false, 01 §3.5)

## Paths

| Path | Blob or SHA-256 |
|---|---|
| `SHRINCS.md` | `0aa1d997043ebfba4ab4db665eab65dbdb66bee3` |
| `docs/state.md` | `f6d04a55a5ac84b30b375ad69a4ae695de3d8194` |
| `pydoc_insert.py` | `a1e8af1d1a918c24ee2cdd86403a1f7ea97ba67b` |
| `impl/meta/__init__.py` | `eb2ec2cc94b333d84eb7ec0bffa072390adb47b3` |
| `impl/meta/common.py` | `3f459567217102c53b6778f91086ca083ec665f6` |
| `impl/meta/stateful_params.py` | `e068dca0460b7ecc8f4a23d71c2a31e3a3c92747` |
| `impl/meta/stateless_params.py` | `6e3d4d0cd8d97ebdbac76b4baa942e643c795673` |

## Permalinks

- Repository at the pinned commit: https://github.com/SHRINCS/shrincs-bip/tree/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14
- `SHRINCS.md`: https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/SHRINCS.md
- `docs/state.md`: https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/docs/state.md
- `pydoc_insert.py`: https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/pydoc_insert.py

## License

Upstream license as stated: `CC0-1.0 OR MIT`. SHRINCS.md carries an in-document `CC0-1.0 OR MIT` statement (lines 13 and 3269 at R0). The repository has no LICENSE file and the GitHub API reports no license. `docs/state.md` and the scripts carry no separate license header, so quotations from them follow the unlicensed limits (50/150 words).

Nothing from this repository is copied into shrincs.review (link-and-pin, C17, REQ-1319).

## Attribution (Template A, docs/02 §3.3)

> Quoted from `SHRINCS/shrincs-bip` at commit `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14`, `SHRINCS.md` lines `<a–b>`, https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/SHRINCS.md. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.

## External citation: the academic paper

The paper this BIP derives from is recorded here as citation metadata, not as a pin, because an ePrint revision has no commit ID (REQ-1104). Its revision, archive URL and PDF hash are not yet verified and must be filled in by the Phase 1 bootstrap.

Fields marked unverified: `citation.revision`, `citation.archive_url`, `citation.pdf_sha256`. They need checking against upstream before any finding relies on them.

## Correction (2026-12-11)

Blob ids for `docs/state.md`, `pydoc_insert.py`, `impl/meta/__init__.py`, `impl/meta/common.py`, `impl/meta/stateful_params.py`, `impl/meta/stateless_params.py` were `unverified` at the R0 cut. They are filled in from the operator's verified audit of this same commit (`/work/inputs/r1/AUDIT.md` F6 and `facts.json`, fetched for the R1 cut). This is a correction of facts about R0's own commit, not a rebaseline: the commit, role and every other field are unchanged. Records that already cited these blobs now check against the pin instead of being flagged `pin.blob-unverified`.
