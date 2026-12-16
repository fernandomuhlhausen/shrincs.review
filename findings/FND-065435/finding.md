---
id: FND-065435
type: finding
title: R1 verifier's H_msg_sf sf_root binding prevents adaptive rogue-key grafting; final EQUAL alone insufficient
summary: GRV-017441 incorrectly claimed sf_root in H_msg_sf is non-load-bearing, stating final EQUAL alone binds root. For R1 verifier without OP_TX/tapleaf, omitting sf_root from H_msg_sf allows adaptive rogue-key grafting in ~66 trials, breaking S-CEO.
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
- pin: PIN-R1-impl-gsr
  path: gsr/stateful.gsr
  lines: 1-124
  symbol: stateful.gsr (SFR at L75, L85, L124; PREFIX at L87)
  permalink: https://github.com/bitcoin-gsr/shrincs-gsr/blob/83ec6cc7f2028736796c44b8cb67019930792ebb/gsr/stateful.gsr#L1-L124
- pin: PIN-R1-impl-gsr
  path: gsr/verifiers.py
  lines: 180-218
  symbol: stage3_balanced
  permalink: https://github.com/bitcoin-gsr/shrincs-gsr/blob/83ec6cc7f2028736796c44b8cb67019930792ebb/gsr/verifiers.py#L180-L218
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3277-3339
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3277-L3339
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1182-1211
  symbol: H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1182-L1211
links:
- type: about
  target: COD-gsr-stateful-script
- type: about
  target: PIN-R1-impl-gsr
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-017441
finding_type: sec
claim: In the R1 verifier (SHRINCS.md:1200-1209, :3322-3333), removing sf_root from H_msg_sf while keeping final EQUAL enables an observer to forge a second public key for an honest signature in ~66 trials via adaptive pk_seed' search, breaking S-CEO.
targets:
- COD-gsr-stateful-script
- PIN-R1-impl-gsr
- PIN-R1-bip
claimed_severity: high
severity_argument: This is high severity because it breaks a core security property (S-CEO) under conditions the R1 verifier permits, with a concrete 66-trial attack against the claimed 128-bit security margin.
assumptions:
- R1 verifier lacks OP_TX/tapleaf binding
- Adversary can observe honest signatures and adaptively choose pk_seed'
evidence: 'SHRINCS.md shows H_msg_sf hashes sf_root; R1 verifier has no OP_TX term. Counterexample: keep honest signature, vary pk_seed'' until H_grind sum=240 (p=0.0152, mean 65.7 trials), compute recovered root V, publish (pk_seed'', sl_root, V). With sf_root omitted from H_msg_sf, verification passes.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-017441 via promoted misalignment MIS-000728. Related to GRV-017441; GRV-000268:114-116 and GRV-010083:88 describe similar adaptive-key case.
task: TASK-910319
lease: LSE-049813
misalignment_origin:
  misalignment_id: MIS-000728
  graveyard_id: GRV-017441
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265734969
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-017441 claimed sf_root in H_msg_sf is 'non-load-bearing' because final EQUAL stops transplant to pre-chosen X'. This ignores adaptive rogue-key threat where attacker chooses root after evaluating walk, which H_msg_sf binding prevents.
---

## What the text says

In `gsr/stateful.gsr` (lines 1-124), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed sf_root in H_msg_sf is 'non-load-bearing' because final EQUAL stops transplant to pre-chosen X'. This ignores adaptive rogue-key threat where attacker chooses root after evaluating walk, which H_msg_sf binding.

## The issue

In the R1 verifier (SHRINCS.md:1200-1209, :3322-3333), removing sf_root from H_msg_sf while keeping final EQUAL enables an observer to forge a second public key for an honest signature in ~66 trials via adaptive pk_seed' search, breaking S-CEO.

## Does it matter

This is high severity because it breaks a core security property (S-CEO) under conditions the R1 verifier permits, with a concrete 66-trial attack against the claimed 128-bit security margin.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-017441`
- **Misalignment ID:** `MIS-000728`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-017441 claimed sf_root in H_msg_sf is 'non-load-bearing' because final EQUAL stops transplant to pre-chosen X'. This ignores adaptive rogue-key threat where attacker chooses root after evaluating walk, which H_msg_sf binding prevents.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the answer: the final equality rejects transplant to an already chosen different root, and the message hash alone is insufficient. Do not call the SFR hash input non-load-bearing. In the R1 verifier it prevents an observer from choosing a root after evaluating the walk. The record's counterfactual removal of SFR from H_msg_sf breaks that protection; its claimed residual ~2^128 cost is valid only for a different fixed-target model, not for the removal it analyzes.

Independent confirmations: nemotron-3-ultra: The candidate's misalignment verdict is correct. GRV-017441 analyzes the GSR script (which has OP_TX/tapleaf binding as a third binding for sf_root) but claims broadly that H_msg_sf's sf_root input is 'non-load-bearing' because 'the final comparison against X' still fails' in a transplant scenario (fixed X'). This ignores the adaptive rogue-key threat model for the R1 verifier (SHRINCS.md), which lacks OP_TX. GRV-000268:114-116 and GRV-010083:87-88 independently prove that without sf_root in H_msg_sf, an observer can forge a second public key for an honest signature in ~66 trials (WOTS+C constant-sum filter p=2^-6.04) by choosing pk_seed', computing the sf_root-independent digest, recovering root', and publishing (pk_seed', sl_root, root'). This breaks S-CEO at R1. The record's step 'If SFR were dropped from the message hash... final comparison against X' still fails' only addresses fixed-target transplant, not adaptive key choice. For the R1 verifier, the H_msg_sf binding IS load-bearing for sf_root. | glm-5.3: Verified at PIN-R1-bip: H_msg_sf hashes sf_root (SHRINCS.md:1200-1209); shrincs_verify (SHRINCS.md:3326-3333) gates only on wots_c_map_digest's constant sum (L1659-1664; fxmss_pubkey_from_sig L2477-2507 propagates only that failure) and root==sf_root. The R1 verifier has no OP_TX/tapleaf term (message is a parameter; the OP_TX fetch is GSR-leaf-only, verifiers.py:43,146-151,210). Exact P(32 nibbles sum to 240)=0.0152262992848, mean 65.68 trials - matches the reviewer. A clean-room model of the dataflow confirms the counterexample: with SFR removed from H_msg_sf, an unmodified honest signature yields a second key (pk_seed',sl_root,V), V:=walk output, in ~66 grind trials (200/200 runs); with SFR present the same search is a 128-bit fixed point (0/200000 trials). So GRV-017441's unqualified conclusion that the hash input is not load-bearing (

## Supporting evidence

At PIN-R1-bip SHRINCS.md:1200-1209, H_msg_sf hashes sf_root; :3322-3333 hashes it and returns root==sf_root. There is no OP_TX/tapleaf term in this verifier. Counterexample to the record's SFR-removal case: (1) keep an honest signature, its message, R, counter, chain values and authentication path, and keep sl_root; (2) vary pk_seed' until H_grind still gives sum 240 (independently computed acceptance p=0.0152262992848, mean 65.67584 trials); (3) with SFR omitted from H_msg_sf, compute the recovered root V using pk_seed'; (4) publish the different R1 key (pk_seed',sl_root,V). The unchanged message/signature verifies at :3326-3333 because the recovered value equals the newly declared V. Neither V's choice nor the search requires secret material or a 2^128 fixed point. Pinned GSR verifiers.py:189,205-217 confirms that OP_TX is peculiar to the stage-5 leaf, while SHRINCS verification contains no such independent commitment. GRV-010083:88 and GRV-000268:114-116 describe the same adaptive-key case.
