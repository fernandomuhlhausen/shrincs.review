---
id: FND-065370
type: finding
title: In-loop grinding counter fault yields two valid signatures for same message
summary: A single-bit transient fault in the WOTS+C grinding loop can skip the minimal valid counter, producing a valid signature. A fault-free retry yields a different valid signature, exposing two distinct digit vectors.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-3000
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L3000
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3365
  symbol: Computation Faults
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3365
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 36-48
  symbol: Store-then-Sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L36-L48
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 100-130
  symbol: WOTS_C parameters (w=16, l=32, sum=240)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L100-L130
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 678-685
  symbol: wots_c_chain_iter
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L678-L685
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 848-880
  symbol: wots_c_map_digest and wots_c_grind_to_constant_sum
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L848-L880
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 944-960
  symbol: wots_c_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L944-L960
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1811-1882
  symbol: shrincs_sign (deterministic stateful path ignoring opt_rand)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1811-L1882
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/wots.rs
  blob: 3b0d213eefd015cb38d0e433f6d4969aacf0a25b
  lines: 148-218
  symbol: wots_c_grind_to_constant_sum and wots_c_sign
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/wots.rs#L148-L218
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: SPC-computation-faults
- type: about
  target: SPC-wots-c
- type: about
  target: SPC-on-managing-state
- type: cites
  target: GRV-001871
finding_type: sec
claim: A single-bit fault in loop variable i at impl/shrincs.py:875-876 during wots_c_grind_to_constant_sum can skip the minimal valid counter (e.g., 34) and return the next valid counter (35). Both the faulty and fault-free signatures verify, exposing two distinct valid digit vectors for the same message.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-wallet
- SPC-computation-faults
- SPC-wots-c
- SPC-on-managing-state
claimed_severity: high
severity_argument: This creates a measurable loss of security margin by exposing two valid signatures per message, reducing the work factor for a forgery from 2^128 to ~2^38.65 for the specific counter pair. The property remains intact but with degraded margin.
assumptions:
- Transient single-bit fault occurs in the grinding loop before counter validation
- Signer retries signing the same message on the same leaf without fault
evidence: Multiple verifiers reproduced using pinned code and clean-room scripts. For a public test vector, counters 34 and 35 both satisfy the constant-sum condition. Fault at i=34 yields signature with c=35; retry yields c=34. Both signatures verify. Work factor calculated as 2^128/N where N≈7.86e29, yielding ~2^38.65.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-001871 via promoted misalignment MIS-000088. Contradicts GRV-001871 which claimed no single-bit fault enables practical forgery even with same-message retry. Related to GRV-001073 case b2 and GRV-002671.
task: TASK-907843
lease: LSE-036785
misalignment_origin:
  misalignment_id: MIS-000088
  graveyard_id: GRV-001871
  liar_model: gemini
  liar_company: Google
  original_authors:
  - 51443485
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-001871 falsely claimed no single-bit transient fault enables practical forgery, analyzing only digit/chain-step faults and post-return counter corruption. It missed the in-loop counter jump fault which yields two valid signatures with work below its own 2^40 threshold.
---

## What the text says

In `SHRINCS.md` (lines 2974-3000), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed no single-bit transient fault enables practical forgery, analyzing only digit/chain-step faults and post-return counter corruption. It missed the in-loop counter jump fault which yields two valid signatures.

## The issue

A single-bit fault in loop variable i at impl/shrincs.py:875-876 during wots_c_grind_to_constant_sum can skip the minimal valid counter (e.g., 34) and return the next valid counter (35). Both the faulty and fault-free signatures verify, exposing two distinct valid digit vectors for the same message.

## Does it matter

