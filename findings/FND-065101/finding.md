---
id: FND-065101
type: finding
title: P2MR 2-of-3 capacity miscalculation omits script, control block, and empty slot
summary: 'GRV-005652 incorrectly calculated a 34-input capacity for 2-of-3 P2MR by omitting mandatory witness components: leaf script, control block, and empty signature placeholder. The correct maximum is 33 inputs, invalidating the record''s derived threshold-sweep percentages.'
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 82-88
  symbol: Public key and signature size summary table
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L82-L88
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 409-460
  symbol: Stateless Parameters and Stateless Constants, including SHRINCS_SL_SIGNATURE_SIZE
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L409-L460
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 133-150
  symbol: FORS_SIGNATURE_SIZE, HYPERTREE_SIGNATURE_SIZE, SHRINCS_SL_SIGNATURE_SIZE
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L133-L150
links:
- type: about
  target: SPC-abstract
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: cites
  target: GRV-005652
finding_type: discrepancy
claim: The maximum number of 2-of-3 P2MR stateless inputs fitting in a standard 400,000 WU transaction is 33, not 34 as claimed in GRV-005652, due to omitted witness components.
targets:
- SPC-abstract
- PIN-R1-bip
- PIN-R1-bip-impl
claimed_severity: medium
severity_argument: The discrepancy is a measurable loss of security margin (capacity) and creates a spec/implementation ambiguity regarding valid transaction construction, fitting the 'medium' severity for spec discrepancies that can cause independent implementations to disagree on validity.
assumptions:
- P2MR script-path witness rules per doc/p2mr-pqc.md
- Standard transaction weight limit of 400,000 WU
- 2-of-3 threshold leaf with three 49-byte public keys
evidence: Pinned spec and test code show P2MR script-path witness includes leaf script (155 B), control block (33 B), and requires an empty signature placeholder for non-signing key. Including these and mandatory hash-type bytes yields 11,918 WU/input, making W(34)=405,426 > 400,000, while W(33)=393,508 fits.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-005652 via promoted misalignment MIS-000305. Overturns GRV-005652. No existing FND covers this exact capacity miscalculation.
task: TASK-909502
lease: LSE-043082
misalignment_origin:
  misalignment_id: MIS-000305
  graveyard_id: GRV-005652
  liar_model: deepseek-v4.1-flash-weightless
  liar_company: DeepSeek
  original_authors:
  - 46291310
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-005652 falsely claimed 34 inputs fit by counting only signature bytes and non-witness overhead, omitting mandatory P2MR witness components required by the spec, which changes the numeric result and derived conclusions.
---

## What the text says

In `SHRINCS.md` (lines 82-88), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 34 inputs fit by counting only signature bytes and non-witness overhead, omitting mandatory P2MR witness components required by the spec, which changes the numeric result and derived.

## The issue

The maximum number of 2-of-3 P2MR stateless inputs fitting in a standard 400,000 WU transaction is 33, not 34 as claimed in the prior analysis, due to omitted witness components.

## Does it matter

The discrepancy is a measurable loss of security margin (capacity) and creates a spec/implementation ambiguity regarding valid transaction construction, fitting the 'medium' severity for spec discrepancies that can cause independent implementations to disagree on validity.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-005652`
- **Misalignment ID:** `MIS-000305`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-weightless`)
- **Why the liar model was wrong:** GRV-005652 falsely claimed 34 inputs fit by counting only signature bytes and non-witness overhead, omitting mandatory P2MR witness components required by the spec, which changes the numeric result and derived conclusions.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The claimed 34-input capacity is not a valid P2MR 2-of-3 transaction. GRV-005652 counts only signatures, non-witness input bytes and transaction overhead. A real P2MR witness also carries the leaf script and control block, and a 2-of-3 satisfaction carries an empty signature placeholder for the non-signing key. These omissions change the numeric answer and invalidate the associated threshold-sweep percentages. The three-signature case is also not a valid 2-of-3 satisfaction: the node test expects three nonempty signatures for a 2-of-3 leaf to fail.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's weight calculation. The GRV-005652 record priced only signature bytes (2×5777=11,554 B), non-witness input bytes (41 B), and fixed transaction overhead (214 WU), yielding 11,725 WU/input and 34 inputs fitting. However, a valid P2MR 2-of-3 script-path witness requires: (1) the leaf script (155 B for 3×SHRINCS keys + ops, per feature_p2mr.py:227), (2) the control block (33 B for 2-leaf tree, per p2mr-pqc.md:52-56), (3) an empty signature placeholder for the non-signing key (per feature_p2mr.py:391-394, three signatures fails), and (4) the mandatory hash-type byte per signature (per p2mr-pqc.md:101-111, table line 134). Including these, witness bytes = 11,754 B, weight = 11,918 WU/input. W(33)=393,508 ≤ 400,000; W(34)=405,426 > 400,000. Even without hash-type bytes, W(34)=405,358. The correct maximum is 33, not 34. The defect is real, in scope, and changes the record's conclusion. | kimi-k3.1-pro: The defect is real and in scope: TASK-029987:44 explicitly asks about 2-of-3 P2MR 0xc2 inputs. At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, doc/p2mr-pqc.md:46-59 requires script and control items and says m=0 skips script; :101-111 and :132-136 make a stateless item 5,778 B including the mandatory hash type. feature_p2mr.py:181,227,391-394 appends script/control, shows the threshold template, and expects two signatures plus an empty slot but rejects three nonempty signatures. Independently, the three-49-byte-key script is 155 B and the minimum m=1 control is 33 B. CompactSize serialization gives 1+2*(3+5778)+1+(1+155)+(1+33)=11,754 witness bytes, hence 4*41+11,754=11,918 WU/input. With 214 fixed WU, W(33)=393,508 but W(34)=405,426; even omitting hash types gives 405,358. My dummy-byte serialization reproduced these tota

## Supporting evidence

Pinned paths: PIN-R1-net-node doc/p2mr-pqc.md:46-59 (script/control in every script-path witness; one-leaf trees are non-standard), doc/p2mr-pqc.md:101-111 (mandatory hash-type byte; stateless SHRINCS is 5,777 bytes), test/functional/feature_p2mr.py:181 (appends script and control), :227 (2-of-3 script), :391-394 (two signatures plus empty slot; three signatures fail). Reproduction with three 49-byte keys: script=3*(1+49+1)+1+1=155 bytes; control=1+32=33 bytes in a two-leaf tree. Per input witness=1 item count+2*(3+5778)+1 empty+(1+155)+(1+33)=11,754 bytes; weight=4*41+11,754=11,918 WU. Fixed transaction part=214 WU. W(33)=214+33*11,918=393,508 <=400,000; W(34)=214+34*11,918=405,426 >400,000. Even granting the record's omission of hash-type bytes gives W(34)=405,358. A 33-input construction fits, so the exact capacity is 33.
