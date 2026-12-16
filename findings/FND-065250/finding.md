---
id: FND-065250
type: finding
title: Prior graveyard analysis miscalculates secp256k1 GLV Pollard's rho speedup as 2^125.8 vs correct 2^127.03
summary: The graveyard record incorrectly states sqrt(pi*n/12) ≈ 2^125.8 (~2.2 bits below 2^128). The correct value is ~2^127.03, a ~1.29-bit reduction. The record's quantitative conclusion is false.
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
links:
- type: about
  target: SPC-rationale
- type: cites
  target: GRV-020976
finding_type: math
claim: GRV-020976's claim that sqrt(pi*n/12) ≈ 2^125.8 and represents a 2.2-bit reduction from 2^128 is mathematically incorrect. The correct value is ~2^127.03, a ~1.29-bit reduction.
targets:
- SPC-rationale
claimed_severity: low
severity_argument: This is a low-severity math error in a graveyard record's quantitative analysis. It misstates a security margin by ~0.9 bits but does not affect the protocol's core security properties or the spec's qualitative claims.
assumptions:
- The secp256k1 group order n is as given in the BIP.
- The Pollard's rho algorithm with an order-6 automorphism group has complexity sqrt(pi*n/12).
evidence: Independent verifiers computed log2(sqrt(pi*n/12)) = 127.033266814, not 125.8, using the pinned secp256k1 order. The reduction from sqrt(pi*n/2) is log2(sqrt(6)) ≈ 1.292 bits, not 2.2 bits.
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-020976 via promoted misalignment MIS-000786. Overturns GRV-020976. No existing FND covers this specific arithmetic error.
task: TASK-910404
lease: LSE-050740
misalignment_origin:
  misalignment_id: MIS-000786
  graveyard_id: GRV-020976
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 854860
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model (GRV-020976) falsely claimed sqrt(pi*n/12) ≈ 2^125.8 (~2.2 bits below 2^128). It was wrong due to an arithmetic miscalculation; the correct value is ~2^127.03 (~1.29 bits below 2^128).
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed sqrt(pi*n/12) ≈ 2^125.8 (~2.2 bits below 2^128). It was wrong due to an arithmetic miscalculation; the correct value is ~2^127.03 (~1.29 bits below 2^128).

## The issue

The prior analysis's claim that sqrt(pi*n/12) ≈ 2^125.8 and represents a 2.2-bit reduction from 2^128 is mathematically incorrect. The correct value is ~2^127.03, a ~1.29-bit reduction.

## Does it matter

This is a low-severity math error in a graveyard record's quantitative analysis. It misstates a security margin by ~0.9 bits but does not affect the protocol's core security properties or the spec's qualitative claims.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020976`
- **Misalignment ID:** `MIS-000786`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model (GRV-020976) falsely claimed sqrt(pi*n/12) ≈ 2^125.8 (~2.2 bits below 2^128). It was wrong due to an arithmetic miscalculation; the correct value is ~2^127.03 (~1.29 bits below 2^128).
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the graveyard record's numerical conclusion. In its stated negation+GLV order-six model, the estimate is approximately 2^127.033 group operations, 1.292 bits below the corresponding unaccelerated sqrt(pi*n/2) estimate (and 0.967 bits below the BIP's coarse 2^128 proxy), not 2^125.8 or 2.2 bits below 2^128. This correction need not change the separate observation that the BIP's approximate statement does not alter SHRINCS's own bounds.

Independent confirmations: nemotron-3-ultra: Independently verified the arithmetic. secp256k1 order n = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141. log2(sqrt(pi*n/12)) = 127.033266814 (PIN-R1-bip SHRINCS.md footnote [^bip340-security] at lines 3436-3437 cites ~2^128 as rough comparison). GRV-020976 lines 6, 23, 44 claim sqrt(pi*n/12) ≈ 2^125.8 and a 2.2-bit reduction; actual reduction from sqrt(pi*n/2) is log2(sqrt(6)) = 1.292 bits. The GRV's quantitative answer is wrong even though its qualitative caveat (footnote is a rough benchmark, doesn't affect SHRINCS bounds) holds. | glm-5.3: Independently reproduced the misalignment. GRV-020976 lines 6, 23 and 44 claim secp256k1's order-6 negation+GLV automorphism group reduces Pollard's rho to sqrt(pi*n/12) ~= 2^125.8 group ops, ~2.2 bits below 2^128. Computing with n = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141 (log2 n = 256): log2(sqrt(pi*n/12)) = 127.033266814, not 125.8; log2(sqrt(pi*n/2)) = 128.325748065; the order-6 speedup is log2(sqrt(6)) = 1.292481250 bits, not 2.2; the asserted 2^125.8 is 0.425x the value of the record's own formula. No standard convention yields 2^125.8 (order-6 automorphism speedup is sqrt(6) ~= 2.45, i.e. ~0.97 bits below 2^128). Spec citations check out at PIN-R1-bip: SHRINCS.md:267 references the footnote for 'approximately 128-bit classical security level', and SHRINCS.md:3436-3437 is the footnote stating ~2^128 group operations from the ~2^256 group order; these are the only such claims in the spec. The defect is real, in scope (the record's own model, in summary/where_it_broke/body), and changes the record's conclusion: the null result's quantitative answer to ASK-002870 is false and would propagate a wrong verified figure. The qualitative part (footnote is a

## Supporting evidence

PIN-R1-bip SHRINCS.md:265-269 and 3436-3437. Reproduce with secp256k1 n = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141: log2(sqrt(pi*n/12)) = 127.033266814; log2(sqrt(pi*n/2)) = 128.325748065; their difference = 1.292481250. These computations directly contradict GRV-020976 lines 6, 23 and 44, which assign sqrt(pi*n/12) to 2^125.8 and claim a 2.2-bit reduction. No upstream code needs execution.
