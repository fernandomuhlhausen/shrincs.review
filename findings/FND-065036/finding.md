---
id: FND-065036
type: finding
title: The prior analysis overgeneralizes QROM reprogramming lower bound to all black-box reductions
summary: GRV-009006 falsely claims every black-box QROM reprogramming reduction faces an inherent Ω(p²/2ⁿ) barrier, but FND-001701 constructs a consistent first-challenge reprogramming scheme achieving squared distance ≤2pq/N with no p² term, invalidating the universal barrier claim.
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
- pin: PIN-R1-sa
  path: ITSR-Classical.pdf
  blob: 8cbbcbf987be9a1a648c9b6e507dfafce79fc45185685477b6857e8cc0ca43b3
  symbol: Section 1 (classical-only scope p. 3), Definition 4 (repeated messages allowed pp. 5-6), and Theorem 2
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/ITSR-Classical.pdf
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  blob: 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138
  symbol: Claim 6.1 (p. 77), Section 7 open quantum ITSR problem (pp. 86-87), and Appendix F Theorem F.3 (p. 119)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/ITSR/Theorem2.lean
  lines: 133-189
  symbol: advantage_le_sum_structures and advantage_le_mainBound (classical presampled pull-witness union bound)
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/ITSR/Theorem2.lean#L133-L189
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Concrete/Quantum/Generic.lean
  lines: 120-127
  symbol: itsrQ (Theorem F.3 combining balls-into-bins Gamma with reproS p q / nK)
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Concrete/Quantum/Generic.lean#L120-L127
- pin: PIN-R1-sa-lean-2
  path: lean-reprogramming/ShrincsSecurity/ReproNote/ReadsCor.lean
  lines: 632-650
  symbol: ReadsCor.tight_any_S (inherent R(R-1)/16 lower bound in Repro_b^ret on repeated message x_2 at q = 0)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/3c915682f2332b92809ea1cadaa1004485d59e38/lean-reprogramming/ShrincsSecurity/ReproNote/ReadsCor.lean#L632-L650
links:
- type: about
  target: PIN-R1-sa
- type: about
  target: PIN-R1-sa-lean-1
- type: about
  target: PIN-R1-sa-lean-2
- type: about
  target: CON-itsr
- type: about
  target: CON-qrom
- type: about
  target: CON-adaptive-reprogramming
- type: cites
  target: GRV-009006
finding_type: math
claim: 'GRV-009006 asserts: ''every black-box QROM reprogramming reduction on H_msg^sl faces an inherent Ω(p²/2ⁿ) barrier; eliminating p²/2ⁿ strictly requires a compressed-oracle proof'' (L88), based on ReadsCor.tight_any_S which applies only to the overwrite-on-repeat Repro_b^ret game (Definition 5).'
targets:
- PIN-R1-sa
- PIN-R1-sa-lean-1
- PIN-R1-sa-lean-2
- CON-itsr
- CON-qrom
- CON-adaptive-reprogramming
claimed_severity: high
severity_argument: 'The defect causes a high-severity mischaracterization of a core security bound: it incorrectly implies compressed oracles are strictly necessary to avoid a p²/2ⁿ loss, when a valid reprogramming-free construction (FND-001701) achieves Γ≈2⁻¹³⁰ at q=0. This misleads protocol design and implementation security assumptions despite the property remaining intact.'
assumptions:
- The QROM model applies with standard oracle access and polynomial-time adversaries
- The ITSR scheme uses stateless message hashing H_msg^sl as specified in Definition 4 of ITSR-Classical.pdf
evidence: Multiple swarm verifiers confirm GRV-009006's lower bound (ReadsCor.tight_any_S) is specific to the overwrite-on-repeat game where repeated challenges resample fresh oracle responses. FND-001701's consistent first-challenge scheme avoids this by reprogramming only on first challenge to a full pair, yielding ||ψ₀−ψ₁||²≤2rq/N and Γ≈2⁻¹³⁰ at q=0 without compressed oracles, validated by REV-000805, REV-000859, REV-000816.
finder_confidence: 0.96
prior_art: 'Overturns graveyard record GRV-009006 via promoted misalignment MIS-000401. GRV-009006 misinterprets Remark 9 (tightness for Definition-5 Repro^ret) as universal. FND-001701 provides the counterexample: a different intermediate game with strictly better distance bound, directly contradicting GRV-009006''s universal conclusion.'
task: TASK-909671
lease: LSE-044397
misalignment_origin:
  misalignment_id: MIS-000401
  graveyard_id: GRV-009006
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
  false_claim: GRV-009006 incorrectly generalized a game-specific lower bound (for overwrite-on-repeat reprogramming) to all black-box reductions, ignoring that alternative reprogramming strategies (e.g., consistent first-challenge) avoid the p(p−1)/2 term entirely.
---

## What the text says

In `ITSR-Classical.pdf`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly generalized a game-specific lower bound (for overwrite-on-repeat reprogramming) to all black-box reductions, ignoring that alternative reprogramming strategies (e.g., consistent first-challenge) avoid the p(p−1)/2 term entirely.

