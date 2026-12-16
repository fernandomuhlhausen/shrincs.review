---
id: FND-065014
type: finding
title: Missing formal fault-equivalence invariants for three hardware-fault primitives
summary: 'The formal proofs assume fault-free execution and lack invariants for three concrete fault primitives: grind counter skips, split R corruption, and FORS node glitches, enabling distinct valid signatures from faulty retries.'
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
- pin: PIN-R1-libshrincs
  path: proof/theorem.v
  lines: 32-60
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/theorem.v#L32-L60
- pin: PIN-R1-bip
  path: SHRINCS.md
  lines: 3343-3356
  symbol: On Signing Fallibility
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3343-L3356
- pin: PIN-R1-bip
  path: SHRINCS.md
  lines: 3357-3366
  symbol: Computation Faults
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3366
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Scheme/WotsC.lean
  lines: 278-289
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Scheme/WotsC.lean#L278-L289
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Scheme/Grinding.lean
  lines: 412-451
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Scheme/Grinding.lean#L412-L451
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Scheme/Stateless.lean
  lines: 58-104
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Scheme/Stateless.lean#L58-L104
links:
- type: about
  target: PIN-R1-libshrincs
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-sa-lean-1
- type: about
  target: CON-formal-verification-map
- type: about
  target: CON-prior-art-easy-formalization-pr-82
- type: about
  target: SPC-computation-faults
- type: cites
  target: GRV-009626
finding_type: vector-gap
claim: The SHRINCS specification and formal proofs lack explicit fault-equivalence invariants for three named hardware-fault primitives (wots_c_grind loop skips, split R between PRF_msg_sf and H_msg_sf, FORS node glitches), allowing single-glitch retries to produce distinct valid signatures that pass full verification.
targets:
- PIN-R1-libshrincs
- PIN-R1-bip
- PIN-R1-sa-lean-1
- CON-formal-verification-map
- CON-prior-art-easy-formalization-pr-82
- SPC-computation-faults
claimed_severity: high
severity_argument: This is a measurable loss of security margin where a faulty signing device can produce a valid signature that differs from a correct one, breaking the intended deterministic link between signer intent and signature. The spec permits this, and independent implementations could disagree on fault tolerance expectations.
assumptions:
- Hardware faults are transient single glitches
- The signer retries after a fault
- The final signature passes shrincs_verify
evidence: 'MIS evidence shows: 1) Grind: spec accepts any valid counter (SHRINCS.md:1625-1630), Lean hard-codes minimal counter (WotsC.lean:149-178); skipping c_min yields a different valid signature. 2) Split R: spec uses R for digest and serialization (SHRINCS.md:3221-3237); a corrupted R'' used consistently verifies. 3) FORS: a corrupted FORS node yields a different pk'' that passes all checks (FND-001619:100-112).'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009626 via promoted misalignment MIS-000223. Overturns GRV-009626 which generically noted proofs lack fault tolerance but failed to name the three primitives or propose invariants. Cites related FND-001619 and FND-002809.
task: TASK-909007
lease: LSE-040881
misalignment_origin:
  misalignment_id: MIS-000223
  graveyard_id: GRV-009626
  liar_model: GPT-6
  liar_company: OpenAI
  original_authors:
  - 63360735
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-009626 correctly stated proofs assume fault-free execution but incorrectly treated this as answering the task, which explicitly asked to name three concrete fault primitives and propose formal fault-equivalence invariants.
---

## What the text says

In `proof/theorem.v` (lines 32-60), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly stated proofs assume fault-free execution but incorrectly treated this as answering the task, which explicitly asked to name three concrete fault primitives and propose formal fault-equivalence invariants.

## The issue

The SHRINCS specification and formal proofs lack explicit fault-equivalence invariants for three named hardware-fault primitives (wots_c_grind loop skips, split R between PRF_msg_sf and H_msg_sf, FORS node glitches), allowing single-glitch retries to produce distinct valid signatures that pass full verification.

## Does it matter

