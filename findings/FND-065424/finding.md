---
id: FND-065424
type: finding
title: 'Full-key stateless MBS bound overstated: layer-3 graft attack reduces cost to ~2^75.8 classical compressions'
summary: GRV-014183 incorrectly claimed full-key stateless MBS cost is 2^87.83 classical compressions; FND-002215 shows a layer-3 root collision attack on shrincs_verify_sl achieves forgery in ~2^75.8 compressions by fixing FORS/layer-0..3 bytes and colliding 128-bit layer-3 roots.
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
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 11-31
  symbol: enum R (Fast vs Exact) and coin(p) (128-bit joint randomizer opening)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L11-L31
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 97-114
  symbol: sign_sl (R::Fast coin vs R::Exact hmac_open before sl_plan)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L97-L114
- pin: PIN-R1-impl-mpc
  path: ff4/src/party.rs
  lines: 364-431
  symbol: open_raw (3-copy consistency check) and random_secret (RSS stream exclusion blinding R from P_3)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/party.rs#L364-L431
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 66-124
  symbol: Agreement::progress (commits msg and ctx via echoed SHA-256 hash prior to node.run)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L66-L124
links:
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: CON-buff-security
- type: about
  target: COD-mpc-ff4-sign
- type: about
  target: CON-message-digest
- type: cites
  target: GRV-014183
finding_type: sec
claim: The full-key stateless MBS bound for a malicious signer controlling all parties and sk_seed is 2^87.83 classical compressions and 2^58.33 BHT compressions, identical to the 175-bit digest birthday bound.
targets:
- PIN-R1-impl-mpc
- CON-buff-security
- COD-mpc-ff4-sign
- CON-message-digest
claimed_severity: high
severity_argument: The defect causes a 2^12.53-fold reduction in classical work for full-key stateless MBS (from 2^87.83 to ~2^75.8), breaking the claimed security level for the full-key attacker model. The spec permits the vulnerable verification structure (no binding of FORS/layer-0..3 bytes to sk_seed), and the attack is executable under realistic conditions where the signer controls sk_seed and can fix signature components before message selection.
assumptions:
- The verifier shrincs_verify_sl (stateless.rs:302-362) is used as specified in the protocol.
- The signer controls sk_seed and can fix R, FORS, and layer-0..3 signature bytes before selecting messages.
- The layer-4 tree index is determined solely by the top 9 bits of tree_index (sl_plan:186-194), enabling root collision filtering.
evidence: Multiple swarm verifiers independently confirmed that shrincs_verify_sl reconstructs FORS and XMSS roots but only checks final root == sl_root, with no binding of earlier layers to sk_seed. A malicious signer fixes R and FORS/layer-0..3 bytes, filters messages to those sharing the same top 9 tree-index bits, and finds a 128-bit layer-3 root collision (~2^64.3 evaluations, ~2^75.8 compressions classically; ~2^42.7 evaluations, ~2^53.1 BHT). This matches FND-002215's layer-3 graft attack.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-014183 via promoted misalignment MIS-000623. GRV-014183 incorrectly cited FND-000020's 175-bit digest bound for full-key stateless MBS. FND-002215 supersedes this by demonstrating a concrete layer-3 graft attack on the same verifier, reducing the bound to ~2^75.8 classical compressions.
task: TASK-910055
lease: LSE-047606
misalignment_origin:
  misalignment_id: MIS-000623
  graveyard_id: GRV-014183
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 131133531
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-014183 assumed the full-key stateless MBS required a 175-bit digest collision (2^87.83 compressions), ignoring that the verifier does not bind FORS/layer-0..3 bytes to sk_seed, enabling a cheaper 128-bit layer-3 root collision attack. The model's security argument relied on an incorrect structural assumption about verification constraints.
---

## What the text says

In `ff4/src/sign.rs` (lines 11-31), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis assumed the full-key stateless MBS required a 175-bit digest collision (2^87.83 compressions), ignoring that the verifier does not bind FORS/layer-0..3 bytes to sk_seed, enabling a cheaper 128-bit layer-3 root.

## The issue

The full-key stateless MBS bound for a malicious signer controlling all parties and sk_seed is 2^87.83 classical compressions and 2^58.33 BHT compressions, identical to the 175-bit digest birthday bound.

## Does it matter

