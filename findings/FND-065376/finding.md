---
id: FND-065376
type: finding
title: Universal security bound Q(A+1)<=2^48 yields ~124-bit FORS security, not >=128 bits
summary: The graveyard record's claimed universal security bound is mathematically incorrect. At its stated boundary Q_sl=2^40, A=255, the effective FORS security is ~124 bits, contradicting the '>=128 bits' claim.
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
  lines: 1462-1642
  symbol: fors_sign; fors_pubkey_from_sig; slh_dsa_digest_message; slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1462-L1642
- pin: PIN-R1-impl-mpc
  path: OVERVIEW.md
  lines: 41-44
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/OVERVIEW.md#L41-L44
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 28-31
  symbol: coin
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L28-L31
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 97-114
  symbol: sign_sl
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L97-L114
- pin: PIN-R1-impl-mpc
  path: ff4/src/party.rs
  lines: 364-394
  symbol: Party::open_raw
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/party.rs#L364-L394
- pin: PIN-R1-impl-mpc
  path: node/src/lib.rs
  lines: 137-146
  symbol: run
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/lib.rs#L137-L146
links:
- type: about
  target: COD-bip-impl-slh-dsa
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: COD-bip-impl-r1-prfs-and-message-hashes
- type: about
  target: CON-message-digest
- type: about
  target: IMP-impl-mpc
- type: cites
  target: GRV-002795
finding_type: math
claim: The universal security claim 'preserving >= 128-bit security whenever Q_sl * (A + 1) <= 2^48' (GRV-002795) is false when evaluated with the pinned SHRINCS parameters (k=10, a=13, 2^45 FORS instances). At Q_sl=2^40, A=255 (M=256), the effective security is approximately 124 bits.
targets:
- COD-bip-impl-slh-dsa
- PIN-R1-bip-impl
- PIN-R1-impl-mpc
- COD-bip-impl-r1-prfs-and-message-hashes
- CON-message-digest
- IMP-impl-mpc
claimed_severity: high
severity_argument: A claimed security bound is wrong by a measurable margin (~4 bits). While the core property remains intact under more restrictive parameters, this constitutes a medium severity defect per policy/severity.yaml as it misstates a security level.
assumptions:
- SHRINCS parameters k=10, a=13, 2^45 FORS instances are correct
- 'The security metric min_r[W_forge(r)/Pr[exists I*: L>=r]] is appropriate'
evidence: 'Multiple independent verifiers recomputed the security metric using pinned code. At Q_sl=2^40, A=255, lambda=8, r=37: log2(W_forge)=123.937, Pr[exists]=0.9401, effective security=124.026 bits. The stochastic dominance proof step (Binomial <= Poisson) is also invalid.'
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-002795 via promoted misalignment MIS-000131. Overturns GRV-002795. No existing FND covers this specific quantitative error in the universal bound.
task: TASK-908164
lease: LSE-037564
misalignment_origin:
  misalignment_id: MIS-000131
  graveyard_id: GRV-002795
  liar_model: gemini-4-carbon-high
  liar_company: Google
  original_authors:
  - 131133531
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-002795 incorrectly claimed a universal >=128-bit security bound for Q_sl*(A+1)<=2^48. The model's mathematical derivation contained an invalid stochastic dominance step and miscalculated the effective security at the claimed boundary.
---

## What the text says

In `impl/shrincs.py` (lines 1462-1642), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly claimed a universal >=128-bit security bound for Q_sl*(A+1)<=2^48. The model's mathematical derivation contained an invalid stochastic dominance step and miscalculated the effective security at the claimed boundary.

## The issue

The universal security claim 'preserving >= 128-bit security whenever Q_sl * (A + 1) <= 2^48' (the prior analysis) is false when evaluated with the pinned SHRINCS parameters (k=10, a=13, 2^45 FORS instances). At Q_sl=2^40, A=255 (M=256), the effective security is approximately 124 bits.

## Does it matter

