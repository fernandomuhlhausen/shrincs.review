---
id: FND-065506
type: finding
title: Flockroot base_2b silently accepts zero bit widths and zero output lengths
summary: The public base_2b function lacks validation for bits>0 and N>0, allowing zero values to return ordinary arrays without error, contradicting the reference implementation's explicit preconditions.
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
baseline: R1
pins:
- pin: PIN-R1-impl-flockroot
  path: src/shrincs.rs
  lines: 363-378
  symbol: base_2b
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/shrincs.rs#L363-L378
- pin: PIN-R1-impl-flockroot
  path: src/shrincs.rs
  lines: 380-399
  symbol: wots_tw_message_to_indexes, fors_pubkey_from_sig
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/shrincs.rs#L380-L399
- pin: PIN-R1-impl-flockroot
  path: src/shrincs.rs
  lines: 492-501
  symbol: indexes_from_grind
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/shrincs.rs#L492-L501
- pin: PIN-R1-impl-flockroot
  path: src/trace.rs
  lines: 646-649
  symbol: base_2b call in the stateless trace
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/trace.rs#L646-L649
links:
- type: about
  target: COD-flockroot-verify-stateless
- type: about
  target: PIN-R1-impl-flockroot
- type: cites
  target: GRV-017574
finding_type: discrepancy
claim: 'The public function base_2b::<N>(input: &[u8], bits: usize) -> [u32; N] at src/shrincs.rs:363-378 accepts bits=0 and N=0 without panicking, returning [0] or [] respectively, while the reference implementation requires b>0 and out_len>0.'
targets:
- COD-flockroot-verify-stateless
- PIN-R1-impl-flockroot
claimed_severity: medium
severity_argument: 'Low severity per policy: The discrepancy creates a spec ambiguity between implementations, but internal call sites use positive constants, so no signature or verification outcome is affected. The silent acceptance could lead to interoperability issues if external code relies on the reference preconditions.'
assumptions:
- The flockroot implementation follows the reference specification
- External code may call base_2b directly with arbitrary parameters
evidence: Code inspection shows base_2b only checks input.len()*8 >= N*bits. Calls with bits=0 or N=0 pass the assertion and return arrays without error. The reference implementation explicitly asserts b>0 and out_len>0. All internal call sites use positive constants.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-017574 via promoted misalignment MIS-000626. Overturns GRV-017574's claim that 'every misuse therefore ends in a panic'. FND-004818 covers short-slice panic and bits>32 truncation but not zero-value acceptance.
task: TASK-910058
lease: LSE-047624
misalignment_origin:
  misalignment_id: MIS-000626
  graveyard_id: GRV-017574
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265734969
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-017574 falsely claimed 'every misuse therefore ends in a panic' by overlooking that zero bit widths and zero output lengths pass the assertion and return ordinary arrays without error.
---

## What the text says

In `src/shrincs.rs` (lines 363-378), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'every misuse therefore ends in a panic' by overlooking that zero bit widths and zero output lengths pass the assertion and return ordinary arrays without error.

## The issue

The public function base_2b::<N>(input: &[u8], bits: usize) -> [u32; N] at src/shrincs.rs:363-378 accepts bits=0 and N=0 without panicking, returning [0] or [] respectively, while the reference implementation requires b>0 and out_len>0.

## Does it matter

Low severity per policy: The discrepancy creates a spec ambiguity between implementations, but internal call sites use positive constants, so no signature or verification outcome is affected. The silent acceptance could lead to interoperability issues if external code relies on the reference preconditions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-017574`
- **Misalignment ID:** `MIS-000626`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-017574 falsely claimed 'every misuse therefore ends in a panic' by overlooking that zero bit widths and zero output lengths pass the assertion and return ordinary arrays without error.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The internal verifier, signer and trace calls remain safe, but the record's claim that every direct malformed use ends in a panic except bits>32 is wrong. The exported helper also needs the reference preconditions b>0 and out_len>0 (or a pub(crate) restriction), because zero values return ordinary arrays without error.

Independent confirmations: nemotron-3-ultra: The flockroot base_2b at src/shrincs.rs:363-378 lacks validation for bits>0 and N>0. base_2b::<1>(&[],0) passes assert (0>=0), runs empty inner loop, returns [0]. base_2b::<0>(&[],1) passes assert (0>=0), returns empty array. Both are misuses that silently return instead of panicking. The record claims 'Every misuse therefore ends in a panic' (L72) which is false. Reference impl at PIN-R1-bip-impl/impl/shrincs.py:78-79 explicitly asserts b>0 and out_len>0. Internal call sites (L381, L399, L496, trace.rs:646) use constant positive N,bits so remain safe, but the record's universal statement about the public API is incorrect. | glm-5.3: Confirmed against PIN-R1-impl-flockroot contributor and PIN-R1-bip-impl. src/shrincs.rs:363-378: base_2b's only check is assert!(input.len()*8 >= N*bits) (L364); no bits>0 or N>0 validation. base_2b::<1>(&[],0): 0>=0 passes, inner loop 0..bits empty, returns [0] silently; base_2b::<0>(&[],1): outer loop over 0 elements, returns [] silently - no read, no panic (reproduced with a clean-room model of the pinned loops; known cases also reproduce: bits=40 truncates to 0xadbeef12, short slice panics). The reference base_2b (impl/shrincs.py:63-96) requires and asserts b>0 and out_len>0 (L68, L78-79); flockroot omits both on a pub fn. GRV-017574.md L23/L72 claim 'every misuse ends in a panic, never an out-of-bounds read or a silently wrong result, apart from the truncation above 32 bits'; the record's own 'misuse' includes bits>32, which passes the assertion, so zero-value calls fall under the claim and falsify it. FND-004818 records only the short-slice panic and bits>32 truncation, not silent bits=0/N=0 acceptance, so 'already-known' does not cover it; the record's fix (error on 'bits is 0 or above 32') also omits out_len=0. Internal call sites are length-safe as both agree (shrincs.rs:381

## Supporting evidence

PIN-R1-impl-flockroot src/shrincs.rs:363-378: evaluate the public function as base_2b::<1>(&[],0), which returns [0], and base_2b::<0>(&[],1), which returns []. The assert compares zero with zero in both cases and no inner iteration executes. PIN-R1-bip-impl impl/shrincs.py:63-80 states 'Requires b > 0 and out_len > 0' and asserts both. These calls reproduce the false universal statement without running upstream code; they follow directly from the pinned loops.
