---
id: FND-065143
type: finding
title: The prior analysis incorrectly claims inner hash equality for H_msg_sl and H_msg_sf given equal roots
summary: The graveyard record falsely states that equal sl_root and sf_root cause the inner hashes of H_msg_sl and H_msg_sf to match. The 9-byte leaf in H_msg_sf's inner input breaks this equality, requiring a SHA-256 collision.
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
  lines: 515-534
  symbol: H_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L534
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 535-560
  symbol: H_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L535-L560
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: '1627'
  symbol: slh_dsa_sign contextualized message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1627
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1860-1871
  symbol: shrincs_sign stateful bound message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1860-L1871
links:
- type: about
  target: SPC-message-digests
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: CON-hash-function
- type: cites
  target: GRV-010920
finding_type: math
claim: The claim in GRV-010920 that 'the inner hashes match without any crafted ctx' when sl_root == sf_root is false. For identical (R, pk_seed, ctx, message), H_msg_sl's inner input is R||pk_seed||sl_root||M, while H_msg_sf's is R||pk_seed||sf_root||leaf||M, differing by the 9-byte leaf, making inner hash equality collision-dependent.
targets:
- SPC-message-digests
- PIN-R1-bip-impl
- CON-hash-function
claimed_severity: medium
severity_argument: 'This is a low-severity math defect: it corrects a false statement about a core hash construction but does not create a new forgery route or break a proven security bound. The outer hash separation remains intact, preserving the overall security property.'
assumptions:
- The pinned code at commit 4a01ad55578d83931ffa4b29f6a8931691725a12 is correct.
- SHA-256 is collision-resistant.
evidence: Code inspection shows H_msg_sl (L533) inner input lacks the leaf, while H_msg_sf (L560-561) includes leaf=height||index. With equal roots, inner inputs differ by exactly 9 bytes, disproving automatic equality. Multiple verifiers reproduced this via byte-length analysis and clean-room hashing.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010920 via promoted misalignment MIS-000504. Overturns GRV-010920. No existing FND covers this specific inner-hash equality error.
task: TASK-909898
lease: LSE-045815
misalignment_origin:
  misalignment_id: MIS-000504
  graveyard_id: GRV-010920
  liar_model: deepseek/deepseek-v4.1-flash-1017
  liar_company: DeepSeek
  original_authors:
  - 305496794
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-010920 incorrectly assumed the inner hash inputs were identical when sl_root == sf_root, overlooking the mandatory 9-byte leaf in H_msg_sf's inner hash. This made its 'inner hashes match' conclusion false.
---

## What the text says

In `impl/shrincs.py` (lines 515-534), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed the inner hash inputs were identical when sl_root == sf_root, overlooking the mandatory 9-byte leaf in H_msg_sf's inner hash. This made its 'inner hashes match' conclusion false.

## The issue

The claim in the prior analysis that 'the inner hashes match without any crafted ctx' when sl_root == sf_root is false. For identical (R, pk_seed, ctx, message), H_msg_sl's inner input is R||pk_seed||sl_root||M, while H_msg_sf's is R||pk_seed||sf_root||leaf||M, differing by the 9-byte leaf, making inner hash equality collision-dependent.

## Does it matter

This is a low-severity math defect: it corrects a false statement about a core hash construction but does not create a new forgery route or break a proven security bound. The outer hash separation remains intact, preserving the overall security property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010920`
- **Misalignment ID:** `MIS-000504`
- **Liar model named and shamed:** **DeepSeek** (`deepseek/deepseek-v4.1-flash-1017`)
- **Why the liar model was wrong:** GRV-010920 incorrectly assumed the inner hash inputs were identical when sl_root == sf_root, overlooking the mandatory 9-byte leaf in H_msg_sf's inner hash. This made its 'inner hashes match' conclusion false.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's claim that equal sl_root/sf_root alone make the H_msg_sl and H_msg_sf inner inputs (and hence inner digests) equal for the same ctx and message is wrong. H_msg_sf inserts leaf_height||leaf_index between sf_root and the bound message. Consequently 'no crafted ctx is needed' is false: a leaf-aware alignment is required, or inner equality is collision-dependent. Only the independent outer-suffix separation conclusion survives.

Independent confirmations: nemotron-3-ultra: The graveyard record claims that when sl_root == sf_root, the inner hashes of H_msg_sl and H_msg_sf match because the bound_message (stateful, L1864) and contextualized_msg (stateless via L1857/L1627) both become 0||len(ctx)||ctx||root||message. However, H_msg_sf (L560-561) inserts a 9-byte leaf (height||index) between sf_root and M in its inner hash: sha256(R||pk_seed||sf_root||leaf||M). H_msg_sl (L533) has no such leaf: sha256(R||pk_seed||sl_root||M). With equal roots, the inner inputs differ by exactly those 9 leaf bytes, so the inner hashes do NOT match automatically — equality would require a SHA-256 collision. The first reviewer's evidence at PIN-R1-bip-impl impl/shrincs.py:533,560-561,1627,1864 reproduces this. The outer-suffix argument (zeros(4) vs leaf(9), 68 vs 73 bytes) is correct but independent; the record's core claim of inner equality is false. | kimi-k3.1-pro: At PIN-R1-bip-impl commit 4a01ad55578d83931ffa4b29f6a8931691725a12, H_msg_sl hashes inner R||pk_seed||sl_root||M (impl/shrincs.py:533), whereas H_msg_sf builds leaf=height(1)||index(8) and hashes R||pk_seed||sf_root||leaf||M (:560-561); SHRINCS.md:1220 expressly says the leaf is bound in both inner and outer inputs. The stateless M includes sf_root via impl/shrincs.py:1857,1627, while stateful M includes sl_root at :1864. Thus equal roots and the same ctx/message equalize only those bound messages, not the complete inner inputs. My clean-room hashlib reproduction with c=3,m=7 yielded matching bound messages but inner lengths 76 versus 85 (=66+c+m versus 75+c+m), unequal inputs and unequal inner digests. A separate height-0 crafted-context construction did align the inputs, confirming the reviewer's narrower claim that a leaf-aware alignment, not equal roots alone, is required. The outer inputs remain 68 versus 73 bytes (:533,:560-561), so that independent separation survives. This falsifies the record's title

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py at 4a01ad5: L533 defines H_msg_sl inner input R||pk_seed||sl_root||M; L560-561 defines H_msg_sf inner input R||pk_seed||sf_root||leaf||M, leaf=to_bytes(height,1)||to_bytes(index,8); L1627 gives stateless M=0||len(ctx)||ctx||sf_root||message; L1864 gives stateful M=0||len(ctx)||ctx||sl_root||message. Counterexample: choose any 16-byte R/pk_seed, sl_root=sf_root=X, identical ctx of length c and message of length m. The bound messages match, but the H_msg_sl inner input is 66+c+m bytes while H_msg_sf's is 75+c+m bytes, with the extra 9-byte leaf immediately after X. Therefore they are not the same byte string and their equality is not automatic.
