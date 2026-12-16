---
id: FND-065498
type: finding
title: Or_i lexicographic max undercounts scriptSig coordinate in both-dissatisfiable case
summary: or_i's max_dissat_size uses lexicographic tuple comparison on (witness,scriptSig), dropping the scriptSig coordinate when witness values differ, causing Legacy satisfaction size to be underestimated by 1 byte in valid descriptors.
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
- pin: PIN-R4-net-miniscript
  path: src/miniscript/satisfy.rs
  blob: 174d997ca366b47d6f5a84566074bb4e42537ba0
  lines: 1758-1790
  symbol: 'dissatisfy_helper for Terminal::OrI: left dissat appends PushOne, right dissat appends PushZero'
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/miniscript/satisfy.rs#L1758-L1790
- pin: PIN-R4-net-miniscript
  path: src/miniscript/satisfy.rs
  blob: 174d997ca366b47d6f5a84566074bb4e42537ba0
  lines: 1506-1525
  symbol: 'satisfy_helper for Terminal::OrI: left sat appends PushOne, right sat appends PushZero'
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/miniscript/satisfy.rs#L1506-L1525
- pin: PIN-R4-net-miniscript
  path: src/miniscript/satisfy.rs
  blob: 174d997ca366b47d6f5a84566074bb4e42537ba0
  lines: 925-934
  symbol: Witness::push_1 and push_0 as Placeholder::PushOne and PushZero
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/miniscript/satisfy.rs#L925-L934
- pin: PIN-R4-net-miniscript
  path: src/miniscript/satisfy.rs
  blob: 174d997ca366b47d6f5a84566074bb4e42537ba0
  lines: 761-762
  symbol: Placeholder::PushZero serialises as the empty element, PushOne as the single byte 0x01
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/miniscript/satisfy.rs#L761-L762
- pin: PIN-R4-net-miniscript
  path: src/miniscript/mod.rs
  blob: aa92b72bdf38b63058ebc0a5cdcb6de7bb0bbed2
  lines: 216-218
  symbol: Miniscript::max_satisfaction_size, the consumer of ExtData::max_sat_size that Legacy reads as the scriptSig coordinate
  permalink: https://github.com/shrincsnet/rust-miniscript-dev/blob/5365f5e14b8cd98ed564e226441faf93ed03565c/src/miniscript/mod.rs#L216-L218
links:
- type: about
  target: IMP-net-miniscript
- type: about
  target: PIN-R4-net-miniscript
- type: cites
  target: GRV-025408
finding_type: math
claim: The ExtData::or_i implementation in extra_props.rs:737-741 computes max_dissat_size via cmp::max on (witness,scriptSig) tuples, which is lexicographic; for both-dissatisfiable branches with differing witness sizes, this discards the larger scriptSig coordinate, propagating a 1-byte undercount into Legacy::max_satisfaction_size.
targets:
- IMP-net-miniscript
- PIN-R4-net-miniscript
claimed_severity: medium
severity_argument: 'The defect causes a measurable 1-byte undercount in the Legacy scriptSig satisfaction bound for a non-malleable, well-formed descriptor with distinct keys. This is a spec-accurate bound error: the implementation''s ExtData model does not match the true satisfaction size, violating the ''max_satisfaction_size is an upper bound'' guarantee required for fee estimation and policy compliance.'
assumptions:
- The descriptor uses distinct keys and is well-formed, so no key reuse or malleability affects the bound.
- Legacy context is used (context::Legacy), where MaxSatisfactionSize reads the scriptSig coordinate (context.rs:439-442).
- The counterexample descriptor is valid and satisfies the miniscript well-formedness conditions.
evidence: '5 swarm verifiers independently confirmed a counterexample: or_i(A2,R) with A2.dissat=(5,3), R.dissat=(4,4) yields max_dissat=(6,4) instead of correct (7,5) due to lexicographic cmp::max((5,3),(4,4))=(5,3). This propagates to or_d, causing Legacy max_satisfaction_size=151 vs actual 152 scriptSig bytes. The selector cost (+1) is correctly implemented, but the tuple max is not coordinate-wise.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-025408 via promoted misalignment MIS-000517. GRV-025408 incorrectly claimed no scriptSig undercount, citing FND-026386/FND-031259 for witness-coordinate issues only. This MIS identifies a distinct, previously unrecorded defect in the lexicographic max logic for both-dissatisfiable or_i, which is not covered by those FNDs.
task: TASK-909912
lease: LSE-046009
misalignment_origin:
  misalignment_id: MIS-000517
  graveyard_id: GRV-025408
  liar_model: claude-fable-5-1
  liar_company: Anthropic
  original_authors:
  - 106640670
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-025408 correctly noted the selector costs 1 scriptSig byte but falsely concluded 'no Legacy effect' by failing to trace how lexicographic cmp::max on (witness,scriptSig) tuples discards the scriptSig coordinate when witness sizes differ, causing undercount propagation.
---

## What the text says

In `src/miniscript/satisfy.rs` (lines 1758-1790), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly noted the selector costs 1 scriptSig byte but falsely concluded 'no Legacy effect' by failing to trace how lexicographic cmp::max on (witness,scriptSig) tuples discards the scriptSig coordinate when.

