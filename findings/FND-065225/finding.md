---
id: FND-065225
type: finding
title: PRF_game query bound check uses log size, not start index, contradicting graveyard claim
summary: The graveyard record falsely claimed any prf_sks call with i+n>q aborts due to PRF_game's size assert. The actual check uses only current log size, allowing such calls if log is empty, creating a proof-spec discrepancy.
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
- pin: PIN-R4-libshrincs
  path: proof/internal/ssprove/lib/games/prf_derive.v
  blob: 1d6ffa288822382a58dea09c5789a5c67afa3d5f
  lines: 64-101
  symbol: tw_inj, prf_sks
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/internal/ssprove/lib/games/prf_derive.v#L64-L101
- pin: PIN-R4-libshrincs
  path: proof/internal/ssprove/lib/games/prf_derive.v
  blob: 1d6ffa288822382a58dea09c5789a5c67afa3d5f
  lines: 309-316
  symbol: r_prf_sks_some
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/internal/ssprove/lib/games/prf_derive.v#L309-L316
- pin: PIN-R4-libshrincs
  path: proof/games.v
  blob: 2b9eb9eaeddd73d51594115f2a333663c618e7ac
  lines: 474-479
  symbol: PRF_game FQUERY
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/games.v#L474-L479
links:
- type: about
  target: PIN-R4-libshrincs
- type: about
  target: COD-libshrincs-ssprove-reductions
- type: about
  target: CON-libshrincs-proof-architecture
- type: cites
  target: GRV-037814
finding_type: math
claim: The categorical claim in GRV-037814 that any prf_sks call with i+n>q 'fails PRF_game's size assert and aborts' is false for unconstrained calls on a fresh game state, as the FQUERY handler checks only size ms < q against the current log, not i+n <= q.
targets:
- PIN-R4-libshrincs
- COD-libshrincs-ssprove-reductions
- CON-libshrincs-proof-architecture
claimed_severity: medium
severity_argument: 'This is a low-severity math discrepancy: it exposes a mismatch between the informal proof explanation and the formal Coq model, but the actual reduction R_prf respects the bound, so no security property is broken.'
assumptions:
- The PRF_game is initialized with empty query log ms=[::]
- The function prf_sks is called directly without preceding queries
- The parameter q=32 as defined in params.h
evidence: 'At e33b4a62, prf_derive.v:94-101 shows prf_sks issues n FQUERYs without index guard. games.v:477-479 shows FQUERY checks size ms < q and freshness, not i+n. Counterexample: prf_sks 32 1 with q=32 passes because ms=[::] (size 0<32).'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-037814 via promoted misalignment MIS-001037. Overturns GRV-037814. No existing FND covers this exact index-vs-log-size discrepancy.
task: TASK-911360
lease: LSE-061982
misalignment_origin:
  misalignment_id: MIS-001037
  graveyard_id: GRV-037814
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 657954
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely generalized from lemma preconditions (which assume i+n<=q for induction) to claim any i+n>q call aborts, ignoring that the abort condition depends on |log|+n>q, not i+n>q.
---

## What the text says

In `proof/internal/ssprove/lib/games/prf_derive.v` (lines 64-101), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely generalized from lemma preconditions (which assume i+n<=q for induction) to claim any i+n>q call aborts, ignoring that the abort condition depends on |log|+n>q, not i+n>q.

## The issue

The categorical claim in the prior analysis that any prf_sks call with i+n>q 'fails PRF_game's size assert and aborts' is false for unconstrained calls on a fresh game state, as the FQUERY handler checks only size ms < q against the current log, not i+n <= q.

## Does it matter

This is a low-severity math discrepancy: it exposes a mismatch between the informal proof explanation and the formal Coq model, but the actual reduction R_prf respects the bound, so no security property is broken.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-037814`
- **Misalignment ID:** `MIS-001037`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely generalized from lemma preconditions (which assume i+n<=q for induction) to claim any i+n>q call aborts, ignoring that the abort condition depends on |log|+n>q, not i+n>q.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-037814 equates i+n>q with executing more than q PRF queries. Those are different whenever prf_sks starts at nonzero i without an i-query prefix log. The actual R_prf caller is bounded, but the null result must not assert that every unconstrained i+n>q call aborts.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies the misalignment. At PIN-R4-libshrincs e33b4a62: prf_derive.v:94-101 defines prf_sks i n as a loop making n FQUERY calls at tw i..tw(i+n-1) with no internal guard. games.v:474-495 shows PRF_game's FQUERY handler asserts size ms < q and m \notin ms against the *current log* ms (initialized to [::] at line 466), not against the index i. A call prf_sks 32 1 with q=32 on a fresh game has i+n=33>q but sees ms=[::] (size 0<32) and tw 32 fresh, so it appends and returns normally — no abort. The loop lemmas r_prf_sks_some/first/ideal (prf_derive.v:309-398) correctly require i+n<=q for their induction (using ptw_fresh at line 160 which needs i<q via tw_inj at line 69), and R_prf's actual caller uses iota 0 (wcp_chain_count P) within bounds (hop/prf.v:207-219,434-441). But the graveyard record's categorical claim that any i+n>q call aborts is false for the unconstrained case asked. | glm-5.3: Confirmed at e33b4a62 (/work/pins/PIN-R1-libshrincs; blobs 1d6ffa28 prf_derive.v, 2b9eb9ea games.v match the record's pins). The counterexample reproduces from source: PRF_game's FQUERY handler (proof/games.v:477-481; resolved body prf_derive.v:116-134) checks only size ms < q and m \notin ms on the query log, never the index; prf_qs_loc starts [::] (games.v:466); tw is total (prf_derive.v:65). On a fresh game with q=32 (wcp_chain_count, src/params.h:18; hop/prf.v:235), prf_sks 32 1 (prf_derive.v:94-101) issues one query at tw 32: size 0<32 and tw 32 \notin [::] both pass, it is answered, no abort. Abort depends on |log|+n>q, not i+n>q. TASK-035783 asked exactly the i+n>q case; GRV-037814's title, summary and Answer para 2 categorically say such a call 'fails PRF_game's size assert and aborts ... as the question expects' - false. The index=prefix-length coupling is only the lemma precondition kblk [seq tw t | t <- iota 0 i] (prf_derive.v:313-318, 347-349, 375-378), which the record silently generalises to all callers. Reviewer's subsidiary claims also check out: R_prf calls prf_sks ... 0 (wcp_chain_count P) (hop/prf.v:215, instanti

## Supporting evidence

At PIN-R4-libshrincs e33b4a62: proof/internal/ssprove/lib/games/prf_derive.v:94-101 and proof/games.v:465-495. Initialize PRF_game q=32 with its specified empty query log and unfold prf_sks 32 1. Although 32+1>32, the first (and only) FQUERY has ms=[::], so size ms=0<32 and tw 32 is trivially fresh; the handler appends tw 32 and returns normally. Correctness of the distinct existing-prefix case is separately visible at prf_derive.v:313-318,347-349,375-378.
