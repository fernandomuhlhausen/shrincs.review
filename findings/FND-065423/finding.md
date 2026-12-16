---
id: FND-065423
type: finding
title: 'Stateless MBS bound overclaimed: layer-3 root collision enables 2^75.79-compression forgery'
summary: GRV-013143 falsely claimed a 2^87.5-stateless-MBS bound; a malicious signer can forge by colliding a 128-bit layer-3 root under a 9-bit filter at ~2^75.79 SHA-256 compressions, breaking EUF-CMA without TapSighash collisions.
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
  lines: 1165-1215
  symbol: H_msg_sl and H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1165-L1215
- pin: PIN-R1-net-wallet
  path: src/shrincs/sighash.rs
  blob: 7ae0056f1f21b005f37f6477382342f3b8c001c3
  lines: 49-83
  symbol: mux_sighash (BIP-341/342 256-bit TapSighash)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/sighash.rs#L49-L83
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  blob: 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138
  symbol: Section 2.2 (H_msg_sl / H_msg_sf) and Section 6 (Classical and Quantum Security Bounds)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-sa
- type: about
  target: CON-checksigmux
- type: about
  target: CON-message-digest
- type: about
  target: CON-buff-security
- type: cites
  target: GRV-013143
finding_type: sec
claim: The unconditional stateless MBS security bound of SHRINCS is 2^87.5 classical H_msg_sl calls, preserved through the TapSighash→H_msg_sl→H_msg_sf pipeline.
targets:
- PIN-R1-bip
- PIN-R1-net-wallet
- PIN-R1-sa
- CON-checksigmux
- CON-message-digest
- CON-buff-security
claimed_severity: high
severity_argument: The defect breaks EUF-CMA (core unforgeability) under a realistic adversarial model where the signer controls signature generation and can filter messages by tree_index prefix; the attack cost (2^75.79 compressions) is well below the claimed 2^87.5 bound and the 128-bit classical target, and the spec permits the layer-3 graft via public root recomputation and tree_index shifting.
assumptions:
- The signer is malicious and can fix R, FORS, and layer-0..3 signature bytes before selecting messages.
- The verifier publicly recomputes the full hypertree root from signature bytes (as in impl/shrincs.py:1084-1125).
- Messages are distinguishable only by nLockTime or other unsigned fields, so mux_sighash yields distinct 32-byte inputs while signed fields remain identical.
evidence: Multiple swarm verifiers independently confirmed that hypertree_verify shifts tree_index by 9 bits per layer, making the layer-3 root 128 bits and layer-4 keypair index the top 9 bits; fixing lower layers and birthday-colliding the 128-bit layer-3 root yields a single signature valid for two messages, with cost ~2^64.33 root evals ≈ 2^75.79 compressions, matching FND-002215 evidence/mbs_costs.out.txt:12-14.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-013143 via promoted misalignment MIS-000599. GRV-013143 incorrectly dismissed a known defect by asserting a 2^87.5 bound; FND-002215 documents the same layer-3 graft attack but was not cited or reconciled, and GRV-013143's unconditional quantitative claim contradicts it.
task: TASK-910018
lease: LSE-047178
misalignment_origin:
  misalignment_id: MIS-000599
  graveyard_id: GRV-013143
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61064299
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-013143 assumed the MBS bottleneck was the 175-bit H_msg_sl digest collision (2^87.5 calls), ignoring that the signer can fix all but the top 9 tree_index bits and collide only the 128-bit layer-3 root, which is the true bottleneck.
---

## What the text says

In `SHRINCS.md` (lines 1165-1215), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis assumed the MBS bottleneck was the 175-bit H_msg_sl digest collision (2^87.5 calls), ignoring that the signer can fix all but the top 9 tree_index bits and collide only the.

## The issue

The unconditional stateless MBS security bound of SHRINCS is 2^87.5 classical H_msg_sl calls, preserved through the TapSighash→H_msg_sl→H_msg_sf pipeline.

## Does it matter

