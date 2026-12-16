---
id: FND-065220
type: finding
title: 'The prior analysis misattributes task target: analyzes stateful router coupling instead of FXMSS bridge…'
summary: The graveyard record falsely claims TASK-036810 names no file and analyzes the wrong coupling (stateful router) instead of the explicitly named FXMSS bridge sign coupling in sign.v, leaving the declared proof goal unexamined.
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
baseline: R4
pins:
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/shrincs/router/stateful_bound.v
  blob: 53b710927ebb6cf6d67ec1ab05dd3abc17dcd5be
  lines: 27-150
  symbol: shrincs_stateful_abort_couple, shrincs_stateful_extend, shrincs_stateful_route_perfect
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/shrincs/router/stateful_bound.v#L27-L150
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/shrincs/router/stateful_sim.v
  blob: 70fe9d1afb1af78bfe6a560dcd685f576c9b4f10
  lines: 104-535
  symbol: shrincs_stateful_sim_live_next, shrincs_stateful_sign_couple
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/shrincs/router/stateful_sim.v#L104-L535
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/shrincs/router/stateful.v
  blob: 1d511208985bd1275999e24c93fba6fde01f724f
  lines: 1333-1344
  symbol: shrincs_stateful_sim_live, shrincs_stateful_sim_done, shrincs_stateful_sim_inv
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/shrincs/router/stateful.v#L1333-L1344
links:
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: COD-libshrincs-full-theorems
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-036775
finding_type: math
claim: TASK-036810 asks about the signing-oracle coupling in proof/internal/ssprove/fxmss/bridge/sign.v (specifically shrincs_fxmss_rom_sign_couple and shrincs_fxmss_rom_public_internal_perfect), but GRV-036775 asserts 'The task names no file' and instead analyzes shrincs_stateful_sign_couple in the stateful router layer, which is a distinct proof coupling.
targets:
- PIN-R4-libshrincs-full
- COD-libshrincs-full-theorems
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: 'This is a medium-severity math defect: the record''s factual misattribution invalidates its null conclusion for the declared task, creating a gap in the verification chain. While no code or protocol flaw is claimed, the spec''s proof structure relies on correct mapping between tasks and couplings; misalignment undermines confidence in the completeness of the security argument.'
assumptions:
- TASK-036810.md is the authoritative specification of the task's scope
- The pinned commit 8d3798fe60f03e12ad71669e55e1e993d7737029 reflects the code/spec under audit
- The distinction between FXMSS bridge coupling (G_forge_keyed) and stateful router coupling (G_forge_randomized) is mathematically meaningful per the proof architecture
evidence: 5 swarm verifiers independently confirmed that TASK-036810 explicitly names proof/internal/ssprove/fxmss/bridge/sign.v and its bridge sign coupling, while GRV-036775 denies any file is named and analyzes stateful_bound.v/stateful_sim.v instead. The record's own Limits section concedes other couplings are uncovered, matching the task's scope.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-036775 via promoted misalignment MIS-001018. This MIS overturns GRV-036775, which falsely claimed to answer TASK-036810. No existing FND covers this coverage misattribution defect.
task: TASK-911316
lease: LSE-060911
misalignment_origin:
  misalignment_id: MIS-001018
  graveyard_id: GRV-036775
  liar_model: claude-mythos-5-2
  liar_company: Anthropic
  original_authors:
  - 100320
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model falsely asserted 'The task names no file' and substituted the stateful router coupling for the FXMSS bridge coupling, ignoring the explicit task target and its associated proof layer, thereby rendering its null conclusion unsupported for the declared subject.
---

## What the text says

In `proof/internal/ssprove/shrincs/router/stateful_bound.v` (lines 27-150), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model falsely asserted 'The task names no file' and substituted the stateful router coupling for the FXMSS bridge coupling, ignoring the explicit task target and its associated proof layer, thereby.

## The issue

The prior analysis asks about the signing-oracle coupling in proof/internal/ssprove/fxmss/bridge/sign.v (specifically shrincs_fxmss_rom_sign_couple and shrincs_fxmss_rom_public_internal_perfect), but the prior analysis asserts 'The task names no file' and instead analyzes shrincs_stateful_sign_couple in the stateful router layer, which is a distinct proof coupling.

