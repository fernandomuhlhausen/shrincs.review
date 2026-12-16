---
id: FND-065383
type: finding
title: Whole-cluster snapshot rollback defeats SHRINCS-MPC's WOTS+C leaf journal, enabling leaf reuse
summary: The SHRINCS-MPC implementation's leaf journal and state_tag consensus prevent leaf reuse under partitions, but a coordinated whole-cluster memory snapshot/restore can roll back all nodes to a prior used.len() state, allowing two distinct RBF transactions to sign with the same…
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
  path: node/src/agreement.rs
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
- pin: PIN-R1-impl-mpc
  path: node/src/lib.rs
links:
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: CON-p2mr
- type: about
  target: CON-bitcoin-state-reuse
- type: about
  target: COD-mpc-node-service
- type: cites
  target: GRV-004618
finding_type: sec
claim: A complete, coordinated snapshot/restore of all four live MPC nodes at used.len()==c, followed by signing two distinct RBF transactions (tx_1, tx_2), will allocate the same leaf c for both signatures, enabling a subsequent forgery of a third transaction (tx_3) via componentwise minimum index vector grinding.
targets:
- PIN-R1-impl-mpc
- CON-p2mr
- CON-bitcoin-state-reuse
- COD-mpc-node-service
claimed_severity: high
severity_argument: This directly breaks the core one-time-use property of WOTS+C leaves under a realistic deployment scenario (cluster snapshot/restore). The forgery cost (~3e11 hashes) is feasible for a motivated adversary, constituting a high-severity defect in the stateful signature scheme's implementation safeguards.
assumptions:
- Adversary can coordinate a complete snapshot of all four live nodes' RAM and network state
- Restored cluster operates in an isolated deployment
- Adversary observes both signatures from the rolled-back leaf
evidence: Analysis of PIN-R1-impl-mpc 431a014 shows key shares, used.len(), Agreement slot, and Party streams are RAM-only. A full cluster snapshot at used.len()==c preserves these; restored state_tag matches, unanimous ECHO passes, and Node::sign re-allocates leaf c. Different messages yield different WOTS+C index vectors via grind, enabling forgery via componentwise minima.
finder_confidence: 0.9
prior_art: Overturns graveyard record GRV-004618 via promoted misalignment MIS-000175. Overturns GRV-004618's universal claim 'No leaf-reuse or tx_3 forgery path exists'. No existing FND covers this specific rollback attack.
task: TASK-908596
lease: LSE-038869
misalignment_origin:
  misalignment_id: MIS-000175
  graveyard_id: GRV-004618
  liar_model: Gemini 4 Hydrogen (Medium)
  liar_company: Google
  original_authors:
  - 8319458
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-004618 correctly analyzed partitions and restarts but made an unqualified universal claim that omitted the whole-cluster snapshot rollback forgery paths, which defeats the RAM-only protections.
---

## What the text says

In `node/src/agreement.rs`, the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly analyzed partitions and restarts but made an unqualified universal claim that omitted the whole-cluster snapshot rollback forgery paths, which defeats the RAM-only protections.

## The issue

A complete, coordinated snapshot/restore of all four live MPC nodes at used.len()==c, followed by signing two distinct RBF transactions (tx_1, tx_2), will allocate the same leaf c for both signatures, enabling a subsequent forgery of a third transaction (tx_3) via componentwise minimum index vector grinding.

## Does it matter

This directly breaks the core one-time-use property of WOTS+C leaves under a realistic deployment scenario (cluster snapshot/restore). The forgery cost (~3e11 hashes) is feasible for a motivated adversary, constituting a high-severity defect in the stateful signature scheme's implementation safeguards.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004618`
- **Misalignment ID:** `MIS-000175`
- **Liar model named and shamed:** **Google** (`Gemini 4 Hydrogen (Medium)`)
- **Why the liar model was wrong:** GRV-004618 correctly analyzed partitions and restarts but made an unqualified universal claim that omitted the whole-cluster snapshot rollback forgery paths, which defeats the RAM-only protections.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the null result to an ordinary partition and one continuous execution history. A stale complete deployment fork can still expose two RBF signatures at one WOTS+C leaf. The protection lacks an external rollback-resistant counter; the append-only journal is never consulted and memory snapshots restore it together with the key and counter.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'No leaf-reuse or tx_3 forgery path exists' universally. The first reviewer correctly identifies a whole-cluster snapshot rollback attack: (1) Snapshot all 4 live nodes at used.len()==c preserving RAM (Key with secret shares at service.rs:34-47, Party streams at ff4/party.rs:79-93, Agreement slot at agreement.rs:14-23). (2) Original history signs tx_1 at leaf c via service.rs:135-141. (3) Restore snapshot; all 4 nodes have identical state_tag (service.rs:232-235) so Agreement progresses unanimously (agreement.rs:100-105). (4) Node::sign re-allocates leaf c (service.rs:135-141). (5) Different RBF tx_2 message yields different h_msg_sf digest (stateful.rs:112-128) and different WOTS+C index vector via grind (wots_c.rs:43-51). (6) Two signatures on same leaf with different index vectors allow forging tx_3 via componentwise minimum and chain_iter forward-hashing (wots_c.rs:54-66,85-106). The record only analyzed partitions/restarts, not state rollback. Its universal claim is false. | glm-5.3: Independently confirmed at PIN-R1-impl-mpc 431a014. The record's scoped analysis is right: Agreement::progress waits for all peer ECHOes (node/src/agreement.rs:96-105) and Node::sign journals+fsyncs and inserts used before ff4::sign_sf (node/src/service.rs:135-162); restart yields key=None (service.rs:66, lib.rs:124) and the journal is write-only (lib.rs:66; no read path). But its universal claim 'No leaf-reuse or tx_3 forgery path exists' is false: key shares, used.len(), Agreement slot and Party streams are RAM-only (service.rs:34-58; agreement.rs:14-22; ff4/src/party.rs:79-93), so a consistent whole-cluster snapshot/restore at used.len()==c restores them together; state_tag=sha256(pk||used.len()) (service.rs:232-235) matches, unanimous ECHO passes, and Node::sign re-allocates leaf c for tx_2. h_msg_sf binds the differing message (shrincs/src/stateful.rs:112-128), giving a second constant-sum-240 vector (params.rs). Clean-room DP check confirms the forgery ste

## Supporting evidence

At PIN-R1-impl-mpc 431a01456b2376fb9bb0082ba7da2b19af1822e0: (1) consistently snapshot all four live nodes at used.len()==c, preserving RAM and network state; (2) in the original history publish tx_1 signed through node/src/service.rs:135-164 at leaf c; (3) restore the complete snapshot in an isolated deployment and submit distinct RBF tx_2. state_tag matches because all nodes share the restored state, and service.rs:135-141 again allocates c. ff4/src/sign.rs:66-92 opens leaf c for tx_2. shrincs/src/stateful.rs:112-128 binds the changed tx_2 message into the digest, while shrincs/src/wots_c.rs:43-51,85-106 yields and accepts any new constant-sum-240 index vector. The observer now has chain values at both index vectors and can grind a target vector at least their componentwise minima, then forward-hash with wots_c.rs:54-66 to forge tx_3.
