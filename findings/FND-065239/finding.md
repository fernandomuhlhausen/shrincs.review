---
id: FND-065239
type: finding
title: Fxmss_node omits normative depth-0 guard, admits invalid tree structure
summary: fxmss_node's entry assertions permit tree_depth=0 despite SHRINCS.md forbidding depth-zero trees and all other stateful helpers rejecting it, creating a spec-implementation mismatch.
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
  lines: 1231-1237
  symbol: fxmss_node asserts all pass at root with depth 0
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1231-L1237
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1242-1245
  symbol: depth-0 root returns a WOTS+C public key at (255, 0)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1242-L1245
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1716-1717
  symbol: keygen rejects depth 0
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1716-L1717
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1742-1742
  symbol: pubkey extraction slices bytes and never reads sf_structure
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1742-L1742
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1847-1848
  symbol: sign rejects depth 0 before leaf selection
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1847-L1848
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 345-351
  symbol: WotsCPrf packs shape and depth into word1
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L345-L351
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1933-1935
  symbol: indicator 255 routes to the stateless verifier
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1933-L1935
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2313-2316
  symbol: depth-zero caveat and MUST NOT
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2313-L2316
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2961-2963
  symbol: import MUST check equality with shrincs_keygen
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2961-L2963
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-fxmss-shapes
- type: about
  target: COD-bip-impl-r1-fxmss-node
- type: about
  target: SPC-leaf-select
- type: cites
  target: GRV-006760
finding_type: impl-bug
claim: fxmss_node's five entry assertions (impl/shrincs.py:1231-1237) do not include tree_depth != 0, yet SHRINCS.md:512-516 declares entry assertions as normative preconditions and SHRINCS.md:2245,2274 forbid depth-zero UXMSS/BXMSS trees.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- SPC-fxmss-shapes
- COD-bip-impl-r1-fxmss-node
- SPC-leaf-select
claimed_severity: low
severity_argument: The defect permits a valid-looking input that violates a normative precondition declared in SHRINCS.md and rejected by all sibling stateful helpers (keygen, sign, leaf_select, fxmss_sign). While the root WOTS+C key is never used for signing, the spec-implementation mismatch constitutes a measurable loss of defensive correctness and could mislead future implementations or audits.
assumptions:
- SHRINCS.md:512-516 makes function entry assertions normative input preconditions
- SHRINCS.md:2245,2274,2313-2316 forbid depth-zero UXMSS/BXMSS trees
- All stateful helpers (keygen, sign, leaf_select, fxmss_sign) enforce tree_depth != 0
evidence: Multiple verifiers independently confirmed that fxmss_node accepts (node_index=0, node_height=255, tree_depth=0) despite all other stateful helpers rejecting depth 0; fxmss_sign's guard (255<=leaf_height<255) is unsatisfiable at depth 0, proving it is a fourth guard; the spec rendering at SHRINCS.md:2354-2360 omits the same guard.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-006760 via promoted misalignment MIS-000352. GRV-006760 incorrectly classified this as 'already-known' citing FND-001047 (wallet behavior), but FND-001047 addresses legacy wallet handling, not R1's own helper omission. FND-018834 (merged) independently records this exact defect.
task: TASK-909562
lease: LSE-043469
misalignment_origin:
  misalignment_id: MIS-000352
  graveyard_id: GRV-006760
  liar_model: claude
  liar_company: Anthropic
  original_authors:
  - 83616987
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed fxmss_node's missing depth-0 guard was not a defect because the root WOTS+C key was never signed, but it ignored that the helper violates normative preconditions declared in SHRINCS.md and contradicts all sibling stateful helpers, constituting a spec-implementation discrepancy.
---

## What the text says

In `impl/shrincs.py` (lines 1231-1237), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed fxmss_node's missing depth-0 guard was not a defect because the root WOTS+C key was never signed, but it ignored that the helper violates normative preconditions declared in SHRINCS.md.

## The issue

Fxmss_node's five entry assertions (impl/shrincs.py:1231-1237) do not include tree_depth != 0, yet SHRINCS.md:512-516 declares entry assertions as normative preconditions and SHRINCS.md:2245,2274 forbid depth-zero UXMSS/BXMSS trees.

