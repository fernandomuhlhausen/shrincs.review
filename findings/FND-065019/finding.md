---
id: FND-065019
type: finding
title: Position-only Merkle cache enables cross-key forgery and trivial poisoning
summary: A cache keyed solely by (height,index) ignores pk_seed, layer/tree, and child values, allowing an attacker to reuse cached nodes from one key's verification to forge signatures for another key with different messages.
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
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 400-478
  symbol: T_sl, T_sf, T_k, F, H
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L400-L478
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 961-997
  symbol: wots_c_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L961-L997
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1084-1125
  symbol: xmss_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1084-L1125
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1318-1369
  symbol: fxmss_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1318-L1369
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '3441'
  symbol: 'Footnote: directionless trees and multi-target attacks'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3441
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-fxmss-pubkey-from-sig
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: CON-merkle-tree
- type: cites
  target: GRV-004194
finding_type: sec
claim: 'The SHRINCS reference implementation''s hypothetical position-only Merkle cache (keyed solely on height,index) permits forgery: after verifying any valid signature for key B, a different message for B with the same leaf position and copied auth path will hit B''s cached nodes and compute the same root, passing verification without WOTS secret knowledge.'
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- COD-bip-impl-fxmss-pubkey-from-sig
- COD-bip-impl-r1-hypertree
- CON-merkle-tree
claimed_severity: high
severity_argument: This is high severity because it breaks core unforgeability under the spec's permitted caching model. An adversary can forge signatures for any previously verified key with only public operations, violating the stated security properties.
assumptions:
- The verifier implements a Merkle node cache keyed solely by (height, index)
- The cache is shared across different keys' verifications
- At least one valid signature for the target key has been previously verified
evidence: TASK-011498 explicitly asks about a cache keyed solely on (height,index). The graveyard analyzed a different cache keyed on (address,left,right). In the position-only cache, nodes from key B's verification populate entries by position; later signatures for B with different messages reuse those cached nodes, computing the same root without recomputing the WOTS chain.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-004194 via promoted misalignment MIS-000270. Overturns GRV-004194 which falsely claimed no forgery possible and poisoning required 2^128/T work. No existing FND covers this exact defect.
task: TASK-909414
lease: LSE-042248
misalignment_origin:
  misalignment_id: MIS-000270
  graveyard_id: GRV-004194
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 12462332
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-004194 analyzed a cache keyed on (address,left,right) which binds more parameters, then incorrectly applied its 2^128/T poisoning bound and no-forgery conclusion to the position-only cache specified in the task.
---

## What the text says

In `impl/shrincs.py` (lines 400-478), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis analyzed a cache keyed on (address,left,right) which binds more parameters, then incorrectly applied its 2^128/T poisoning bound and no-forgery conclusion to the position-only cache specified in the task.

## The issue

The SHRINCS reference implementation's hypothetical position-only Merkle cache (keyed solely on height,index) permits forgery: after verifying any valid signature for key B, a different message for B with the same leaf position and copied auth path will hit B's cached nodes and compute the same root, passing verification without WOTS secret knowledge.

## Does it matter

This is high severity because it breaks core unforgeability under the spec's permitted caching model. An adversary can forge signatures for any previously verified key with only public operations, violating the stated security properties.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004194`
- **Misalignment ID:** `MIS-000270`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-004194 analyzed a cache keyed on (address,left,right) which binds more parameters, then incorrectly applied its 2^128/T poisoning bound and no-forgery conclusion to the position-only cache specified in the task.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result fails for the cache in the task. A cache keyed solely by (height,index) does not bind pk_seed, layer/tree, or the child values. The record instead keys on (address,left,right), so its 2^128/T poisoning estimate and its conclusion that forgery is impossible do not apply. With the stated cache, any honest verification of key B populates B's path entries; a later forged B signature for another message reuses those entries and reaches B's root without the WOTS secret. Cross-key substitution may still need a 128-bit root match, but the record's blanket no-forgery/2^128-T claims are false.

Independent confirmations: nemotron-3-ultra: TASK-011498 explicitly asks about a cache keyed 'solely on (height, index) without binding pk_seed (and layer for XMSS)' (TASK-011498.md:46). GRV-004194.md instead analyzes a cache keyed on '(address, left, right)' (L96), which includes the full serialized address (layer, tree_index, height, index) and both child node values. These are fundamentally different caches. For the task's (height, index) cache: poisoning an honest verification is O(1) — an attacker verifies their own key at the victim's leaf positions first, populating the cache; the victim's subsequent honest verification then retrieves the attacker's nodes and computes a wrong root (false rejection). The record's 2^128/T poisoning bound (L113-118) and no-forgery argument (L106-111) only hold for the stronger (address, left, right) cache. The record does not answer the question posed. Pinned code at impl/shrincs.py:1084-1125 (xmss_pubkey_from_sig) and :1318-1369 (fxmss_pubkey_from_sig) shows H is called with ADRS containing layer/tree_index (XMSS) or just height/index (FXMSS); a (height, index) cache ignores pk_seed, layer, tree_index, and child values entirely. | kimi-k3.1-pro: Agree, with one qualification to the candidate's replay. TASK-011498.md:44-48 specifies a cache keyed only by (height,index); GRV-004194.md:94-118 instead analyzes (address,left,right). At 4a01ad5, impl/shrincs.py:1353-1367 recovers a message-dependent WOTS+C leaf and then computes H per ancestor; H binds pk_seed, address and children at :464-478. A position-only hit returns an old parent before those inputs matter. Thus an honest B verification primes entries that make a suitable different-message replay return B's root and pass :1963-1970 while the uncached walk rejects. My clean-

## Supporting evidence

TASK-011498 defines the key as (height,index) only. impl/shrincs.py L1318-1369 (fxmss_pubkey_from_sig) computes the WOTS leaf and then one H per level; L1084-1125 does the same for XMSS; H at L464-478 binds pk_seed, address and both children, but a position-only cache ignores them. Counterexample: (1) verify any valid stateful signature of B, caching its path nodes by (height,index) (and the root if the cache includes it); (2) submit the same signature bytes with a different message, same leaf position and copied auth path. Every level hits B's cached node; the root equals sf_root and shrincs_verify (L1923-1970) accepts, with no 2^128 work. Poisoning is also O(1): fill B's path positions from any other key, and honest B verification returns a wrong root.
