---
id: FND-065084
type: finding
title: Omission of context length prefix creates root-boundary ambiguity in SHRINCS message parsing
summary: Without the context length prefix, the cross-root appended after the context can be absorbed into the context, allowing a single signed byte string to be parsed as two different (context, message) pairs.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2852-2935
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2852-L2935
links:
- type: about
  target: SPC-contexts
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-003098
finding_type: ambiguity
claim: If the 1-byte context length prefix is omitted from the SHRINCS contextualized message construction, the cross-root (sf_root in stateless, sl_root in stateful) that follows the context can be absorbed into the context, creating a parsing ambiguity where one byte string yields two valid (context, message) interpretations.
targets:
- SPC-contexts
- PIN-R1-bip
claimed_severity: medium
severity_argument: This is a medium severity ambiguity because it creates a spec discrepancy where independent implementations could disagree on the validity of a signature if they parse the contextualized message differently, potentially leading to consensus splits. The security property (unforgeability) remains intact under the current spec, but the ambiguity violates the spec's requirement for unambiguous parsing.
assumptions:
- The hypothetical scenario considers omission of the context length prefix.
- The pinned R1 implementation includes the length prefix, so no current implementation defect exists.
evidence: Spec and code review confirms the cross-root (sf_root/sl_root) is appended after the context in both signing paths, not at fixed offsets 32-47 as claimed in GRV-003098. Counterexamples demonstrate byte-identical strings can represent different (context, message) splits if the length prefix is absent.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003098 via promoted misalignment MIS-000169. Overturns GRV-003098 which falsely claimed the cross-root sits at fixed offsets 32-47 ahead of variable bytes, making root absorption impossible.
task: TASK-908588
lease: LSE-038727
misalignment_origin:
  misalignment_id: MIS-000169
  graveyard_id: GRV-003098
  liar_model: deepseek-v4
  liar_company: DeepSeek
  original_authors:
  - 176285760
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-003098 incorrectly stated the cross-root is hashed at fixed offsets 32-47 before the context. In reality, the cross-root follows the context in the message construction, making it vulnerable to absorption if the length prefix is omitted.
---

## What the text says

In `SHRINCS.md` (lines 2852-2935), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly stated the cross-root is hashed at fixed offsets 32-47 before the context. In reality, the cross-root follows the context in the message construction, making it vulnerable to absorption.

## The issue

If the 1-byte context length prefix is omitted from the SHRINCS contextualized message construction, the cross-root (sf_root in stateless, sl_root in stateful) that follows the context can be absorbed into the context, creating a parsing ambiguity where one byte string yields two valid (context, message) interpretations.

## Does it matter

This is a medium severity ambiguity because it creates a spec discrepancy where independent implementations could disagree on the validity of a signature if they parse the contextualized message differently, potentially leading to consensus splits. The security property (unforgeability) remains intact under the current spec, but the ambiguity violates the spec's requirement for unambiguous parsing.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003098`
- **Misalignment ID:** `MIS-000169`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4`)
- **Why the liar model was wrong:** GRV-003098 incorrectly stated the cross-root is hashed at fixed offsets 32-47 before the context. In reality, the cross-root follows the context in the message construction, making it vulnerable to absorption if the length prefix is omitted.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The null result is wrong for the hypothetical omitted len(ctx): the fixed root at H_msg_sl offsets 32..47 is sl_root, not the cross-root. The actual cross-root is appended after ctx in both paths (sf_root in the stateless message argument; sl_root in bound_message). Without a length prefix, a context can absorb the cross-root and the same signed bytes admit a second (ctx, message) parse. No R1 implementation defect is claimed because pinned code includes len(ctx).

Independent confirmations: nemotron-3-ultra: The graveyard record claims the cross-root sits at fixed offsets 32..47 before ctx. This is false for both paths. Stateless: H_msg_sl inner hash (SHRINCS.md:1172) has sl_root at 32..47; the cross-root sf_root is appended to the message in shrincs_sign (3212, impl:1857) and appears in M after ctx at offset 50+len(ctx). Stateful: H_msg_sf inner hash (1209) has sf_root at 32..47; the cross-root sl_root is in bound_message (3219, impl:1864) after ctx at offset 59+len(ctx). In both paths the cross-root follows ctx, so dropping len(ctx) creates root-boundary ambiguity (ctx||cross_root||M ≡ (ctx||cross_root)||M), not merely ctx/message ambiguity. The first reviewer's counterexample reproduces. Pinned R1 includes len(ctx) so no implementation defect exists; the misalignment is the record's false unreachability claim. | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, the graveyard reverses the root order. H_msg_sl places sl_root at inner offsets 32..47 (SHRINCS.md:1168-1172; impl/shrincs.py:515-533), but stateless signing supplies sf_root||message (SHRINCS.md:3212,3298; impl/shrincs.py:1857,1935), and SLH-DSA places that argument after 0x00||len(ctx)||ctx (SHRINCS.md:2860,2908; impl/shrincs.py:1627,1669). Thus sf_root starts at 50+len(ctx), not 32. Stateful bound_message is 0x00||len(ctx)||ctx||sl_root||message (SHRINCS.md:3219,3324; impl/shrincs.py:1864,1961), after H_msg_sf's fixed sf_root and 9-byte leaf (SHRINCS.md:1208-1209), so sl_root starts at 59+len(ctx). My clean-room byte/digest check reproduced both counterexamples: without the length byte, (ctx,sf_root||M') and (ctx||sf_root,M') produce identical stateless inputs; substituting sl_root gives the stateful equality. The actual prefix makes both differ. R1 itself includes the prefix in signer and verifier, so there is no current R1 implementation defect, but the null result's c

## Supporting evidence

SHRINCS.md:3212 (impl/shrincs.py:1857) prepends sf_root to the stateless message; slh_dsa_sign at 2860 forms 0x00||len(ctx)||ctx||message; H_msg_sl at 1172. Stateful bound_message at 3219/3324 (impl:1864/1961) contains ctx||sl_root||message; H_msg_sf at 1209. Counterexample (stateless): original (ctx, sf_root||M') yields M=00||ctx||sf_root||sf_root||M'; alternative (ctx||sf_root, M') is byte-identical. Stateful: original (ctx, sl_root||M') and alternative (ctx||sl_root, M') are byte-identical.
