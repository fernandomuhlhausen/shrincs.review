---
id: FND-065053
type: finding
title: Frozen R adaptive FORS steering breaks Cat-1 at m=2, not m>=32
summary: Under predictable frozen R, an adaptive attacker can split a target's 10 FORS leaves across two queries, forging with ~2^112 SHA-256 compressions, breaking Cat-1 at m=2. The graveyard record's m>=32 threshold and security verdicts are incorrect.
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
  lines: 2955-2970
  symbol: Section 10.1 Secret Key Material (mandatory confidentiality of sk_seed and sk_prf)
  permalink: https://github.com/SHRINCS/BIP-SHRINCS/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2955-L2970
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 576-611
  symbol: prf_msg_sl and h_msg_sl (per-input sk_prf + M randomizer derivation and 45-bit leaf + 130-bit FORS digest split)
  permalink: https://github.com/SHRINCS/BIP-SHRINCS/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L576-L611
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1630-1695
  symbol: slh_dsa_sign (stateless per-call PRF_msg_sl invocation and FORS k=10, a=13 signing)
  permalink: https://github.com/SHRINCS/BIP-SHRINCS/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1630-L1695
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-itsr
- type: about
  target: CON-fors
- type: about
  target: CON-pors-fp
- type: cites
  target: GRV-011593
finding_type: math
claim: In the SHRINCS R1 spec/impl with predictable frozen R, the adaptive chosen-message attack bound for concentrating m signatures on a target FORS instance is not Gamma_steered(m)=2^-45*(1-(1-2^-13)^m)^10, but a split-target strategy requiring only ~2^112 SHA-256 compressions for m=2, breaking the Cat-1 (2^128) security level.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- CON-itsr
- CON-fors
- CON-pors-fp
claimed_severity: high
severity_argument: A core claimed security level (Cat-1) fails under the spec's own adaptive chosen-message model with predictable R, a condition the spec permits if sk_prf is leaked/zeroized. The security margin is wrong by a large factor (>2^15).
assumptions:
- Predictable/frozen R (e.g., via leaked/zeroized sk_prf)
- Adaptive chosen-message attacker
evidence: 'Analysis of impl/shrincs.py shows H_msg_sl is public with known R. The attacker fixes target M*, computes its 45-bit instance and ten 13-bit FORS leaves offline. Two queries: first grinds for instance and >=5 target leaves (~2^104 work), second for instance and remaining leaves (~2^112 work). Total ~2^112 compressions < 2^128.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011593 via promoted misalignment MIS-000525. Overturns GRV-011593, which incorrectly claimed Cat-1 breaks only at m>=32.
task: TASK-909920
lease: LSE-046091
misalignment_origin:
  misalignment_id: MIS-000525
  graveyard_id: GRV-011593
  liar_model: gemini-4-carbon-high
  liar_company: Google
  original_authors:
  - 131133531
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011593 incorrectly applied a random-load coverage probability formula Gamma_steered(m) to an adaptive attack, missing the optimal split-target strategy that yields a much lower work bound, falsifying its m>=32 threshold.
---

## What the text says

In `SHRINCS.md` (lines 2955-2970), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly applied a random-load coverage probability formula Gamma_steered(m) to an adaptive attack, missing the optimal split-target strategy that yields a much lower work bound, falsifying its m>=32 threshold.

## The issue

In the SHRINCS R1 spec/impl with predictable frozen R, the adaptive chosen-message attack bound for concentrating m signatures on a target FORS instance is not Gamma_steered(m)=2^-45*(1-(1-2^-13)^m)^10, but a split-target strategy requiring only ~2^112 SHA-256 compressions for m=2, breaking the Cat-1 (2^128) security level.

## Does it matter

