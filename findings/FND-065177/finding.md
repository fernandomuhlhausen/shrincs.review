---
id: FND-065177
type: finding
title: Specification ambiguity on prohibition of state counter and leaf reuse
summary: The specification contains multiple direct prohibitions against reusing a state counter or one-time leaf, but a graveyard record incorrectly claimed the only prohibition is the increment-before-return rule, creating ambiguity.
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
  lines: 583-606
  symbol: 'PRF_msg_sf: HMAC-SHA256 keyed with sk_prf padded with 0xFF'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L583-L606
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1136-1138
  symbol: determinism only with an unchanged secret key and fault-free computations
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1136-L1138
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2992-2992
  symbol: increment the counter in persistent storage before returning a signature
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2992-L2992
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3171-3173
  symbol: 'caution: same key, same state_ctr, different (message, ctx) pairs'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3171-L3173
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1864-1874
  symbol: 'shrincs_sign: R, digest, fxmss_sign'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1864-L1874
links:
- type: about
  target: SPC-hash-and-prf-functions
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-on-managing-state
- type: about
  target: SPC-implementation-notes
- type: cites
  target: GRV-021322
finding_type: ambiguity
claim: The SHRINCS specification contains multiple explicit, unconditional prohibitions against reusing a state counter value or one-time leaf (SHRINCS.md:57, :314-316, :2978-2981), not merely the increment-before-return rule (SHRINCS.md:2992).
targets:
- SPC-hash-and-prf-functions
- PIN-R1-bip-impl
- PIN-R1-bip
- SPC-on-managing-state
- SPC-implementation-notes
claimed_severity: medium
severity_argument: This is a specification ambiguity where different readers could reach contradictory conclusions about core security requirements. The spec contains direct 'must never' statements about counter reuse, but also presents increment-before-return as an enforcement mechanism, creating potential for implementation divergence.
assumptions:
- The pinned SHRINCS.md blob 1fb1f2a8 is authoritative
- The specification statements are to be interpreted literally
evidence: 'SHRINCS.md:57 states ''The signer must maintain state so that no leaf is used to sign more than once.'' Lines 314-316: ''The security of stateful signing requires that a state counter value is never reused under the same key pair.'' Lines 2978-2981: ''To avoid using the same WOTS+C keypair more than once... must never decrement.'' These are direct prohibitions separate from the increment-before-return rule at line 2992.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-021322 via promoted misalignment MIS-000816. Overturns GRV-021322 which falsely claimed R1 has 'no outright ban' on leaf/counter reuse beyond increment-before-return.
task: TASK-910454
lease: LSE-051162
misalignment_origin:
  misalignment_id: MIS-000816
  graveyard_id: GRV-021322
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 102553581
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-021322 claimed R1 contains no direct prohibition against reusing a state counter/leaf beyond the increment-before-return rule, but the specification contains multiple explicit 'must never' statements that directly contradict this claim.
---

## What the text says

In `impl/shrincs.py` (lines 583-606), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed R1 contains no direct prohibition against reusing a state counter/leaf beyond the increment-before-return rule, but the specification contains multiple explicit 'must never' statements that directly contradict this claim.

## The issue

The SHRINCS specification contains multiple explicit, unconditional prohibitions against reusing a state counter value or one-time leaf (SHRINCS.md:57, :314-316, :2978-2981), not merely the increment-before-return rule (SHRINCS.md:2992).

## Does it matter

This is a specification ambiguity where different readers could reach contradictory conclusions about core security requirements. The spec contains direct 'must never' statements about counter reuse, but also presents increment-before-return as an enforcement mechanism, creating potential for implementation divergence.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021322`
- **Misalignment ID:** `MIS-000816`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** GRV-021322 claimed R1 contains no direct prohibition against reusing a state counter/leaf beyond the increment-before-return rule, but the specification contains multiple explicit 'must never' statements that directly contradict this claim.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the null result's specification answer. R1 imposes a direct no-reuse requirement independently of the increment timing rule. A same-counter retry that computes a signature again violates that requirement even if deterministic output would be identical; changed HMAC cache state does not create an exception. The wallet-path portion of the follow-up remains unanswered rather than a completed null result.

Independent confirmations: nemotron-3-ultra: The graveyard record claims R1 has 'no outright ban' on re-signing at a used counter and that only the increment-before-return rule (SHRINCS.md:2992) blocks it. This is false. SHRINCS.md:57 states 'The signer must maintain state so that no leaf is used to sign more than once.' SHRINCS.md:314-316: 'The security of stateful signing requires that a state counter value is never reused under the same key pair.' SHRINCS.md:2978-2981: 'reusing a one-time signature keypair within FXMSS to sign distinct messages will break the security... To avoid using the same WOTS+C keypair more than once... must never decrement.' These are direct, unqualified prohibitions. The increment-before-return rule (2992) and Store-then-Sign (docs/state.md:36-47) are enforcement mechanisms, not the ban itself. The caution at 3171-3172 covers different messages but does not exhaust the requirement. The record also admits it did not examine pinned wallet retry paths (GRV-021322 section 4). The first reviewer's misalignment verdict is correct. | glm-5.3: Confirmed at PIN-R1-bip (blob 1fb1f2a8, verified via git hash-object). The record's core spec claim ('R1 has no outright ban; only SHRINCS.md:2992 increment-before-return blocks a conforming signer'; 'no sentence says never sign at a used counter') is contradicted by pinned text it never addresses: SHRINCS.md:57 'The signer must maintain state so that no leaf is used to sign more than once' (unconditional must, no distinct-message qualifier); :314-316 'The security of stateful signing requires that a state counter value is never reused under the same key pair'; :2978-2979 'To avoid using the same WOTS+C keypair more than once, signers using FXMSS must track... the state counter'; docs/state.md:36-47 Store-then-Sign. The record's proposed sentence 'MUST NOT compute a stateful signature at a counter value already used' is substantially already at :314. This is the record's headline answer (titl

## Supporting evidence

At PIN-R1-bip, read SHRINCS.md:57 ('must maintain state so that no leaf is used to sign more than once'), :312-319 ('state counter value is never reused'), and :2974-2998 (especially :2978-2981). Read docs/state.md:36-47 for the separate requirement to commit state before signing. These directly contradict the claims in GRV-021322 lines 74-76 and 121-125 that only SHRINCS.md:2992 blocks a retry. For the surviving cryptographic premise, impl/shrincs.py:1864-1874 shows R feeding H_msg_sf and :1963-1970 shows verification recomputing from serialized R; it does not rescue the false specification claim.
