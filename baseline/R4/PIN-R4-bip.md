---
id: "PIN-R4-bip"
type: "baseline-pin"
title: "SHRINCS BIP specification (bip-XXXX.md, Version 0.2.0) and state guidance"
summary: "The primary SHRINCS specification and state guide: the head of bitcoin/bips PR 2407 (SHRINCS/bips branch shrincs-bip at 7bfbd44, Version 0.2.0). Read-only via commit-pinned blob URLs; swarm agents never interact with bitcoin/bips or SHRINCS/*."
key: "bip"
baseline: "R4"
role: "Canonical SHRINCS BIP specification & state guidance (bitcoin/bips PR 2407 head)"
lane: "spec"
repo: "SHRINCS/bips"
branch: "shrincs-bip"
upstream_pr: "bitcoin/bips PR 2407"
upstream_state: "open (Version 0.2.0), 1 commit, 11 files"
commit: "7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de"
object_format: "sha1"
paths:
  "bip-XXXX.md": "1269d9fabe800d835f1cec0a09066c6c3a4cb763"
  "bip-XXXX/docs/state.md": "67ab237bca8c7b68ae73153e3ab4020737dc9e9d"
  "bip-XXXX/impl/shrincs.py": "414ed01cf03ab909cc4c3e1e248b890a33d9b04b"
  "bip-XXXX/img/adrs-stateful.svg": "0ae6f72130c65ed978bbd9589887ca81734b7f41"
  "bip-XXXX/img/adrs-stateless.svg": "f0313e12afd2b76848a874a74a9dd593ec609180"
  "bip-XXXX/img/fors.svg": "9ceb79757bee2c4c9b832606414b1b63b0cfa5e0"
  "bip-XXXX/img/hypertree-signature.svg": "931e5b8133ecf406b77f0eb9fd4b7ef393be581c"
  "bip-XXXX/img/hypertree.svg": "30e90d8a38f5c44871c90a0b696283df103d689a"
  "bip-XXXX/img/shrincs-keys.svg": "faccb611e0b6c98d64b26383397bb8d87363ac98"
  "bip-XXXX/img/slh-dsa-signature.svg": "eaf181514fae5669885d8cd0f08e1af1341722b0"
  "bip-XXXX/img/wots-diagram-generic.svg": "a4cb9b55d426a7dc33b6bb0e0a2ca37c1e3e246c"
license: "CC0-1.0 OR MIT"
license_paths:
  - "bip-XXXX.md"
family: "A"
bip_window: "4a01ad55578d83931ffa4b29f6a8931691725a12"
adapter: null
constant_time_claim: false
date_pinned: "2026-12-14"
changed_since_previous: "Promoted to primary `bip` source document (owner decision 2026-12-14, ADR 0045), superseding `PIN-R2-bip-pr` at the same commit (`SHRINCS/bips` `7bfbd44`, `bitcoin/bips PR 2407` head, no longer GitHub Draft) with all 11 submitted file blobs now verified. The authors' upstream drafting repository moves to secondary pin `PIN-R4-bip-src` at `SHRINCS/shrincs-bip` `aba7b30` (+7 commits)."
links:
  - type: "supersedes"
    target: "PIN-R2-bip-pr"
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

# PIN-R4-bip: SHRINCS BIP specification (bip-XXXX.md, Version 0.2.0) and state guidance

From R3 on, the BIP submission itself (`bip-XXXX.md`, 3,447 lines, header `Version: 0.2.0`, submitted as `bitcoin/bips PR 2407` from `SHRINCS/bips` branch `shrincs-bip` at `7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de`) is the **primary canonical specification source document** for the review (owner decision 2026-12-14, ADR 0045). `bip-XXXX/docs/state.md` is the supplemental guide for stateful signers, and `bip-XXXX/impl/shrincs.py` is byte-identical (`414ed01c`) to `impl/shrincs.py` at `PIN-R4-bip-impl`. All 11 files in the submission, including the eight SVG figures, are pinned by verified git blob ID below.

**Zero direct interaction (protocol F4 & F5, hard rule).** No agent or automated component in the swarm may ever interact with `bitcoin/bips` (including `bitcoin/bips PR 2407`) or any `SHRINCS/*` repository directly: no comments, reviews, reactions, issues, pull requests, stars, forks, or clickable issue/PR/commit URLs that generate GitHub cross-references. Agents read only commit-pinned blob URLs (`https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/...`) and cite `bitcoin/bips PR 2407` strictly inside code spans.