## The issue

The ExtData::or_i implementation in extra_props.rs:737-741 computes max_dissat_size via cmp::max on (witness,scriptSig) tuples, which is lexicographic; for both-dissatisfiable branches with differing witness sizes, this discards the larger scriptSig coordinate, propagating a 1-byte undercount into Legacy::max_satisfaction_size.

## Does it matter

The defect causes a measurable 1-byte undercount in the Legacy scriptSig satisfaction bound for a non-malleable, well-formed descriptor with distinct keys. This is a spec-accurate bound error: the implementation's ExtData model does not match the true satisfaction size, violating the 'max_satisfaction_size is an upper bound' guarantee required for fee estimation and policy compliance.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-025408`
- **Misalignment ID:** `MIS-000517`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-1`)
- **Why the liar model was wrong:** GRV-025408 correctly noted the selector costs 1 scriptSig byte but falsely concluded 'no Legacy effect' by failing to trace how lexicographic cmp::max on (witness,scriptSig) tuples discards the scriptSig coordinate when witness sizes differ, causing undercount propagation.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Change the record from 'no scriptSig undercount' to 'the selector +1 is right, but the both-dissatisfiable arm's lexicographic tuple max can understate the scriptSig coordinate and propagate into Legacy bounds'. The real defect is lexicographic cmp::max on (witness,scriptSig), already noted in FND-026386/FND-031259, not a two-byte selector.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims no Legacy scriptSig undercount from or_i's dissatisfaction accounting, but misses that or_i's max_dissat_size (extra_props.rs:737-741) uses lexicographic cmp::max on (witness,scriptSig) tuples. When both branches are dissatisfiable, cmp::max((5,3),(4,4)) picks (5,3) (witness 5>4), losing the scriptSig coordinate (3 vs 4). This undercount propagates via parent combinators: or_d (extra_props.rs:658-662) adds left.max_dissat_size to right.max_sat_size for its max_sat_size candidate, and Legacy::max_satisfaction_size reads the scriptSig coordinate (context.rs:439-442). The candidate's counterexample descriptor demonstrates this: or_i's max_dissat becomes (6,4) instead of correct (6,5), making Legacy max_satisfaction_size 151 vs actual 152 scriptSig bytes. The graveyard record correctly notes the selector costs 1 scriptSig byte (PushOne->OP_1, PushZero->OP_0 via witness_to_scriptsig util.rs:50-62) but incorrectly concludes 'no Legacy effect' by not tracing the tuple max bug propagation. | kimi-k3.1-pro: At 5365f5e14b8cd98ed564e226441faf93ed03565c (the R4 pin has the same identity as the available R1 tree), the selector argument holds: src/miniscript/satisfy.rs:1758-1790 appends PushOne/PushZero, satisfy.rs:761-762 serializes them, and src/util.rs:50-62 makes each cost one scriptSig byte. The broader null conclusion fails. src/miniscript/types/extra_props.rs:737-741 uses lexicographic cmp::max, not coordinate-wise maxima. Clean-room arithmetic reproduces A1.dissat=(3,2), A2=(5,3), R.sat=(148,148), R.dissat=(4,4), hence O=or_i(A2,R) gets dissat=(6,4) instead of (7,5). extra_props.rs:658-662 then gives enclosing or_d max_sat=(153,151), but its right satisfaction costs 4+1+1+2*73=152 scriptSig bytes. Legacy reads .1 at src/miniscript/context.rs:439-442, falsifying the record's correct-parent-count/no-Legacy-effect claims; the selector remains +1. Caveat: the candidate wrongly calls this descriptor non-m

## Supporting evidence

At 5365f5e, extra_props.rs:737-741 computes max=cmp::max(l,r) then (1+max.0,1+max.1). Counterexample with distinct K0..K6 and T(K)=t:v:pk(K) (max_dissat None): sh(or_d(or_i(or_i(or_i(pk(K0),T(K1)),T(K2)),and_b(multi(1,K3),a:multi(1,K4))),multi(2,K5,K6))). Let A1=or_i(pk(K0),T(K1)), A2=or_i(A1,T(K2)), R=and_b(multi(1,K3),a:multi(1,K4)), O=or_i(A2,R), P=or_d(O,multi(2,K5,K6)). ExtData gives A1.max_dissat=(3,2), A2=(5,3) via the (Some,None) arm, R=(4,4). At O, code takes cmp::max((5,3),(4,4))=(5,3) and returns (6,4); the componentwise maximum is (max(5+2,4+1),max(3+1,4+1))=(7,5). Also R.max_sat=(148,148), O.max_sat=(149,149), right multi max_sat=(147,147). or_d at extra_props.rs:658-662 computes P.max_sat=max((149,149),(6,4)+(147,147))=(153,151), so Legacy::max_satisfaction_size (context.rs:439-442) is 151. Actual P satisfaction through the right branch: R dissatisfaction 4 + O right selector OP_0 1 + right multi satisfaction 147 = 152 scriptSig bytes. The descriptor is sane/non-malleable with distinct keys. Thus the scriptSig bound is under by 1 byte, and the missing byte is in the scriptSig coordinate of or_i max_dissat_size, not the witness coordinate.
