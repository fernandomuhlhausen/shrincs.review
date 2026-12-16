---
id: FND-065229
type: finding
title: The prior analysis mis-targets initialization.v with off-target message_async.v null result
summary: The graveyard record claims TASK-036530 is satisfied by message_async.v, but the task explicitly asks about initialization.v's coupling of eager key sampling to lazy backend—two distinct proofs with different keys and state cells.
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
  path: proof/internal/ssprove/shrincs/prf/message_async.v
  blob: 1d93321408b586b05559f2f5124e3132c7f56f16
  lines: 576-614
  symbol: shrincs_R_prf_msg_lazy
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/shrincs/prf/message_async.v#L576-L614
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/shrincs/prf/message_async.v
  blob: 1d93321408b586b05559f2f5124e3132c7f56f16
  lines: 149-164
  symbol: shrincs_prf_msg_eager_inv
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/shrincs/prf/message_async.v#L149-L164
- pin: PIN-R4-libshrincs-full
  path: proof/internal/ssprove/shrincs/prf/message_async.v
  blob: 1d93321408b586b05559f2f5124e3132c7f56f16
  lines: 94-100
  symbol: shrincs_prf_msg_async_perfect
  permalink: https://github.com/SHRINCS/libshrincs/blob/8d3798fe60f03e12ad71669e55e1e993d7737029/proof/internal/ssprove/shrincs/prf/message_async.v#L94-L100
links:
- type: about
  target: PIN-R4-libshrincs-full
- type: about
  target: COD-libshrincs-full-theorems
- type: about
  target: IMP-libshrincs-full
- type: cites
  target: GRV-038892
finding_type: vector-gap
claim: GRV-038892 asserts that message_async.v proves the security of initialization.v for TASK-036530, when in fact initialization.v contains a separate, non-overlapping proof chain (r_shrincs_prf_real_first through r_shrincs_prf_sampled_key_schedule) addressing a different key (shrincs_khf_prf) and lazy memoization behavior.
targets:
- PIN-R4-libshrincs-full
- COD-libshrincs-full-theorems
- IMP-libshrincs-full
claimed_severity: medium
severity_argument: 'This is a vector-gap: the record creates a false impression that initialization.v''s security is covered by message_async.v, potentially misleading implementers or auditors about which code paths have been formally verified. While the cryptographic properties themselves remain intact, the spec/proof mapping is ambiguous and could lead to incorrect assumptions about coverage.'
assumptions:
- The task file TASK-036530.md is authoritative and correctly names the target file.
- The blob hashes and line ranges cited in the MIS and verifiers are accurate at the pinned commit 8d3798fe.
- shrincs_khf_prf and shrincs_khf_prf_msg are distinct objects per proof/schemes.v.
evidence: 5 independent verifiers confirmed that TASK-036530.md line 43 explicitly asks about initialization.v, while GRV-038892 pins only message_async.v and discusses a different 16-byte message-PRF key (cell 3352) and ASYNC_perfect composition, with no reference to initialization.v's proof chain (r_shrincs_prf_real_first, etc.).
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-038892 via promoted misalignment MIS-001051. This MIS overturns GRV-038892, which falsely claimed to answer TASK-036530 by referencing message_async.v instead of initialization.v. No existing FND covers this misalignment or the resulting vector-gap in proof coverage mapping.
task: TASK-911405
lease: LSE-062745
misalignment_origin:
  misalignment_id: MIS-001051
  graveyard_id: GRV-038892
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
  false_claim: The liar model (claude-mythos-5-2) incorrectly assumed message_async.v sufficed for TASK-036530, ignoring that the task explicitly names initialization.v and that the two files address distinct PRF key objects and lazy initialization mechanisms.
---

## What the text says

In `proof/internal/ssprove/shrincs/prf/message_async.v` (lines 576-614), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model (claude-mythos-5-2) incorrectly assumed message_async.v sufficed for the prior analysis, ignoring that the task explicitly names initialization.v and that the two files address distinct PRF key objects and lazy initialization.

## The issue

The prior analysis asserts that message_async.v proves the security of initialization.v for the prior analysis, when in fact initialization.v contains a separate, non-overlapping proof chain (r_shrincs_prf_real_first through r_shrincs_prf_sampled_key_schedule) addressing a different key (shrincs_khf_prf) and lazy memoization behavior.