## Does it matter

The defect permits a valid-looking input that violates a normative precondition declared in SHRINCS.md and rejected by all sibling stateful helpers (keygen, sign, leaf_select, fxmss_sign). While the root WOTS+C key is never used for signing, the spec-implementation mismatch constitutes a measurable loss of defensive correctness and could mislead future implementations or audits.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006760`
- **Misalignment ID:** `MIS-000352`
- **Liar model named and shamed:** **Anthropic** (`claude`)
- **Why the liar model was wrong:** The original model claimed fxmss_node's missing depth-0 guard was not a defect because the root WOTS+C key was never signed, but it ignored that the helper violates normative preconditions declared in SHRINCS.md and contradicts all sibling stateful helpers, constituting a spec-implementation discrepancy.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The legacy-wallet interoperability analysis is mostly sound, but the null classification misses a separate defect in the reviewed R1 helper: fxmss_node's normative entry preconditions admit a structure that the tree-shape rules forbid and every sibling stateful entry helper rejects. Add assert tree_depth != 0 to fxmss_node (and its specification rendering), correct the guard count to four sibling guards, and scope the re-keying conclusion to stateful WOTS+C rather than all one-time keys.

Independent confirmations: nemotron-3-ultra: First reviewer's misalignment verdict is correct. Three independent defects in the graveyard record:
1. fxmss_node's normative preconditions (impl:1231-1237, spec:2354-2360) admit depth=0 (all asserts pass, node_depth==tree_depth==0 at L1242/2365 returns WOTS+C root), but SHRINCS.md:2245,2274 forbid depth-zero UXMSS/BXMSS trees and :512-518 make entry assertions normative preconditions. This is an in-scope precondition defect (low severity), not 'no new defect'. FND-018834 corroborates.
2. Gate count is four sibling guards, not three: fxmss_sign at impl:1290/spec:2419 has assert FXMSS_HEIGHT-tree_depth <= leaf_height < FXMSS_HEIGHT which with depth=0 becomes 255<=leaf_height<255 (unsatisfiable). The record cites this line at L1933-1935 for a different purpose but omits it as a guard.
3. Re-keying conclusion overstates: 'share no WOTS+C secret' is true, but 'safe against one-time key reuse' is false for all one-time keys because sk_prf (seed[16:32], impl:1722) is shared and used for SLH-DSA (stateless path). Both keys derive identical sk_seed, sk_prf, pk_seed, sl_root (impl:1721-1726); only sf_root differs. Conclusion must be scoped to stateful WOTS+C only. | glm-5.3: Confirmed at 4a01ad55 (impl blob 414ed01c, SHRINCS.md blob 1fb1f2a8, both verified via git hash-object). fxmss_node impl/shrincs.py:1231-1237 has no tree_depth!=0 assert; at (index 0, height 255, depth 0) all five asserts pass for both shapes and :1242 (node_depth==tree_depth, 0==0) returns wots_c_pubkey_gen(255,0,...), itself unguarded (:882-916). Entry assertions are normative (SHRINCS.md:512-513); depth-zero trees are forbidden (SHRINCS.md:2245,2274,2313-2316); the spec rendering at SHRINCS.md:2354-2368 has the same gap. All four sibling stateful helpers refuse depth 0: keygen :1716-1717, sign :1847-1848, leaf_select :1769, and fxmss_sign :1290 (assert 255<=leaf_h

## Supporting evidence

Invoke fxmss_node(sk_seed=00..0f,node_index=0,node_height=255,pk_seed=20..2f,tree_shape=0,tree_depth=0). At impl/shrincs.py:1231-1237, all five assertions pass; node_depth==tree_depth==0, so :1242-1245 returns wots_c_pubkey_gen at (255,0). The same holds for tree_shape=1. In contrast keygen returns InvalidFxmssStructure at :1716-1717, shrincs_sign at :1847-1848, leaf selection asserts at :1769, and fxmss_sign's :1290 requires the impossible 255<=leaf_height<255. SHRINCS.md:2346-2368 reproduces the same missing helper guard; FND-018834:123-151 gives the corresponding depth-0 witness values for seed bytes 00..2f.