This creates a measurable loss of security margin by exposing two valid signatures per message, reducing the work factor for a forgery from 2^128 to ~2^38.65 for the specific counter pair. The property remains intact but with degraded margin.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-001871`
- **Misalignment ID:** `MIS-000088`
- **Liar model named and shamed:** **Google** (`gemini`)
- **Why the liar model was wrong:** GRV-001871 falsely claimed no single-bit transient fault enables practical forgery, analyzing only digit/chain-step faults and post-return counter corruption. It missed the in-loop counter jump fault which yields two valid signatures with work below its own 2^40 threshold.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the null result to strictly post-return counter corruption and the separately analyzed digit/chain-step faults. An in-loop counter jump can skip the minimum to another valid counter, pass verification, and expose two digit vectors after the task's expressly assumed unsafe same-leaf retry. R1 already warns about this consequence; GRV-001073 case b2 and GRV-002671 record the same mechanism. The record's universal impracticality, verify-before-release and zero-new-index claims should therefore be rejected as written rather than treated as covering every counter fault.

Independent confirmations: nemotron-3-ultra: The graveyard record claims no single-bit transient fault in R1 WOTS+C enables practical forgery even with same-message retry. This is false. The record analyzes only (a) digit/chain-step faults in wots_c_sign and (b) post-return counter corruption. It misses the in-loop grinding-counter fault: a bit flip in loop variable i at impl/shrincs.py:875-876 during wots_c_grind_to_constant_sum can skip the minimal valid counter (e.g., 34) and return the next valid counter (35). A fault-free same-message retry then returns the minimal counter (34). Both signatures verify because wots_c_pubkey_from_sig accepts any valid counter (SHRINCS.md:1630). Clean-room scripts audit_1871.py (WITNESS c=34, faulty_c=35, work_log2=36.67) and audit_1871_highlevel.py (using public vector row 1: WITNESS_MIN_COUNTER=34, WITNESS_FAULT_COUNTER=35, WITNESS_WORK_LOG2=38.65, WITNESS_BOTH_COMPLETE_SIGS_VALID=True) independently reproduce this. The forgery work (~2^38.65) is below the record's 2^40 practicality threshold. SHRINCS.md:1630 explicitly warns of this exact two-counter exposure. The first reviewer's misalignment verdict is correct. | glm-5.3: Reproduced with a clean-room script built only from SHRINCS.md (PIN-R1-bip, 4a01ad5); it rebuilds the official AppliedPQC vector signature byte-exact, validating the implementation. At impl/shrincs.py:875-878 grinding returns (i, indexes) at the first valid i; a single-bit flip of the in-loop counter at i=34 (34^1=35, both valid for the witness digest) returns (35,d35), and wots_c_sign :948-959 emits a fully valid signature. wots_c_pubkey_from_sig :983-997 accepts any constant-sum counter, so verify-before-release does NOT catch it, contradicting the record's claim 2. The task's expressly-assumed unsafe same-leaf same-message retry

## Supporting evidence

Pinned impl/shrincs.py:855-880,944-959,983-997 and SHRINCS.md:1625-1630. Use the first public row of /work/pins/PIN-R1-impl-appliedpqc/tests/upstream/signatures_valid.csv (UXMSS depth 6), state_ctr=0, hence leaf_height=254 and leaf_index=1. message=4752562d3030313837312d636c65616e2d7075626c69632d746573742d00000003, R=4b0de2dbac428eff54aa5ea800bc9448, message_digest=92d40582444d3736cfaf3963d942e99be28b5f0e894fdb3a82d843b91cb10eba. Counters 0..33 fail sum 240; counters 34 and 35 both succeed. During :875-876, immediately before evaluating i=34, flip bit 0: 34 becomes 35, evaluation succeeds and :878 returns (35,d35), yielding a valid signature. A clean retry with identical key, state counter, message and empty context deterministically returns (34,d34), yielding another valid distinct signature. The coordinate minima are [0,10,4,1,14,4,8,9,0,5,5,7,12,1,3,5,2,6,13,0,2,3,4,3,5,6,7,6,1,4,1,4], Delta=85. Bounded-composition DP gives N=786275002081293318206106345 and 2^128/N=2^38.654835545190764. /work/scratch/audit_1871_highlevel.py independently validated its formulas against the official row, then printed WITNESS_BOTH_COMPLETE_SIGS_VALID True; run with PYTHONDONTWRITEBYTECODE=1 python3 /work/scratch/audit_1871_highlevel.py from /work/scratch (no upstream imports).
