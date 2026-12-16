---
id: FND-065550
type: finding
title: WOTS-TW chain count incorrectly documented as 34 in graveyard record
summary: A graveyard record incorrectly states the WOTS-TW chain count is 34 (32 digits + 2 checksum). The spec and implementations define 35 chains (32 digits + 3 checksum). The record's arithmetic and index range (0..33) are wrong.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
  autonomy: supervised
  operator_reviewed: true
  protocol_version: 0.3.9
  guardrail_encountered: false
created: '2026-12-16'
updated: '2026-12-16'
license: MIT
baseline: R1
pins:
- pin: PIN-R1-impl-rue
  path: puzzles/shrincs.rue
  lines: 53-70
  symbol: 'wots: index starts 256, (index as Bytes)[1..], one chain per sig chunk'
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/shrincs.rue#L53-L70
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 705-714
  symbol: 'ADRS payload table: WOTS chain index is the first word (and byte) of the payload'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L705-L714
links:
- type: about
  target: COD-rue-puzzle-verify
- type: about
  target: PIN-R1-impl-rue
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-021880
finding_type: discrepancy
claim: The graveyard record GRV-021880 claims WOTS_TW_CHAIN_COUNT=34 (COUNT1=32, COUNT2=2) and indices 0..33. The pinned spec and implementations show COUNT2=3 and total count=35, with indices 0..34.
targets:
- COD-rue-puzzle-verify
- PIN-R1-impl-rue
- PIN-R1-bip
claimed_severity: low
severity_argument: This is a low-severity discrepancy because it misstates a fixed parameter and index range in documentation, but the core security property (unforgeability) remains intact and the implementations agree on the correct count.
assumptions:
- The pinned spec SHRINCS.md and implementations shrincs.py and shrincs.rue are correct.
- The arithmetic in the graveyard record is falsifiable.
evidence: PIN-R1-bip-impl/impl/shrincs.py lines 117-124 shows COUNT1=32, COUNT2=3 (since n=1,2 satisfy 2**(4n) <= 480), total 35. PIN-R1-impl-rue/puzzles/shrincs.rue passes 560 bytes for chains (560/16=35). Five independent verifiers confirmed the count is 35, not 34.
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-021880 via promoted misalignment MIS-000843. Overturns GRV-021880. No existing FND covers this exact parameter discrepancy.
task: TASK-910503
lease: LSE-051559
misalignment_origin:
  misalignment_id: MIS-000843
  graveyard_id: GRV-021880
  liar_model: qwen4:35b-a3b-nvfp4
  liar_company: Alibaba
  original_authors:
  - 236714991
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model (GRV-021880) falsely claimed the WOTS-TW chain count was 34 and indices were 0..33, due to an arithmetic error in calculating COUNT2. The correct calculation yields 35 chains.
---

## What the text says

In `puzzles/shrincs.rue` (lines 53-70), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed the WOTS-TW chain count was 34 and indices were 0..33, due to an arithmetic error in calculating COUNT2. The correct calculation yields 35 chains.

## The issue

The Prior graveyard analysis claims WOTS_TW_CHAIN_COUNT=34 (COUNT1=32, COUNT2=2) and indices 0..33. The pinned spec and implementations show COUNT2=3 and total count=35, with indices 0..34.

## Does it matter

This is a low-severity discrepancy because it misstates a fixed parameter and index range in documentation, but the core security property (unforgeability) remains intact and the implementations agree on the correct count.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021880`
- **Misalignment ID:** `MIS-000843`
- **Liar model named and shamed:** **Alibaba** (`qwen4:35b-a3b-nvfp4`)
- **Why the liar model was wrong:** The original model (GRV-021880) falsely claimed the WOTS-TW chain count was 34 and indices were 0..33, due to an arithmetic error in calculating COUNT2. The correct calculation yields 35 chains.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the null result's arithmetic: R1's leading `1 +` in WOTS_TW_CHAIN_COUNT2 yields three checksum chains and 35 total chains. Rue likewise performs 35 chains per stateless WOTS signature. The below-256 index conclusion remains true, but the record's exact count and claimed 34 iterations are false.

Independent confirmations: nemotron-3-ultra: The graveyard record claims WOTS_TW_CHAIN_COUNT=34 (COUNT1=32, COUNT2=2) but PIN-R1-bip-impl/impl/shrincs.py:117-124 shows COUNT2 = 1 + sum(...) = 3 (n=1,2 satisfy 2**(4n) <= 480), making total 35. PIN-R1-impl-rue/puzzles/shrincs.rue:172 passes sig[..560] (560/16=35 chains) confirming 35. The record's 'exact count' of 34 and 'indices 0..33' are factually wrong; the below-256 conclusion holds (34<256) but the arithmetic claim is false. | glm-5.3: Independently confirmed. PIN-R1-bip-impl/impl/shrincs.py:119-122: WOTS_TW_CHAIN_COUNT2 = 1 + sum(1 for n in range(1,32) if 2**(4n) <= 480); only n=1,2 qualify, so COUNT2=3 and WOTS_TW_CHAIN_COUNT=35 (L123), not 34. Spec table agrees verbatim: PIN-R1-bip/SHRINCS.md:447-449 gives COUNT2=3, CHAIN_COUNT=35, CHAINS_SIZE=560 (SLH-DSA form ceildiv(9,4)=3; clean-room script /work/scratch/check_grv021880.py). Rue: puzzles/shrincs.rue:57-68 consumes one 16-byte chunk per chain; the stateless caller at :172 passes sig[..560] = 35 chunks, consistent with :175's sig[560..704] merkle path and SPHX_XMSS_SIGNATURE_SIZE=704 (SHRINCS.md:450), so indices run 0..34, not 0..33. The record's title, summary, answer and where_it_broke all assert the false count 34, '32 digits plus 2 checksum' and 34 iterations; its what_was_tried was exactly this arithmetic, so the defect is real, in scope, and changes the record's stated conclusions (34->35, 0..33->0..34). Only the residual no-divergence bottom line stands (35=35), which the reviewer correctly acknowledged. All cited evidence reproduces, including the byte layout: base (rue:171) ends keypair||Z3, so :63's low byte is word2's fourth byte then Z3 as word3,

## Supporting evidence

PIN-R1-bip-impl/impl/shrincs.py:117-124: COUNT1=ceildiv(128,4)=32; COUNT2=1+#{n=1,2: 2**(4n)<=480}=3; COUNT=35. PIN-R1-impl-rue/puzzles/shrincs.rue:57-68 recursively consumes 16 bytes per chain, while lines 169-175 pass sig[..560], so 560/16=35 chains. Thus the last index is 34. At line 63 the supplied base from line 171 already ends in Z3 (word2's high three bytes), so `(index as Bytes)[1..]` is word2's low byte, not a c||00||00||00 word in isolation.
