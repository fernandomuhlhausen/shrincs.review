---
id: FND-065095
type: finding
title: SHRINCS stateful signature replay possible for identical sighash across distinct UTXOs
summary: Withheld stateful signatures remain valid for any later UTXO with identical sighash, context, and public key, contradicting the graveyard's categorical 'fits no other transaction' claim.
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
  lines: 2965-2972
  symbol: Contexts
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2965-L2972
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-3000
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L3000
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3209-3237
  symbol: shrincs_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3209-L3237
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3277-3333
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3277-L3333
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 535-561
  symbol: H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L535-L561
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1854-1882
  symbol: shrincs_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1854-L1882
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1884-1970
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1884-L1970
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 177-183
  symbol: Fresh Addresses
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L177-L183
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-fxmss
- type: about
  target: CON-fxmss
- type: about
  target: COD-bip-impl-fxmss-pubkey-from-sig
- type: about
  target: COD-bip-impl-shrincs-verify
- type: about
  target: COD-bip-impl-shrincs-sign
- type: about
  target: SPC-on-managing-state
- type: cites
  target: GRV-003916
finding_type: ambiguity
claim: Under TASK-021418's premise of identical sighash M, context ctx, and public key pk for a second UTXO, a withheld stateful signature sig_sf verifies successfully for that second spend despite the graveyard record claiming it 'fits no other transaction'.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-fxmss
- CON-fxmss
- COD-bip-impl-fxmss-pubkey-from-sig
- COD-bip-impl-shrincs-verify
- COD-bip-impl-shrincs-sign
- SPC-on-managing-state
- SPC-contexts
claimed_severity: medium
severity_argument: This is a low-severity spec ambiguity with no direct security property break. The protocol's stateless verification allows authorization replay across distinct UTXOs when all inputs match, which contradicts the graveyard's categorical uniqueness claim but doesn't enable forgery or key reuse.
assumptions:
- The second UTXO uses identical sighash M, context ctx, and public key pk as the first
- The attacker withholds the stateful signature until after the stateless spend confirms
evidence: shrincs_verify takes only (message, signature, ctx, shrincs_pubkey) with no counter or UTXO state. With identical inputs, verification succeeds identically. GRV-003916 line 134 concedes distinct-coin transactions can both confirm, contradicting its main conclusion.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003916 via promoted misalignment MIS-000273. Overturns GRV-003916 which falsely claimed stateful signatures 'fit no other transaction'. No existing FND covers this exact replay scenario.
task: TASK-909424
lease: LSE-042285
misalignment_origin:
  misalignment_id: MIS-000273
  graveyard_id: GRV-003916
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 264835241
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model answered whether a signature can move to a different message (no) instead of the task's question about identical-sighash replay across distinct UTXOs (yes). Its categorical transaction-uniqueness conclusion was false under the task's premise.
---

## What the text says

In `SHRINCS.md` (lines 2965-2972), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model answered whether a signature can move to a different message (no) instead of the task's question about identical-sighash replay across distinct UTXOs (yes). Its categorical transaction-uniqueness conclusion was false.

## The issue

Under the prior analysis's premise of identical sighash M, context ctx, and public key pk for a second UTXO, a withheld stateful signature sig_sf verifies successfully for that second spend despite the graveyard record claiming it 'fits no other transaction'.

## Does it matter

This is a low-severity spec ambiguity with no direct security property break. The protocol's stateless verification allows authorization replay across distinct UTXOs when all inputs match, which contradicts the graveyard's categorical uniqueness claim but doesn't enable forgery or key reuse.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003916`
- **Misalignment ID:** `MIS-000273`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model answered whether a signature can move to a different message (no) instead of the task's question about identical-sighash replay across distinct UTXOs (yes). Its categorical transaction-uniqueness conclusion was false under the task's premise.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV answers whether a signature can move to a different message, but the task stipulates the exact same sighash, key and context. Its categorical transaction-uniqueness/conflict conclusion is false. The correct answer is yes, conditionally: the old stateful authorization remains verifiably valid for the second authorization; this is not a new cryptographic forgery or one-time-key-reuse defect.

Independent confirmations: nemotron-3-ultra: TASK-021418 explicitly asks about a second UTXO with the 'exact same sighash M' and 'reusing the same pk'. GRV-003916 answers a different question (can sig_sf move to a different message?) and concludes 'fits no other transaction' and 'plain conflicting spend'. But shrincs_verify (SHRINCS.md:3322-3333, impl/shrincs.py:1959-1970) takes only message, signature, ctx, pk — no counter, no UTXO ID, no prior-spend state. With identical (M, ctx, pk), the withheld sig_sf verifies for the second UTXO. This is authorization replay, not forgery or WOTS+C reuse. GRV line 134 concedes 'If they spend different coins, both can be confirmed' but the main conclusion denies this. The first reviewer's 'misalignment' verdict is correct: the GRV's categorical transaction-uniqueness claim is false under the task's premise. | glm-5.3: Confirmed at the pinned blobs (git hash-object matches shrincs.py 414ed01, SHRINCS.md 1fb1f2a, state.md 67ab23). shrincs_verify takes only (message, signature, ctx, shrincs_pubkey), impl/shrincs.py:1884-1886; the stateful path splits the pubkey (1923-1925), reads R/leaf height/index from the signature (1943-1947), builds bound_message from ctx, sl_root and message (1961), hashes it (1963-1965) and accepts iff the recovered root equals sf_root (1966-1970). No counter, outpoint or confirmation state enters, so a withheld sig_sf verifies forever for identical (pk,M,ctx) - the record itself concedes this at GRV-003916.md:115. TASK-021418.md:44-46 stipulates the exact same sighash M, pk and ctx for a second UTXO ('sighash-reusable script'). Under that premise the signature does fit the second spend, so the summary's 'fits no other transaction' and the title's 'plain conflicting spend' are false: the second UTXO is different coins, and GRV-003916.md:134 itself concedes different-coin spends both confirm, i.e. the replay succeeds - the affirmative answer the headline denies. The record answers 'can the signature move to

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:1884-1970, especially inputs at 1884-1886, public-key/message reconstruction at 1923-1925 and 1959-1965, and root-only acceptance at 1966-1970. Reproduction is by substituting the withheld bytes and unchanged (pk,M,ctx) stipulated by TASK-021418.md:44-46 into a second verification after the stateless spend: all verification inputs and computations are identical, so the result is unchanged. GRV-003916.md:134 itself allows distinct-coin transactions both to confirm.
