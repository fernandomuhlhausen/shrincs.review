---
id: FND-065491
type: finding
title: SHRINCS-MPC top-level shrincs_sign crashes on depth-0 structure before reaching stateless fallback
summary: The SHRINCS-MPC crate's public shrincs_sign unconditionally builds an FXMSS tree before checking for stateless fallback, causing stack overflow or panic at depth 0, contradicting the claim that all 5 Rust signers support depth-0 stateless signing.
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
  lines: 2313-2317
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2313-L2317
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3199-3214
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3199-L3214
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 295-312
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L295-L312
- pin: PIN-R1-impl-yuvadm
  path: src/sign.rs
  lines: 189-201
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/sign.rs#L189-L201
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: SPC-signing-fallibility
- type: about
  target: SPC-fxmss-shapes
- type: about
  target: SPC-leaf-select
- type: cites
  target: GRV-008944
finding_type: impl-bug
claim: The record claims 'all 5 Rust R1 signers allow depth-0 stateless signing' and that the MPC signer's shrincs_sign reaches the stateless branch for depth 0 inputs, but the actual implementation calls shrincs_keygen (which constructs the tree) before the state match, and tree construction at depth 0 causes infinite recursion due to underflow in Fxmss::node.
targets:
- PIN-R1-bip
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-yuvadm
- SPC-signing-fallibility
- SPC-fxmss-shapes
- SPC-leaf-select
claimed_severity: medium
severity_argument: This is a high-severity defect because the top-level API of the reference implementation (SHRINCS-MPC) crashes on a valid input shape permitted by the spec's Structure enum, breaking availability and preventing fallback to the stateless primitive even though the spec permits stateless signing for depth 0. The crash occurs in normal use when a caller passes depth 0, and the spec does not forbid this shape.
assumptions:
- The Structure enum permits depth 0 (balanced(0) and unbalanced(0) are valid)
- The spec allows stateless signing for depth 0 via the state_ctr=None branch (SHRINCS.md L3207-3212)
- The public shrincs_sign API is the intended entry point for signing in the MPC crate
evidence: Multiple independent verifiers confirmed that at PIN-R1-impl-mpc commit 431a0145, shrincs_sign calls shrincs_keygen before checking state; for depth 0, Structure::leaves() returns empty, causing Fxmss::new to recurse infinitely (height underflows from 0 to 255 in release), making the stateless branch unreachable. The other 4 signers explicitly handle depth 0 in leaf selection and reach the stateless path.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-008944 via promoted misalignment MIS-000409. This MIS overturns GRV-008944, which falsely claimed all 5 Rust signers support depth-0 stateless signing. The narrower recovery (via shrincs_sign_sl) is valid per spec, but the GRV's broader claim about the top-level API is incorrect. No existing FND covers this specific implementation crash in the MPC crate's top-level signer.
task: TASK-909679
lease: LSE-044494
misalignment_origin:
  misalignment_id: MIS-000409
  graveyard_id: GRV-008944
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 251908455
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly assumed shrincs_sign checks state before constructing the tree, but the code calls shrincs_keygen (which builds the tree) unconditionally before the state match, and tree construction at depth 0 fails before the stateless branch is reached.
---

## What the text says

In `SHRINCS.md` (lines 2313-2317), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly assumed shrincs_sign checks state before constructing the tree, but the code calls shrincs_keygen (which builds the tree) unconditionally before the state match, and tree construction at depth 0.

## The issue

The record claims 'all 5 Rust R1 signers allow depth-0 stateless signing' and that the MPC signer's shrincs_sign reaches the stateless branch for depth 0 inputs, but the actual implementation calls shrincs_keygen (which constructs the tree) before the state match, and tree construction at depth 0 causes infinite recursion due to underflow in Fxmss::node.

## Does it matter