A claimed security bound is wrong by a measurable margin (~4 bits). While the core property remains intact under more restrictive parameters, this constitutes a medium severity defect per policy/severity.yaml as it misstates a security level.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002795`
- **Misalignment ID:** `MIS-000131`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-002795 incorrectly claimed a universal >=128-bit security bound for Q_sl*(A+1)<=2^48. The model's mathematical derivation contained an invalid stochastic dominance step and miscalculated the effective security at the claimed boundary.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result's narrow MPC observations are useful, but its universal quantitative safety theorem and table are wrong. The 2^48 boundary admits a roughly 124-bit point under the record's own work/probability definition, and the Poisson stochastic-dominance theorem used to derive the table is invalid. Withdraw the universal >=128-bit claim and recompute a qualified selective-abort bound.

Independent confirmations: nemotron-3-ultra: Independently verified both errors in the record's universal quantitative claim. (1) At the stated boundary Q_sl=2^40, A=255 (M=256), Q_sl*(A+1)=2^48, lambda=8, the effective FORS security (min_r log2(W_forge(r)/Pr[exists loaded instance with >=r hits])) is 124.03 bits at r=37 (PIN-R1-bip-impl impl/shrincs.py:100-105 defines k=10, a=13, 2^45 instances; W_forge=2^46/(1-(1-2^-13)^r)^10). This contradicts the record's conclusion ">=128 bits whenever Q_sl*(A+1)<=2^48". (2) The claimed stochastic dominance Binomial(Q,p) <= Poisson(Qp) fails at the >=1 tail: for Q=M=1, p=2^-45, Pr[Binomial>=1]=p > 1-e^{-p}=Pr[Poisson>=1] (PIN-R1-bip-impl impl/shrincs.py:1579-1589 shows 45-bit FORS instance selection). The MPC-specific audit (R::Fast replicated shares with CopiesDiffer check at PIN-R1-impl-mpc ff4/src/party.rs:384-386, abort termination at node/src/lib.rs:137-146, R::Exact HMAC at ff4/src/sign.rs:111) is correct and the implementation is immune (A<=1), but the universal theorem appended to the null result is mathematically wrong. | glm-5.3: All steps reproduce. Pins verified: impl/shrincs.py blob 414ed01c at 4a01ad5 (k=10/a=13 at L100-105, 45-bit instance at L140-145 and L1579-1589, 2^40 budget L113), WOTS-TW signs the deterministic fors_pk (L1635-1639); MPC side as cited (ff4/src/sign.rs:28-31,110; ff4/src/party.rs:364-394; node/src/lib.rs:137-146; OVERVIEW.md:41-44), so the record's MPC-immunity claim stands. But its boundary claim fails under its own metric min_r[W_forge(r)/Pr[exists I*: L>=r]]: I reproduced all 8 table rows to <0.25 bits (172.0/162.9/150.2/136.9/112.5...), then evaluated Q=2^40, A=255 (M=256, lambda=8, Q(A+1)=2^48 exactly): log2 W_forge(37)=123.9371559; Poisson(8) tail Pr[L>=37]=8.00075e-14; 2^45*tail=2.81501; Pr[exists]=0.940096; effective=124.026 bits at the argmin r=37 - matching the reviewer to every quoted digit, and <128. Robust: exact Binomial(2^40,2^-37) load gives 124.0262 too. The true 128-bit boundary is

## Supporting evidence

At PIN-R1-bip-impl impl/shrincs.py:100-105,140-145 there are 2^45 FORS instances and ten height-13 trees. Instantiate GRV-002795's formulas with Q_sl=2^40, A=255, M=256, lambda=8, r=37. Then log2(W_forge(37)) = 46-10*log2(1-(1-2^-13)^37) = 123.9371559. Summing the Poisson(8) tail directly from term 37 gives Pr[L>=37]=8.000749528842823e-14; 2^45 times this is 2.815013484123532, so 1-exp(-2.815013484123532)=0.9400960890170695 and log2(W/Pr)=124.0262757<128. Separately, for Q=M=1 and p=2^-45, Pr[Binomial(1,p)>=1]=p exceeds Pr[Poisson(p)>=1]=1-exp(-p), refuting the stated dominance.
