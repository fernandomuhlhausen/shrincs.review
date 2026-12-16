---
id: FND-065156
type: finding
title: Malicious equal-root key enables shared inner SHA-256 query in H_msg_sl/H_msg_sf
summary: When sf_root == sl_root, a malicious key can make the inner inputs to H_msg_sl and H_msg_fs byte-identical, allowing one SHA-256 evaluation to serve both paths. The original graveyard record falsely claimed 0 shared queries.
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 528-566
  symbol: H_msg_sl and H_msg_sf (256-bit inner SHA-256 and 9-byte leaf vs 4-byte zero domain separation)
  permalink: https://github.com/SHRINCS/BIP-SHRINCS/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L528-L566
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1845-1895
  symbol: shrincs_sign and shrincs_verify (cross-root binding and indicator byte b == 255 vs b < 255 dispatch)
  permalink: https://github.com/SHRINCS/BIP-SHRINCS/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1845-L1895
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3240-3310
  symbol: Section 10.8 shrincs_verify (stateful/stateless cross-root message binding)
  permalink: https://github.com/SHRINCS/BIP-SHRINCS/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3240-L3310
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  blob: 3ca0b8632197e0dcf1d180ae31c595f9064e74f9ae6e999cd5d68fcfb2ba4138
  symbol: Appendix C.2 Lemma C.6 (honest-key QROM preimage bound)
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Undetectability/Theorems/SmPre.lean
  lines: 107-120
  symbol: smOw_le_of_marginalLinear (tight quadratic 8*(q+1)^2 / 2^128 QROM search bound)
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Undetectability/Theorems/SmPre.lean#L107-L120
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-sa
- type: about
  target: PIN-R1-sa-lean-1
- type: about
  target: CON-buff-security
- type: about
  target: CON-hash-function
- type: about
  target: CON-qrom
- type: cites
  target: GRV-012282
finding_type: math
claim: Under a malicious public key where sf_root == sl_root, with leaf height 0 and appropriate message construction, the inner SHA-256 inputs for H_msg_sl and H_msg_sf become identical, enabling a single query to serve both paths, contradicting the categorical '0 shared queries' claim in GRV-012282.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- PIN-R1-sa
- PIN-R1-sa-lean-1
- CON-buff-security
- CON-hash-function
- CON-qrom
claimed_severity: medium
severity_argument: This is a low-severity defect because it only reduces the QROM cost for a malicious key by one SHA-256 evaluation, which is negligible compared to the overall security margin. It does not break any core security property or enable forgery.
assumptions:
- Malicious key with sf_root == sl_root
- Leaf height 0
- Controlled message construction
evidence: Direct inspection of PIN-R1-bip-impl (impl/shrincs.py) shows inner inputs become identical when sf_root == sl_root, leaf height 0, and message_sl = leaf || message_sf. Clean-room SHA-256 reproduction confirms the byte-identical inner hash.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-012282 via promoted misalignment MIS-000567. Overturns GRV-012282. No existing FND covers this specific inner-query sharing defect.
task: TASK-909973
lease: LSE-046676
misalignment_origin:
  misalignment_id: MIS-000567
  graveyard_id: GRV-012282
  liar_model: gemini-4-carbon-high
  liar_company: Google
  original_authors:
  - 131133531
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-012282 falsely claimed '0 shared queries' and 'disjoint byte layouts' under sf_root == sl_root. It incorrectly asserted the 9-byte leaf insertion always prevents inner input equality, missing the case where leaf height 0 and controlled messages enable byte-identical inputs.
---

## What the text says

In `impl/shrincs.py` (lines 528-566), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed '0 shared queries' and 'disjoint byte layouts' under sf_root == sl_root. It incorrectly asserted the 9-byte leaf insertion always prevents inner input equality, missing the case where.

## The issue

Under a malicious public key where sf_root == sl_root, with leaf height 0 and appropriate message construction, the inner SHA-256 inputs for H_msg_sl and H_msg_sf become identical, enabling a single query to serve both paths, contradicting the categorical '0 shared queries' claim in the prior analysis.

## Does it matter

