---
id: FND-065192
type: finding
title: STCRP SQUERY public game aborts on valid queries via bounded counter exhaustion
summary: 'The STCRP_game SQUERY oracle aborts via #assert false when its bounded counter search exhausts, even for queries that pass all caller protocol checks. This contradicts the graveyard record''s universal claim that public games abort only on invalid calls.'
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
  path: proof/audit/guards.v
  blob: d1cd70ec774e94acb6dda5dfe27b1408d6df20bb
  lines: 29-95
  symbol: pinned_guard_repeat, AdvOf pins, and Pr_code fail checks
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/audit/guards.v#L29-L95
- pin: PIN-R4-libshrincs-full
  path: proof/games.v
  blob: d2114609fc00094a2eab11cf29e8e3a1cfc6be03
  lines: 297-345
  symbol: 'SMUD_game #assert guards and total samplers'
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/games.v#L297-L345
- pin: PIN-R4-libshrincs-full
  path: proof/audit/probe.v
  blob: 786f02b2b87811ecc4b4dfe6ead425c557d42ccf
  lines: 1-27
  symbol: Gate 4 Print Assumptions checks
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/audit/probe.v#L1-L27
links:
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: COD-libshrincs-full-audit-guards
- type: about
  target: COD-libshrincs-proof-audit
- type: cites
  target: GRV-027776
finding_type: discrepancy
claim: 'In proof/games.v lines 382-412, the STCRP_game SQUERY oracle can execute #assert false at line 410 when its bounded counter search (lines 399-401) returns an empty list, which occurs on valid queries that satisfy all protocol guards at lines 385-390.'
targets:
- PIN-R4-libshrincs-full
- COD-libshrincs-full-audit-guards
- COD-libshrincs-proof-audit
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it is an intentional, documented design behavior (exhaustion abort) that does not affect the core security property. The abort is bit-independent, so it does not create a forgery route or bypass.
assumptions:
- The bounded counter search uses a lossless distribution (dBytes) for sampling.
- The query passes all protocol guards (target_class, reveal, tweak list, p limit).
evidence: 'Code inspection of proof/games.v lines 382-412 shows SQUERY checks protocol guards, samples counters, and aborts via #assert false if no counter passes. The same pattern appears in stcrp_rom query_body at lines 1906-1926. proof/README.md lines 19,23 confirm raw grinding intentionally aborts on exhaustion.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-027776 via promoted misalignment MIS-000912. Overturns GRV-027776, which falsely claimed no public game aborts on legitimate queries. No existing FND covers this specific discrepancy.
task: TASK-910632
lease: LSE-054610
misalignment_origin:
  misalignment_id: MIS-000912
  graveyard_id: GRV-027776
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 1171516
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-027776 claimed 'no public game in proof/games.v aborts on legitimate queries' after an incomplete audit that omitted STCRP_game SQUERY. The model was wrong because SQUERY's exhaustion abort occurs on valid queries, as confirmed by code and documentation.
---

## What the text says

In `proof/audit/guards.v` (lines 29-95), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'no public game in proof/games.v aborts on legitimate queries' after an incomplete audit that omitted STCRP_game SQUERY. The model was wrong because SQUERY's exhaustion abort occurs on valid.

## The issue

In proof/games.v lines 382-412, the STCRP_game SQUERY oracle can execute #assert false at line 410 when its bounded counter search (lines 399-401) returns an empty list, which occurs on valid queries that satisfy all protocol guards at lines 385-390.

## Does it matter

This is a low-severity discrepancy because it is an intentional, documented design behavior (exhaustion abort) that does not affect the core security property. The abort is bit-independent, so it does not create a forgery route or bypass.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-027776`
- **Misalignment ID:** `MIS-000912`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** GRV-027776 claimed 'no public game in proof/games.v aborts on legitimate queries' after an incomplete audit that omitted STCRP_game SQUERY. The model was wrong because SQUERY's exhaustion abort occurs on valid queries, as confirmed by code and documentation.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null-result conclusion rests on a false exhaustive audit. Raw STCRP SQUERY has a valid-call, bit-independent abort when its bounded encoding search is exhausted; this is not a caller protocol violation. The record should acknowledge that concrete instance (and the existing analysis of it) instead of asserting that public games only abort on invalid calls. This need not be a security defect, but it changes the answer to TASK-038572.

Independent confirmations: nemotron-3-ultra: First reviewer's verdict 'misalignment' is correct. The graveyard record claims 'no public game mistakenly aborts on legitimate queries' (L66, L86-87), but STCRP_game SQUERY (proof/games.v:382-412) is a top-level public game that aborts via #assert false at L410 when its bounded counter search (L399-401) exhausts on a VALID query (all protocol checks at L385-390 pass). The stcrp_rom query_body (L1906-1926) repeats this at L1923. proof/README.md:19,23 explicitly confirms 'Budget exhaustion aborts before the game bit is tested' and 'aborting on exhaustion'. The SQUERY oracle is bit-independent (b only used in SCHECK at L426+), so both G true and G false lose identical mass via fail on valid calls, yielding AdvOf=0%R per guard_adv_eq (proof/internal/ssprove/lib/guard/common.v:56-69). The record's exhaustive audit missed STCRP_game entirely (only lists STCRP_option at L601-662), making its universal claim false. | kimi-k3.1-pro: At 8d3798fe, GRV-027776's universal ‘only protocol violations’ conclusion is false. In proof/games.v:384-390, an initial SQUERY with target_class := fun _ => true, reveal=false, tws=[], and p=1 passes every caller guard. The proposed enc=(t,m), prp=false, cap=1 makes the filter at proof/games.v:399-402 empty for every sampled pp; proof/schemes.v:102-116,130-135 defines th_dPP=dBytes 16 and proves it lossless. proof/games.v:408-410 then executes #assert false, whose continuation has null mass (proof/internal/ssprove/rom/grind_transport.v:19-24). SQUERY never reads b (proof/games.v:382-412), so both branches lose identical mass; guard_adv_oracle_eq covers exactly this zero-advantage case at proof/internal/ssprove/lib/guard/common.v:82-92. The ROM repeat is at proof/games.v:1906-1924. Crucially, proof/README.md:19,23 and proof/schemes.v:159-162 explicitly describe raw-grinding exhaustion aborts, including the concrete one-target instance; exhaustion is not a calle

## Supporting evidence

PIN-R4-libshrincs-full (8d3798fe), proof/games.v:382-412 (STCRP_game SQUERY, especially 399-410) and proof/games.v:1906-1926 (stcrp_rom query_body, especially 1915-1924). Counterexample: T=shrincs_thf (proof/schemes.v:130-135), target_class=fun _ => true, Mb=th_M shrincs_thf, enc=fun t m _ => (t,m), prp=fun _ => false, cap=1, p=1; first SQUERY (t,m) on the initial heap passes lines 385-390, pp sampling uses lossless dBytes, found=[] at 399-402, and #assert false fires at 410. proof/README.md:19,23 confirms raw grinding intentionally aborts on exhaustion.
