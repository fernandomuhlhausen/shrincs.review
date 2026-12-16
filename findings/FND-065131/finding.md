---
id: FND-065131
type: finding
title: Spec incorrectly claims untrusted caller can grind FORS/WOTS-TW selection via opt_rand
summary: The spec's graveyard record falsely states an untrusted caller can choose opt_rand to offline-grind FORS/WOTS-TW coordinates. This is impossible without secret sk_prf, as R=HMAC(sk_prf, opt_rand||M) is secret-dependent.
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
  lines: 1097-1098
  symbol: The stateless randomizer is HMAC keyed by sk_prf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1097-L1098
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1121-1137
  symbol: The stateful randomizer, its padding and the determinism note
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1121-L1137
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2804-2817
  symbol: From the digest to the coordinate the signature touches
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2804-L2817
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2824-2830
  symbol: The deterministic variant, documented rather than hidden
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2824-L2830
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1230-1234
  symbol: 'The sanctioned use: an XOF for pruning, chosen by the key''s owner'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1230-L1234
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-shrincs-sign
- type: about
  target: CON-message-digest
- type: cites
  target: GRV-010617
finding_type: math
claim: The specification document SHRINCS.md and its graveyard record GRV-010617 incorrectly claim that an untrusted caller who chooses opt_rand can offline-grind to manipulate the resulting FORS digest, tree index, and leaf index selection.
targets:
- PIN-R1-bip
- COD-bip-impl-shrincs-sign
- CON-message-digest
claimed_severity: medium
severity_argument: This is a medium severity math error in the security analysis. It mischaracterizes a core property (caller's control over signature selection) and could mislead implementers about API security assumptions, though the actual protocol remains secure.
assumptions:
- The spec's description of PRF_msg_sl and coordinate derivation is correct.
- sk_prf remains secret from an untrusted caller.
evidence: SHRINCS.md:1097-1098 defines R = HMAC-SHA256(key=sk_prf, message=opt_rand||M)[:16]. FORS coordinates derive from H_msg_sl(R, ...). Without sk_prf, a caller cannot compute R or test coordinates offline. Signing reveals R only after coordinates are selected.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010617 via promoted misalignment MIS-000473. Overturns GRV-010617. No existing FND covers this exact math/analysis error.
task: TASK-909790
lease: LSE-045329
misalignment_origin:
  misalignment_id: MIS-000473
  graveyard_id: GRV-010617
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-010617 claimed 'A caller who can pick opt_rand can therefore grind candidate values offline until the resulting coordinate suits them.' This is false because R depends on secret sk_prf, making offline grinding impossible without the secret.
---

## What the text says

In `SHRINCS.md` (lines 1097-1098), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'A caller who can pick opt_rand can therefore grind candidate values offline until the resulting coordinate suits them.' This is false because R depends on secret sk_prf, making.

## The issue

The specification document SHRINCS.md and its Prior graveyard analysis incorrectly claim that an untrusted caller who chooses opt_rand can offline-grind to manipulate the resulting FORS digest, tree index, and leaf index selection.

## Does it matter

This is a medium severity math error in the security analysis. It mischaracterizes a core property (caller's control over signature selection) and could mislead implementers about API security assumptions, though the actual protocol remains secure.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010617`
- **Misalignment ID:** `MIS-000473`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-010617 claimed 'A caller who can pick opt_rand can therefore grind candidate values offline until the resulting coordinate suits them.' This is false because R depends on secret sk_prf, making offline grinding impossible without the secret.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Replace the claimed transfer of selection control with the actual result: caller-chosen opt_rand is only a chosen PRF input. Without sk_prf the caller cannot predict or steer R or the FORS/WOTS-TW coordinates offline; only online signing queries reveal them after the fact. The no-key-leak conclusion stands, but the stated offline-grinding capability and the comparison to a publicly computable deterministic digest do not.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims an untrusted caller can grind opt_rand offline to manipulate FORS/WOTS-TW selection. This is false. Per SHRINCS.md:1097-1098 and impl/shrincs.py:563-581, R = HMAC-SHA256(key=sk_prf, message=opt_rand||M)[:16] where sk_prf is a 16-byte secret. The caller chooses opt_rand but cannot compute R without sk_prf. Per SHRINCS.md:2804-2817 and impl/shrincs.py:1558-1589, the FORS digest, tree_index, and leaf_index are derived from H_msg_sl(R, pk_seed, sl_root, M), which requires R. Without sk_prf, the caller cannot compute R, H_msg_sl, or the coordinates offline. Offline grinding is impossible; only online signing queries reveal R (in the signature) after the signer has already selected coordinates. The graveyard record's comparison to the deterministic variant (SHRINCS.md:2829-2830) is also incorrect: deterministic mode uses opt_rand=pk_seed but R=HMAC(sk_prf, pk_seed||M) still requires secret sk_prf. The no-key-leak conclusion stands, but the offline-grinding claim and deterministic-variant analogy do not. | kimi-k3.1-pro: At PIN-R1-bip commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:1080-1098 defines R as truncated HMAC-SHA256 under secret sk_prf over opt_rand||M; impl/shrincs.py:563-581 matches. Choosing opt_rand therefore supplies only a chosen PRF input, not an offline way to evaluate R. SHRINCS.md:1169-1173,2804-2817 makes H_msg_sl and the FORS/tree/leaf coordinates public functions of R, but R is the missing secret-dependent value. Signing computes R and the coordinates before returning R inside the signature (SHRINCS.md:2860-2874; impl/shrincs.py:1627-1641), so a query reveals them only after that signature exists. Deterministic mode merely substitutes pk_seed as the PRF input (SHRINCS.md:2862-2866), not as R. The spec also says arbitrary signing queries do not let an adversary control signed FORS index

## Supporting evidence

PIN-R1-bip SHRINCS.md:1092-1098 defines R=hmac_sha256(key=sk_prf,message=opt_rand||M)[:16]; impl/shrincs.py:563-581 is identical. SHRINCS.md:2804-2817 derives fors_digest/tree_index/leaf_index from H_msg_sl(R,...), and SHRINCS.md:2855-2868 plus impl/shrincs.py:1592-1641 show slh_dsa_sign evaluating that chain. Reproduce: fix any public pk_seed, roots, ctx, message and candidate opt_rand values; without the secret 16-byte sk_prf there is no way to compute R or test the resulting coordinates, so an offline search for a desired FORS keypair/leaf cannot be performed. A signing query reveals R only after the signer has selected the coordinates.
