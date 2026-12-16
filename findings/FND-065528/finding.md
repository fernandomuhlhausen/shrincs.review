---
id: FND-065528
type: finding
title: The prior analysis overestimates graft-search cost by ~2^9 due to invalid subtree assumption
summary: The record incorrectly assumes graft candidates require full height-9 subtrees, but the verifier accepts arbitrary 16-byte siblings and hashes them directly, reducing graft cost to ~2^29 per candidate and shifting dominance thresholds from ~38 to ~29–46 depending on layer.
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
  lines: 1079-1100
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1079-L1100
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1105-1138
  symbol: PRF_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1105-L1138
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2803-2818
  symbol: slh_dsa_digest_message
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2803-L2818
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2824-2876
  symbol: slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2824-L2876
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3024-3069
  symbol: shrincs_keygen
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3024-L3069
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3357-3365
  symbol: Computation Faults
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3357-L3365
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 242-269
  symbol: ShrincsSigner::sign_message
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L242-L269
- pin: PIN-R1-net-wallet
  path: src/shrincs/mod.rs
  blob: 0eeab3a3b5d69661575eb517de06d19e8496aac3
  lines: 139-160
  symbol: seed_from_xprv
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/mod.rs#L139-L160
- pin: PIN-R1-net-wallet
  path: examples/p2mr_signet.rs
  blob: 31dd1b092a5ea646e38bfa31f990ca9b59903115
  lines: 225-232
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L225-L232
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 491-532
  symbol: keygen, keygen_with_limit
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L491-L532
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 73-112
  symbol: keygen
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L73-L112
- pin: PIN-R1-impl-mpc
  path: ff4/src/party.rs
  lines: 420-431
  symbol: Party::random_secret
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/party.rs#L420-L431
links:
- type: about
  target: SPC-prfs
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: SPC-keygen-inputs
- type: about
  target: SPC-computation-faults
- type: cites
  target: GRV-020568
finding_type: math
claim: GRV-020568 states that graft-search cost is ~2^38 per candidate and that the sk_prf search no longer dominates below about e=38; in reality, xmss_pubkey_from_sig hashes caller-supplied authentication-path siblings without subtree validation, so a one-leaf graft with arbitrary lower siblings and a grindable top sibling yields median cost ~2^29, making the sk_prf search dominate only for e ≲ 29 (k=2..4), ~37 (k=1), ~46 (k=0).
targets:
- SPC-prfs
- PIN-R1-bip
- PIN-R1-net-wallet
- PIN-R1-impl-mpc
- SPC-keygen-inputs
- SPC-computation-faults
claimed_severity: medium
severity_argument: The error is a substantive miscalculation of a core attack cost parameter (graft-search work) that changes the per-layer cost structure and the threshold where sk_prf search dominates. It does not break unforgeability (attack still requires leaked sk_prf and fault), but it misrepresents the security margin and could mislead implementation or parameter decisions.
assumptions:
- The verifier code at PIN-R1-bip (SHRINCS/shrincs-bip@4a01ad55) is the canonical reference for R1.
- Authentication-path siblings in the signature are raw 16-byte values supplied by the prover, with no structural validation required by the verifier.
- An attacker with sk_prf can forge a WOTS-TW signature at a chosen leaf and independently grind the top authentication sibling to match a target root.
evidence: Multiple independent verifiers confirm that xmss_pubkey_from_sig hashes caller-supplied siblings directly via H without subtree validation; clean-room arithmetic and FND-001619 corroborate the corrected graft cost of ~2^29 for layers k=2..4, ~2^37 for k=1, ~2^46 for k=0, invalidating the record's 2^38 estimate and resulting thresholds.
finder_confidence: 0.97
prior_art: Overturns graveyard record GRV-020568 via promoted misalignment MIS-000783. GRV-020568 is the misaligned graveyard record; FND-001619 independently reports the same corrected layer costs (~2^28.9 for k=2..4, ~2^37 for k=1), confirming the MIS but not covering the threshold misstatement in GRV-020568.
task: TASK-910399
lease: LSE-050715
misalignment_origin:
  misalignment_id: MIS-000783
  graveyard_id: GRV-020568
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 265734969
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model assumed each graft candidate required building a full height-9 subtree (~2^38 work), but the verifier accepts arbitrary sibling bytes and hashes them directly, so only one H call per candidate is needed, reducing the median graft search to ~2^29.
---

## What the text says

In `SHRINCS.md` (lines 1079-1100), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model assumed each graft candidate required building a full height-9 subtree (~2^38 work), but the verifier accepts arbitrary sibling bytes and hashes them directly, so only one H call per.