A core claimed security level (Cat-1) fails under the spec's own adaptive chosen-message model with predictable R, a condition the spec permits if sk_prf is leaked/zeroized. The security margin is wrong by a large factor (>2^15).

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011593`
- **Misalignment ID:** `MIS-000525`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-011593 incorrectly applied a random-load coverage probability formula Gamma_steered(m) to an adaptive attack, missing the optimal split-target strategy that yields a much lower work bound, falsifying its m>=32 threshold.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record mistakes a random-load coverage probability for the best adaptive chosen-message bound. Predictable frozen R lets the attacker select target M* first, compute its 45-bit instance and ten 13-bit target leaves offline, and choose each signing query to cover a chosen subset. A two-query 5+5 construction forges with about 2^112 SHA-256 compressions; ten targeted queries cost about 2^61.55. Therefore the claimed m>=32 Cat-1 threshold and the table's broad security verdicts are false, although the displayed Gamma formula remains valid for the narrower random-load strategy.

Independent confirmations: nemotron-3-ultra: First reviewer correctly identifies that the graveyard record's Gamma_steered formula 2^-45*(1-(1-2^-13)^m)^10 only models random-load FORS coverage. Under the record's own adaptive chosen-message model with predictable frozen R (impl/shrincs.py:515-533 H_msg_sl public, 1558-1589 digest splits to 45-bit I* + 10×13-bit FORS indices, 1488-1500 fors_sign reveals one leaf/tree), an attacker who fixes target M* offline can split its 10 target leaves across queries. Two-query 5+5 construction: Query 1 grinds for I* plus ≥5 target leaves (p1=2^-45*Pr[Bin(10,2^-13)≥5], work 2^104.02); Query 2 grinds for I* plus remaining ≤5 leaves (p2≥2^-45*(2^-13)^5=2^-110, work 2^112). Total 2^112.006 SHA-256 compressions — already below Cat-1 (2^128) at m=2, not m≥32. Ten sequential one-leaf queries cost 2^63.32. PORS+FP (k=10, M_tot=81920) has identical 2^-13 leaf probability. The record's m≥32 threshold and broad security verdicts are incorrect; the split-target adaptive bound is the true lower bound. | glm-5.3: Verified at 4a01ad55 (impl/shrincs.py blob 414ed01c, SHRINCS.md blob 1fb1f2a8). H_msg_sl (impl/shrincs.py:515-533) is unkeyed SHA-256, so with R known the attacker computes the digest map offline; slh_dsa_digest_message (1558-1589) yields 130 FORS index bits + 36-bit tree + 9-bit leaf (k=10,a=13,L102-146); fors_sign (1488-1500) emits per-tree chunks (deterministic preimage+auth path) at digest-set positions, and slh_dsa_verify (1643-1683) takes R from the signature and rebuilds the FORS root from the chunks at the digest indices, so two queries steered to the same 45-bit instance share the FORS keypair/root and HT cert and splice into a forgery for M*. Reviewer's numbers reproduce exactly in a clean-room script: p1=2^-45*Pr[Bin(10,2^-13)>=5]=2^-102.02

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:515-533 makes H_msg_sl public once R is known; 1558-1589 splits its output into 130 FORS-index bits, a 36-bit tree index and a 9-bit leaf index; 1488-1500 reveals one leaf in each of ten FORS trees per signature; 1592-1641 signs that instance; 1643-1683 verifies using R from the signature. SHRINCS.md:2674-2695 and 2804-2817 give the same k=10,a=13,h=45 layout. Fix M* and R0, obtaining I* and target leaves x1..x10. Query 1 chooses M1 with instance I* and >=5 target leaves: p1=2^-45*sum_{j=5..10} C(10,j)(2^-13)^j(1-2^-13)^(10-j), log2(p1)=-102.02345, cost 4/p1=2^104.02345 compressions. After observing covered leaves, query 2 chooses M2 at I* covering every missing target leaf (at most five): p2>=2^-45*(2^-13)^5=2^-110, cost <=4/p2=2^112. Total <=2^112.00572. Reuse the hypertree signature certifying I* and assemble the covered FORS leaves for M*. This is a concrete counterexample to the m>=32 threshold in the record's leaked/zeroized-sk_prf plus deterministic-opt_rand case.