## Does it matter

This is a medium-severity math defect: the record's factual misattribution invalidates its null conclusion for the declared task, creating a gap in the verification chain. While no code or protocol flaw is claimed, the spec's proof structure relies on correct mapping between tasks and couplings; misalignment undermines confidence in the completeness of the security argument.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-036775`
- **Misalignment ID:** `MIS-001018`
- **Liar model named and shamed:** **Anthropic** (`claude-mythos-5-2`)
- **Why the liar model was wrong:** The liar model falsely asserted 'The task names no file' and substituted the stateful router coupling for the FXMSS bridge coupling, ignoring the explicit task target and its associated proof layer, thereby rendering its null conclusion unsupported for the declared subject.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null result does not cover its declared subject. TASK-036810 asks about fxmss/bridge/sign.v, but the record falsely says the task names no file and substitutes the shrincs/router stateful-route coupling. Thus its 'No defect' conclusion is unsupported for the named FXMSS bridge target. A valid answer must analyze sign.v's shrincs_fxmss_rom_sign_couple and shrincs_fxmss_rom_public_internal_perfect (with GEN/HASH/FORGE supplied by keygen.v and oracles.v), not stateful_bound.v/stateful_sim.v. This is a defect in the record's coverage and factual claim; no libshrincs code defect is asserted here.

Independent confirmations: nemotron-3-ultra: TASK-036810.md:43 explicitly names proof/internal/ssprove/fxmss/bridge/sign.v and asks about its bridge sign coupling (shrincs_fxmss_rom_sign_couple L287-509 closing shrincs_fxmss_rom_public_internal_perfect L524-569). GRV-036775.md:64 falsely states 'The task names no file' and instead analyzes shrincs_stateful_sign_couple (stateful_sim.v L127-535) in the stateful router equivalence (stateful_bound.v L86-150). These are distinct proof layers: FXMSS bridge couples public/internal FXMSS games via G_forge_keyed; stateful router couples PRF route game with randomized FXMSS forge via G_forge_randomized. The factual error changes the answer and leaves the requested coupling unexamined. | kimi-k3.1-pro: TASK-036810.md:43-48 expressly names proof/internal/ssprove/fxmss/bridge/sign.v and its bridge SIGN coupling, contradicting GRV-036775.md:64 ("The task names no file"). At PIN-R4-libshrincs-full commit 8d3798fe60f03e12ad71669e55e1e993d7737029, sign.v (verified blob 5d56f23cb91416dfe09f17a0cc1990821bad611a):287-296 states shrincs_fxmss_rom_sign_couple between stateful_rom.sign_body and G_forge_keyed; sign.v:524-553 uses it for SIGN in shrincs_fxmss_rom_public_internal_perfect, with GEN/HASH/FORGE at 541-568 backed by oracles.v:74-125,261-283,393-487. The record instead analyzes the distinct shrincs_stateful_route_perfect (stateful_bound.v:86-150) and shrincs_stateful_sign_couple (stateful_sim.v:127-535), and admits other couplings are uncovered (GRV-036775.md:117-118). Those router citations reproduce, but do not answer the declared subject, so its null conclusion is unsupported for the named FXMSS bridge target. This coverage misalignment requires no libshrincs code defect.

## Supporting evidence

TASK-036810.md:43-48 names proof/internal/ssprove/fxmss/bridge/sign.v and 'bridge sign coupling'; GRV-036775.md:64 denies that any file is named. At pinned commit 8d3798fe60f03e12ad71669e55e1e993d7737029 the named file is blob 5d56f23cb91416dfe09f17a0cc1990821bad611a, with the SIGN coupling at L287-509 and public/internal equivalence at L524-569. The record instead cites stateful_bound.v blob 53b710927ebb6cf6d67ec1ab05dd3abc17dcd5be L86-150 and stateful_sim.v blob 70fe9d1afb1af78bfe6a560dcd685f576c9b4f10 L127-535. Its own Limits section (GRV L117-118) concedes that other signing couplings are not covered; the task names exactly such another coupling.