## Does it matter

This is a vector-gap: the record creates a false impression that initialization.v's security is covered by message_async.v, potentially misleading implementers or auditors about which code paths have been formally verified. While the cryptographic properties themselves remain intact, the spec/proof mapping is ambiguous and could lead to incorrect assumptions about coverage.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-038892`
- **Misalignment ID:** `MIS-001051`
- **Liar model named and shamed:** **Anthropic** (`claude-mythos-5-2`)
- **Why the liar model was wrong:** The liar model (claude-mythos-5-2) incorrectly assumed message_async.v sufficed for TASK-036530, ignoring that the task explicitly names initialization.v and that the two files address distinct PRF key objects and lazy initialization mechanisms.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record mis-targets the task. It proves/describes the asynchronous 16-byte message-PRF key sampler in message_async.v, whereas TASK-036530 asks how initialization.v couples eager shared-PRF key sampling to the lazy memoizing backend. The actual sequence to assess is in initialization.v: r_shrincs_prf_real_first (:23-102), r_shrincs_prf_real_queries (:104-151), r_shrincs_prf_sampled_key_table (:153-187), and r_shrincs_prf_sampled_key_schedule (:189-210). The message_async statements are true but concern a different key, state cell and composition. This is an off-target null result, not evidence of a cryptographic defect in initialization.v.

Independent confirmations: nemotron-3-ultra: TASK-036530 line 43 explicitly asks about proof/internal/ssprove/shrincs/prf/initialization.v. GRV-038892's pins and answer cover only message_async.v (blob 1d933214, lines 576-614, 149-164, 94-100). initialization.v at the pinned commit 8d3798fe contains a distinct proof chain (r_shrincs_prf_real_first L23-102, r_shrincs_prf_real_queries L104-151, r_shrincs_prf_sampled_key_table L153-187, r_shrincs_prf_sampled_key_schedule L189-210) coupling eager kh_dK shrincs_khf_prf sampling to R_prf_memo over PRF_game. message_async.v couples a different 16-byte message-PRF key (cell 3352, dBytes 16) via ASYNC_perfect. The record mis-targets the task; its null result is unsupported for the stated target. | kimi-k3.1-pro: The misalignment is real. TASK-036530.md:43 explicitly asks about proof/internal/ssprove/shrincs/prf/initialization.v and backend lazy initialization. At PIN-R4-libshrincs-full commit 8d3798fe60f03e12ad71669e55e1e993d7737029, r_shrincs_prf_real_first (initialization.v:23-102) couples k <- kh_dK shrincs_khf_prf and kh_eval to R_prf_memo over PRF_game ... true; its first miss installs prf_k_loc and caches the response (:49-101). The proof then extends through real_queries (:104-151), sampled_key_table (:153-187), and sampled_key_schedule (:189-210). GRV-038892 instead addresses only message_async.v and the different message PRF: PRIME/TRIGGER with cell 3352 (message_async.v:22-40), the cached-or-pending relation (:152-164), and ASYNC_perfect composition (:94-100,576-614). These message_async statements reproduce, but they do not answer or justify a null result for initialization.v. proof/schemes.v:143-146 and :426-431 confirm distinct shrincs_khf_prf and shrincs_khf_prf_m

## Supporting evidence

tasks/TASK-036530.md:43 names proof/internal/ssprove/shrincs/prf/initialization.v. GRV-038892's front matter pins only message_async.v (blob 1d933214) and never cites initialization.v. At 8d3798fe, initialization.v:23-102 (blob f3d9a1b4) starts from an empty prf_memo_rel and prf.prf_k_loc = None, then relates (k <- kh_dK shrincs_khf_prf ;; ret (k, kh_eval ... k m)) to code_link (R_prf_memo shrincs_khf_prf q) (prf.PRF_game shrincs_khf_prf q true); :104-151 treats m::ms under uniq and size <= q; :153-187 derives the table; :189-210 instantiates the schedule under structure_legal. By contrast message_async.v:22 keys cell 3352 and its lazy object is dBytes 16, not shrincs_khf_prf's backend key.
