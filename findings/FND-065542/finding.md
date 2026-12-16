---
id: FND-065542
type: finding
title: The prior analysis falsely omitted bdk-dev's automated CI fingerprint check of SHRINCS CSVs
summary: The graveyard record incorrectly claimed only AppliedPQC regenerates and verifies upstream CSV fingerprints in CI; bdk-dev's CI runs identical Rust-based SHA-256 checks against committed .fp files via crates/shrincs/tests/upstream_vectors.rs.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next+mistral.mistral-large-3-675b-instruct
  autonomy: supervised
  operator_reviewed: true
  protocol_version: 0.3.9
  guardrail_encountered: false
created: '2026-12-16'
updated: '2026-12-16'
license: MIT
baseline: R3
pins:
- pin: PIN-R3-impl-appliedpqc
  path: .github/workflows/ci.yml
  lines: 134-160
  symbol: checkout SHRINCS/shrincs-bip; regenerate-kat.py --check
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/.github/workflows/ci.yml#L134-L160
- pin: PIN-R3-impl-appliedpqc
  path: regenerate-kat.py
  lines: 144-171
  symbol: 'generate_published: fingerprint comparison'
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/regenerate-kat.py#L144-L171
- pin: PIN-R3-famC-hashsig
  path: .github/workflows/go.yml
  lines: 54-75
  symbol: vectors determinism job (own JSON KATs)
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/.github/workflows/go.yml#L54-L75
links:
- type: about
  target: IMP-impl-appliedpqc
- type: about
  target: PIN-R3-impl-appliedpqc
- type: about
  target: PIN-R3-famC-hashsig
- type: cites
  target: GRV-023097
finding_type: discrepancy
claim: Only AppliedPQC shrincs-rs runs a CI job that regenerates upstream's CSVs and checks them against the committed .fp files; no other pinned repository regenerates the SHRINCS CSVs in CI.
targets:
- IMP-impl-appliedpqc
- PIN-R3-impl-appliedpqc
- PIN-R3-famC-hashsig
claimed_severity: low
severity_argument: 'This is a low-severity discrepancy: the error does not affect cryptographic soundness, implementation correctness, or Bitcoin consensus rules; it misrepresents the ecosystem of automated verification, potentially misleading future audits or implementation decisions about verification coverage.'
assumptions:
- The pinned commit shrincsnet/bdk-dev@88a2202a87c4cce92db474c5c0c4997ada2d4cab accurately reflects the CI behavior at time of GRV-023097 authoring.
- The Rust test functions in crates/shrincs/tests/upstream_vectors.rs constitute a CI-regenerated, fingerprint-checked verification of upstream CSVs per the definition used in GRV-023097.
evidence: 'Multiple swarm verifiers independently confirmed that bdk-dev''s CI (cont_integration.yml) runs `cargo test --workspace --all-features`, which includes crates/shrincs/tests/upstream_vectors.rs with two unignored #[test]s that reconstruct keygen.csv and signatures_valid.csv and assert SHA-256 against hardcoded fingerprints from upstream .fp files; this matches the definition of ''regenerates and checks upstream CSVs in CI'' used in GRV-023097.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-023097 via promoted misalignment MIS-000431. GRV-023097 is a null-result claiming uniqueness of AppliedPQC's verification; MIS-000431 refutes this by showing bdk-dev performs the same verification. No existing FND covers this specific discrepancy in verification coverage reporting.
task: TASK-909710
lease: LSE-044849
misalignment_origin:
  misalignment_id: MIS-000431
  graveyard_id: GRV-023097
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 23396902
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly concluded no wallet or other pinned repository regenerates and checks upstream CSV fingerprints in CI, based on incomplete search of CI workflows and failure to recognize Rust integration tests as fulfilling the same functional role as Python regeneration scripts.
---

## What the text says

In `.github/workflows/ci.yml` (lines 134-160), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly concluded no wallet or other pinned repository regenerates and checks upstream CSV fingerprints in CI, based on incomplete search of CI workflows and failure to recognize Rust integration.

## The issue

Only AppliedPQC shrincs-rs runs a CI job that regenerates upstream's CSVs and checks them against the committed .fp files; no other pinned repository regenerates the SHRINCS CSVs in CI.

