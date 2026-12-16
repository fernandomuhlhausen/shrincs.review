---
id: FND-065462
type: finding
title: Family B reuses XOF bits for PORS and hypertree indices, violating disjoint-slice design
summary: Family B extracts PORS candidate indices and the hypertree index from overlapping XOF bit ranges, while the BIP uses disjoint slices; this structural coupling was falsely denied in GRV-011914 and matches FND-004260's known defect.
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
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/5-functions-and-addresses.tex
  lines: 7-18
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/5-functions-and-addresses.tex#L7-L18
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/5-functions-and-addresses.tex
  lines: 48-54
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/5-functions-and-addresses.tex#L48-L54
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/5-functions-and-addresses.tex
  lines: 77-93
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/5-functions-and-addresses.tex#L77-L93
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/9-pors.tex
  lines: 32-82
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/9-pors.tex#L32-L82
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/9-pors.tex
  lines: 146-180
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/9-pors.tex#L146-L180
- pin: PIN-R1-famB-c
  path: src/pors_fp.c
  lines: 31-56
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/pors_fp.c#L31-L56
- pin: PIN-R1-famB-c
  path: src/pors_fp.c
  lines: 170-199
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/pors_fp.c#L170-L199
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1151-1177
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1151-L1177
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1228-1232
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1228-L1232
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-533
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L533
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  blob: 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138
  symbol: page 8, definitions of the stateless and stateful message digests
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
links:
- type: about
  target: CON-pors-fp
- type: about
  target: PIN-R1-famB-spec
- type: about
  target: PIN-R1-famB-c
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-sa
- type: about
  target: CON-fors
- type: about
  target: CON-message-digest
- type: cites
  target: GRV-011914
finding_type: discrepancy
claim: Family B's index expansion reuses the same XOF bit ranges for PORS leaf selection and hypertree index selection, whereas the BIP uses disjoint slices; the record incorrectly claimed no such structure exists and misidentified the hash construction as non-MGF1.
targets:
- CON-pors-fp
- PIN-R1-famB-spec
- PIN-R1-famB-c
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-sa
- CON-fors
- CON-message-digest
- SPC-message-digests
- SPC-famb-spec-params
claimed_severity: medium
severity_argument: 'The spec permits the overlapping extraction layout (shrincs_spec 9-pors.tex:64-85, 10-shrincs.tex:91-93), and independent implementations (BIP vs. Family B) now differ in how XOF bits are partitioned. This creates a measurable loss of security margin (FND-004260: r|glm-5.3) without breaking unforgeability, qualifying as medium severity per policy/severity.yaml.'
assumptions:
- The pinned code (BlockstreamResearch/shrincs-c@345b0a64) and spec (shrincs-spec@85e77944) accurately reflect the deployed design.
- The XOF is modeled as a random oracle producing a single long output per seed.
- The adversary can observe or influence the XOF input (PK.seed*, ADRS, digest) and control message blocks.
evidence: Multiple verifiers confirmed that for B/L, candidate 18 (blk=1,i=8) uses bits 448-471, which are exactly the 24 bits read as the hypertree index by parse_idx (shrincs.c:7-16); for B32, candidate 25 uses bits 426-442 inside hypertree bits 424-455. The spec author noted this reuse risk. The hash H_xof_pors = SHA256(seed||BE32(blk)) is MGF1-SHA-256, contradicting the record's claim.
finder_confidence: 0.97
prior_art: Overturns graveyard record GRV-011914 via promoted misalignment MIS-000165. GRV-011914 falsely concluded no structural difference between Family B and BIP index expansion. FND-004260 documents the same bit-reuse defect in a different context (PORS/hypertree coupling), but this MIS identifies it as a spec/impl discrepancy in Family B's current design, not yet covered by a formal finding.
task: TASK-908556
lease: LSE-038580
misalignment_origin:
  misalignment_id: MIS-000165
  graveyard_id: GRV-011914
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 86306035
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'The record claimed Family B''s index expansion has ''no structure the BIP digest lacks'' and that it ''does not use MGF1'', but both are false: overlapping bit extraction is present, and the construction matches MGF1-SHA-256 exactly.'
---

## What the text says

In `shrincs_spec/content/5-functions-and-addresses.tex` (lines 7-18), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The record claimed Family B's index expansion has 'no structure the BIP digest lacks' and that it 'does not use MGF1', but both are false: overlapping bit extraction is present, and the.

## The issue

