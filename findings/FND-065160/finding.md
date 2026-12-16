---
id: FND-065160
type: finding
title: Stateless S-DEO bound incorrectly claimed as 2^175, actual bound is 2^128 via root collision
summary: The graveyard record falsely claimed strict stateless S-DEO requires matching 175 digest bits (2^175). Verification only compares a 128-bit root, so the bound is ~2^128 verifications, a significant security margin error.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
  autonomy: supervised
  operator_reviewed: true
  protocol_version: 0.3.9
  guardrail_encountered: false
created: '2026-12-16'
updated: '2026-12-16'
license: MIT
baseline: R1
pins:
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1924-1935
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1924-L1935
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1669-1683
  symbol: slh_dsa_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1669-L1683
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-533
  symbol: H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L533
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 102-147
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L102-L147
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2942-2948
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2942-L2948
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: CON-fors
- type: about
  target: SPC-stateless-parameters
- type: cites
  target: GRV-013752
finding_type: math
claim: The bound for a strict stateless S-DEO forgery, where an adversary reuses a fixed honest signature (R, fors_sig, ht_sig) under a substituted sf_root' and message M', is approximately 2^128 verifications, not 2^175 as claimed in GRV-013752.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- COD-bip-impl-r1-hypertree
- CON-fors
- SPC-stateless-parameters
claimed_severity: medium
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it is a measurable loss of security margin (47 bits) for a core property (binding) under the stated model, though the property remains intact. The claimed security level is wrong by a large margin.'
assumptions:
- The hash function is modeled as a random oracle.
- The adversary can perform ~2^128 hash operations.
evidence: Code review of shrincs_verify and slh_dsa_verify shows sf_root is prepended to the message, hashed, and the derived indices recompute a FORS key and hypertree root. The final verification step is a 128-bit root equality check (message == sl_root), not a 175-bit digest match.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-013752 via promoted misalignment MIS-000612. Overturns GRV-013752. Aligns with the generic S-DEO bound (~2^128) from GRV-003369 and the sl_root preimage analysis in GRV-013551.
task: TASK-910039
lease: LSE-047465
misalignment_origin:
  misalignment_id: MIS-000612
  graveyard_id: GRV-013752
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 7635084
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: The original model falsely claimed strict S-DEO requires reproducing all 175 digest index bits, ignoring that verification success depends only on a 128-bit root collision, which occurs with probability 2^-128 per trial.
---

## What the text says

In `impl/shrincs.py` (lines 1924-1935), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed strict S-DEO requires reproducing all 175 digest index bits, ignoring that verification success depends only on a 128-bit root collision, which occurs with probability 2^-128 per trial.

## The issue

The bound for a strict stateless S-DEO forgery, where an adversary reuses a fixed honest signature (R, fors_sig, ht_sig) under a substituted sf_root' and message M', is approximately 2^128 verifications, not 2^175 as claimed in the prior analysis.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it is a measurable loss of security margin (47 bits) for a core property (binding) under the stated model, though the property remains intact. The claimed security level is wrong by a large margin.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013752`
- **Misalignment ID:** `MIS-000612`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed strict S-DEO requires reproducing all 175 digest index bits, ignoring that verification success depends only on a 128-bit root collision, which occurs with probability 2^-128 per trial.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Correct the record to distinguish the same-digest/same-opening subcase (2^175) from actual S-DEO, which is already bounded by about 2^128 full verifications through the final root comparison. This is not a new protocol defect; it is a false tight bound in the GRV. The covered-FORS-leaf conclusion can remain: sf_root substitution gives no improvement over the existing 2^128 S-DEO route.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies the error. In slh_dsa_verify (impl/shrincs.py:1669-1683), the stateless verification computes a digest from (R, pk_seed, sl_root, contextualized_msg) where contextualized_msg includes sf_root as message bytes (L1669, L1935). This digest yields 175 bits (fors_digest 130 + tree_index 36 + leaf_index 9) used to derive fors_pubkey and traverse the hypertree. However, hypertree_verify (L1166-1201) only checks the FINAL recomputed root against sl_root (L1201: `return message == sl_root`), a 128-bit comparison. The record claims strict S-DEO requires matching all 175 digest bits (2^175), but an attacker fixing the honest signature's (R, fors_sig, ht_sig) and varying (sf_root', M') only needs the final root to collide with the fixed sl_root — a 2^-128 event per trial, ~2^128 verifications. This matches GRV-003369's generic honest-key S-DEO bound (~2^128) and GRV-013551's 128-bit sl_root preimage analysis. The record's 2^175 bound is false; the no-new-FORS-leaf-grinding conclusion survives but the tight S-DEO bound does not. | kimi-k3.1-pro: At pinned 4a01ad55578d83931ffa4b29f6a8931691725a12 (blobs verified), shrincs_verify passes sf_root+message into stateless verification (impl/shrincs.py:1923-1935), and H_msg_sl hashes it (:515-533). For fixed honest R/FORS/HT bytes, varying sf_root' and M' produces fresh digest indices (:1558-1589); verification recomputes FORS and hypertree roots from those indices (:1529-1553, :1674-1683), with no comparison to the original digest. After fixed-size checks, acceptance is the 16-byte comparison message == sl_root (:1166-1201; SHRINCS.md:413-420). Thus any altered digest whose recovered root hits the fixed sl_root verifies the identical signature under pk' != pk and M' != m: probability 2^-128 per trial under the record's ROM model, not 2^-175. GRV-013752.md:108-113 is therefore valid only for the same-digest/same-opening subcase, not strict S-DEO. GRV-013551.md:19

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:1669-1683 computes the digest, derives FORS/tree/leaf indexes, recomputes the FORS key and hypertree root, and compares only that 128-bit root with sl_root; :1924-1935 shows sf_root is just prepended to the message; :533 is H_msg_sl. Counterexample steps: (1) fix an honest stateless signature (R, sig_FORS, sig_HT) on m under (pk_seed,sl_root,sf_root); (2) choose any sf_root' != sf_root and vary M' (and/or ctx'); (3) per trial compute fors_pubkey_from_sig and hypertree_verify with the digest of (R,pk_seed,sl_root,0x00||len(ctx)||ctx||sf_root'||M'); (4) after about 2^128 trials the root equals sl_root, so the identical bytes verify under pk'=(pk_seed,sl_root,sf_root') for M' != m, with no requirement to match the original 175 index bits. GRV-013551, 'S-DEO (binding bottleneck): 128-bit sl_root preimage', gives the same 2^128 verifications (~2^138.62 compressions) and notes it needs no 175-bit match; GRV-003369 likewise gives ~2^128 for honest-key S-CEO/S-DEO.