The defect causes a 2^12.53-fold reduction in classical work for full-key stateless MBS (from 2^87.83 to ~2^75.8), breaking the claimed security level for the full-key attacker model. The spec permits the vulnerable verification structure (no binding of FORS/layer-0..3 bytes to sk_seed), and the attack is executable under realistic conditions where the signer controls sk_seed and.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014183`
- **Misalignment ID:** `MIS-000623`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** GRV-014183 assumed the full-key stateless MBS required a 175-bit digest collision (2^87.83 compressions), ignoring that the verifier does not bind FORS/layer-0..3 bytes to sk_seed, enabling a cheaper 128-bit layer-3 root collision attack. The model's security argument relied on an incorrect structural assumption about verification constraints.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Replace the full-key row: stateless MBS against a malicious signer is one 128-bit intermediate-root collision (about 2^75.8 classical compressions and 2^53.1 BHT compressions per FND-002215), not a 175-bit digest birthday bound. The R::Fast-specific conclusion for a single P3 may stand, but the record's claimed full-key bound and its unqualified 'No' do not.

Independent confirmations: nemotron-3-ultra: The graveyard record's full-key stateless MBS bound (2^87.83 cl / 2^58.33 BHT, 175-bit digest collision) is stale. FND-002215 demonstrates a layer-3 graft attack on the same verification structure: shrincs_verify_sl (stateless.rs:302-362) reconstructs FORS roots then 5 XMSS layers, only checking the final root == sl_root. It does not bind FORS/layer-0..3 bytes to sk_seed. A malicious signer holding sk_seed fixes R and arbitrary FORS/layer-0..3 bytes, filters messages to a chosen top-9 tree-index (layer-4 keypair), collides the 128-bit layer-3 root (~2^64.3 evaluations, ~2^75.8 compressions classically; ~2^42.7 evaluations, ~2^53.1 BHT), and signs that root once with the honest top-layer key. Both messages verify. The record's table explicitly cites the incorrect 2^87.83/2^58.33 bound as 'identical to FND-000020', which FND-002215 refines. The single-P3/R::Fast analysis may stand, but the record's full-key bound and unqualified 'No' are factually wrong. | kimi-k3.1-pro: At PIN-R1-impl-mpc (431a0145), shrincs/src/stateless.rs:314-358 takes FORS and all five XMSS values from sig, recomputes each root, and checks only final 128-bit message==sl_root; no sk_seed derivation check exists. Its sl_plan at :182-194 makes layer 4 tree=0 and keypair=tree_index>>27. Fix R plus FORS/layer-0..3 signature bytes, retain messages with equal top nine tree-index bits, and collide their layer-3 roots. The full signer can sign the common root once at layer 4 using sk_seed (PIN-R1-bip SHRINCS.md:1993-2012), so one 5,777-byte signature verifies for M1!=M2. My clean-room recomputation from mpc params.rs:9-15 gives 2^64.325748 filtered root evaluations / 2^75.789013 compressions and BHT 2^42.666667 evaluations / 2^53.111807 compressions, refuting GRV-014183.md:4,68-72's 2^87.83/2^58.33 full-key bound. This 64-bit-BUFF issue is expressly in scope (protocol.txt:948-953) and changes the title/full-key conclusion, not merely a missing citation. The narrower single-P3/R::Fast no-degradation

## Supporting evidence

At PIN-R1-impl-mpc/shrincs/src/stateless.rs:318-358, shrincs_verify_sl computes FORS roots from signature bytes, then for layers 0..4 takes WOTS chain values (335-345) and XMSS siblings (346-356) from the signature, assigns message=node at 356, and only compares the final message with sl_root at 358; no check ties layers 0..3 to sk_seed. Reproduce: fix R and arbitrary FORS/layer-0..3 bytes; for candidate messages compute plan=sl_plan (182-203) and the resulting layer-3 root; keep only messages whose top 9 tree_index bits equal t (the layer-4 keypair after shifts at 186-194); find M1 != M2 with equal 128-bit layer-3 roots; sign that root once with the honest top-layer key at keypair t. The assembled signature verifies for both messages under shrincs_verify_sl. findings/FND-002215/finding.md gives the concrete construction and costs (about 2^64.3 root evaluations / 2^75.8 compressions; BHT about 2^42.7 evaluations / 2^53.1 compressions), and it applies unchanged to this verifier.
