---
id: FND-065132
type: finding
title: Precompute-only bswap slip hidden by zero/palindromic pk_seed; test vectors insufficient
summary: A loader that skips bswap32 only on W[0..15] of the pk_seed block yields correct midstates for zero or word-byte-palindromic test seeds, hiding the defect. Later blocks cannot detect it, making test vectors insufficient for this specific slip.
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
baseline: R1
pins:
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 476-480
  symbol: Padding
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L476-L480
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1231-1232
  symbol: 'Implementation notes: midstate caching'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1231-L1232
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 372-381
  symbol: sha256
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L372-L381
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 400-513
  symbol: T_sl, T_sf, T_k, F, H, H_grind, PRF
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L400-L513
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 100-126
  symbol: chain and FORS sizes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L100-L126
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-padding
- type: about
  target: COD-bip-impl-r1-tweaked-hashes
- type: cites
  target: GRV-010707
finding_type: sec
claim: 'The graveyard record''s universal detection claim is false: a precompute-only bswap32 slip on W[0..15] of the pk_seed||0^48 block is not exposed by words 0-3 when pk_seed is all-zero or word-byte-palindromic, and later correctly-loaded blocks cannot detect it, allowing a full sign/verify test to pass despite the defect.'
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-padding
- COD-bip-impl-r1-tweaked-hashes
claimed_severity: medium
severity_argument: This is a medium severity defect because it creates a test-coverage gap where a specific implementation flaw (precompute-only bswap slip) remains undetected by the spec's test vectors when using certain seeds, potentially allowing a faulty implementation to pass tests yet fail in production.
assumptions:
- The implementation uses a midstate cache for the pk_seed block
- The slip only affects W[0..15] of that first block
- Test vectors include zero or word-byte-palindromic pk_seed values
evidence: Clean-room SHA-256 shows identical midstates for zero/palindromic seeds with correct vs buggy loading, while production seed 000102...0f yields different midstates. The buggy midstate with zero/palindromic seeds still produces correct F output, so sign/verify passes.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010707 via promoted misalignment MIS-000474. Overturns GRV-010707 which falsely claimed words 0-3 always expose the slip and later blocks catch it. No existing FND covers this exact precompute-only slip detection gap.
task: TASK-909810
lease: LSE-045400
misalignment_origin:
  misalignment_id: MIS-000474
  graveyard_id: GRV-010707
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 251908455
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assumed the slip applies uniformly to every block, missing the precompute-only case where only the first block's W[0..15] are affected, and incorrectly claimed words 0-3 always expose the slip when they don't for zero/palindromic seeds.
---

## What the text says

In `SHRINCS.md` (lines 476-480), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assumed the slip applies uniformly to every block, missing the precompute-only case where only the first block's W[0..15] are affected, and incorrectly claimed words 0-3 always expose the.

## The issue

The graveyard record's universal detection claim is false: a precompute-only bswap32 slip on W[0..15] of the pk_seed||0^48 block is not exposed by words 0-3 when pk_seed is all-zero or word-byte-palindromic, and later correctly-loaded blocks cannot detect it, allowing a full sign/verify test to pass despite the defect.

## Does it matter

This is a medium severity defect because it creates a test-coverage gap where a specific implementation flaw (precompute-only bswap slip) remains undetected by the spec's test vectors when using certain seeds, potentially allowing a faulty implementation to pass tests yet fail in production.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010707`
- **Misalignment ID:** `MIS-000474`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly assumed the slip applies uniformly to every block, missing the precompute-only case where only the first block's W[0..15] are affected, and incorrectly claimed words 0-3 always expose the slip when they don't for zero/palindromic seeds.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record models only a loader that applies the slip to every block. The task's case is a pk_seed-midstate precompute path that skips bswap32 on W[0..15] while later blocks are loaded correctly. For an all-zero or word-byte-palindromic test pk_seed, W[0..3] are also invariant, so the midstate and all seven calls remain correct and the test passes. For production pk_seed 000102030405060708090a0b0c0d0e0f the same precompute-only slip changes the midstate and F output. Hence the discrepancy surfaces exactly when a pk_seed word is not byte-palindromic; later blocks cannot detect a precompute-only loader, contrary to the record's test guidance.

Independent confirmations: nemotron-3-ultra: The candidate's misalignment verdict is correct. The graveyard record models a loader that applies the byte-order slip to every block, but TASK-020283 asks about a precompute-only slip: a midstate caching routine that mishandles W[0..15] of the pk_seed||0^48 block while subsequent blocks are loaded correctly. Clean-room SHA-256 confirms: for pk_seed=0^16 and pk_seed=00010100000101000001010000010100 (word-byte-palindromic), the midstate after the first block is identical with correct (big-endian) and buggy (little-endian) loading (midstate da5698be... and 712aa7d2... respectively, matching candidate evidence at /work/scratch/test_sha256_full.py). Thus a precompute-only slip produces the correct cached midstate for these test keys, and all seven tweaked hashes (F, H, H_grind, PRF, T_sl, T_sf, T_k) subsequently match. Only for a non-palindromic production pk_seed (e.g., 000102030405060708090a0b0c0d0e0f) does the slip change the midstate (45838f74... vs 23b62a18...). The graveyard record's claims that "words 0-3 always expose a slip" and "full sign/verify catches the rest" are false for the precompute-only case with zero/palindromic test keys. The pinned reference impl/shrincs.py:372-3 | kimi-k3.1-pro: The in-scope case is specifically a precompute-only W[0..15] loader error with later blocks correct (tasks/TASK-020283.md:44-46), but the record instead assumes the error repeats in every block (GRV-010707.md:86-108) and expressly excludes block-dependent errors at lines 115-117. At commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:478-479 specifies the cached pk_seed||0^48 block, while impl/shrincs.py:372-381 uses one-shot hashlib and lines 400-513 give all seven prefixed

## Supporting evidence

Pinned sources: SHRINCS.md L476-480 (pk_seed || 0^48) and impl/shrincs.py L372-381, L400-513 (one-shot hashlib reference; all seven calls use that prefix). Clean-room SHA-256 compression check, comparing the midstate after pk_seed || 0^48 with W[0..15] loaded big-endian versus little-endian: pk_seed 00000000000000000000000000000000 gives identical midstate da5698be17b9b46962335799779fbeca8ce5d491c0d26243bafef9ea1837a9d8; palindromic 00010100000101000001010000010100 gives identical 712aa7d2a541f7da717a0c946284ee28e2125808a88b96c2fb5b92dd2a529b03; production 000102030405060708090a0b0c0d0e0f gives 45838f7475fab31a78f3562b1af672e7f3907d7124737fdb83360031554eb30d versus buggy 23b62a18c4c93f4c20a41f92e6b19ebaafb779965a9144301673d44e7ec1f601. Continuing with F's 38-byte suffix (ADRS 01000000000000000210000000000000000300000004, payload a0a1a2a3a4a5a6a7a8a9aaabacadaeaf), the zero and palindromic buggy midstates reproduce hashlib F, while the production buggy midstate does not. Thus a full sign/verify test with such a test pk_seed passes despite the production failure.