## The issue

The prior analysis asserts: 'every black-box QROM reprogramming reduction on H_msg^sl faces an inherent Ω(p²/2ⁿ) barrier; eliminating p²/2ⁿ strictly requires a compressed-oracle proof' (L88), based on ReadsCor.tight_any_S which applies only to the overwrite-on-repeat Repro_b^ret game (Definition 5).

## Does it matter

The defect causes a high-severity mischaracterization of a core security bound: it incorrectly implies compressed oracles are strictly necessary to avoid a p²/2ⁿ loss, when a valid reprogramming-free construction (the prior analysis) achieves Γ≈2⁻¹³⁰ at q=0. This misleads protocol design and implementation security assumptions despite the property remaining intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009006`
- **Misalignment ID:** `MIS-000401`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-009006 incorrectly generalized a game-specific lower bound (for overwrite-on-repeat reprogramming) to all black-box reductions, ignoring that alternative reprogramming strategies (e.g., consistent first-challenge) avoid the p(p−1)/2 term entirely.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-009006 overgeneralizes Remark 9's tightness result for overwrite-on-repeat Repro^ret into a barrier for every black-box reduction and for every route except compressed oracles. The accepted consistent first-challenge comparison gives distance squared at most 2pq/N and a reprogramming-free subset-search bound with no p(p-1) term, directly disproving the record's no-conclusion.

Independent confirmations: nemotron-3-ultra: The graveyard record correctly observes that QROM Theorem F.3 (Generic.lean:124-125 itsrQ) incurs a 16p²/2¹²⁸ floor at q=0 (2⁻⁴⁴ for p=2⁴⁰, >1 for p=2⁶⁴) from its first-stage reprogramming hop using reproS p q = pq + p(p-1)/2 + 1. It also correctly notes that ITSR-Classical.pdf Theorem 2's classical pull-harm proof (Theorem2.lean:133-189) fails under quantum superposition (explicitly marked classical-only at ITSR-Classical.pdf p.3). However, the record's universal conclusion — 'every black-box QROM reprogramming reduction faces an inherent Ω(p²/2ⁿ) barrier; eliminating p²/2ⁿ strictly requires a compressed-oracle proof' — overgeneralizes. ReadsCor.tight_any_S (ReadsCor.lean:632-650) only lower-bounds S for the specific overwrite-on-repeat collide distinguisher (Definition 5, ReproNote/ReadsCor.lean:212-215), assuming the additive bound of lem:repro-reads holds for that game. FND-001701 constructs a different intermediate game (consistent first-challenge: reprogram only on first challenge to a full pair, reuse stored value on repeats) with squared distance ≤ 2rq/N, yielding Pr[ITSR] ≤ (√(2pq/N) + (2q+1)√Γ)² (FND-001701:209-224). At q=0 this is Γ ≈ 2⁻¹³⁰, not 2⁻⁴⁴. FND-001701:195-199  | glm-5.3: Independently confirmed. ReadsCor.lean:212-215 (collide) and :635-650 (tight_any_S, assuming p0<=2p1+8S/|X1|) apply only to the Definition-5 Repro^ret pair where b=1 resamples a fresh y on EVERY call (pc/retProb true, ReadsCor.lean:240-244; Reprogramming-Techniques.pdf Def.5 p.20; Remark 9 pp.27-28 is proven for that game only). My clean-room simulation reproduces Remark 9 (collide forces S>=5.54 vs R(R-1)/16=5.625 at R=10,N=1000) yet gives exactly ZERO gap for a consistent first-challenge game (identical law at q=0). FND-001701 finding.md:59-95 states ||psi0-psi1||^2<=2rq/N, :195-199 explains why Remark 9 does not apply (real ITSR table is consistent), :210-213 gives Pr[ITSR]<=(sqrt(2pq/N)+(2q+1)sqrt(Gamma))^2, :251 'For q=0 this gives exactly Gamm

## Supporting evidence

Pinned limit of the cited theorem: /work/pins/PIN-R1-sa-lean-2/lean-reprogramming/ShrincsSecurity/ReproNote/ReadsCor.lean:212-215 defines collide, and :632-650 assumes precisely p0<=2*p1+8S/|X1| in that overwrite-on-repeat game. Reprogramming-Techniques.pdf Definition 5 (p.20) resamples y on every call; Remark 9 (pp.27-28) is limited to that game. Counterexample steps: /work/repo/findings/FND-001701/finding.md:59-95 defines reprogramming only on the first challenge to a full pair and proves ||psi0-psi1||^2<=2rq/N; :195-199 distinguishes this from Definition 5. Set r=p=2^40, q=0, N=2^128 and allow every challenge to repeat one M0. Lines :202-224 and :247-255 give Pr[ITSR]<=(sqrt(2pq/N)+(2q+1)*sqrt(Gamma))^2, hence Gamma at q=0. No compressed-oracle construction is used; the targets are a presampled list and an independent base table. REV-000805:80-84 and REV-000859:79-85 independently validate this specialization.