This is a low-severity defect because it only reduces the QROM cost for a malicious key by one SHA-256 evaluation, which is negligible compared to the overall security margin. It does not break any core security property or enable forgery.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012282`
- **Misalignment ID:** `MIS-000567`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-012282 falsely claimed '0 shared queries' and 'disjoint byte layouts' under sf_root == sl_root. It incorrectly asserted the 9-byte leaf insertion always prevents inner input equality, missing the case where leaf height 0 and controlled messages enable byte-identical inputs.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Replace the categorical no-sharing conclusion. A malicious equal-root key can make one inner evaluation serve both H_msg paths, saving the duplicated inner work; only the different outer frames prevent this fact alone from sharing final digests. Any end-to-end QROM BUFF conclusion must account for that sharing rather than assert that it is impossible.

Independent confirmations: nemotron-3-ultra: The graveyard record claims malicious sf_root==sl_root enables '0 shared queries' across H_msg_sl/H_msg_sf inner hashes. This is false. At PIN-R1-bip-impl (4a01ad55), impl/shrincs.py:533 (H_msg_sl) and :560-561 (H_msg_sf) are called via framings at :1857 (stateless: bound_message = 0x00||len(ctx)||ctx||sf_root||M) and :1864 (stateful: bound_message = 0x00||len(ctx)||ctx||sl_root||M). With sf_root=sl_root=r=0^16, leaf_height=0 (leaf=0^9), ctx='', msg_user_sf arbitrary, and msg_user_sl=leaf||msg_user_sf, both inner inputs become R||pk_seed||0^43||msg_user_sf (verified in /work/scratch/test_grv3.py). The inner SHA-256 evaluation is shared (1 query saved), contradicting '0 shared queries' and '0.00 bits saved'. Outer hashes differ (4-byte zeros vs 9-byte leaf), so no end-to-end collision, but the record's categorical no-sharing claim is incorrect. | glm-5.3: Reproduced at PIN-R1-bip-impl 4a01ad55 (blob 414ed01c). With malicious PK pk_seed||X||X, X=41424344454647000941424344454647, ctx=414243444546470009, same R (verifier reads R=sig[1:17] on both paths, shrincs.py:1674,1943), stateful leaf (h=0,i=0x0941424344454647) and M_sl=leaf||M_sf, the H_msg_sl inner input (L533 via framings L1669/1935) and H_msg_sf inner input (L560-561 via L1961-1965) are one identical 93-byte string; sha256=6500bcb3dcfe316989e21f3c3896f042627eb6a9ed454ebb8610160126acc5b3, matching the evidence. Outer inputs differ (68B ||0^4 vs 73B ||leaf), so final digests differ; no end-to-end BUFF break (reviewer concedes). Distinct roots make byte-identity impossible (bytes 32-47 differ), so equal roots are the enabler: the record's '0 Cross-Mode Sharing'/'0 shared queries', 'neither enables cross-path inner collisions', and its 2^85.33-BHT inner margin are false in the equal-root case (alignment is free), and its verified invariant 'byte-layout separation under sf_root==sl_root' fails for inner layouts; its sig sizes (4,241/306-798 B) contradict the pin (5,777/548-4,619 B). So the record's concluded claims

## Supporting evidence

PIN-R1-bip-impl at 4a01ad55578d83931ffa4b29f6a8931691725a12, impl/shrincs.py:515-561, 1627-1633, 1669, 1854-1871, 1932-1965. Let R=000102030405060708090a0b0c0d0e0f, pk_seed=101112131415161718191a1b1c1d1e1f, ctx=414243444546470009 and sl_root=sf_root=X=41424344454647000941424344454647. Use leaf height 0 and 8-byte index 0941424344454647 (leaf=000941424344454647), message_sf=6475616c2d70617468, message_sl=X[7:16]||message_sf=0009414243444546476475616c2d70617468. Substituting the pinned framings gives the exact same inner byte string on both paths and SHA-256 inner digest 6500bcb3dcfe316989e21f3c3896f042627eb6a9ed454ebb8610160126acc5b3. Outer inputs are respectively R||pk_seed||inner||00000000 (68 bytes) and R||pk_seed||inner||leaf (73 bytes). /work/scratch/check_grv_012282.py independently performs this substitution without importing upstream code.
