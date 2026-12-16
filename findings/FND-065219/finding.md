---
id: FND-065219
type: finding
title: UD hybrid generators store ud_root, not slh_model_root, contradicting universal claim
summary: The liar model claimed every generator stores slh_model_root, but UD hybrid generators for s>0 store ud_root, which differs due to override-augmented tables. This is a discrepancy in the formal model.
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
  path: proof/README.md
  blob: f41c533359aefb4d3be8c263e4f74f9303c15daf
  lines: 29-29
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/README.md#L29
links:
- type: about
  target: COD-libshrincs-full-slh-hypertree
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-036350
finding_type: math
claim: The formal claim 'every GEN that can produce a stored state sets pk.2 to slh_model_root pp keys' is false for UD hybrid generators with index s>0, which store pk.2 = ud_root s (ud_lookup keys) keys pp.
targets:
- COD-libshrincs-full-slh-hypertree
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: This is a medium-severity discrepancy because it is a measurable deviation in the formal model's state representation between hybrids, though the security proof's final reduction (hybrid 0) correctly equates to the real game. It could cause confusion or errors in independent verification.
assumptions:
- The SSProve model's definitions are correct as pinned.
- The UD hybrid schedule and override tables are as defined in ud/*.v.
evidence: Code from ud/games.v, ud/model.v, ud/reduction.v, and ud/final.v shows UD hybrid generators store ud_root, which consults override tables for s>0. Equality with slh_model_root is proved only at s=0 (ud/model.v:187-189).
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-036350 via promoted misalignment MIS-001014. Overturns GRV-036350. GRV-027386 notes equality is proved only at hybrid 0.
task: TASK-911309
lease: LSE-060672
misalignment_origin:
  misalignment_id: MIS-001014
  graveyard_id: GRV-036350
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
  false_claim: GRV-036350 falsely claimed a universal property for all generators, ignoring that UD hybrid generators (s>0) store a different root (ud_root) due to override-augmented tables.
---

## What the text says

In `proof/README.md` (lines 29-29), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed a universal property for all generators, ignoring that UD hybrid generators (s>0) store a different root (ud_root) due to override-augmented tables.

## The issue

The formal claim 'every GEN that can produce a stored state sets pk.2 to slh_model_root pp keys' is false for UD hybrid generators with index s>0, which store pk.2 = ud_root s (ud_lookup keys) keys pp.

## Does it matter

This is a medium-severity discrepancy because it is a measurable deviation in the formal model's state representation between hybrids, though the security proof's final reduction (hybrid 0) correctly equates to the real game. It could cause confusion or errors in independent verification.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-036350`
- **Misalignment ID:** `MIS-001014`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-036350 falsely claimed a universal property for all generators, ignoring that UD hybrid generators (s>0) store a different root (ud_root) due to override-augmented tables.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record overgeneralized from the real game and TCR hop to every generator. UD hybrid generators compute the root over override-augmented tables, and only hybrid 0 is proved equal to slh_model_root. The correct answer must distinguish those hybrid states from the real/hop states; the record's universal keygen claim is false.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'every GEN that can produce a stored state sets pk.2 to slh_model_root pp keys' (universal claim). I independently confirmed the first reviewer's finding that this is false for UD hybrid generators. Evidence: slh/games.v:120-129 (slh_gen_body stores slh_model_root); slh/sampling/hop.v:72-82 (slh_tcr_gen stores slh_model_root); slh/sampling/hop.v:122-133 (slh_hop_rel requires st.2.2 = slh_model_root); slh/sampling/hop.v:279-285 (CHECK passes hroot to hop_wit_ok). BUT ud/games.v:63-72 (slh_ud_gen_body s stores ud_root s (ud_lookup keys) keys pp); ud/model.v:106-107,187-189 (ud_root defined, ud_root_empty proves equality ONLY at s=0); ud/reduction.v:39-49 (slh_ud_red_gen stores ud_root s.+1); ud/final.v:61,204-228 (ud_fpos=15, world P uses ud_root 15); ud/perfect_real.v:87-93 (ladder uses hybrids 0..15). The shrincs_slh_forgery_case_ok at hypertree/forgery.v:133-141 requires pk.2 = slh_model_root. The record's universal 'every GEN'/'no case left open' claim is false because UD hybrids (s>0) store ud_root ≠ slh_model_root. The first reviewer's 'misalignment' verdict is correct. | kimi-k3.1-pro: At 8d3798fe60f03e12ad71669e55e1e993d7737029 (paths under proof/internal/ssprove/slh/), the real path reproduces: games.v:120-129 and sampling/hop.v:72-82 store slh_model_root; sampling/hop.v:122-132 preserves it and sampling/hop.v:279-285 supplies hroot. The task expressly covers all real and UD hybrid keys. ud/games.v:63-72 instead samples tag-7 entries and stores ud_root s; ud/model.v:52-62 makes positive digits at s>0 consult those overrides, while ud/model.v:187-189 proves equality with slh_model_root only at s=0. ud/reduction.v:39-49 stores ud_root s.+1, and ud/final.v:61,204-228 stores ud_root 15. ud/base.v:73-87 equates only hybrid-zero GEN with real GEN. A bounded clean-room min(s,d) check confirmed override-free branching for every digit at s=0 and override consultation for positive digits at s=1. Direct forgery_case_ok callers take hroot and none is in UD, so this is

## Supporting evidence

At 8d3798fe: ud/games.v:63-72 stores (pp, ud_root s (ud_lookup keys) keys pp); ud/model.v:52-62,106-107 shows ud_root reads tag-7 overrides, while slh/games.v:93-94 computes slh_model_root from the ordinary XMSS tree and ud/model.v:187-189 proves equality only at s=0. Also ud/reduction.v:39-49 and ud/final.v:204-228 store ud_root (s+1) and ud_root 15; ud/perfect_real.v:87-106 uses hybrids 0..15. Concrete case: instantiate slh_ud_gen_body at s=1 with a table containing tag-7 override entries; the stored pk.2 is ud_root 1 ... by construction, not slh_model_root pp keys. GRV-027386 already notes that equality is proved only at hybrid 0.
