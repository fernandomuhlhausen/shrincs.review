---
id: "PIN-R0-bip-impl"
type: "baseline-pin"
title: "SHRINCS reference implementation (impl/shrincs.py)"
summary: "The Python reference implementation the BIP text calls its normative source. Demonstration code: naive and not constant-time."
key: "bip-impl"
baseline: "R0"
role: "Reference implementation (normative per SHRINCS.md L3243)"
repo: "SHRINCS/shrincs-bip"
commit: "5a6878a03bb9e7be713b310f3d7ca31d8a05ec14"
object_format: "sha1"
paths:
  "impl/shrincs.py": "2f5dc84e68deebd63dfca5cc67be5ac59e134b45"
license: "CC0-1.0 OR MIT"
license_paths:
  - "impl/shrincs.py"
family: "A"
tier: "Tier-1"
bip_window: "5a6878a03bb9e7be713b310f3d7ca31d8a05ec14"
adapter: null
constant_time_claim: false
date_pinned: "2026-12-10"
unverified: ["license (coverage of impl/shrincs.py by the in-document statement is inferred in docs/02)"]
---

# PIN-R0-bip-impl: SHRINCS reference implementation (impl/shrincs.py)

`impl/shrincs.py` (1,907 lines at R0) is the Python implementation that the specification text names as normative for its algorithms. It is demonstration code: naive and explicitly not constant-time, so `constant_time_claim` is false and timing side-channel claims against it are out of scope (01 §3.5).

## Pin

- Repository: `SHRINCS/shrincs-bip` (branch `main`)
- Commit: `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14` (SHA-1 object format, 40 hex digits)
- Role in this review: Reference implementation (normative per SHRINCS.md L3243)
- Family: A; tier Tier-1
- BIP window: 5a6878a03bb9e7be713b310f3d7ca31d8a05ec14
- Constant-time claim: no (timing side-channel claims are out of scope while this is false, 01 §3.5)

## Paths

| Path | Blob or SHA-256 |
|---|---|
| `impl/shrincs.py` | `2f5dc84e68deebd63dfca5cc67be5ac59e134b45` |

## Permalinks

- Repository at the pinned commit: https://github.com/SHRINCS/shrincs-bip/tree/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14
- `impl/shrincs.py`: https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/impl/shrincs.py

## License

Upstream license as stated: `CC0-1.0 OR MIT`. Covered by the Copyright section of SHRINCS.md, which applies `CC0-1.0 OR MIT` to "the SHRINCS reference code". That coverage is docs/02's reading (tagged inferred).

Nothing from this repository is copied into shrincs.review (link-and-pin, C17, REQ-1319).

## Attribution (Template A, docs/02 §3.3)

> Quoted from `SHRINCS/shrincs-bip` at commit `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14`, `impl/shrincs.py` lines `<a–b>`, https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/impl/shrincs.py. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.

Fields marked unverified: `license (coverage of impl/shrincs.py by the in-document statement is inferred in docs/02)`. They need checking against upstream before any finding relies on them.