Line numbers in `bip-XXXX.md` at `7bfbd44` match `SHRINCS.md` at `4a01ad5` (`PIN-R1-bip` / `PIN-R2-bip`) 1-for-1 (both 3,447 lines; only relative BIP links differ). The upstream drafting repository's newer `main` head (`aba7b30`, +7 commits) is tracked separately in `PIN-R4-bip-src`.

## Pin

- Repository: `SHRINCS/bips` (branch `shrincs-bip`)
- Commit: `7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de` (SHA-1 object format, 40 hex digits)
- Role in this review: Canonical SHRINCS BIP specification & state guidance (`bitcoin/bips PR 2407` head)
- Lane: spec
- Family: A
- BIP window (spec commit it renders): `4a01ad55578d83931ffa4b29f6a8931691725a12`
- Upstream pull request: `bitcoin/bips PR 2407` (open, Version 0.2.0, 1 commit, 11 files; cited in a code span, never as a link)
- Constant-time claim: no (timing side-channel claims are out of scope while this is false, 01 §3.5)

## Paths

| Path | Blob or SHA-256 |
|---|---|
| `bip-XXXX.md` | `1269d9fabe800d835f1cec0a09066c6c3a4cb763` |
| `bip-XXXX/docs/state.md` | `67ab237bca8c7b68ae73153e3ab4020737dc9e9d` |
| `bip-XXXX/impl/shrincs.py` | `414ed01cf03ab909cc4c3e1e248b890a33d9b04b` |
| `bip-XXXX/img/adrs-stateful.svg` | `0ae6f72130c65ed978bbd9589887ca81734b7f41` |
| `bip-XXXX/img/adrs-stateless.svg` | `f0313e12afd2b76848a874a74a9dd593ec609180` |
| `bip-XXXX/img/fors.svg` | `9ceb79757bee2c4c9b832606414b1b63b0cfa5e0` |
| `bip-XXXX/img/hypertree-signature.svg` | `931e5b8133ecf406b77f0eb9fd4b7ef393be581c` |
| `bip-XXXX/img/hypertree.svg` | `30e90d8a38f5c44871c90a0b696283df103d689a` |
| `bip-XXXX/img/shrincs-keys.svg` | `faccb611e0b6c98d64b26383397bb8d87363ac98` |
| `bip-XXXX/img/slh-dsa-signature.svg` | `eaf181514fae5669885d8cd0f08e1af1341722b0` |
| `bip-XXXX/img/wots-diagram-generic.svg` | `a4cb9b55d426a7dc33b6bb0e0a2ca37c1e3e246c` |

## Permalinks

- Repository at the pinned commit: https://github.com/SHRINCS/bips/tree/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de
- `bip-XXXX.md`: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md
- `bip-XXXX/docs/state.md`: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX/docs/state.md
- `bip-XXXX/impl/shrincs.py`: https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX/impl/shrincs.py

## License

Upstream license as stated: `CC0-1.0 OR MIT` in the header of `bip-XXXX.md` (line 13) and its Copyright section ("This document is licensed under either the CC0-1.0 or MIT license"). The copied implementation (`bip-XXXX/impl/shrincs.py`) and state guide (`bip-XXXX/docs/state.md`) carry no standalone licence header (see `PIN-R4-bip-impl`), so quotations from them follow the unlicensed limits (50/150 words), while `bip-XXXX.md` keeps the 300/800 limits.

Nothing from this repository is copied into shrincs.review (link-and-pin, C17, REQ-1319).

## Attribution (Template A, docs/02 §3.3)

> Quoted from `SHRINCS/bips` at commit `7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de`, `bip-XXXX.md` lines `<a–b>`, https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.

## External citation: the academic paper

Carried from `PIN-R0-bip` unchanged: ePrint 2025/2203, revision, archive URL and PDF hash still unverified.

## Changed since R3

Promoted to the primary `bip` source document (owner decision 2026-12-14, ADR 0045), superseding `PIN-R2-bip-pr` at the same commit (`7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de`), with all 11 submitted file blobs verified via the GitHub tree API. `bitcoin/bips PR 2407` moved out of GitHub Draft status; when it merges and receives a BIP number, a follow-up baseline re-pins `bitcoin/bips` at the merge commit. The upstream drafting repository (`SHRINCS/shrincs-bip`) is now tracked as secondary pin `PIN-R4-bip-src` at `aba7b302fbd97059a52f06c3feb2acde9d3f56e0`.

Fields marked unverified: `citation.revision`, `citation.archive_url`, `citation.pdf_sha256`. They need checking against upstream before any finding relies on them.
