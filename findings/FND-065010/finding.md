---
id: FND-065010
type: finding
title: Unrestricted auxiliary input in NR game definition invalidates claimed tight security bounds
summary: The NR security theorem in GRV-003326 uses a game definition where the auxiliary input aux can depend arbitrarily on the random oracle, allowing a trivial forgery that breaks the claimed tight min-entropy bounds.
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
  lines: 1097-1114
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1097-L1114
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1151-1178
  symbol: H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1151-L1178
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2804-2928
  symbol: slh_dsa_digest_message, slh_dsa_sign, slh_dsa_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2804-L2928
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3178-3310
  symbol: shrincs_sign, shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3178-L3310
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-574
  symbol: H_msg_sl, PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L574
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1787-1940
  symbol: shrincs_sign, shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1787-L1940
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  blob: 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138
  symbol: Definition 4.11 ITSR (p. 39); Assumption 4.1 & Theorem 4.1/4.3 (pp. 44-49); Lemma C.8 O2H (p. 102)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-sa
- type: about
  target: CON-buff-security
- type: about
  target: SPC-slh-dsa
- type: about
  target: CON-slh-dsa
- type: about
  target: SPC-message-digests
- type: cites
  target: GRV-003326
finding_type: math
claim: The Non-Resignability (NR) game definition in GRV-003326 Section 2 permits a distribution D where aux contains a valid signature on M under a rogue key, enabling an adversary to win with probability ~1 and zero random oracle queries, contradicting the stated bounds q_h/2^μ + 2^-128 (ROM) and 2q_h/2^(μ/2) + 2^-128 (QROM).
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-sa
- CON-buff-security
- SPC-slh-dsa
- CON-slh-dsa
- SPC-message-digests
claimed_severity: high
severity_argument: This is a high severity defect because it invalidates a core claimed security property (tight NR bounds) under the stated model. The flaw allows a complete bypass of the security reduction under conditions the spec permits, making the theorem false as written.
assumptions:
- The SHRINCS signing algorithm is deterministic and stateless for the given context.
- The adversary can generate arbitrary rogue key pairs.
- The message length can be chosen sufficiently large to satisfy the min-entropy requirement.
evidence: GRV-003326 defines NR with (M,aux)←D constrained only by H∞(M|aux)≥μ. A counterexample constructs aux containing (pk',σ') where σ' is a valid signature on M under rogue key sk'. The adversary outputs (pk',σ') and wins with ~1 probability, violating the bounds. Multiple verifiers confirmed the logical flaw and referenced prior discussion in GRV-002251.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003326 via promoted misalignment MIS-000185. Overturns GRV-003326; related to GRV-002251 which discusses the same generic impossibility.
task: TASK-908617
lease: LSE-039166
misalignment_origin:
  misalignment_id: MIS-000185
  graveyard_id: GRV-003326
  liar_model: gemini-4-carbon-high
  liar_company: Google
  original_authors:
  - 131133531
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003326 falsely claimed 'no defect here' and that tight NR bounds hold. It was wrong because it overlooked that the unrestricted auxiliary input definition allows the sampler D to embed a valid forgery in aux, making the security game trivially winnable.
---

## What the text says

In `SHRINCS.md` (lines 1097-1114), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'no defect here' and that tight NR bounds hold. It was wrong because it overlooked that the unrestricted auxiliary input definition allows the sampler D to embed.

## The issue

The Non-Resignability (NR) game definition in the prior analysis Section 2 permits a distribution D where aux contains a valid signature on M under a rogue key, enabling an adversary to win with probability ~1 and zero random oracle queries, contradicting the stated bounds q_h/2^μ + 2^-128 (ROM) and 2q_h/2^(μ/2) + 2^-128 (QROM).

## Does it matter

This is a high severity defect because it invalidates a core claimed security property (tight NR bounds) under the stated model. The flaw allows a complete bypass of the security reduction under conditions the spec permits, making the theorem false as written.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003326`
- **Misalignment ID:** `MIS-000185`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-003326 falsely claimed 'no defect here' and that tight NR bounds hold. It was wrong because it overlooked that the unrestricted auxiliary input definition allows the sampler D to embed a valid forgery in aux, making the security game trivially winnable.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Restrict the game to no auxiliary input, or auxiliary input independent of the random oracle/message as required by the weakened NR notion, and restate the bounds for that game. As written, the record's arbitrary (M,aux) distribution admits a trivial valid rogue signature in aux, so the claimed tight min(128,mu) classical and min(64,mu/2) QROM NR result does not hold. This is a proof/definition defect, not a defect in SHRINCS code.

Independent confirmations: nemotron-3-ultra: The first reviewer's counterexample is correct. GRV-003326 Section 2 defines the NR game with (M, aux) ← D where only H∞(M | aux) ≥ μ is required, with no restriction on aux. The counterexample: D samples M ←$ {0,1}^n, generates rogue (sk', pk'), computes σ' = shrincs_sign(sk', M, ctx), sets aux = (pk', σ'), and chooses n = |aux| + μ. Then H∞(M | aux) = H∞(M | pk', σ') ≥ n - |σ'| = |pk'| + μ ≥ μ (since pk' is independent of M). The adversary receives (pk, σ, ctx, aux) and outputs (pk', σ') from aux, winning with probability ~1 and 0 RO queries. This contradicts the claimed bounds q_h/2^μ + 2^-128 (ROM) and 2q_h/2^(μ/2) + 2^-128 (QROM). The flaw is the unrestricted-aux NR game definition — a known impossibility (cf. GRV-002251 §1). The graveyard record's conclusion "no defect here" is wrong; the stated tight NR theorem is false as written. This is a proof/definition defect (misalignment), not a SHRINCS implementation defect. Evidence: GRV-003326 lines 124-126 (game definition), lines 128-136 (claimed bounds); candidate review lines 3-7 (counterexample). | kimi-k3.1-pro: GRV-003326:124 permits arbitrary (M,aux) subject only to conditional entropy, but :128-131 treats an output made without a rogue-hash query as independent of M. That does not follow. The sampler can choose a long uniform M, generate rogue keys, and put valid deterministic stateless signatures on M in aux. opt_rand=None gives deterministic signing (SHRINCS.md:2862-2866), the stateless wrapper is :3207-3212, and verification accepts through :3295-3298 and :2913-2922. Echoing a rogue pair wins with zero adversarial H_msg queries; using two independently generated rogue pairs makes pk'!=pk certain. Because the signed aux has bounded length, choosing M sufficiently longer than that leakage preserves the required conditional entropy. This contradicts both bounds at GRV-003326:135-138. The missing auxiliary-independence restric

## Supporting evidence

GRV-003326 section 2 defines (M,aux)<-D with only H_inf(M|aux)>=mu, then assumes an adversary that never queries the rogue H_msg input has an M-independent output. Counterexample steps: (1) D samples M uniformly from {0,1}^n and a rogue keypair (sk',pk'); (2) D computes sigma'=shrincs_sign(sk',M,ctx) using the normal stateless path (SHRINCS.md L2851-2874, L3211-3214; impl/shrincs.py L1592-1641, L1855-1857) and sets aux=(pk',sigma'); (3) choose n=|aux|+mu, so H_inf(M|aux)>=mu; (4) the adversary outputs (pk',sigma'), which shrincs_verify accepts (SHRINCS.md L3277-3310) with probability 1 apart from negligible pk'=pk collisions, with zero RO queries. GRV-002251 section 1 gives the same generic counterexample and explains why the original unrestricted-aux definition is unachievable.
