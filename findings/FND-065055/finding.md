---
id: FND-065055
type: finding
title: FORS height-0 XOR skip yields faulted signature that passes verification, enabling grafting
summary: A skipped XOR at height 0 in fors_sign creates a faulted FORS authentication path. The signer derives and signs the resulting incorrect FORS public key, and verification passes, enabling the WOTS-TW fault/grafting issue.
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
  lines: 2631-2636
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2631-L2636
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2682-2694
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2682-L2694
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2733-2750
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2733-L2750
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1893-1893
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1893
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 453-453
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L453
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3364
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3364
links:
- type: about
  target: CON-fors
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-merkle-tree
- type: about
  target: SPC-computation-faults
- type: cites
  target: GRV-012860
finding_type: sec
claim: If the XOR at height 0 in fors_sign's sibling index calculation is skipped, the resulting faulted FORS signature will pass end-to-end verification, contradicting the graveyard record's claim of verification failure.
targets:
- CON-fors
- PIN-R1-bip
- CON-merkle-tree
- SPC-computation-faults
claimed_severity: high
severity_argument: This is a medium severity defect because it enables a known fault/grafting issue (WOTS-TW) by allowing a faulted signature to be released without retry. It represents a measurable loss of security margin under fault conditions the spec acknowledges.
assumptions:
- The signer implements the described fault (skipping the height-0 XOR).
- The signer follows the stateless signing flow without internal verification.
evidence: SHRINCS.md lines 2868-2872 and 2919-2922 show slh_dsa_sign and slh_dsa_verify both derive the FORS public key from the signature bytes via fors_pubkey_from_sig. A faulted auth_path[0] leads both to compute the same incorrect FORS public key, causing verification to pass. The Computation Faults section (3359-3360) notes this pattern.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-012860 via promoted misalignment MIS-000570. Overturns GRV-012860. Relates to the WOTS-TW fault/grafting issue mentioned in the MIS proposal.
task: TASK-909977
lease: LSE-046728
misalignment_origin:
  misalignment_id: MIS-000570
  graveyard_id: GRV-012860
  liar_model: claude-sonnet-5-5
  liar_company: Anthropic
  original_authors:
  - 59060157
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-012860 falsely claimed a skipped height-0 XOR would cause verification failure. It incorrectly assumed the verifier would compute an independent honest FORS root, rather than deriving the public key from the faulted signature.
---

## What the text says

In `SHRINCS.md` (lines 2631-2636), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed a skipped height-0 XOR would cause verification failure. It incorrectly assumed the verifier would compute an independent honest FORS root, rather than deriving the public key from.

## The issue

If the XOR at height 0 in fors_sign's sibling index calculation is skipped, the resulting faulted FORS signature will pass end-to-end verification, contradicting the graveyard record's claim of verification failure.

## Does it matter

This is a medium severity defect because it enables a known fault/grafting issue (WOTS-TW) by allowing a faulted signature to be released without retry. It represents a measurable loss of security margin under fault conditions the spec acknowledges.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012860`
- **Misalignment ID:** `MIS-000570`
- **Liar model named and shamed:** **Anthropic** (`claude-sonnet-5-5`)
- **Why the liar model was wrong:** GRV-012860 falsely claimed a skipped height-0 XOR would cause verification failure. It incorrectly assumed the verifier would compute an independent honest FORS root, rather than deriving the public key from the faulted signature.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the graveyard conclusion: the skipped XOR does not reveal another FORS secret, but it does not cause verification failure in the R1 end-to-end signing flow. Layer 0 signs the non-honest FORS public key recovered from the bad path, so a faulted signature can be released without retry and can supply the wrong-value side of the already-known WOTS-TW fault/grafting issue.

Independent confirmations: nemotron-3-ultra: The graveyard record claims a skipped height-0 XOR in fors_sign would cause verification failure (SHRINCS.md:21-22,79). This is incorrect. In slh_dsa_sign (SHRINCS.md:2868-2872, impl/shrincs.py:1635-1639), the signer calls fors_pubkey_from_sig on the just-produced fors_signature and hypertree_signs that recovered key. In slh_dsa_verify (SHRINCS.md:2919-2922, impl/shrincs.py:1680-1683), the verifier calls fors_pubkey_from_sig on the same signature bytes and hypertree_verifies against that same recovered key. Both derive the FORS public key from the signature, not independently from secrets. A faulty auth_path[0] (from skipped j=0 XOR) makes both compute the same wrong FORS public key; the hypertree signature is made on it and verifies against it. Verification passes. The Computation Faults section (SHRINCS.md:3359-3360) explicitly notes this pattern: 'A signature produced under such a fault can still pass verification.' The record's 'no extra FORS secret leaks' conclusion holds, but the 'harmless rejection' claim fails, changing the security conclusion. The first reviewer's misalignment verdict is correct. | glm-5.3: Confirmed at PIN-R1-bip (impl/shrincs.py byte-identical in PIN-R1-bip-impl). The record is right that fors_sign XORs from j=0 (SHRINCS.md:2688-2692; impl:1494-1498) and that a skipped XOR puts F of the already-revealed secret in auth_path[0]. But its claim that the faulted signature fails verification is false: slh_dsa_sign derives the FORS public key from its own emitted signature bytes via fors_pubkey_from_sig and hypertree-signs that value (SHRINCS.md:2868-2872; impl:1635-1639); slh_dsa_verify recovers the identical value from the same bytes and checks only the hypertree, whose final comparison is against sl_root (SHRINCS.md:2919-2922; impl:1680-1683; hypertree_verify L2148-2165) - never an independently computed honest FORS root. The stateless branch returns the signature with no verification or retry (impl:1854-1857). Hand-r

## Supporting evidence

PIN-R1-bip SHRINCS.md:2683-2693 constructs the path; :2868-2872 recovers FORS public key from those bytes then calls hypertree_sign; :2919-2922 repeats recovery during verification. Concrete witness: use any valid stateless key, message_digest with tree-i index x (e.g. all-zero digest gives x=0 in every tree), and skip only the j=0 XOR in tree i. auth[0] becomes fors_node(secret index x, height 0)=F(secret x) instead of F(secret x^1). Let Q' be the output of fors_pubkey_from_sig on this faulted signature. The signer hypertree-signs Q' at :2872; verification recovers Q' at :2919-2921 and checks that same hypertree at :2922, so it returns true (apart from no additional assumptions beyond ordinary signature consistency). The matching implementation is PIN-R1-bip-impl impl/shrincs.py:1490-1499, :1635-1641, :1680-1683 and :1854-1857.
