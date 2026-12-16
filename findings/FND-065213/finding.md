---
id: FND-065213
type: finding
title: 'The prior analysis misattributes state reads: omits keys_loc, sd_loc, rt_loc in…'
summary: The graveyard record incorrectly attributes the state reads of shrincs_fxmss_full_forge_body to generic games.v check_body, omitting three required state variables (keys_loc, sd_loc, rt_loc) that are read before verification.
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
  path: proof/games.v
  blob: d2114609fc00094a2eab11cf29e8e3a1cfc6be03
  lines: 896-920
  symbol: check_body, forge_body
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/games.v#L896-L920
links:
- type: about
  target: COD-libshrincs-full-theorems
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-035092
finding_type: vector-gap
claim: 'The task TASK-036642 asks which state variables shrincs_fxmss_full_forge_body retrieves before verification; GRV-035092 answers that it reads only st_loc, done_loc, log_loc, but the actual function reads six locations: st_loc, done_loc, log_loc, keys_loc, sd_loc, rt_loc.'
targets:
- COD-libshrincs-full-theorems
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: The omission changes the set of state variables the forge_body depends on before verdict, which affects the formal security model’s assumption about what the adversary can observe or control. This is a measurable loss of security margin in the proof’s state-access model, as the verifier may incorrectly assume fewer state dependencies than actually exist.
assumptions:
- The task TASK-036642 is correctly interpreted as asking for all state variables read before the verdict logic in shrincs_fxmss_full_forge_body.
- The pinned commit 8d3798fe and blob ebc3b00e correctly represent the source at time of review.
evidence: 'Multiple independent verifiers confirmed that shrincs_fxmss_full_forge_body in proof/internal/ssprove/fxmss/tree/forgery.v (L41-66) performs six state reads before verdict (L51): st_loc, done_loc, log_loc, keys_loc, sd_loc, rt_loc. GRV-035092 instead cites generic check_body/forge_body in proof/games.v (L899-920, L1094-1112), which read only st_loc, done_loc, log_loc, and never mentions the omitted three.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-035092 via promoted misalignment MIS-000998. This misalignment was buried in GRV-035092 as a null result claiming correctness, but the record answers a different function (generic games.v) than the task (shrincs_fxmss_full_forge_body). No prior FND covers this specific misattribution of state reads.
task: TASK-911257
lease: LSE-059883
misalignment_origin:
  misalignment_id: MIS-000998
  graveyard_id: GRV-035092
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed GRV-035092 answered TASK-036642 by citing generic games.v check_body, but the task explicitly targets shrincs_fxmss_full_forge_body, which reads three additional state variables not present in the cited generic implementation.
---

## What the text says

In `proof/games.v` (lines 896-920), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed the prior analysis answered the prior analysis by citing generic games.v check_body, but the task explicitly targets shrincs_fxmss_full_forge_body, which reads three additional state variables not present in.

## The issue

The task the prior analysis asks which state variables shrincs_fxmss_full_forge_body retrieves before verification; the prior analysis answers that it reads only st_loc, done_loc, log_loc, but the actual function reads six locations: st_loc, done_loc, log_loc, keys_loc, sd_loc, rt_loc.

## Does it matter

The omission changes the set of state variables the forge_body depends on before verdict, which affects the formal security model’s assumption about what the adversary can observe or control. This is a measurable loss of security margin in the proof’s state-access model, as the verifier may incorrectly assume fewer state dependencies than actually exist.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-035092`
- **Misalignment ID:** `MIS-000998`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed GRV-035092 answered TASK-036642 by citing generic games.v check_body, but the task explicitly targets shrincs_fxmss_full_forge_body, which reads three additional state variables not present in the cited generic implementation.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

TASK-036642 asks which state variables shrincs_fxmss_full_forge_body retrieves in fxmss/tree/forgery.v. The pinned target retrieves six locations before verification: the state/key pair, done flag, signing log, key table, preassigned digest table, and randomizer table. GRV-035092 substitutes two generic proof/games.v bodies and reports only the first three, so it does not correctly answer the task.

Independent confirmations: nemotron-3-ultra: Confirmed misalignment. The graveyard record cites proof/games.v:899-920 (stateful) and 1094-1112 (full) generic check_body/forge_body, which read only 3 locations: st_loc (key pair), done_loc (flag), log_loc (signing log). However, the task target shrincs_fxmss_full_forge_body in proof/internal/ssprove/fxmss/tree/forgery.v:41-50 reads 6 locations before verification: st_loc (L43), done_loc (L44-46), log_loc (L47), keys_loc (L48), sd_loc (L49), rt_loc (L50). The record omits keys_loc (key table), sd_loc (preassigned digest table), and rt_loc (randomizer table), and cites the wrong file. The first reviewer's evidence at forgery.v:41-50 and games.v:899-920/1094-1112 reproduces exactly. | glm-5.3: Verified at PIN-R4-libshrincs-full (commit 8d3798fe; games.v blob d2114609 matches the pin). TASK-036642 asks which state variables shrincs_fxmss_full_forge_body in proof/internal/ssprove/fxmss/tree/forgery.v retrieves. That function (forgery.v:41-66) reads six locations before its verdict logic at L51: getSome shrincs_fxmss_st_loc (L43), get shrincs_fxmss_done_loc with assert/put (L44-46), get shrincs_fxmss_log_loc (L47), get shrincs_fxmss_keys_loc (L48), get shrincs_fxmss_sd_loc (L49), get shrincs_fxmss_rt_loc (L50); FORGE reaches it at L163-166. GRV-035092 instead describes the generic check_body/forge_body of proof/games.v (stateful_rom L899-920, path_rom L1094-1112), which read only st/done/log; the record never cites forgery.v or the keys/sd/rt reads (grep confirms no mention). Its games.v description is accurate for what it cites, but it answers a different function, so its answer to the task is incomplete and wrong. The first reviewer's citations all reproduce; the misalignment is real, in scope for the R4 libshrincs-full cross-review, and changes the record's conclusion that it answered TASK-036642.

## Supporting evidence

At PIN-R4-libshrincs-full 8d3798fe, proof/internal/ssprove/fxmss/tree/forgery.v:41-50 defines shrincs_fxmss_full_forge_body with this sequence: getSome shrincs_fxmss_st_loc (L43), get shrincs_fxmss_done_loc (L44), assert/put done (L45-46), get shrincs_fxmss_log_loc (L47), get shrincs_fxmss_keys_loc (L48), get shrincs_fxmss_sd_loc (L49), get shrincs_fxmss_rt_loc (L50). FORGE reaches it at L163-166. A call on any candidate exhibits all six reads before the verdict logic at L51. The record's proof/games.v:899-920 and 1094-1112 citations are separate generic implementations and lack this exact six-read sequence.