## The issue

The prior analysis states that graft-search cost is ~2^38 per candidate and that the sk_prf search no longer dominates below about e=38; in reality, xmss_pubkey_from_sig hashes caller-supplied authentication-path siblings without subtree validation, so a one-leaf graft with arbitrary lower siblings and a grindable top sibling yields median cost ~2^29, making the sk_prf search dominate only for e ≲ 29 (k=2..4), ~37 (k=1), ~46 (k=0).

## Does it matter

The error is a substantive miscalculation of a core attack cost parameter (graft-search work) that changes the per-layer cost structure and the threshold where sk_prf search dominates. It does not break unforgeability (attack still requires leaked sk_prf and fault), but it misrepresents the security margin and could mislead implementation or parameter decisions.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020568`
- **Misalignment ID:** `MIS-000783`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** The original model assumed each graft candidate required building a full height-9 subtree (~2^38 work), but the verifier accepts arbitrary sibling bytes and hashes them directly, so only one H call per candidate is needed, reducing the median graft search to ~2^29.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record's cost table and the threshold 'below about 38 the sk_prf search no longer dominates' are false. It prices a full height-9 subtree per graft candidate. A one-leaf graft with arbitrary authentication-path siblings is sufficient for a chosen target, and each candidate root costs one H call. This lowers the graft term from about 2^38 to about 2^29 and changes the per-layer totals and thresholds. The attack still needs a weak/leaked sk_prf and a fault, so the record's outside-model/no-R1-defect conclusion is not itself refuted.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that GRV-020568 overstates the graft-search cost. In xmss_pubkey_from_sig (PIN-R1-bip impl/shrincs.py L1117-L1123), the verifier hashes each authentication-path sibling directly via H without checking it is a valid subtree root. An attacker who knows sk_prf can: (1) produce a valid WOTS-TW signature at the faulted leaf (forging the message digest to dominate the two revealed chain values, median 2^-29.3 per the record's own recount); (2) supply arbitrary 16-byte values for the 8 lower siblings; (3) vary only the top sibling (k=8) until the final root matches the target. Each candidate root costs one H call, so the median graft search is ~2^29 H, not ~2^38. The corrected per-layer totals are ~2^29 for k=4,3; ~2^29.4 for k=2; ~2^37 for k=1; ~2^46 for k=0. The 'below about 38' threshold becomes ~29 (k=2..4), ~37 (k=1), ~46 (k=0). FND-001619 independently confirms ~2^28.9 for layers 2-4 and ~2^37 for layer 1. The record's outside-model/no-R1-defect conclusion still holds (attack requires weak/leaked sk_prf and a fault), but its cost table and threshold are incorrect. | kimi-k3.1-pro: At 4a01ad5, PIN-R1-bip/impl/shrincs.py:1112-1125 computes an XMSS root from supplied WOTS bytes plus nine raw 16-byte siblings; hypertree_verify only compares the final root (:1195-1201), so no sibling must be a valid subtree. H is one hash (:464-478). Fixing one known leaf and eight lower siblings and varying auth[8] therefore samples each candidate root with one H. Chain recovery at :815-823 lets the forged WOTS signature recover the same upper key/root. My clean-room model verified both properties. The record's own median forgeable fraction 2^-29.3 (GRV-020568.md:251-264) then gives about 2^29 graft work, invalidating its 2^38 estimate at :180-196. Including routin

## Supporting evidence

Pinned paths: PIN-R1-bip impl/shrincs.py L1084-1123 (xmss_pubkey_from_sig hashes caller-supplied sibling bytes without validating them), L464-475 (H), L1579-1589 (digest/path indices), L1130-1165 (hypertree layers). Counterexample for a faulted layer-k key, k>=1: (1) grind the target's R until its digest routes through that key, 2^(9(5-k)) trials; (2) read the target's layer-(k-1) leaf index from the digest; (3) generate one WOTS leaf at that index, choose arbitrary lower siblings, and vary only the top sibling, computing each candidate graft root with one H; (4) after a median about 2^29 candidates the root's WOTS-TW digits dominate the two revealed values, so the leaked chain values sign it, while the valid WOTS signature recovers the same upper-layer key and leaves the honest root unchanged. Total about 2^e + 2^(9(5-k)+1) + 2^29 hash calls: k=1 gives about 2^37, k=2 about 2^29.4, k=3,4 about 2^29. FND-001619 (findings/FND-001619/finding.md, sections 1-2) reports the same cheaper layer costs.
