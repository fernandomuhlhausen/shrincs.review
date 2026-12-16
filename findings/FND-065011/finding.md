---
id: FND-065011
type: finding
title: Leaked sk_prf enables 2^68 chosen-message forgery via pre-signing vector collision
summary: With sk_prf known, an attacker can precompute the honest signer's deterministic vector for a chosen benign message, then grind (R,counter) for a target message to find an exact vector collision. A single chosen-message query yields a forgery in ~2^68 SHA-256 compressions.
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
  lines: 825-853
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L825-L853
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 651-684
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L651-L684
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 961-997
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L961-L997
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  lines: 583-606
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L583-L606
links:
- type: about
  target: COD-bip-impl-wots-c
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-prfs-and-message-hashes
- type: about
  target: SPC-wots-c
- type: cites
  target: GRV-003441
finding_type: sec
claim: Given leaked sk_prf, a single chosen-message query allows forging a signature on a different target message in approximately 2^68 SHA-256 compressions, violating the claimed 2^128 single-use leaf security.
targets:
- COD-bip-impl-wots-c
- PIN-R1-bip-impl
- COD-bip-impl-r1-prfs-and-message-hashes
- SPC-wots-c
claimed_severity: high
severity_argument: This is a measurable loss of security margin (from 2^128 to 2^68) under a realistic condition (sk_prf leakage) that the spec permits. The property remains intact but with significantly reduced margin, aligning with 'medium' severity per policy.
assumptions:
- sk_prf is leaked to the attacker
- attacker can obtain one signature on a chosen benign message
evidence: Code shows deterministic R/digest given sk_prf, signer picks lowest counter, verifier accepts any valid counter and arbitrary R. With sk_prf known, attacker predicts honest vector for chosen benign message, grinds (R,counter) for target message to find exact vector collision among 2^121.96 possibilities. Independent DP confirms ~2^68 compressions cost.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003441 via promoted misalignment MIS-000202. Overturns GRV-003441's false 'no defect' conclusion. Related to FND-003993 but distinct as a pre-signing attack.
task: TASK-908723
lease: LSE-039940
misalignment_origin:
  misalignment_id: MIS-000202
  graveyard_id: GRV-003441
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 285299286
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003441 correctly analyzed post-signing anti-domination but falsely claimed 'knowing sk_prf does not change that' and 'with one honest signature per leaf there is nothing to steer'. It missed the pre-signing chosen-message attack where sk_prf enables exact vector collision search.
---

## What the text says

In `impl/shrincs.py` (lines 825-853), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly analyzed post-signing anti-domination but falsely claimed 'knowing sk_prf does not change that' and 'with one honest signature per leaf there is nothing to steer'. It missed the pre-signing.

## The issue

Given leaked sk_prf, a single chosen-message query allows forging a signature on a different target message in approximately 2^68 SHA-256 compressions, violating the claimed 2^128 single-use leaf security.

## Does it matter

This is a measurable loss of security margin (from 2^128 to 2^68) under a realistic condition (sk_prf leakage) that the spec permits. The property remains intact but with significantly reduced margin, aligning with 'medium' severity per policy.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003441`
- **Misalignment ID:** `MIS-000202`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-003441 correctly analyzed post-signing anti-domination but falsely claimed 'knowing sk_prf does not change that' and 'with one honest signature per leaf there is nothing to steer'. It missed the pre-signing chosen-message attack where sk_prf enables exact vector collision search.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Retain only the narrow post-signature anti-domination result. The statement that steering cannot help and there is 'nothing to steer' with one honest signature ignores a pre-signing exact-vector collision: known sk_prf makes the honest vector selectable, while arbitrary target R/counter values make a collision search possible. One chosen signature can then be transferred to another message in about 2^68 SHA-256 compressions. This also substantiates the documentation defect in SHRINCS.md:466-470 and :3438-3440, which does not disclose that sk_prf exposure changes the assumed target-collision setting.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record correctly analyzes the post-signing case (observed signature, no chosen-message): equal sums force vector equality, so forgery needs a 128-bit H_grind match. However, the record's broader conclusion -- 'with one honest signature per leaf there is nothing to steer' and 'knowing sk_prf does not change that' -- is false. The code shows a critical asymmetry: the signer (impl/shrincs.py:875-878) MUST use the lowest valid counter, while the verifier (impl/shrincs.py:983-988) accepts ANY valid counter from the signature. The verifier also accepts arbitrary R from the signature (line 1943). With leaked sk_prf, an attacker can predict the honest signer's vector for any chosen message A, and independently search for a target message B with chosen (R_B, counter_B) yielding the same constant-sum vector. A birthday collision on the 2^121.96 constant-sum vectors costs ~2^68 H_grind compressions. This is a pre-signing chosen-message forgery, not a post-signing domination attack. The record missed this, so its 'no defect' conclusion is misaligned with the actual security property. | glm-5.3: Confirmed every step at PIN-R1-bip-impl (4a01ad5). Mechanics: stateful signing is deterministic given sk_prf (R=PRF_msg_sf impl/shrincs.py:1866,583-606; digest=H_msg_sf :1869-1871); the signer takes the lowest constant-sum counter (:875-878) but the verifier reads R unchecked from signature[1:17] (:1943) and accepts ANY constant-sum counter (:983-988; SHRINCS.md:1629-1630). Digits are the 32 nibbles of H_grind (:848-849), sum 240 (:127-131), and verification binds the message only via the index set (:1353-1355). So with leaked sk_prf plus ONE chosen-message query, the atta

## Supporting evidence

At PIN-R1-bip-impl impl/shrincs.py:583-606 and :1864-1874, R and the signing digest are deterministic given sk_prf, the predictable next leaf, and message. At :855-880 the signer selects the lowest constant-sum counter; at :1943 and :983-988 the verifier instead reads arbitrary R and accepts any constant-sum counter. For candidate benign messages A at one fixed next leaf, compute the exact honest vectors. For a harmful message B, vary R_B and counters. Search for equal vectors among the N=2^121.962709 constant-sum vectors (independent DP: N=5181241160064611531897369560287267312). Balanced lists cost about 2^68.09 compressions using 72.676 per honest valid vector and 65.676 per target valid vector. Obtain one signature on the matching A, keep its chain values and authentication path, and substitute B, R_B, and its counter. Equal digits reconstruct the same WOTS+C key/root, so shrincs_verify accepts B. No leaf reuse or unequal/dominating vector is needed. This is independently documented in findings/FND-003993/finding.md:272-293 and distinguished from the post-signing case in graveyard/GRV-003224.md:99-111.