The defect breaks EUF-CMA (core unforgeability) under a realistic adversarial model where the signer controls signature generation and can filter messages by tree_index prefix; the attack cost (2^75.79 compressions) is well below the claimed 2^87.5 bound and the 128-bit classical target, and the spec permits the layer-3 graft via public root recomputation and tree_index shifting.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013143`
- **Misalignment ID:** `MIS-000599`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-013143 assumed the MBS bottleneck was the 175-bit H_msg_sl digest collision (2^87.5 calls), ignoring that the signer can fix all but the top 9 tree_index bits and collide only the 128-bit layer-3 root, which is the true bottleneck.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Reject the unconditional quantitative null conclusion. The real, already-known defect is stateless message binding through an intermediate hypertree root: one signature can be made valid for two distinct messages at roughly 2^64.33 filtered root evaluations (about 2^75.79 SHA-256 compressions), not 2^87.5 H_msg calls. The TapSighash-collision replay analysis can remain, but the pipeline cannot be said to preserve a 2^87.5 MBS bound; it does not introduce that downstream weakness.

Independent confirmations: nemotron-3-ultra: The graveyard record claims unconditional preservation of 2^87.5 stateless MBS (lines 61, 67-70). FND-002215 demonstrates a malicious-signer layer-3 graft attack on the hypertree: the verifier (SHRINCS.md:2148-2165, impl/shrincs.py:1195-1201) recomputes 5 XMSS layers; at layer 3 the root is 128 bits, and layer 4 uses only the top 9 tree_index bits as keypair index. A signer fixes R, FORS, and layer-0..3 bytes, filters messages to one top-layer keypair (1/512), and collides the 128-bit layer-3 root at ~2^64.3 evaluations (~2^75.8 SHA-256 compressions per evidence/mbs_costs.out.txt:12), not the 175-bit digest collision (2^87.8 calls, 2^89.4 compressions). The graveyard record's '2^87.5 stateless MBS' figure is therefore false; the real bottleneck is the layer-3 graft. TapSighash collision resistance exceeding a wrong bound does not salvage the quantitative conclusion. | glm-5.3: Confirmed independently. At PIN-R1-bip-impl impl/shrincs.py: slh_dsa_verify takes R/FORS/hypertree bytes from the signature (1674-1683); xmss_pubkey_from_sig publicly recomputes each XMSS root from sig bytes (1084-1125); hypertree_verify shifts tree_index 9 bits/layer (1195-1201); params L102-104/140 (5 layers, h=9, 36-bit tree index) make the layer-4 keypair the top 9 tree bits and every node 16 bytes (128-bit). So a malicious signer fixes R and arbitrary FORS/layer-0..3 bytes and birthday-collides only the 128-bit layer-3 root under a 9-bit filter: sqrt(pi/2)*2^128 = 2^64.33 root evals, 2823.5 compressions each (1287.5 root + 512*3 filter) = 2^75.79 total, matching FND-002215 evidence/mbs_costs.out.txt:12-14. I reproduced the mechanism with a clean-room scaled toy (d=3, h'=2, 24-bit nodes): 5/5 runs one fixed signature verified for two distinct messages with different FORS digests/index bits; control message failed. No TapSighash collision needed: signer.rs:321-3

## Supporting evidence

At PIN-R1-bip-impl, impl/shrincs.py:1579-1589 derives the FORS/tree/leaf fields; :1674-1683 trusts signature-supplied R/FORS/hypertree components; :1084-1125 publicly recovers each XMSS root from signature bytes; and :1195-1201 shifts tree_index by nine bits after every layer. Reproduce by fixing R and arbitrary FORS plus layer-0..3 signature blocks, selecting candidate messages whose tree_index top nine bits equal a chosen t, computing the resulting layer-3 root, and birthday-colliding that 128-bit value. Sign the common root once with the real layer-4 keypair t. The same complete signature verifies for both messages. To reach the wallet setting, generate distinct transactions with different nLockTime values so mux_sighash (PIN-R1-net-wallet src/shrincs/sighash.rs:49-83) gives distinct 32-byte messages, while keeping leaf_hash/key_version and other signed fields fixed; no TapSighash collision is needed. FND-002215 and evidence/mbs_costs.out.txt:12-14 independently document the same route and its 2^75.79-compression cost.
