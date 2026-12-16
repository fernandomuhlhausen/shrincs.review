---
id: FND-065146
type: finding
title: Incorrect claim that stateful R is tag-invariant due to sl_root absorption in PRF_msg_sf
summary: The graveyard record falsely claimed PRF_msg_sf yields the same stateful R for identical seed, leaf, and message under any tag, ignoring that sl_root is part of bound_message and changes with the tag, altering the PRF output.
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
  lines: 400-513
  symbol: 'T_sl, T_sf, T_k, F, H, H_grind, PRF: sha256(pk_seed + zeros(48) + ...)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L400-L513
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-606
  symbol: 'H_msg_sl, H_msg_sf, PRF_msg_sl, PRF_msg_sf: no pk_seed padding'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L606
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1720-1729
  symbol: 'shrincs_keygen: sl_root and sf_root computed from the padded hashes'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1720-L1729
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-r1-tweaked-hashes
- type: about
  target: COD-bip-impl-r1-prfs-and-message-hashes
- type: about
  target: SPC-padding
- type: about
  target: CON-adrs
- type: cites
  target: GRV-011630
finding_type: math
claim: The claim in GRV-011630 that 'PRF_msg_sf gives the same stateful R for the same seed, leaf and message under any tag' is false because bound_message includes sl_root, which changes with the tag, making the HMAC input to PRF_msg_sf differ.
targets:
- PIN-R1-bip-impl
- COD-bip-impl-r1-tweaked-hashes
- COD-bip-impl-r1-prfs-and-message-hashes
- SPC-padding
- CON-adrs
claimed_severity: medium
severity_argument: This is a medium severity math error because it misstates a core cryptographic property (determinism of stateful R) under a spec-permitted key derivation variant, creating a discrepancy in the documented behavior, though the underlying protocol remains sound.
assumptions:
- The spec's definition of bound_message includes sl_root.
- PRF_msg_sf HMACs pk_seed||leaf||M where M is bound_message.
- Tagging changes sl_root via the padded tweakable hash functions in keygen.
evidence: Code review of impl/shrincs.py shows bound_message construction includes sl_root (L1864), which is passed to PRF_msg_sf (L1866). PRF_msg_sf HMACs pk_seed||leaf||M (L605-606). Independent verifiers computed different sl_root and stateful R values for tagged vs. untagged keys using the same seed and message.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011630 via promoted misalignment MIS-000521. Overturns GRV-011630. No existing FND covers this specific false claim about stateful R invariance.
task: TASK-909916
lease: LSE-046057
misalignment_origin:
  misalignment_id: MIS-000521
  graveyard_id: GRV-011630
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly asserted that PRF_msg_sf absorbs no root and thus stateful R is tag-invariant, failing to recognize that sl_root is part of bound_message (M) and changes with the tag, breaking the claimed equality.
---

## What the text says

In `impl/shrincs.py` (lines 400-513), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly asserted that PRF_msg_sf absorbs no root and thus stateful R is tag-invariant, failing to recognize that sl_root is part of bound_message (M) and changes with the tag, breaking.

## The issue

The claim in the prior analysis that 'PRF_msg_sf gives the same stateful R for the same seed, leaf and message under any tag' is false because bound_message includes sl_root, which changes with the tag, making the HMAC input to PRF_msg_sf differ.

## Does it matter

This is a medium severity math error because it misstates a core cryptographic property (determinism of stateful R) under a spec-permitted key derivation variant, creating a discrepancy in the documented behavior, though the underlying protocol remains sound.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011630`
- **Misalignment ID:** `MIS-000521`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly asserted that PRF_msg_sf absorbs no root and thus stateful R is tag-invariant, failing to recognize that sl_root is part of bound_message (M) and changes with the tag, breaking the claimed equality.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the record: a pk_seed-padding tag changes both roots and therefore all root-dependent message randomizers/digests, including PRF_msg_sf via bound_message. The claimed cross-network equality of stateful R for the same seed/leaf/message does not follow and is false for distinct sl_root values (barring an HMAC collision). This is not an R1 defect; it invalidates the record's stated unseparated-stateful-R/linkability conclusion.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies an error in the graveyard record. At shrincs_sign:1864-1866, bound_message = 0x00||len(ctx)||ctx||sl_root||message is passed as M to PRF_msg_sf. PRF_msg_sf:605-606 hashes pk_seed||leaf||M, so sl_root is absorbed. Since keygen:1725-1726 derives sl_root via xmss_node which uses T_sl/T_k/H/F/PRF (all with pk_seed+zeros(48) at L414,430,446,462,478,495,513), the tag changes sl_root. Thus stateful R = PRF_msg_sf(...) changes with the tag. The record's claim "PRF_msg_sf absorbs only pk_seed, leaf and M, so it gives the same stateful R... under any tag" is false. The record's script only tests stateless R (PRF_msg_sl at L143), never stateful R. | kimi-k3.1-pro: Independently confirmed at 4a01ad55578d83931ffa4b29f6a8931691725a12. impl/shrincs.py:1721-1729 derives sl_root with xmss_node; its leaves and nodes consume the padded tweakable hashes (414,462,478,513,721-752,1002-1042). The real stateful caller loads that root from the secret key (1837-1842), includes it in bound_message (1862-1864), and passes bound_message to PRF_msg_sf (1866). PRF_msg_sf's HMAC message is pk_seed||leaf||M (583-606), so identical seed, leaf and user message do not preserve M when sl_root changes. H_msg_sf receives the same changed bound_message (1869-1871). The record's only cross-variant R comparison is stateless slA/slB (record:140-143), not stateful R. My clean-room stdlib recomputation, using the record's seed, TAG, structure bytes([1,10]), counter 0, empty ctx and M=b'msg', gave sl_root A=97dad161c98bd07bf7c0f3ec1620ed8a, B=23622db686121a9bab1dcd35e2c73502 and stateful R A=e5d2ad0b9c0847a68cf39d6126caa2ae, B=aa195afa684dbde2b817a149ecc5e7e6. Thus the same-stateful-R/linkability conclusion is false; zero-padded R1 itself still has no defect, exactly the proposed correction.

## Supporting evidence

PIN-R1-bip-impl impl/shrincs.py:1721-1729 derives sl_root/sf_root from padded hashes; 1864 defines bound_message = 0x00 || len(ctx) || ctx || sl_root || message; 1866 calls PRF_msg_sf(..., bound_message); 605-606 hashes pk_seed || leaf || M. Concrete check: use the record's seed, TAG=b'signet'+42 zero bytes, any stateful counter (e.g. 0), fixed ctx/message. Tagged keygen gives sl_root' != sl_root; at counter 0 the two PRF_msg_sf HMAC messages differ in the 16 sl_root bytes, so the premise for equal stateful R is absent. H_msg_sf likewise receives the changed bound_message at 1869-1871.
