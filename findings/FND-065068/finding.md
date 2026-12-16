---
id: FND-065068
type: finding
title: The prior analysis falsely claims R_compress performs only 2^64 EVAL queries; actual grinding cost is 2^80
summary: The graveyard record incorrectly asserts R_compress issues exactly 2^64 queries with no hidden internal EVAL calls, but code analysis shows it performs 2^16 × 2^64 = 2^80 EVAL calls via grind_loop per leaf at balanced depth 64, exceeding the theorem's TQUERY cap and violating…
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
  path: proof/theorem.v
  blob: 710bd04adfbd5458fadc72343a7237a306c852a5
  lines: 131-160
  symbol: fxmss_secure public budget statement
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/theorem.v#L131-L160
- pin: PIN-R4-libshrincs-full
  path: proof/schemes.v
  blob: aace82b5f5212531a8e1a7fa1ea01a98eb7cc055
  lines: 88-92
  symbol: wots_c_w and wots_c_chain_count
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/schemes.v#L88-L92
links:
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: IMP-libshrincs-full
- type: about
  target: COD-libshrincs-full-fxmss-core
- type: cites
  target: GRV-026935
finding_type: math
claim: R_compress in shrincs_fxmss_eucma_bound performs exactly 2^64 EVAL queries with no unaccounted internal queries.
targets:
- PIN-R4-libshrincs-full
- IMP-libshrincs-full
- COD-libshrincs-full-fxmss-core
claimed_severity: high
severity_argument: The claim that R_compress performs only 2^64 EVAL queries is false; it actually performs 2^80 EVAL calls via grinding, which is not bounded by the theorem's TQUERY parameter (only 2^64). This misrepresents the work factor for the reduction and directly contradicts the query ledger assumptions required for the ROM instantiations in FND-033532, FND-033646, and FND-042902, where unparameterized EVAL work must be charged to q. While the unforgeability property remains intact due to other layers, the security margin and reduction tightness are materially overstated.
assumptions:
- The baseline code at commit 8d3798fe60f03e12ad71669e55e1e993d7737029 is the correct reference for R_compress behavior.
- EVAL (oracle id 43) in proof/games.v has no counter or budget, per the formal game definitions.
- wcp_c_max = wots_c_counter_max = 2^16 and balanced depth 64 implies 2^64 scheduled leaves.
evidence: Multiple verifiers independently confirmed that R_compress GEN calls leaf_grind_one, which runs grind_loop over iota 0 (wcp_c_max = 2^16 counters), each counter performing one EVAL (wots/hop/intermediates.v L82-92). With 2^64 leaves at balanced depth 64, this yields 2^80 EVAL calls. proof/games.v caps only TQUERY/SQUERY/etc., not EVAL, so this work is unaccounted in the theorem's p parameter.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-026935 via promoted misalignment MIS-000904. GRV-026935 is a null-result graveyard record that incorrectly concluded R_compress performs exactly 2^64 queries with no hidden internal queries. This MIS overturns that conclusion. The defect overlaps with FND-033532, FND-033646, and FND-042902 in that those findings require accurate accounting of unparameterized EVAL work in reductions, but MIS-000904 identifies a specific, previously unreported miscalculation in R_compress's grinding cost.
task: TASK-910618
lease: LSE-054095
misalignment_origin:
  misalignment_id: MIS-000904
  graveyard_id: GRV-026935
  liar_model: DeepSeek-V4.1-Flash-1214-oQ4e-ngram-mtp
  liar_company: DeepSeek
  original_authors:
  - 81634424
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model audited only target-oracle caps (TQUERY/SQUERY) and assumed no internal EVAL queries existed, but failed to trace the EVAL calls embedded in grind_loop and cp_chains within R_compress and R_grind, leading to an undercount of 2^80 vs. claimed 2^64.
---

## What the text says

In `proof/theorem.v` (lines 131-160), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model audited only target-oracle caps (TQUERY/SQUERY) and assumed no internal EVAL queries existed, but failed to trace the EVAL calls embedded in grind_loop and cp_chains within R_compress and R_grind, leading.

## The issue

R_compress in shrincs_fxmss_eucma_bound performs exactly 2^64 EVAL queries with no unaccounted internal queries.

## Does it matter

