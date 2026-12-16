---
id: "PIN-R1-bip"
type: "baseline-pin"
title: "SHRINCS specification (SHRINCS.md, Version 0.2.0) and state guidance"
summary: "The canonical SHRINCS specification on shrincs-bip main at 4a01ad5, the content submitted as BIP PR 2407 (Version 0.2.0, Draft), with its state guide and templating tools."
key: "bip"
baseline: "R1"
role: "Canonical spec & state guidance (== BIP PR 2407 content)"
lane: "spec"
repo: "SHRINCS/shrincs-bip"
branch: "main"
commit: "4a01ad55578d83931ffa4b29f6a8931691725a12"
object_format: "sha1"
paths:
  "SHRINCS.md": "1fb1f2a88ff66f0932928de3b6bf37f8b3409f61"
  "docs/state.md": "67ab237bca8c7b68ae73153e3ab4020737dc9e9d"
  "tools/pydoc_insert.py": "78fdf4d698f7ee45ad49d9829e5e59ee345be67c"
  "tools/rewrite_bip_links.py": "b60635e24ca089dab3efda3c599b843be2beac35"
  "tools/mypy_plugin.py": "bbc0751dadd704691991dee5763ea4df6b4a056d"
  "README.md": "2e33c88a6f68efc1bcf0d632a64bf8a9e10f936d"
license: "CC0-1.0 OR MIT"
license_paths:
  - "SHRINCS.md"
family: "A"
bip_window: "4a01ad55578d83931ffa4b29f6a8931691725a12"
adapter: null
constant_time_claim: false
date_pinned: "2026-12-11"
changed_since_previous: "From `PIN-R0-bip` (`5a6878a`): 50 commits later (all merged 2026-12-08..10). `SHRINCS.md` +264/−127 with normative changes (depth-zero BXMSS/UXMSS trees are errors, FXMSS leaf index < 2^32 and < 2^64 leaves, signature length checked on entry, entry assertions and output ranges normative, message-length bounds, stateless tree contracts, custom-shape requirements, state-reuse safety). `pydoc_insert.py` moved to `tools/`. All blobs now verified."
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

# PIN-R1-bip: SHRINCS specification (SHRINCS.md, Version 0.2.0) and state guidance

`SHRINCS.md` (3,447 lines, header `Version: 0.2.0`) is the SHRINCS specification and the primary review target from R1 on. It is the text submitted to the Bitcoin BIPs repository as `bitcoin/bips` PR 2407 (see `PIN-R1-bip-pr`, which pins the BIP-formatted render). `docs/state.md` is the supplemental guide for stateful signers (durable, rollback-resistant counter storage). The `tools/` scripts template code from `impl/shrincs.py` into the Markdown and rewrite links for the BIP render.

## Pin

- Repository: `SHRINCS/shrincs-bip` (branch `main`)
- Commit: `4a01ad55578d83931ffa4b29f6a8931691725a12` (SHA-1 object format, 40 hex digits)
- Role in this review: Canonical spec & state guidance (== BIP PR 2407 content)
- Lane: spec
- Family: A
- BIP window (spec commit it targets): 4a01ad55578d83931ffa4b29f6a8931691725a12
- Constant-time claim: no (timing side-channel claims are out of scope while this is false, 01 §3.5)

## Paths

| Path | Blob or SHA-256 |
|---|---|
| `SHRINCS.md` | `1fb1f2a88ff66f0932928de3b6bf37f8b3409f61` |
| `docs/state.md` | `67ab237bca8c7b68ae73153e3ab4020737dc9e9d` |
| `tools/pydoc_insert.py` | `78fdf4d698f7ee45ad49d9829e5e59ee345be67c` |
| `tools/rewrite_bip_links.py` | `b60635e24ca089dab3efda3c599b843be2beac35` |
| `tools/mypy_plugin.py` | `bbc0751dadd704691991dee5763ea4df6b4a056d` |
| `README.md` | `2e33c88a6f68efc1bcf0d632a64bf8a9e10f936d` |

## Permalinks

- Repository at the pinned commit: https://github.com/SHRINCS/shrincs-bip/tree/4a01ad55578d83931ffa4b29f6a8931691725a12
- `SHRINCS.md`: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md
- `docs/state.md`: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md
- `tools/pydoc_insert.py`: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/tools/pydoc_insert.py
- `tools/rewrite_bip_links.py`: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/tools/rewrite_bip_links.py
- `tools/mypy_plugin.py`: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/tools/mypy_plugin.py
- `README.md`: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/README.md

## License

Upstream license as stated: `CC0-1.0 OR MIT`, in the header of `SHRINCS.md` (line 13). At R1 the Copyright section (line 3402) says "This document is licensed under either the CC0-1.0 or MIT license"; it no longer names the reference code (see `PIN-R1-bip-impl`). The repository has no LICENSE file. `docs/state.md`, `README.md` and the `tools/` scripts carry no licence statement, so quotations from them follow the unlicensed limits (50/150 words).

Nothing from this repository is copied into shrincs.review (link-and-pin, C17, REQ-1319).

## Attribution (Template A, docs/02 §3.3)

> Quoted from `SHRINCS/shrincs-bip` at commit `4a01ad55578d83931ffa4b29f6a8931691725a12`, `SHRINCS.md` lines `<a–b>`, https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.

## External citation: the academic paper

Carried from `PIN-R0-bip` unchanged: ePrint 2025/2203, revision, archive URL and PDF hash still unverified.

## Changed since R0

From `PIN-R0-bip` (`5a6878a`): 50 commits later (all merged 2026-12-08..10). `SHRINCS.md` +264/−127 with normative changes (depth-zero BXMSS/UXMSS trees are errors, FXMSS leaf index < 2^32 and < 2^64 leaves, signature length checked on entry, entry assertions and output ranges normative, message-length bounds, stateless tree contracts, custom-shape requirements, state-reuse safety). `pydoc_insert.py` moved to `tools/`. All blobs now verified. Source: operator audit of R0, `facts.json` and verified file copies (fetched 2026-12-11T00:02:07Z; blob ids recomputed at the cut).

Line references do not carry over from R0: map R0 citations through the upstream diff `5a6878a..4a01ad5` (02 §7.4 carry-forward).

Fields marked unverified: `citation.revision`, `citation.archive_url`, `citation.pdf_sha256`. They need checking against upstream before any finding relies on them.
