---
id: FND-065380
type: finding
title: Whole-cluster RAM restore enables two-time WOTS+C signing at same leaf after abort
summary: A coherent whole-cluster memory snapshot restore after an aborting /sign session allows reusing the same counter c for a second signing, exposing duplicate WOTS+C values—breaking unforgeability—despite the protocol's claim that the counter is permanently spent.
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
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 131-165
  symbol: Node::sign
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L131-L165
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 167-192
  symbol: Node::sign_stateless
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L167-L192
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 237-267
  symbol: Node::run (fatal errors)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L237-L267
- pin: PIN-R1-impl-mpc
  path: node/src/lib.rs
  lines: 61-146
  symbol: run (four-party config, append-only journal, event loop exit)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/lib.rs#L61-L146
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 75-133
  symbol: Agreement::progress
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L75-L133
- pin: PIN-R1-impl-mpc
  path: node/src/error.rs
  lines: 1-48
  symbol: Error; From<ff4::Error>
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/error.rs#L1-L48
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 55-93
  symbol: sign_sf
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L55-L93
- pin: PIN-R1-impl-mpc
  path: ff4/src/party.rs
  lines: 174-203
  symbol: Party::send, Party::recv, hang_up_on
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/party.rs#L174-L203
- pin: PIN-R1-impl-mpc
  path: ff4/src/party.rs
  lines: 364-418
  symbol: Party::open_raw, Party::open_agreed
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/party.rs#L364-L418
- pin: PIN-R1-impl-mpc
  path: ff4/src/error.rs
  lines: 1-28
  symbol: ff4::Error
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/error.rs#L1-L28
- pin: PIN-R1-impl-mpc
  path: OVERVIEW.md
  lines: 41-44
  symbol: Limitations
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/OVERVIEW.md#L41-L44
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-3000
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L3000
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1133-1139
  symbol: PRF_msg_sf determinism note
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1133-L1139
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3090-3136
  symbol: shrincs_sf_leaf_select
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3090-L3136
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3343-3355
  symbol: On Signing Fallibility
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3343-L3355
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 36-47
  symbol: Store-then-Sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L36-L47
links:
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-leaf-select
- type: about
  target: SPC-signing-fallibility
- type: about
  target: CON-fxmss
- type: about
  target: CON-state-counter
- type: about
  target: COD-mpc-node-service
- type: about
  target: COD-mpc-ff4-sign
- type: cites
  target: GRV-003851
finding_type: sec
claim: The record GRV-003851 claims categorically that 'an aborted SHRINCS-MPC signing session never leads to a retry at its counter' and 'None is reachable' for a second session at c, but this is false when all four nodes are restored from a coherent RAM snapshot taken after keygen and before abort.
targets:
- PIN-R1-impl-mpc
- PIN-R1-bip
- SPC-leaf-select
- SPC-signing-fallibility
- CON-fxmss
- CON-state-counter
- COD-mpc-node-service
- COD-mpc-ff4-sign
claimed_severity: high
severity_argument: This defect enables a two-time WOTS+C signature on the same leaf (TASK-011158), directly violating the existential unforgeability of the underlying signature scheme. The attacker can achieve this by performing a whole-cluster memory rollback (e.g., via container snapshot, VM checkpoint, or process cloning), which is a realistic deployment scenario in MPC-as-a-service or cloud-native environments. The spec and implementation provide no defense against this state reuse, and the abort protocol does not persist or invalidate the used counter across such restores.
assumptions:
- All four nodes are snapshotted/clone-restored coherently (same memory state, same used.len(), same key shares) after keygen and before abort.
- The abort occurs after share copies are sent (party.rs:364–394) but before final signature commitment, leaving partial WOTS+C material exposed.
- The journal is append-only and never read (lib.rs:66), so it cannot prevent reuse of the same counter after restore.
evidence: Multiple swarm verifiers independently confirmed that Node stores key and used in RAM (service.rs:34–58), sign() derives state=used.len() (service.rs:135), and the journal is never read (lib.rs:66). A coherent whole-cluster restore resumes with used.len()==c, allowing a second /sign at leaf c. Party::open_raw sends share copies before CopiesDiffer check, so aborting sessions may leak WOTS+C material. This matches the exact scenario excluded by GRV-000925:71,87 and supported by FND-007561.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-003851 via promoted misalignment MIS-000154. GRV-003851 incorrectly generalized its normal-path analysis to all execution paths, ignoring the explicitly excluded whole-cluster rollback case noted in GRV-000925:71,87 and validated by FND-007561. No existing FND covers this specific state-reuse vector under coherent cluster restore.
task: TASK-908481
lease: LSE-038389
misalignment_origin:
  misalignment_id: MIS-000154
  graveyard_id: GRV-003851
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 57799306
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model claimed an abort 'never' permits a retry at counter c, but this overgeneralizes by omitting the coherent whole-cluster RAM restore scenario, which the model’s own scope excludes (GRV-000925:71,87) and which FND-007561 confirms is a valid operational mode.
---

