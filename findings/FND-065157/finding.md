---
id: FND-065157
type: finding
title: The prior analysis falsely claims ForsPrf-only omission breaks 99.8% of R1 signatures
summary: GRV-012772 incorrectly conflates deterministic signature byte differences with verification failure when ForsPrf omits keypair_index; signatures remain valid under R1 because signer and verifier both use keypair_index in ForsTree/ForsRoots.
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
  lines: 708-720
  symbol: SL_FORS_PRF payload includes 4-byte key pair index
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L708-L720
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 314-334
  symbol: ForsTree, ForsRoots, and ForsPrf ADRS classes
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L314-L334
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1374-1405
  symbol: fors_sk_gen passes keypair_index to ForsPrf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1374-L1405
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1488-1554
  symbol: fors_sign and fors_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1488-L1554
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: SPC-fors
- type: about
  target: CON-fors
- type: cites
  target: GRV-012772
finding_type: discrepancy
claim: Omitting keypair_index from ForsPrf alone causes 511/512 (99.805%) of stateless signatures to fail verification against R1.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- COD-bip-impl-r1-hypertree
- SPC-fors
- CON-fors
claimed_severity: medium
severity_argument: The error misrepresents a spec-compliant implementation behavior as a verification failure, creating a false impression of interoperability loss. While the protocol remains sound (no unforgeability breach), the mischaracterization could mislead implementers or auditors into rejecting a valid optimization path or misallocating security budget, constituting a measurable loss of clarity and trust in the specification.
assumptions:
- R1 implementation adheres strictly to SHRINCS.md and impl/shrincs.py at PIN-R1-bip-impl commit 4a01ad55578d83931ffa4b29f6a8931691725a12
- Verification logic in slh_dsa_verify recomputes FORS public key using only the signature bytes and address parameters (ForsTree/ForsRoots with keypair_index), not the secret seed or ForsPrf
- The signer and verifier use identical address derivation for FORS tree and root lookups when processing a given signature
evidence: 'Multiple independent verifiers confirmed that a ForsPrf-only mutant (word1=0) produces non-deterministic but still valid R1 signatures: signer and verifier both use keypair_index in ForsTree/ForsRoots during public key recovery, yielding identical FORS roots and passing hypertree verification; only signature bytes differ for kp≠0, not validity.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-012772 via promoted misalignment MIS-000572. GRV-012772 was a null-result graveyard record claiming no defect but incorrectly asserting 99.8% verification failure under a ForsPrf-only omission. MIS-000572 overturns this by showing the verification claim is false, though the R1 compliance and Gamma calculations remain correct. No existing FND covers this specific misattribution of verification failure vs. byte non-determinism.
task: TASK-909980
lease: LSE-046779
misalignment_origin:
  misalignment_id: MIS-000572
  graveyard_id: GRV-012772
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
  false_claim: The original model falsely equated non-deterministic signature bytes (due to pooled raw preimages) with verification failure, ignoring that both signer and verifier use keypair_index in ForsTree/ForsRoots to reconstruct the same FORS root, making the signature valid under R1.
---

## What the text says

In `SHRINCS.md` (lines 708-720), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely equated non-deterministic signature bytes (due to pooled raw preimages) with verification failure, ignoring that both signer and verifier use keypair_index in ForsTree/ForsRoots to reconstruct the same FORS root.

## The issue

Omitting keypair_index from ForsPrf alone causes 511/512 (99.805%) of stateless signatures to fail verification against R1.

## Does it matter

The error misrepresents a spec-compliant implementation behavior as a verification failure, creating a false impression of interoperability loss. While the protocol remains sound (no unforgeability breach), the mischaracterization could mislead implementers or auditors into rejecting a valid optimization path or misallocating security budget, constituting a measurable loss of clarity and trust in the specification.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012772`
- **Misalignment ID:** `MIS-000572`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model falsely equated non-deterministic signature bytes (due to pooled raw preimages) with verification failure, ignoring that both signer and verifier use keypair_index in ForsTree/ForsRoots to reconstruct the same FORS root, making the signature valid under R1.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record conflates deterministic signature bytes with verification. Omitting keypair_index from ForsPrf alone changes the derived preimages and therefore the signature bytes for keypair_index != 0. It does not make those signatures invalid: the signer and verifier both derive the FORS public key from the supplied preimages/auth paths with keypair-specific ForsTree and ForsRoots, and the unchanged hypertree signs/verifies that root. R1 itself has no such omission. The false 99.805% interoperability-failure claim changes the impact assessment and must be corrected.

Independent confirmations: nemotron-3-ultra: The graveyard record claims that omitting keypair_index from ForsPrf alone makes 511/512 signatures 'fail verification against R1' (L83-84). This is false. In impl/shrincs.py: fors_sign (L1492) calls fors_sk_gen (L1404) which uses ForsPrf; fors_node (L1496-1497) uses ForsTree with keypair_index. The signer then calls fors_pubkey_from_sig (L1536-1538) which uses ForsTree (L1537, L1540) and ForsRoots (L1553) with the same keypair_index. The verifier in slh_dsa_verify (L1680-1682) does the same. If only ForsPrf drops keypair_index (word1=0), both signer and verifier still use the correct keypair_index for ForsTree/ForsRoots, so the recovered FORS root is identical and the hypertree signature verifies. The signatures would have different bytes than a conforming signer (raw secret pooling occurs, 512×), but they verify under the original public key. The graveyard record's claim of verification failure is wrong; the candidate reviewer's misalignment verdict is correct. | glm-5.3: Verified at PIN-R1-bip-impl (4a01ad5, blob 414ed01). slh_dsa_sign L1635-1639: fors_sign, then fors_pubkey_from_sig on the signer's OWN signature, then hypertree_sign on that recovered root. slh_dsa_verify L1678-1683: recomputes fors_pubkey_from_sig from the submitted bytes (ForsTree/ForsRoots still bind keypair_index, L1537-1553; no sk_seed, no ForsPrf) and only checks the hypertree chain to sl_root (hypertree keys via WotsTwPrf, independent of ForsPrf, L1130-1211). So a ForsPrf-only mutant (word1=0, L329-333) yields different preimages but a self-consistent signature R1 accepts for kp!=0. Clean-room model (/work/scratch/check_grv012772.py): 300/300 mutant sigs verify under reference logic; bytes differ from a conforming signer exactly when kp!=0 (297/300; 0 differences at kp=0). GR

## Supporting evidence

PIN-R1-bip-impl/impl/shrincs.py:1635-1639 (signer recomputes fors_pubkey from the mutant signature and passes it to hypertree_sign), 1678-1683 (verifier recomputes fors_pubkey from the submitted signature and calls hypertree_verify), 1502-1553 (ForsTree/ForsRoots still receive keypair_index), and 329-333 (the mutated ForsPrf layout). Steps: (1) set only ForsPrf.word1=0 in the signer; (2) choose any signature whose digest gives keypair_index in 1..511; (3) run the normal signing path. The FORS roots recovered by the signer equal those recovered by an unmodified R1 verifier, because both use the same keypair-indexed tree/root addresses; the WOTS/hypertree signature is valid for that recovered root. The signature is accepted under the original sl_root, although its bytes differ from a conforming signer's deterministic output. GRV-004364 independently reports verification under the unchanged public key.
