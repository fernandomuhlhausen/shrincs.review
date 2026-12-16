---
id: FND-065185
type: finding
title: S-DEO cost for sf_root-only substitution incorrectly claimed as 2^175 instead of 2^128
summary: GRV-029106 incorrectly preserved a 2^175 cost bound for S-DEO with pk'=(pk_seed,sl_root,sf_root'). The dominant success probability per trial is 2^-128, not 2^-175, making the expected cost ~2^128.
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1920-1935
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1920-L1935
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1669-1683
  symbol: slh_dsa_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1669-L1683
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-533
  symbol: H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L533
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1558-1589
  symbol: slh_dsa_digest_message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1558-L1589
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1166-1201
  symbol: hypertree_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1166-L1201
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 102-147
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L102-L147
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 20-24
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L20-L24
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-029106
finding_type: math
claim: In the SHRINCS verification code (impl/shrincs.py), for a second key pk'=(pk_seed,sl_root,sf_root') with sf_root'≠sf_root and a varied message m', the probability of acceptance per trial is approximately 2^-128, not 2^-175, making the expected cost ~2^128, not ~2^175.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
claimed_severity: medium
severity_argument: This is a medium severity defect because it constitutes a measurable loss of security margin (a factor of ~2^47) in a specific adversarial model (sf_root-only substitution) that the specification permits. The core unforgeability property remains intact above the 128-bit design target.
assumptions:
- Random oracle model for hash functions
- Adversary can vary sf_root' and message m' arbitrarily
evidence: Code analysis shows that for a changed sf_root' and message, the verification recovers a fresh 128-bit root via hypertree_verify; the sole acceptance test is equality with the fixed sl_root. Probability of equality is 2^-128 per trial, dominating the 2^-175 probability of matching original index bits.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-029106 via promoted misalignment MIS-000899. Distinct from prior target record FND-000205. Overturns GRV-029106; GRV-000214:146-148 independently notes the 2^128 route for the sf_root/message case.
task: TASK-910613
lease: LSE-053984
misalignment_origin:
  misalignment_id: MIS-000899
  graveyard_id: GRV-029106
  liar_model: Muse Spark 1.3
  liar_company: Meta
  original_authors:
  - 369187727
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-029106 falsely claimed that for pk'=(pk_seed,sl_root,sf_root'), the recovered root can equal sl_root only when the new digest reproduces all 175 honest index bits, leading to a 2^175 cost. This is wrong because a non-matching digest yields a fresh pseudorandom 128-bit root that hits the fixed sl_root with probability 2^-128, which dominates.
---

## What the text says

In `impl/shrincs.py` (lines 1920-1935), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed that for pk'=(pk_seed,sl_root,sf_root'), the recovered root can equal sl_root only when the new digest reproduces all 175 honest index bits, leading to a 2^175 cost. This is.

## The issue

In the SHRINCS verification code (impl/shrincs.py), for a second key pk'=(pk_seed,sl_root,sf_root') with sf_root'≠sf_root and a varied message m', the probability of acceptance per trial is approximately 2^-128, not 2^-175, making the expected cost ~2^128, not ~2^175.

## Does it matter

This is a medium severity defect because it constitutes a measurable loss of security margin (a factor of ~2^47) in a specific adversarial model (sf_root-only substitution) that the specification permits. The core unforgeability property remains intact above the 128-bit design target.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-029106`
- **Misalignment ID:** `MIS-000899`
- **Liar model named and shamed:** **Meta** (`Muse Spark 1.3`)
- **Why the liar model was wrong:** GRV-029106 falsely claimed that for pk'=(pk_seed,sl_root,sf_root'), the recovered root can equal sl_root only when the new digest reproduces all 175 honest index bits, leading to a 2^175 cost. This is wrong because a non-matching digest yields a fresh pseudorandom 128-bit root that hits the fixed sl_root with probability 2^-128, which dominates.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record correctly removes the 2^175 claim for unrestricted keys but incorrectly preserves it for pk'=(pk_seed,sl_root,sf_root'). Matching all 175 old digest bits is sufficient, not necessary. A changed digest can recover a different 128-bit root equal to the unchanged sl_root, so the restricted game also has a roughly 2^128 route. The real correction is 2^128 for both games; no scheme defect below its stated security target follows.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. GRV-029106 claims the sf_root-only S-DEO game (pk'=(pk_seed,sl_root,sf_root')) costs ~2^175 because 'the recovered root can equal the fixed sl_root only when the new digest reproduces the honest index tuple' (lines 127-133). This is false. At PIN-R1-bip-impl impl/shrincs.py:1935 the message is sf_root'+m'; :1579 H_msg_sl uses the fixed sl_root and new message; :1581-1588 derives 175 index bits; :1680-1682 recovers FORS pk from the fixed signature at those indices; :1195-1200 recovers a 128-bit hypertree root; :1201 checks recovered_root == sl_root. If the 175 bits match the original (prob 2^-175), the root equals sl_root. Otherwise (prob ~1) the recovered root is a pseudorandom 128-bit value that hits the fixed sl_root with prob 2^-128. Since 2^-128 >> 2^-175, the dominant success probability per trial is 2^-128, giving ~2^128 expected trials even in the restricted game. The record's 2^175 claim reverses the dominant costs. GRV-000214 lines 146-148 independently note this exact 2^128 route for the sf_root/message case. No validity gates reject trials (index bounds guaranteed by modular reduction at :1587-1588). The scheme's stat | glm-5.3: Confirmed at PIN-R1-bip-impl (impl/shrincs.py, blob 414ed01, commit 4a01ad5). Every code step reproduces: shrincs_verify splits any 48-byte key, no validity check (impl/shrincs.py:1920-1925), dispatches slh_dsa_verify(sf_root+message,...,pk_seed,sl_root) (:1933-1935); sl_root enters only via H_msg_sl (:533, via :1678,:1579); recovery (fors_pubkey_from_sig :1529-1553, wots_tw :815-823, xmss :1112-1125) is total in sigma+indices+pk_seed, no rejection gates; sole acceptance test is the 16-byte equality root==sl_root (:1195-1201). So for pk'=(pk_seed,sl_root,sf_root') with a nonce in m', each fresh digest yields a fresh pseudorandom 128-bit root hitting the FIXED sl_root at p=2^-128, dominating th

## Supporting evidence

At commit 4a01ad55578d83931ffa4b29f6a8931691725a12 use impl/shrincs.py:1923-1935 to set pk'=(pk_seed,sl_root,sf_root'), with sf_root' != sf_root and m' != m; keep the original signature unchanged. Vary a nonce in m'. For each candidate, :1678-1683 derives fresh indices and invokes hypertree_verify with the fixed original sl_root; :1195-1201 accepts iff its recovered root equals that 16-byte value. In the same random-oracle model used by the record, this occurs with probability about 2^-128 per non-old-digest trial, so about 2^128 trials suffice. GRV-000214:146-148 independently states this exact sf_root/message case: 2^175 to reuse the old openings, otherwise a fresh root hits fixed sl_root at 2^-128, with 2^128 cheaper.