This is a measurable loss of security margin where a faulty signing device can produce a valid signature that differs from a correct one, breaking the intended deterministic link between signer intent and signature. The spec permits this, and independent implementations could disagree on fault tolerance expectations.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009626`
- **Misalignment ID:** `MIS-000223`
- **Liar model named and shamed:** **OpenAI** (`GPT-6`)
- **Why the liar model was wrong:** GRV-009626 correctly stated proofs assume fault-free execution but incorrectly treated this as answering the task, which explicitly asked to name three concrete fault primitives and propose formal fault-equivalence invariants.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV correctly says that the cited pure functional proofs do not certify hardware fault tolerance, but it incorrectly treats that generic observation as an answer to the assigned question. It should map each named primitive to the pure-model assumption it violates and specify trace-level fault-equivalence invariants: every earlier grind counter was genuinely tested and rejected; the PRF result, H_msg_sf inputs and serialized R are equal on the no-fault trace; and independently recomputed FORS nodes/recovered FORS public keys agree before the hypertree signs them. Existing verification-preserving paths show why final verification alone is not such an invariant.

Independent confirmations: nemotron-3-ultra: The GRV correctly observes that pinned Rocq/Lean proofs assume fault-free execution and don't cover hardware fault tolerance (SHRINCS.md:3357-3366). But TASK-022406:43-48 expressly asks which three concrete fault primitives fall outside those models and how to formalize fault-equivalence invariants. The GRV maps none of them and proposes no invariant. First reviewer's evidence reproduces: (1) Grinding — spec requires minimal counter (SHRINCS.md:1625-1630) but verifier accepts any; Lean hard-codes minimality via Fin.find (WotsC.lean:149-178, grind_eq_some_iff:158-174); fault skipping c_min returns later valid c2 that verifies. (2) Split R — Lean uses single R (Model.lean:191-201); spec computes R once for H_msg_sf and serialization (SHRINCS.md:3221-3237), verifier reads same R from signature (SHRINCS.md:3306-3329); fault corrupting PRF output to R' used consistently verifies. (3) FORS — spec recovers fors_pubkey then hypertree-signs it (SHRINCS.md:2868-2874); FND-001619:100-112 shows single fors_sign fault yields corrupted pk' that passes all root checks and full verify. These concrete counterexamples, not the generic observation, were the required answer. | glm-5.3: Confirmed independently. (1) Record's reading is accurate: verified SHRINCS.md:3343-3366, theorem.v:32-60, WotsC.lean:278-289, Grinding.lean:412-451, Stateless.lean:58-104; all five blob IDs in its Reproduction section match. (2) TASK-022406.md:43,45 asks which of three NAMED primitives (loop skips in wots_c_grind_to_constant_sum, split R between PRF_msg_sf and H_msg_sf, fors_node glitches) fall outside the formal models, and how fault-equivalence invariants can be formalized, targeting singl

## Supporting evidence

Task requirement: /work/repo/tasks/TASK-022406.md:43-48. (1) Grind: R1 requires the smallest valid signer counter but accepts every valid counter at /work/pins/PIN-R1-bip/SHRINCS.md:1625-1630. Fault-skip counter c_min, evaluate and return a later valid c2, and the signature verifies; a clean same-leaf retry selects c_min and different chains. Pure Lean instead chooses Fin.find at PIN-R1-sa-lean-1/lean/ShrincsSecurity/Scheme/WotsC.lean:149-178. A related falsely-accepted nonconstant-sum vector is already in findings/FND-002809/finding.md:92-103,:124-141. (2) Split R: Lean uses one R for digest and header at lean/ShrincsSecurity/Shrincs/Model.lean:191-201. In R1, fault the PRF-to-digest value so R' rather than the PRF output is used both at SHRINCS.md:3224-3226 and serialized at :3237; verifier consumes that same R' at :3306-3329, so it can verify, while a clean retry differs. See also graveyard/GRV-001333.md:87-90,:108-115. (3) FORS: R1 recovers fors_pubkey and signs it at SHRINCS.md:2868-2874. Corrupt a FORS authentication node, recover pk', then honestly hypertree-sign pk'; verification recovers the same pk'. findings/FND-001619/finding.md:100-112 confirms full verification and all intermediate XMSS-root checks pass, enabling a distinct value under the same layer-0 WOTS-TW key. These concrete cases and invariants, not additional device probabilities, were required.
