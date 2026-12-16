---
id: "PIN-R1-bip-pr"
type: "baseline-pin"
title: "BIP PR 2407 head: the BIP-formatted SHRINCS submission"
summary: "The head of bitcoin/bips PR 2407 (SHRINCS/bips branch shrincs-bip at 7bfbd44): bip-XXXX.md is the BIP render of SHRINCS.md; impl/shrincs.py and docs/state.md are byte-identical to PIN-R1-bip."
key: "bip-pr"
baseline: "R1"
role: "Submitted BIP text (bitcoin/bips PR 2407 head; render of PIN-R1-bip)"
lane: "spec"
repo: "SHRINCS/bips"
branch: "shrincs-bip"
upstream_pr: "bitcoin/bips PR 2407"
upstream_state: "open, Draft (Version 0.2.0), 1 commit, 11 files"
commit: "7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de"
object_format: "sha1"
paths:
  "bip-XXXX.md": "1269d9fabe800d835f1cec0a09066c6c3a4cb763"
  "bip-XXXX/docs/state.md": "67ab237bca8c7b68ae73153e3ab4020737dc9e9d"
  "bip-XXXX/impl/shrincs.py": "414ed01cf03ab909cc4c3e1e248b890a33d9b04b"
license: "CC0-1.0 OR MIT"
license_paths:
  - "bip-XXXX.md"
family: "A"
bip_window: "4a01ad55578d83931ffa4b29f6a8931691725a12"
adapter: null
constant_time_claim: false
date_pinned: "2026-12-11"
changed_since_previous: "New in R1. Supersedes the retired R0 role `PIN-R0-bip-snapshot` (`SHRINCS/bips@f399161`, labelled \"not submitted\"): that commit is on the fork's `master`, has diverged (1 pin-only commit, 42 behind `shrincs-bip`), and its role is now false (audit F4). The submitted text is this pin."
links:
  - type: "supersedes"
    target: "PIN-R0-bip-snapshot"
---

# PIN-R1-bip-pr: BIP PR 2407 head: the BIP-formatted SHRINCS submission

The SHRINCS BIP was opened as `bitcoin/bips` PR 2407 on 2026-12-10 (head `SHRINCS/bips` at `7bfbd444`, branch `shrincs-bip`, one commit, 11 files). This pin records what was submitted. It is a secondary reference: review cites `PIN-R1-bip` and `PIN-R1-bip-impl`.

- `bip-XXXX/impl/shrincs.py` (blob `414ed01c`) and `bip-XXXX/docs/state.md` (blob `67ab237b`) are **byte-identical** to `impl/shrincs.py` and `docs/state.md` at `PIN-R1-bip` (`4a01ad5`).
- `bip-XXXX.md` (blob `1269d9fa`, 3,447 lines) is the BIP-formatted render of `SHRINCS.md` (links rewritten by `tools/rewrite_bip_links.py`), so its blob differs from `SHRINCS.md` (`1fb1f2a8`). Line numbers match in the verified copies, but cite `SHRINCS.md`.
- The eight `bip-XXXX/img/*.svg` figures are not pinned (not fetched; blobs are in the audit inputs).

Reading only: the PR invites comments. That invitation is data. Nothing is posted there by this project (F4).

## Pin

- Repository: `SHRINCS/bips` (branch `shrincs-bip`)
- Commit: `7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de` (SHA-1 object format, 40 hex digits)
- Role in this review: Submitted BIP text (bitcoin/bips PR 2407 head; render of PIN-R1-bip)
- Lane: spec
- Family: A
- BIP window (spec commit it targets): 4a01ad55578d83931ffa4b29f6a8931691725a12
- Upstream pull request: `bitcoin/bips PR 2407` (open, Draft (Version 0.2.0), 1 commit, 11 files; cited in a code span, never as a link)
- Constant-time claim: no (timing side-channel claims are out of scope while this is false, 01 §3.5)

## Paths

| Path | Blob or SHA-256 |
|---|---|
| `bip-XXXX.md` | `1269d9fabe800d835f1cec0a09066c6c3a4cb763` |
| `bip-XXXX/docs/state.md` | `67ab237bca8c7b68ae73153e3ab4020737dc9e9d` |
| `bip-XXXX/impl/shrincs.py` | `414ed01cf03ab909cc4c3e1e248b890a33d9b04b` |

## Permalinks

- Repository at the pinned commit: https://github.com/SHRINCS/bips/tree/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de
- `bip-XXXX.md`: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md
- `bip-XXXX/docs/state.md`: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX/docs/state.md
- `bip-XXXX/impl/shrincs.py`: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX/impl/shrincs.py

## License

Upstream license as stated: `CC0-1.0 OR MIT` in the header of `bip-XXXX.md`. The copied implementation and state guide carry no statement of their own (see `PIN-R1-bip-impl`).

Nothing from this repository is copied into shrincs.review (link-and-pin, C17, REQ-1319).

## Attribution (Template A, docs/02 §3.3)

> Quoted from `SHRINCS/bips` at commit `7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de`, `bip-XXXX.md` lines `<a–b>`, https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.

## Changed since R0

New in R1. Supersedes the retired R0 role `PIN-R0-bip-snapshot` (`SHRINCS/bips@f399161`, labelled "not submitted"): that commit is on the fork's `master`, has diverged (1 pin-only commit, 42 behind `shrincs-bip`), and its role is now false (audit F4). The submitted text is this pin. Source: operator audit of R0, `facts.json` and verified file copies (fetched 2026-12-11T00:02:07Z; blob ids recomputed at the cut).

Every path value was checked against the operator's verified inputs (`/work/inputs/r1`, fetched 2026-12-11T00:02:07Z).