This is a high-severity defect because the top-level API of the reference implementation (SHRINCS-MPC) crashes on a valid input shape permitted by the spec's Structure enum, breaking availability and preventing fallback to the stateless primitive even though the spec permits stateless signing for depth 0. The crash occurs in normal use when a caller passes.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008944`
- **Misalignment ID:** `MIS-000409`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** The original model incorrectly assumed shrincs_sign checks state before constructing the tree, but the code calls shrincs_keygen (which builds the tree) unconditionally before the state match, and tree construction at depth 0 fails before the stateless branch is reached.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record's 'all 5 Rust R1 signers allow depth-0 stateless signing' claim is false for the standalone SHRINCS-MPC crate. Its public shrincs_sign constructs the FXMSS tree before checking whether state is None, so a depth-zero Structure panics (debug) or stack-overflows (release) instead of reaching the stateless branch. The narrower recovery statement survives: a caller that bypasses tree construction and invokes the stateless primitive with the original roots can still produce a signature valid under the original public key. The graveyard record should not be treated as evidence that all five top-level signers support depth-zero fallback.

Independent confirmations: nemotron-3-ultra: Independently confirmed: SHRINCS-MPC's top-level shrincs_sign (shrincs/src/lib.rs:67-101) calls shrincs_keygen which builds Fxmss::new (stateful.rs:57-82) before checking state. For depth 0, Structure::leaves returns empty (stateful.rs:45-47, leaf returns None at line 36), then Fxmss::new calls node(pk_seed, nodes, FXMSS_HEIGHT, 0) which recurses down to height 0 and underflows u8 (0-1=255), causing infinite recursion/stack overflow. The other 4 signers all explicitly check depth==0 in their leaf selection and return None to reach stateless fallback: AppliedPQC fxmss.rs:153-155, yuvadm sign.rs:86-88, rue keys.rs:103-105, bdk_shrincs lib.rs:227-229. The graveyard record's claim 'all 5 Rust R1 signers allow depth-0 stateless signing' is false for SHRINCS-MPC's public API. The spec (SHRINCS.md:3202-3203) rejects depth 0 upfront, matching the first reviewer's analysis. | kimi-k3.1-pro: At PIN-R1-impl-mpc commit 431a0145, shrincs/src/lib.rs:77 unconditionally calls shrincs_keygen before the state match at :79; keygen enumerates leaves and calls Fxmss::new at :53-58. For either shape at depth zero, shrincs/src/stateful.rs:35-47 yields no leaves, so Fxmss::new passes the length assertion at :59 and calls node(255,0) at :80 (FXMSS_HEIGHT=255 at params.rs:16). With an empty map, the only stop at stateful.rs:71-73 never fires; the left spine reaches (0,0), where height-1 at :74 underflows in debug or wraps to 255 in release, repeating recursion. My clean-room trace reproduced 256 descent frames and the release cycle. Thus lib.rs:88-100 is unreachable and GRV-008944's MPC evidence for 'all 5' accepting depth-zero stateless signing is false; this is the concrete pinned defect in FND-00443

## Supporting evidence

At PIN-R1-impl-mpc commit 431a0145: call shrincs::shrincs_sign(msg, ctx, seed, Structure::unbalanced(0) or Structure::balanced(0), None). shrincs/src/lib.rs:77 unconditionally calls shrincs_keygen(seed, structure), which calls Fxmss::new at lines 58-60. In shrincs/src/stateful.rs:36,46-47, depth zero makes leaves() empty; Fxmss::new at 57-82 inserts no nodes and calls node(...,255,0). The only stop is a map hit (71-73), so recursion reaches (0,0), executes height-1 at line 74, and fails before lib.rs:79's state match or lines 88-100's stateless path. The direct non-tree-building recovery primitive is shrincs_sign_sl in shrincs/src/stateless.rs:247-300; R1 verification of its output remains sf_structure-independent at SHRINCS.md:3296-3298. This counterexample is also documented in findings/FND-004436/finding.md:20,79-120.
