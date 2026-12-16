---
id: FND-065517
type: finding
title: P2MR ANYONECANPAY sighash does not commit to sibling amounts, enabling fee deception in PSBT policy
summary: GRV-016035 incorrectly claimed P2MR sighash universally commits to all input amounts/scripts. For SIGHASH_ANYONECANPAY types (0x81-0x83), the sighash omits sibling amounts, allowing a forged witness_utxo to produce a consensus-valid signature, which could deceive a PSBT policy…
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
  path: node/src/http.rs
  lines: 106-114
  symbol: serve (/sign, /sign_stateless)
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/http.rs#L106-L114
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 131-192
  symbol: Node::sign, Node::sign_stateless
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L131-L192
links:
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: COD-mpc-node-service
- type: about
  target: CON-p2mr
- type: about
  target: CON-checksigmux
- type: cites
  target: GRV-016035
finding_type: sec
claim: A future PSBT policy engine that trusts witness_utxo without cross-checking non_witness_utxo can be deceived into approving a transaction with an inflated fee, because a P2MR input signed with SIGHASH_ANYONECANPAY (0x81-0x83) produces a valid signature even if sibling inputs' witness_utxo amounts are forged.
targets:
- PIN-R1-impl-mpc
- COD-mpc-node-service
- CON-p2mr
- CON-checksigmux
claimed_severity: medium
severity_argument: 'This is a medium severity defect per policy/severity.yaml. It is a spec discrepancy and misuse hazard: the spec permits ANYONECANPAY, and a policy engine could plausibly disagree on transaction validity (fee calculation) based on untrusted witness_utxo data, leading to financial loss for signers.'
assumptions:
- A future PSBT policy engine exists that validates fees based on witness_utxo data.
- The policy engine does not cross-check witness_utxo against non_witness_utxo for all inputs.
- An adversary can control the witness_utxo data for at least one non-signing input in a transaction.
evidence: PIN-R1-net-node src/script/interpreter.cpp:1641-1667 shows SIGHASH_ANYONECANPAY branch skips aggregate amount/script hashes, committing only the signing input's own prevout. A counterexample demonstrates a valid signature with forged sibling witness_utxo, enabling fee deception. GRV-004577 independently confirms the same behavior.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016035 via promoted misalignment MIS-000699. Overturns GRV-016035. Related to FND-000542 (blind signing) but describes a distinct, net-new defect in the spec's security properties for policy validation.
task: TASK-910228
lease: LSE-049034
misalignment_origin:
  misalignment_id: MIS-000699
  graveyard_id: GRV-016035
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 61064299
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-016035 falsely claimed P2MR sighash universally commits to all input amounts/scripts, making a forged witness_utxo always yield an unspendable signature. This is incorrect for SIGHASH_ANYONECANPAY types, where the sighash omits sibling amounts, allowing a valid signature and potential policy deception.
---

## What the text says

In `node/src/http.rs` (lines 106-114), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed P2MR sighash universally commits to all input amounts/scripts, making a forged witness_utxo always yield an unspendable signature. This is incorrect for SIGHASH_ANYONECANPAY types, where the sighash omits.

## The issue

A future PSBT policy engine that trusts witness_utxo without cross-checking non_witness_utxo can be deceived into approving a transaction with an inflated fee, because a P2MR input signed with SIGHASH_ANYONECANPAY (0x81-0x83) produces a valid signature even if sibling inputs' witness_utxo amounts are forged.

## Does it matter

This is a medium severity defect per policy/severity.yaml. It is a spec discrepancy and misuse hazard: the spec permits ANYONECANPAY, and a policy engine could plausibly disagree on transaction validity (fee calculation) based on untrusted witness_utxo data, leading to financial loss for signers.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016035`
- **Misalignment ID:** `MIS-000699`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-016035 falsely claimed P2MR sighash universally commits to all input amounts/scripts, making a forged witness_utxo always yield an unspendable signature. This is incorrect for SIGHASH_ANYONECANPAY types, where the sighash omits sibling amounts, allowing a valid signature and potential policy deception.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result for pinned SHRINCS-MPC stands only because it has no PSBT/policy layer. The record's general statement that P2MR sighashes commit to all inputs' amounts/scripts and that a forged witness_utxo necessarily yields an unspendable signature is false for hash types 0x81-0x83. A future PSBT policy engine that trusts witness_utxo without cross-checking non_witness_utxo can approve an inflated-fee transaction whose P2MR input signature is consensus-valid. Qualify the claim to non-ANYONECANPAY hash types and identify prevout cross-validation and hash-type policy as necessary to prevent fee deception, not merely leaf waste.

Independent confirmations: nemotron-3-ultra: GRV-016035 claims P2MR sighash universally commits to all inputs' amounts/scripts, but PIN-R1-net-node src/script/interpreter.cpp:1649-1670 shows SIGHASH_ANYONECANPAY (0x81-0x83) omits sha_amounts/sha_scriptpubkeys aggregates and commits only the signing input's own prevout/CTxOut/nSequence. GRV-004577:243-245,269-270 independently confirms the two-session fee lie works for 0x81-0x83 on P2MR. The record's conclusion that forged witness_utxo always yields an unspendable signature is false for ANYONECANPAY; a future PSBT policy engine trusting witness_utxo without cross-checking non_witness_utxo could approve an inflated-fee transaction with a consensus-valid P2MR signature. The misalignment verdict is correct. | kimi-k3.1-pro: The narrow no-PSBT-parser point reproduces (PIN-R1-impl-mpc node/src/http.rs:106-113; node/src/service.rs:131-192), but the record's universal safety claim is false. At PIN-R1-net-node commit d8b78453361927175ce9c3c4465bd9294659f26a, src/script/interpreter.cpp:1641-1667 accepts 0x81-0x83, omits all four aggregate input hashes under ANYONECANPAY, and commits only the signing input's own outpoint, CTxOut and sequence; src/validation.cpp:2095-2105 loads actual coins. I independently modeled two P2MR inputs: input 0 (100,000 sat) signed 0x81, input 1 actually 1,000,000 sat but shown as 10,000, outputs 105,000. The displayed fee is 5,000 sat, actual fee 995,000 sat, and input 0's message is unchanged for 0x81-0x83 but changes for 0x01-0x03. No legacy input is needed. This matches GRV-004577.md:243-245,269-275. GRV-016035.md:44,54,58-59 incorrectly reduces missing sibling-prevout validation to leaf waste; its null conclusion rests only on absent PSBT support, so misalignme

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp:1641-1667 (0x81-0x83 accepted; the ANYONECANPAY branch skips the four aggregate hashes and serializes only the signer's prevout, m_spent_outputs[in_pos] and nSequence) and src/validation.cpp:2095-2105 (consensus takes spent outputs from the coins view). Counterexample: input 0 is P2MR with a correct 100,000-sat witness_utxo and is signed with 0x81; input 1 is attacker-controlled, actually worth 1,000,000 sat, but its PSBT witness_utxo says 10,000 sat; outputs total 105,000 sat. Policy computes a 5,000-sat fee and approves, while the actual fee is 995,000 sat. Input 0's sighash omits input 1's amount and script, so its signature remains valid; the attacker signs input 1 and broadcasts. GRV-004577:243-245,269-270 independently records the same fee-lie success for 0x81-0x83.