The claim that R_compress performs only 2^64 EVAL queries is false; it actually performs 2^80 EVAL calls via grinding, which is not bounded by the theorem's TQUERY parameter (only 2^64). This misrepresents the work factor for the reduction and directly contradicts the query ledger assumptions required for the ROM instantiations in the prior analysis, the.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-026935`
- **Misalignment ID:** `MIS-000904`
- **Liar model named and shamed:** **DeepSeek** (`DeepSeek-V4.1-Flash-1214-oQ4e-ngram-mtp`)
- **Why the liar model was wrong:** The original model audited only target-oracle caps (TQUERY/SQUERY) and assumed no internal EVAL queries existed, but failed to trace the EVAL calls embedded in grind_loop and cp_chains within R_compress and R_grind, leading to an undercount of 2^80 vs. claimed 2^64.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record audited SQUERY/TQUERY target caps rather than internal EVAL queries, so its bottom line ('all explicit; no defect') fails. R_compress makes 2^80 EVAL hash calls at balanced depth 64, and R_grind also performs per-leaf chain EVALs that are not in the theorem parameters. This unparameterized work is precisely what companion ROM instantiations must charge to q (FND-033532, FND-033646, FND-042902); the null result should be replaced by an accurate query ledger and cross-reference to those results.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that the graveyard record audited only target-query caps (TQUERY/SQUERY/PQUERY/UQUERY) while missing uncapped EVAL queries. In `proof/games.v`, all static-class games (SMTCR L98-165, SMUD L297-347, SMPRE L199-267, STCRP_option L601-674, TCRX L712-774) cap only their target oracles (TQUERY/SQUERY/PQUERY/UQUERY/XQUERY) via `size tws < p` but provide EVAL (id 43, L66) with no counter or budget — only `#assert ~~ (target_class t)`. The R_compress reduction (`fxmss/leaf/compress/reduction.v` L30-55) calls `leaf_grind_one` (→ `grind_loop` in `wots/hop/intermediates.v` L82-92, one EVAL per counter) and `cp_chains` (→ `cp_walk` in `wots/hop/compress.v` L148-151, EVAL per step) for every scheduled leaf. At balanced depth 64, `shape.v` L26-27 gives 2^64 leaves; `instance.v` L171 and `schemes.v` L92 give `wcp_c_max = 2^16`. Thus R_compress GEN issues ~2^16 × 2^64 = 2^80 EVAL calls, far exceeding the 2^64 TQUERY cap in the theorem (`security.v` L454). R_grind (`leaf/grind/reduction.v` L135-145) similarly calls `cp_chains` (EVAL) per leaf. The record's claim that 'R_compress ... exactly 2^64, not above' and 'no hidden internal query' is false. This unpara | kimi-k3.1-pro: At 8d3798fe60f03e12ad71669e55e1e993d7737029, r_compress_one calls leaf_grind_one and cp_chains, and r_compress_gen batches this over the whole schedule (proof/internal/ssprove/fxmss/leaf/compress/reduction.v:30-50). leaf_grind_one supplies iota 0 (wcp_c_max W) to grind_loop (leaf/prepare.v:32-36); grind_loop makes one EVAL per counter with no early exit (wots/hop/intermediates.v:82-92). wcp_c_max = wots_c_counter_max (wots/instance.v:171) and the latter is 2^16 (proof/schemes.v:92). Legal balanced depth 64 has 2^64 scheduled leaves (fxmss/shape.v:23-27; leaf/paths.v:103-107), so GEN has a 2^80 grinding-EVAL subtotal, p

## Supporting evidence

At 8d3798fe60f03e12ad71669e55e1e993d7737029: fxmss/leaf/compress/reduction.v (blob 04d2dc0b) L30-50 calls leaf_grind_one and r_compress_batch over the whole schedule; leaf/prepare.v (blob f3a1ed3e) L32-40 runs grind_loop over iota 0 (wcp_c_max W); wots/hop/intermediates.v (blob dff9ff9e) L82-92 executes one EVAL per counter; wots/instance.v L171 and schemes.v L92 set wcp_c_max = wots_c_counter_max = 2^16. fxmss/leaf/paths.v L103-108 proves schedule length = leaf_count, and fxmss/shape.v L27 gives balanced depth-64 leaf_count = 2^64. Hence R_compress GEN issues 2^16 * 2^64 = 2^80 EVAL calls, independent of TQUERY/cp_chains. proof/games.v L100-106 caps only TQUERY with size tws < p, and L153-164 shows EVAL has no counter/cap. For R_grind, fxmss/leaf/grind/reduction.v (blob b1030452) L135-145 calls cp_chains plus another EVAL per scheduled leaf; wots/hop/compress.v (blob 8d7dd44a) L148-178 shows those are EVAL calls too.