## Does it matter

This is a low-severity discrepancy: the error does not affect cryptographic soundness, implementation correctness, or Bitcoin consensus rules; it misrepresents the ecosystem of automated verification, potentially misleading future audits or implementation decisions about verification coverage.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023097`
- **Misalignment ID:** `MIS-000431`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly concluded no wallet or other pinned repository regenerates and checks upstream CSV fingerprints in CI, based on incomplete search of CI workflows and failure to recognize Rust integration tests as fulfilling the same functional role as Python regeneration scripts.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The uniqueness/null-result claim is wrong. bdk-dev's CI runs an integration test that reconstructs both official CSVs and asserts their SHA-256 against hardcoded copies of upstream .fp contents, so the answer must list bdk-dev as well as AppliedPQC. The wallet check is stale for R3: it pins ab78e53's four-row signature fingerprint 25e48a..., whereas R3 has six rows and d63891.... That caveat does not make the wallet a 'No'; it is still an automated CI fingerprint check. AppliedPQC is unique only in running upstream's own generator from a fresh checkout.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'Only AppliedPQC shrincs-rs runs a CI job that regenerates upstream's CSVs and checks them against the committed .fp files' and lists the wallet (bdk-dev) as 'No'. This is false. At PIN-R3-net-wallet (shrincsnet/bdk-dev@88a2202), .github/workflows/cont_integration.yml runs `cargo test --workspace --all-features` (lines 32, 56, 81, 106), which includes crates/shrincs as a workspace member (Cargo.toml:104). crates/shrincs/tests/upstream_vectors.rs:39-70 (keygen_csv_matches_upstream_fingerprint) and 73-113 (signatures_valid_csv_matches_upstream_fingerprint) reconstruct both SHRINCS CSVs in Rust and assert their SHA-256 against hardcoded KEYGEN_FINGERPRINT (bb95274a...) and SIGNATURES_VALID_FINGERPRINT (25e48a0e...) from upstream's .fp files at spec commit ab78e53. crates/shrincs/README.md:45-51 explicitly describes this as regenerating the specification CSVs and checking upstream fingerprints. The check is stale (signatures_valid.csv at current aba7b30 has fingerprint d63891b6... with 6 rows vs ab78e53's 4 rows and 25e48a0e...), but it is an automated CI fingerprint check, contradicting 'only AppliedPQC' and 'wallet: No'. AppliedPQC is unique only in runnin | kimi-k3.1-pro: At PIN-R3-net-wallet=88a2202, .github/workflows/cont_integration.yml:41-46 and :71-76 runs cargo test --workspace --all-features; Cargo.toml:104-105 includes crates/shrincs. crates/shrincs/tests/upstream_vectors.rs:39-70 builds keygen.csv rows and asserts SHA-256 against KEYGEN_FINGERPRINT, while :73-113 does likewise for signatures_valid.csv; :13-17 gives the upstream .fp provenance/constants, and both are unignored #[test]s. crates/shrincs/README.md:45-51 confirms both are specification-vector regeneration/fingerprint checks. This is a second pinned implementation wit

## Supporting evidence

PIN-R3-net-wallet = shrincsnet/bdk-dev 88a2202a87c4cce92db474c5c0c4997ada2d4cab. .github/workflows/cont_integration.yml (blob c071aa84) lines 41-46 and 71-76 runs `cargo test --workspace --all-features`. Cargo.toml (blob d63e280e) lines 104-105 makes crates/shrincs a workspace member, so its integration tests are included. crates/shrincs/tests/upstream_vectors.rs (blob 18214c4b) lines 13-17 defines KEYGEN_FINGERPRINT=bb95274a... and SIGNATURES_VALID_FINGERPRINT=25e48a0e... from ab78e53 test_vectors/*.csv.fp; lines 39-70 construct keygen.csv rows and assert their SHA-256 at line 70; lines 73-113 construct four signature rows and assert SHA-256 at line 113. crates/shrincs/README.md lines 45-51 confirms this regenerates both specification CSVs and checks upstream fingerprints. For contrast, SHRINCS/shrincs-bip@aba7b30 vectors/signatures_valid.csv.fp is d63891b6... (six rows), so the wallet check is old, not absent.
