---
id: FND-065222
type: finding
title: Declarations.awk fails to reject parenthesized Axiom declarations and control-prefixed internal imports
summary: The audit script declarations.awk incorrectly accepts valid Rocq commands that violate gate 2 (no declared assumptions) and gate 6 (no internal imports), due to regex and prefix-stripping gaps.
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
- pin: PIN-R4-libshrincs-full
  path: proof/theorem.v
  blob: 710bd04adfbd5458fadc72343a7237a306c852a5
  lines: 41-92
  symbol: shrincs_correct_and_secure
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/theorem.v#L41-L92
links:
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: COD-libshrincs-proof-audit
- type: about
  target: COD-libshrincs-full-theorems
- type: cites
  target: GRV-036997
finding_type: impl-bug
claim: 'At commit 8d3798fe, proof/audit/declarations.awk line 83 regex /^(Axioms?|Conjectures?|Parameters?|Hypothesis|Hypotheses) / requires a trailing space, missing parenthesized forms like ''Axiom(hidden : False).''; its prefix loop (lines 63-78) omits ''Instructions'' and ''Profile'', allowing ''Instructions From Shrincs.internal...'' to evade the internal import check.'
targets:
- PIN-R4-libshrincs-full
- COD-libshrincs-proof-audit
- COD-libshrincs-full-theorems
claimed_severity: medium
severity_argument: This is a medium severity defect because it allows proof files to bypass declared audit gates, introducing a spec discrepancy where the script's enforcement does not match the full Rocq grammar it claims to cover, potentially permitting hidden assumptions or imports.
assumptions:
- The pinned Rocq grammar (e90f1ee) is correct for parenthesized declarations and control prefixes.
- The audit gates are intended to reject all forms of declared assumptions and internal imports.
evidence: Static analysis of declarations.awk at 8d3798fe shows line 83 regex missing parenthesized axiom forms, and lines 63-78 not stripping Instructions/Profile prefixes. Independent verifiers confirmed these gaps allow commands to pass gates 2 and 6 unrejected.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-036997 via promoted misalignment MIS-001032. Overturns GRV-036997, which claimed 'No defect'. No existing FND covers this exact script enforcement gap.
task: TASK-911337
lease: LSE-061447
misalignment_origin:
  misalignment_id: MIS-001032
  graveyard_id: GRV-036997
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 55131432
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-036997 falsely claimed declarations.awk correctly enforces gate 2 and gate 6, missing the regex space requirement and incomplete control prefix handling, which are genuine enforcement gaps.
---

## What the text says

In `proof/theorem.v` (lines 41-92), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed declarations.awk correctly enforces gate 2 and gate 6, missing the regex space requirement and incomplete control prefix handling, which are genuine enforcement gaps.

## The issue

At commit 8d3798fe, proof/audit/declarations.awk line 83 regex /^(Axioms?|Conjectures?|Parameters?|Hypothesis|Hypotheses) / requires a trailing space, missing parenthesized forms like 'Axiom(hidden : False).'; its prefix loop (lines 63-78) omits 'Instructions' and 'Profile', allowing 'Instructions From Shrincs.internal...' to evade the internal import check.

## Does it matter

This is a medium severity defect because it allows proof files to bypass declared audit gates, introducing a spec discrepancy where the script's enforcement does not match the full Rocq grammar it claims to cover, potentially permitting hidden assumptions or imports.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-036997`
- **Misalignment ID:** `MIS-001032`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-036997 falsely claimed declarations.awk correctly enforces gate 2 and gate 6, missing the regex space requirement and incomplete control prefix handling, which are genuine enforcement gaps.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record accurately describes the scanner's nested-comment and string handling, but incorrectly concludes that gate 2/gate 6 have no defect. Gate 2 can accept a real, unused kernel assumption written with valid parenthesized Rocq syntax; control prefixes can likewise hide assumptions and Shrincs.internal imports. The defect is incomplete command recognition after lexing, not the comment tokenizer.

Independent confirmations: nemotron-3-ultra: Independently confirmed both defects in declarations.awk at PIN-R4-libshrincs-full (8d3798fe). 1) Line 83 regex /^(Axioms?|Conjectures?|Parameters?|Hypothesis|Hypotheses) / requires a space after keyword; valid Rocq 9.2 parenthesized form 'Axiom(hidden : False).' lacks that space, passes gate 2 unrejected. 2) Prefix loop (lines 63-78) omits 'Instructions ', 'Profile ', and strips 'Program ' only when emit_commands=1. In gate 2/6 modes, 'Instructions From Shrincs.internal...' evades imports_internal_module (lines 41-56 only matches ^From...Require or ^(Require|Import|Export) ), and 'Program Axiom x : T.' evades line 83. Both defects are in scope and change the record's 'No defect' conclusion. | glm-5.3: Confirmed at 8d3798fe. declarations.awk L63-78 strips only #[..., Local, Global, Polymorphic, Monomorphic, Time, Timeout N, Redirect STRING (Program only under emit_commands); L83 requires a literal space: /^(Axioms?|Conjectures?|Parameters?|Hypothesis|Hypotheses) /. My clean-room Python transcription: Axiom(hidden : False)., Parameter(x : nat)., Program/Instructions/Profile Axiom hidden : False. all pass gate 2 (check.sh:109-111), and Instructions/Profile 'From Shrincs.internal.ssprove.lib Require Import prelude.' passes gate 6 (check.sh:169-170; L81-82 unreachable), while controls (spaced Axiom, nested (* *) comments, Timeout prefix, plain internal import) are rejected, so the record's lexer claims hold but its enforcement claims do not. Rocq grammar verified at the fork flake.nix pins here (remix7531/rocq e90f1ee76c7119ab8c7d52dccaa0ef40ede5e6d2): g_vernac.mlg assum_list = LIST1 assum_coe, assum_coe = '(' assumpt ')' (keyword and '(' are separate tokens, no space needed); control_flag includes Instructions and Profile STRING; vernacControl.ml runs both via with_measure and after_last_phase returns the wrapped command's noop, so the axiom/Require persists (unlike Succeed). proof/

## Supporting evidence

At 8d3798fe, proof/audit/declarations.awk:58-84 strips only the enumerated prefixes and tests /^(Axioms?|Conjectures?|Parameters?|Hypothesis|Hypotheses) / at line 83. Put the valid Rocq 9.2 command 'Axiom(hidden : False).' in a compiled non-headline proof file. After whitespace normalization it remains unchanged; no prefix applies, the mandatory space is absent, declaration() returns without reject(), and check.sh:109-111 does not fail. Gate 1 has no proof-gap keyword and gate 4 does not see an unused axiom, matching FND-004121's reproducible case. Independently, 'Instructions From Shrincs.internal.ssprove.lib Require Import prelude.' is not stripped by lines 63-78, imports_internal_module is never reached at lines 81-82, and gate 6 at check.sh:169-170 accepts it. FND-004121 verifies the Rocq grammar and state-preserving Instructions/Profile/Program semantics at the same pinned Rocq version.