## What the text says

In `node/src/service.rs` (lines 131-165), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model claimed an abort 'never' permits a retry at counter c, but this overgeneralizes by omitting the coherent whole-cluster RAM restore scenario, which the model’s own scope excludes (the prior.

## The issue

The record the prior analysis claims categorically that 'an aborted SHRINCS-MPC signing session never leads to a retry at its counter' and 'None is reachable' for a second session at c, but this is false when all four nodes are restored from a coherent RAM snapshot taken after keygen and before abort.

## Does it matter

This defect enables a two-time WOTS+C signature on the same leaf (the prior analysis), directly violating the existential unforgeability of the underlying signature scheme. The attacker can achieve this by performing a whole-cluster memory rollback (e.g., via container snapshot, VM checkpoint, or process cloning), which is a realistic deployment scenario in MPC-as-a-service or cloud-native environments..

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003851`
- **Misalignment ID:** `MIS-000154`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The liar model claimed an abort 'never' permits a retry at counter c, but this overgeneralizes by omitting the coherent whole-cluster RAM restore scenario, which the model’s own scope excludes (GRV-000925:71,87) and which FND-007561 confirms is a valid operational mode.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Narrow the null result to the normal connected, non-snapshot 4-of-4 execution path. An abort burns the counter and normal process restart cannot retry it, but external restoration or cloning of all four running nodes restores both key shares and the old used map, allowing a second signing at c and defeating the record's categorical never-retry conclusion. This is a state-reuse case, not a claim that store-then-sign is ordered incorrectly in the ordinary service path.

Independent confirmations: nemotron-3-ultra: The graveyard record GRV-003851 claims categorically that 'an aborted SHRINCS-MPC signing session never leads to a retry at its counter' and 'None is reachable' for a second session at c (section 3). This is false for the pinned code when a whole-cluster memory snapshot restore/clone is considered. The Node struct holds Key and used in memory (service.rs:34-58); Node::sign derives state=used.len() (service.rs:135); the journal is append-only and never read (lib.rs:66); open_raw sends share copies before the CopiesDiffer check (party.rs:364-394). If all four nodes are snapshotted after keygen (used.len()=c), a /sign aborts, then all four are restored/cloned to an isolated mesh, a second /sign selects leaf c again because used.len() is still c, and the journal merely appends duplicate history. GRV-000925:71,87 expressly excludes this whole-cluster rollback: 'This result does not claim safety against restoring or cloning the entire four-node group to an earlier RAM snapshot.' FND-007561 confirms memory restore resumes live MPC state (streams, key shares, used). The record's unqualified 'never' overreaches; the misalignment verdict is correct. | glm-5.3: Confirmed against PIN-R1-impl-mpc@431a0145 and PIN-R1-bip. The record's ordinary-path analysis is right (service.rs:135-141 spends the counter before ff4::sign_sf at :152; Protocol/Io fatal at service.rs:264 and lib.rs:137-145; cold restart keyless, service.rs:61-71; journal never read, lib.rs:66). But its unqualified 'never a retry at c' fails under coherent whole-cluster RAM restore, which the record never scopes out: Node holds key and used in RAM (service.rs:49-58), a restored image resumes with used.len()==c, sign() re-selects leaf c (:135-137), the never-read journal gives no rollback anchor (lib.rs:66), and all four restored nodes share an identical state_tag (service.rs:232-235), so the all-four

## Supporting evidence

PIN-R1-impl-mpc node/src/service.rs:34-58 stores live key material and used in Node; :131-142 derives state from used.len() and reserves it, and :152-162 then signs. ff4/src/party.rs:364-386 sends selected share copies before CopiesDiffer can abort. Reproducer: snapshot all four running nodes after keygen when used.len()=c; run /sign on M1 and retain selected copies when the session aborts; restore or clone all four coherent memory images on an isolated mesh; request /sign on M2!=M1. No constructor is rerun: restored used.len() is still c, so service.rs:135 selects leaf c again, while :139-141 merely appends duplicate history to a journal that lib.rs:66 never reads. The two transcripts expose WOTS+C values for two messages on one leaf. This is exactly the boundary excluded by GRV-000925:71,87 and the live-memory restore premise established by FND-007561:128-136,167-182.
