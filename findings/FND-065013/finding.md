---
id: FND-065013
type: finding
title: Sibling SHRINCS public keys pool H_msg_sl second-preimage targets
summary: Sibling SHRINCS public keys generated from the same 48-byte seed with different sf_structure values share the same (pk_seed, sl_root) domain, causing their H_msg_sl second-preimage targets to pool. This reduces the effective security margin below the claimed 135-bit bound.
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
  lines: 19-23
  symbol: security target (NIST category 1)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L19-L23
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1077-1098
  symbol: PRF_msg_sl, deterministic and hedged variants
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1077-L1098
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1143-1174
  symbol: Message Digest Functions, H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1143-L1174
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2804-2817
  symbol: slh_dsa_digest_message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2804-L2817
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 99-114
  symbol: SPHX parameters and STATELESS_SIGNATURE_BUDGET
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L99-L114
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-533
  symbol: H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L533
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 563-581
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L563-L581
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1558-1589
  symbol: slh_dsa_digest_message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1558-L1589
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1592-1683
  symbol: slh_dsa_sign (deterministic mode) and slh_dsa_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1592-L1683
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-prfs-and-message-hashes
- type: about
  target: COD-bip-impl-slh-dsa
- type: about
  target: CON-message-digest
- type: cites
  target: GRV-003742
finding_type: sec
claim: GRV-003742's universal claim that 'U keys give no pooled targets for any U' is false because sibling keys (same seed, different sf_structure) share the same (pk_seed, sl_root) domain, allowing their 2^40 signature budgets to pool, reducing the effective security margin from 135 bits to 134 bits for 2 siblings and potentially lower for more siblings.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- COD-bip-impl-r1-prfs-and-message-hashes
- COD-bip-impl-slh-dsa
- CON-message-digest
claimed_severity: high
severity_argument: This is a high severity defect because it directly contradicts a core security bound claimed in the specification (135-bit security against second-preimage attacks). The pooling reduces the effective security margin in a way the spec does not account for, and the conditions (using the same seed with different valid structures) are explicitly permitted by the protocol.
assumptions:
- The adversary can obtain valid signatures from sibling public keys
- The adversary can choose which sibling key to target for forgery
- The spec's 2^40 signature budget per public key is accurate
evidence: Key generation code shows sk_seed, sk_prf, pk_seed, and sl_root are derived solely from the 48-byte seed without dependence on sf_structure. Only sf_root depends on tree structure parameters. Verification uses H_msg_sl(R, pk_seed, sl_root, M), so sibling keys share the same domain. With 2 siblings at 2^40 signatures each, pooled targets = 2^41, reducing cost from 2^135 to 2^134.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003742 via promoted misalignment MIS-000220. Overturns GRV-003742. Corroborated by REV-000736:76-112 which confirms sibling keys share one stateless key and its 2^40 budget.
task: TASK-909004
lease: LSE-040862
misalignment_origin:
  misalignment_id: MIS-000220
  graveyard_id: GRV-003742
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 261705278
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003742 falsely claimed universal no pooling across all U keys, missing the valid case where sibling keys generated from the same seed with different sf_structure values share the same (pk_seed, sl_root) domain, causing their H_msg_sl targets to pool.
---

## What the text says

In `SHRINCS.md` (lines 19-23), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed universal no pooling across all U keys, missing the valid case where sibling keys generated from the same seed with different sf_structure values share the same (pk_seed.

## The issue

The prior analysis's universal claim that 'U keys give no pooled targets for any U' is false because sibling keys (same seed, different sf_structure) share the same (pk_seed, sl_root) domain, allowing their 2^40 signature budgets to pool, reducing the effective security margin from 135 bits to 134 bits for 2 siblings and potentially lower for more siblings.

## Does it matter

This is a high severity defect because it directly contradicts a core security bound claimed in the specification (135-bit security against second-preimage attacks). The pooling reduces the effective security margin in a way the spec does not account for, and the conditions (using the same seed with different valid structures) are explicitly permitted by the.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003742`
- **Misalignment ID:** `MIS-000220`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-003742 falsely claimed universal no pooling across all U keys, missing the valid case where sibling keys generated from the same seed with different sf_structure values share the same (pk_seed, sl_root) domain, causing their H_msg_sl targets to pool.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Group targets and the signature budget by the actual stateless identity (pk_seed,sl_root), not by each 48-byte SHRINCS public key. Distinct identities do not pool, but keys generated from one seed under different valid FXMSS structures do. The record's universal no-pooling statement and resulting per-full-key bound are wrong; deterministic mode is irrelevant to this counterexample.

Independent confirmations: nemotron-3-ultra: The candidate reviewer's 'misalignment' verdict is correct. GRV-003742 claims 'Each H_msg_sl query is bound to one key's pk_seed and sl_root, so U keys give no pooled targets' (GRV-003742.md:114-115). However, sibling SHRINCS public keys generated from the same 48-byte seed with different sf_structure values share pk_seed and sl_root (impl/shrincs.py:1721-1726, SHRINCS.md:2948-2956). For stateless signatures, verification uses H_msg_sl(R, pk_seed, sl_root, M) via slh_dsa_verify (impl/shrincs.py:1932-1935, 1579, 533). Since sibling keys share pk_seed and sl_root, their H_msg_sl domains are identical — targets pool. The record's analysis at lines 167-170 only considers random keys (collision probability 2^-193), missing the valid deliberate seed-reuse case. REV-000736:108-110 confirms: 'Two keys made from one seed with different structures share sk_seed, sk_prf, pk_seed and sl_root. They therefore share one stateless key and its 2^40 budget.' With 2 siblings at 2^40 each, pooled targets = 2^41, cost = 2^134, not 2^135. The record's universal no-pooling claim and per-full-key bound are wrong. | glm-5.3: Independently confirmed at PIN-R1-bip-impl (blob 414ed01c) and PIN-R1-bip. keygen L1721-1730: sk_seed/sk_prf/pk_seed are seed slices and sl_root=xmss_node(sk_seed,0,9,pk_seed,4,0) takes no sf_structure; only sf_root does (WotsCPrf carries shape/depth, L343-352). One seed under two valid structures gives two distinct 48-byte pubkeys sharing one (pk_seed,sl_root) H_msg_sl domain. Stateless sign binds the message as sf_root||M (L1857); verify recomputes the projection from the signature's R with the pubkey's pk_seed/sl_root (L1923-1935, L1674-1683), so a 175-bit projection match makes A's reused FORS/HT body verify under sibling B. SHRINCS.md L184/L189 state the 2^40 budget per public key; L2948 confirms slicing off sf_root leaves the stateless key; nothing scopes a seed to one structure (REV-000736:76-112 corroborates). The record's universa

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:1713-1729: generate A and B from the same 48-byte seed with different valid sf_structure values; their full public keys differ only in sf_root. Let a published stateless signature under A have R and body F||HT. Find (R',M') whose 175-bit projection under B's wrapped message sf_root_B||M' equals that published target. Submit 0xff||R'||F||HT for M' under B. impl/shrincs.py:1674-1683 and 1932-1935 recomputes the same projection and verifies the reused body against the shared sl_root; the sf_root wrapper only changes the message being searched. With two siblings at 2^40 signatures each, one domain has 2^41 useful targets; selecting 256 valid siblings yields 2^48 and cost 2^127. Same identity and budget issue is corroborated at findings/FND-000004/reviews/REV-000736.md:76-112.
