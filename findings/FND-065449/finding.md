---
id: FND-065449
type: finding
title: The prior analysis contains incorrect PORS_PK cliff analysis due to erroneous k-root payload model
summary: The graveyard record GRV-013380 incorrectly models the PORS_PK payload as k concatenated 16-byte roots, leading to a false claim of a 2-vs-3 block saving for B/L profiles. The spec defines PORS_PK as a hash over a single 16-byte Merkle root.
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
- pin: PIN-R1-rel-ff
  path: proposal/mixed-layers/impl/mixed.py
  lines: 37-45
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/proposal/mixed-layers/impl/mixed.py#L37-L45
- pin: PIN-R1-rel-ff
  path: proposal/mixed-layers/impl/test_mixed.py
  lines: 147-155
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/proposal/mixed-layers/impl/test_mixed.py#L147-L155
- pin: PIN-R1-rel-ff
  path: proposal/shared-certificate/stateless.py
  lines: 15-37
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/proposal/shared-certificate/stateless.py#L15-L37
- pin: PIN-R1-rel-ff
  path: archive/ref/reference.py
  lines: 13-22
  permalink: https://github.com/FF-GardenFn/shrincs-plus-research/blob/5d977118e6d6629b46dfd205d32a4c7fc0fc35d0/archive/ref/reference.py#L13-L22
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/5-functions-and-addresses.tex
  lines: 10-28
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/5-functions-and-addresses.tex#L10-L28
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/4-params.tex
  lines: 10-32
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/4-params.tex#L10-L32
links:
- type: about
  target: PIN-R1-rel-ff
- type: about
  target: PIN-R1-famB-spec
- type: about
  target: IMP-rel-ff
- type: about
  target: SPC-famb-spec-params
- type: cites
  target: GRV-013380
finding_type: math
claim: GRV-013380's table and analysis of SHA-256 block cliffs for PORS_PK in Family B profiles (B/L, B32) are incorrect because they assume a payload of k*16 bytes, whereas the spec (9-pors.tex) defines PORS_PK = Tw(PK.seed, ADRS, root) over a single 16-byte root.
targets:
- PIN-R1-rel-ff
- PIN-R1-famB-spec
- IMP-rel-ff
- SPC-famb-spec-params
claimed_severity: medium
severity_argument: This is a low-severity math error in a comparative analysis table. It does not affect the core security properties of the scheme, but it misrepresents a performance characteristic (block count) in a published null-result record.
assumptions:
- The spec PIN-R1-famB-spec is correct.
- The SHA-256 block calculation (post-Block-0) is as described.
evidence: Spec lines 9-pors.tex:25-28 and 369-372 define PORS_PK as a hash over a single 16-byte Merkle root. Post-Block-0 input is ADRS (22B or 32B) + root (16B) = 38B or 48B, fitting in one SHA-256 block for all profiles, contradicting GRV-013380's k-root model and its claimed block savings.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-013380 via promoted misalignment MIS-000073. Overturns GRV-013380. No existing FND covers this specific accounting error.
task: TASK-907681
lease: LSE-036461
misalignment_origin:
  misalignment_id: MIS-000073
  graveyard_id: GRV-013380
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 7635084
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-013380 incorrectly assumed the PORS_PK payload consisted of k concatenated 16-byte roots (like WOTS_PK or FORS tip), leading to an erroneous block cliff analysis. The spec defines it as a hash over a single root.
---

## What the text says

In `proposal/mixed-layers/impl/mixed.py` (lines 37-45), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed the PORS_PK payload consisted of k concatenated 16-byte roots (like WOTS_PK or FORS tip), leading to an erroneous block cliff analysis. The spec defines it as a.

## The issue

The prior analysis's table and analysis of SHA-256 block cliffs for PORS_PK in Family B profiles (B/L, B32) are incorrect because they assume a payload of k*16 bytes, whereas the spec (9-pors.tex) defines PORS_PK = Tw(PK.seed, ADRS, root) over a single 16-byte root.

## Does it matter