Family B's index expansion reuses the same XOF bit ranges for PORS leaf selection and hypertree index selection, whereas the BIP uses disjoint slices; the record incorrectly claimed no such structure exists and misidentified the hash construction as non-MGF1.

## Does it matter

The spec permits the overlapping extraction layout (shrincs_spec 9-pors.tex:64-85, 10-shrincs.tex:91-93), and independent implementations (BIP vs. Family B) now differ in how XOF bits are partitioned. This creates a measurable loss of security margin (the prior analysis: r|glm-5.3) without breaking unforgeability, qualifying as medium severity per policy/severity.yaml.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011914`
- **Misalignment ID:** `MIS-000165`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The record claimed Family B's index expansion has 'no structure the BIP digest lacks' and that it 'does not use MGF1', but both are false: overlapping bit extraction is present, and the construction matches MGF1-SHA-256 exactly.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The cache-only mechanics hold, but they do not support the record's blanket no-structure answer. Family B's actual index-expansion consumer reuses stream bits for two outputs, coupling PORS leaf selection and hypertree selection (a known low-severity defect, FND-004260). Its ideal-random-block control uses the same overlapping layout, so matching statistics do not test or eliminate this correlation. The record also incorrectly says the counter construction is not MGF1: SHA256(seed||BE32(blk)) is MGF1-SHA-256.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. Three independent failures in the graveyard record:

1. Bit reuse between PORS indices and hypertree indices (PIN-R1-famB-c:include/constants.h:67-69, src/pors_fp.c:59-68, src/shrincs.c:7-16). For B/L: xof_offset_bits=448, candidate 18 (block1,i=8) uses bits 432-456, overlapping hypertree bits 448-472 by 8 bits. For B32: xof_offset_bits=424, candidate 25 (block1,i=10) uses bits 425-442, wholly inside hypertree bits 424-456. The BIP uses disjoint slices (PIN-R1-bip-impl:impl/shrincs.py:1579-1588).

2. The real-vs-ideal statistical test cannot refute this correlation because both arms use the identical overlapping extraction layout (PIN-R1-famB-c:src/pors_fp.c:59-68 for both real and ideal paths).

3. The record claims "Family B does not use MGF1" but H_xof_pors = SHA-256(PK.seed* || ADRS || digest || BE32(blk)) is exactly MGF1-SHA-256 with seed=PK.seed*||ADRS||digest (PIN-R1-famB-spec:shrincs_spec/content/5-functions-and-addresses.tex:91-93; PIN-R1-famB-c:src/pors_fp.c:44-51). The BIP's H_msg_sl outer hash is also MGF1 but with fixed counter=0 (PIN-R1-bip:SHRINCS.md:1176-1177).

The defect (structural coupling via bit reuse) is r | glm-5.3: Independently confirmed. PIN-R1-famB-c 345b0a6: constants.h:67-69 gives B/L xof_offset_bits=(11+7)*24+16=448 (B32: 424). pors_fp.c:59-68 extracts SHRINCS_C=10 candidates per 256-bit block from block 1 too, so candidate 18 (blk=1,i=8) sits at xof bits 448-471 - the exact bits parse_idx reads as the HSL=24 hypertree index (shrincs.c:7-16). Spec matches (9-pors.tex:64-85 total_bits=472; 10-shrincs.tex:91-93,132-149; author note at 10-shrincs.tex:130 fears 'same data used for two purposes'). BIP slices disjointly (impl/shrincs.py:1581-1588). My clean-room SHA-256 witness reproduced the reviewer's numbers exactly: positions

## Supporting evidence

B/L: 4-params.tex:24-29 and include/constants.h:67-69 give ceil(2^24*6/9245141)=11 and xof_offset_bits=(11+7)*24+16=448. In src/pors_fp.c:59-68, global candidate 18 (block1,i=8) consumes bits256+8*24 through471; src/shrincs.c:9 reads HSL=24 bits at448. Independent witness using PK.seed*=64 zero bytes, ADRS=zero except big-endian type0x0a, digest=80f8aee1363ce07c37b2ba7d34963d75f5ef90440d497109aa0f0aefc6bbad2b, and blk=0,1 in SHA256(PK.seed*||ADRS||digest||BE32(blk)): candidate acceptance positions [4,5,7,8,14,18] yield leaf2481791 at position18 and parse_idx yields the same2481791. B32 has xof_offset_bits424 and candidate25 at426-442 wholly inside hypertree bits424-455. BIP impl/shrincs.py:138-145,1579-1588 slices17+5+2 bytes disjointly.
