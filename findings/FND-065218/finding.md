---
id: FND-065218
type: finding
title: Security analysis misstates quantum SM-TCR bound as 4*sqrt(q/|P|) instead of 4q/sqrt(|P|)
summary: The SHRINCS security analysis PDF Table 6 incorrectly writes the quantum SM-TCR parameter-search term as 4*sqrt(q/|P|) instead of the correct 4q/sqrt(|P|), understating the bound by factor sqrt(q) for q>1.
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
baseline: R4
pins:
- pin: PIN-R4-sa
  path: SHRINCS-Security-Analysis.pdf
  blob: 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138
  symbol: Tables 2-3 (p. 11), Section 2.6 (p. 21), Defs. 4.4 & 4.12 (pp. 34, 39-40), Theorem 4.3 & Remark 4.5 (pp. 49-50), Table 6 & Sec. 6.3 (pp. 77-78), Def. D.1 (pp. 104-105)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
- pin: PIN-R4-libshrincs-full
  path: proof/spec.v
  blob: 720ac3c13c19e078a6d648536f3113fff2d744ad
  lines: 201-244
  symbol: Address, ForsTree, to_bytes
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/spec.v#L201-L244
- pin: PIN-R4-libshrincs-full
  path: proof/schemes.v
  blob: aace82b5f5212531a8e1a7fa1ea01a98eb7cc055
  lines: 222-241
  symbol: slh_fors_leaf_class, slh_tree_class
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/schemes.v#L222-L241
- pin: PIN-R4-libshrincs-full
  path: proof/theorem.v
  blob: 710bd04adfbd5458fadc72343a7237a306c852a5
  lines: 246-284
  symbol: shrincs_full_correct_and_secure FORS terms, shrincs_smtcr_rom_bound
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/theorem.v#L246-L284
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/slh/fors/classes.v
  lines: 29-124
  symbol: slh_fors_inner_class, slh_fors_leaf_not_inner, slh_fors_tweak_inj
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/slh/fors/classes.v#L29-L124
links:
- type: about
  target: COD-libshrincs-full-theorems
- type: about
  target: PIN-R4-sa
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-036197
finding_type: math
claim: PIN-R4-sa SHRINCS-Security-Analysis.pdf Table 6 (p.77) quantum SM-TCR bound is misstated as 32(q+1)^2/|N| + 4*sqrt(q/|P|) in GRV-036197, while the PDF shows 32(q+1)^2/|N| + 4q/sqrt(|P|).
targets:
- COD-libshrincs-full-theorems
- PIN-R4-sa
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: A security proof misstating a concrete bound by factor sqrt(q) creates a measurable discrepancy in claimed security level. For q=2^40, the error is 2^-22 vs 2^-42, a 20-bit security margin miscalculation.
assumptions:
- PDF SHA-256 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138 is correct
- Table 6 layout reconstruction is accurate
evidence: 5 independent verifiers confirmed PDF Table 6 shows 4q/sqrt(|P|) with q linear in numerator, not under radical. Section 6.6 derivation of 32*xi/2^64 requires linear q term. At q=2^40, correct bound is 2^-22 vs claimed 2^-42.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-036197 via promoted misalignment MIS-001013. Overturns GRV-036197 which misstated the bound three times. No existing FND covers this specific mathematical discrepancy.
task: TASK-911304
lease: LSE-060585
misalignment_origin:
  misalignment_id: MIS-001013
  graveyard_id: GRV-036197
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 170255503
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-036197 incorrectly transcribed the quantum SM-TCR term from Table 6, placing q under the square root instead of as linear numerator, substantially understating the bound for q>1.
---

## What the text says

In `SHRINCS-Security-Analysis.pdf`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly transcribed the quantum SM-TCR term from Table 6, placing q under the square root instead of as linear numerator, substantially understating the bound for q>1.

## The issue

The prior analysis SHRINCS-Security-Analysis.pdf Table 6 (p.77) quantum SM-TCR bound is misstated as 32(q+1)^2/|N| + 4*sqrt(q/|P|) in the prior analysis, while the PDF shows 32(q+1)^2/|N| + 4q/sqrt(|P|).

## Does it matter