This is a low-severity math error in a comparative analysis table. It does not affect the core security properties of the scheme, but it misrepresents a performance characteristic (block count) in a published null-result record.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013380`
- **Misalignment ID:** `MIS-000073`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-013380 incorrectly assumed the PORS_PK payload consisted of k concatenated 16-byte roots (like WOTS_PK or FORS tip), leading to an erroneous block cliff analysis. The spec defines it as a hash over a single root.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the null result's PORS+FP accounting. PORS_PK is not analogous to WOTS_PK or a k-root FORS tip: it hashes the single PORS Merkle root. All three Family B profiles therefore have the same one-block PORS_PK cost with either a cached 64-byte pk_seed block followed by 22-byte ADRS^c or by 32-byte ADRS. There is no two-versus-three-block B/L PORS_PK saving and no k-dependent PORS_PK cliff table as claimed.

Independent confirmations: nemotron-3-ultra: First reviewer correctly identifies a fundamental error in GRV-013380's PORS_PK accounting. Family B spec (PIN-R1-famB-spec/shrincs_spec/content/9-pors.tex:25-28,369-372) defines PORS+FP PK = Tw(PK.seed, ADRS, root) where root is a SINGLE 16-byte Merkle root (n=16 per 4-params.tex:16). The Tw function (5-functions-and-addresses.tex:26) is H(PK.seed* || ADRS || m) with PK.seed* = PK.seed||0^48 as cached Block 0. Thus post-Block-0 input is ADRS (32B famB, 22B rel-ff) + root (16B) = 48B or 38B — both fit in 1 SHA-256 block (cliff at 55->56). GRV-013380.md:82-86 incorrectly uses payload = k*16 (96B for B/L k=6, 176B for B32 k=11), inventing a k-root hash that does not exist. k counts revealed leaves in signatures, not root payloads. The claimed 2-vs-3 block B/L saving and k-dependent cliff table are false. The null result's no-ADRS-shrink conclusion survives but its advertised cliff comparison is wrong. | glm-5.3: Independently confirmed. famB-spec PORS+FP is a single Merkle tree whose PK is Tw over ONE 16-byte root: 9-pors.tex:2-3,25-28 (PK = Tw(PK.seed,ADRS,root)) and 369-372 (pkFromSig: root<-I[0][2]; pk<-Tw(PK.seed,ADRS,root)); n=16 and k=6/6/11 at 4-params.tex:16,26. GRV-013380.md:5 (summary), 82-83 (table rows) and 86 (prose) instead model the PORS_PK payload as k*16 bytes (96/176), wrongly copying the WOTS l-root layout (6-wots+c.tex:138) and mixed.py's own k-root FORS tip (mixed.py:334,485). Clean-room check (post-Block-0 blocks = ceil((n+9)/64), matching stateless.py:21-22): correct rows are 22+16=38 -> 1 blk and 32+16=48 -> 1 blk for B/L AND B32, so the claimed B/L 118 -> 2 vs 128 -> 3 (+1 saving), B32 198 -> 4 vs 208 -> 4, and the m-mod-4 PORS cliff at line 86 are false; there is no k-dependent PORS_PK cliff. All other rows reproduce (H join 54 -> 1/64 -> 2, WOTS_PK 5/17 blks, H_grind mixed 48 -> 1/58 -> 2 per test_mixed.py:148-154, FORS MIXED 3/3). rel-ff claims verified (mixed.py:39,43,392; stateles

## Supporting evidence

PIN-R1-famB-spec/shrincs_spec/content/9-pors.tex:25-28 defines PORS+FP PK=Tw(PK.seed,ADRS,root), and lines 369-372 pass exactly one recovered 16-byte root to Tw. PIN-R1-famB-spec/shrincs_spec/content/4-params.tex:16,26 sets n=16 and k=6 or 11 for revealed leaves. Using blocks(n)=(n+72)//64 after the cached Block 0: B/L should be blocks(22+16)=blocks(32+16)=1, not 2 versus 3; B32 should also be 1 versus 1, not 4 versus 4. The erroneous rows are GRV-013380.md:82-86.
