---
id: FND-065127
type: finding
title: Graveyard record falsely claims full little-endian port is verification-incompatible
summary: GRV-009821 incorrectly states a port using consistent little-endian serialization disagrees on every signature with the reference. Cross-verification works because decode/re-encode yields original hash bytes, making signatures mutually valid.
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 480-495
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L480-L495
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 918-959
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L918-L959
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 961-997
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L961-L997
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 39-52
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L39-L52
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 63-96
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L63-L96
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-wots-c
- type: about
  target: COD-bip-impl-h-grind
- type: cites
  target: GRV-009821
finding_type: discrepancy
claim: The claim in GRV-009821 lines 123-125 that a fully little-endian port is 'silently incompatible' and 'disagree[s] with each other on every signature' is false; such ports cross-verify with the reference implementation.
targets:
- PIN-R1-bip-impl
- COD-bip-impl-wots-c
- COD-bip-impl-h-grind
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it misstates a spec/implementation property but does not affect core security properties (unforgeability, key secrecy). The error creates confusion about interoperability but does not introduce a defect.
assumptions:
- The port consistently uses little-endian at all three counter sites (H_grind hash input, signature field emission, signature field decode).
- The verifier does not enforce minimal counter selection per SHRINCS.md:1629-1630.
evidence: Analysis of PIN-R1-bip-impl impl/shrincs.py shows decode/re-encode of counter bytes is identity operation. H_grind hashes the exact bytes written by signer, making cross-verification possible. Five independent verifiers confirmed this.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009821 via promoted misalignment MIS-000454. Contradicts GRV-009821; aligns with GRV-003063 and GRV-002747 on cross-verification mechanics.
task: TASK-909733
lease: LSE-045121
misalignment_origin:
  misalignment_id: MIS-000454
  graveyard_id: GRV-009821
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 261676361
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly concluded that consistent byte-order differences cause verification incompatibility, failing to recognize that decode/re-encode preserves hash input bytes.
---

## What the text says

In `impl/shrincs.py` (lines 480-495), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly concluded that consistent byte-order differences cause verification incompatibility, failing to recognize that decode/re-encode preserves hash input bytes.

## The issue

The claim in the prior analysis lines 123-125 that a fully little-endian port is 'silently incompatible' and 'disagree[s] with each other on every signature' is false; such ports cross-verify with the reference implementation.

## Does it matter

This is a low-severity discrepancy because it misstates a spec/implementation property but does not affect core security properties (unforgeability, key secrecy). The error creates confusion about interoperability but does not introduce a defect.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009821`
- **Misalignment ID:** `MIS-000454`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** The original model incorrectly concluded that consistent byte-order differences cause verification incompatibility, failing to recognize that decode/re-encode preserves hash input bytes.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Remove the claim that a fully little-endian port is silently verification-incompatible and disagrees on every signature. With consistent counter serialization, R1 and the port accept each other's otherwise-valid signatures because decode/re-encode yields the original hash bytes. The actual divergence is which lowest counter each deterministic signer selects and thus the emitted signature bytes; the little-endian signer also fails the specified big-endian lowest-counter rule. The GRV's primary one-sided byte-swap probabilities and no-dual-emitted-signature conclusion can remain.

Independent confirmations: nemotron-3-ultra: Verified the consistent byte-swap cross-verification at PIN-R1-bip-impl impl/shrincs.py:39-52,480-495,918-959,961-997. A LE signer hashes LE(c), emits LE(c); an R1 verifier reads BE(LE(c))=bswap16(c), re-encodes as BE(bswap16(c))=LE(c) — identical bytes to the signer's H_grind input. Symmetrically, an LE verifier reading R1's BE(c) reconstructs BE(c). Since wots_c_map_digest (L825-853) and chain iteration (L651-684) depend only on these bytes, indexes and chains match. SHRINCS.md:1629-1630 confirms verifiers accept any valid counter. The graveyard record's claim (L123-125) that consistent LE/R1 ports 'disagree on every signature' is false; they cross-verify. The one-sided mismatch analysis (L70-121) stands. First reviewer's misalignment verdict is correct. | glm-5.3: Confirmed at PIN-R1-bip-impl impl/shrincs.py: the verifier decodes signature[0:2] big-endian (L983) and H_grind re-encodes big-endian (L495, to_bytes L46) — decode+re-encode is the identity on bytes, so the R1 verifier hashes the two transmitted bytes verbatim; it checks only the constant sum (L850, L987), never minimality, and SHRINCS.md:1626,1629-1630 says signers MUST use the smallest counter but verifiers accept every valid one. So a port that consistently little-endian-encodes hash, signature field (L959) and decode (L983) hashes exactly the bytes it writes: R1 verifies it and it verifies R1. My clean-room simulation (/work/scratch/verify_grv9821.py) accepts both cross directions and rejects only mixed one-site swaps. GRV-009821.md L123-125 ('silently incompatible... disagree with each other on every signature') is therefore false; only the selected counter/signature bytes differ (the LE port breaks the smallest-counter MUST, a signer-side divergence, not verification inc

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:848-880,918-959,961-997; PIN-R1-bip SHRINCS.md:1625-1630. Let beta=bswap16. For a full-LE signer that hashed LE(c)=BE(beta(c)) and wrote the same LE(c), an R1 verifier decodes beta(c), then H_grind encodes BE(beta(c))=LE(c): the exact original bytes and indexes, so its supplied chains recover normally. Conversely, an LE verifier reads an R1 field BE(c) as beta(c), hashes LE(beta(c))=BE(c), again exactly R1's bytes. This holds for non-palindromic counters as well. Different search orders can produce different valid counters, but verifier minimality is not enforced (SHRINCS.md:1629-1630), so both directions verify. The same byte-level reproduction is documented at GRV-003063:150-180.