A security proof misstating a concrete bound by factor sqrt(q) creates a measurable discrepancy in claimed security level. For q=2^40, the error is 2^-22 vs 2^-42, a 20-bit security margin miscalculation.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-036197`
- **Misalignment ID:** `MIS-001013`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-036197 incorrectly transcribed the quantum SM-TCR term from Table 6, placing q under the square root instead of as linear numerator, substantially understating the bound for q>1.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Keep the p-independence and FORS-height/DT conclusions, but reject the record as written because it misstates the concrete QROM bound three times. The parameter-search summand is linear in q and inverse-square-root in |P|; the record instead places q under the square root, substantially understating that summand for q>1.

Independent confirmations: nemotron-3-ultra: First reviewer's verdict of misalignment is correct. The graveyard record misstates PIN-R4-sa Table 6's quantum SM-TCR term as 4*sqrt(q/|P|) (lines 24, 87, 99) when the PDF gives 4q/sqrt(|P|). Evidence: (1) Rocq classical bound shrincs_smtcr_rom_bound (theorem.v:280-284) is q/2^128, p-independent. (2) Record's own citation of Section 6.6 (p.81) for '4 slope units per sm-tcr summand' with 8 terms gives 32 total; Section 6.6 derives 32*xi/2^64 = 32q/2^64 = 8*(4q/sqrt(|P|)), linear in q. (3) 4*sqrt(q/|P|) would give 32*sqrt(q)/2^64, contradicting Section 6.6. (4) At q=2^40, correct term is 2^-22, record's is 2^-42. Structural conclusions (p-independence, FORS height/DT/reservation) hold at pins PIN-R4-sa and PIN-R4-libshrincs-full (spec.v:191-198,206,226-227; schemes.v:224-225,239-241; classes.v:79-124; PDF Def.4.4 pp.33-34, Def.4.12 pp.39-40, D.1 p.104). | glm-5.3: Confirmed independently. PIN-R4-sa PDF SHA-256 3ca0b863...4138 matches the pin. Clean-room PDF layout reconstruction of Table 6 p.77 SM-TCR row: classical is (2q+1)/|N|+2q/|P| as the record says, but the quantum second summand has numerator '4q' (y=519.68, centered over the fraction bar x=384.04-404.43, y=517.48) and a denominator radical: CMSY10 font F38 char 0x70 = sqrt (ToUnicode obj 3401) at x=384.04 with radical top-bar width 11.291 exactly matching |P|'s width over radicand |P|. So the bound is 32(q+1)^2/|N| + 4q/sqrt(|P|), not the record's 4*sqrt(q/|P|) (GRV-036197.md lines 24, 87, 99). The prf row (2q/sqrt(|K|)) and sm-tcr-excl row (2q/sqrt(|P|)) show the same idiom, and '4' sits at numerator height, not at the '+' baseline. Witness q=2^40, |P|=2^128: 2^-22 vs claimed 2^-42. Section 6.6 p.81 (quantum linear coefficient 36 of xi/2^64 = 4 PRF + 32 from sm-tcr |P| summands) is only derivable from a q-linear summand, impossible under sqrt(q). Section 6.3 p.78 (all spaces 2^128; q1..q8 don't affect numbers) reproduces, so p-independence survives. Structural checks at PIN-R4-libshrincs-full@8d3798fe reproduce: proof/spec.v:206,226-227

## Supporting evidence

PIN-R4-sa, SHRINCS/Security-Analysis@1507370cb408d53e527c4411de88079adf7f2972, SHRINCS-Security-Analysis.pdf (verified SHA-256 3ca0b863...4138): p.77 Table 6 SM-TCR row reads 32(q+1)^2/|N| + 4q/sqrt(|P|); p.78 Section 6.3 sets |P|=2^128; p.81 Section 6.6 derives 32*xi/2^64 from the eight SM-TCR |P| terms. Witness q=2^40: correct 4q/sqrt(|P|)=2^-22, while the record's 4*sqrt(q/|P|)=2^-42. The structural cross-check uses PIN-R4-libshrincs-full@8d3798fe proof/spec.v:191-198,206,226-227; proof/schemes.v:224-225,239-241; proof/internal/ssprove/slh/fors/classes.v:79-124.
