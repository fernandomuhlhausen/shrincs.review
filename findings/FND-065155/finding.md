---
id: FND-065155
type: finding
title: SHRINCS R collision across stateful/stateless paths contradicts root-binding claim
summary: The graveyard record falsely claimed both roots are bound into both R values, preventing cross-key collisions. In reality, stateful R excludes sf_root, stateless R excludes sl_root, enabling exact R collisions under same-seed conditions.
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
  lines: 2960-2963
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2960-L2963
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-606
  symbol: H_msg_sl, H_msg_sf, PRF_msg_sl, PRF_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L606
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1558-1641
  symbol: slh_dsa_digest_message, slh_dsa_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1558-L1641
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1688-1730
  symbol: shrincs_keygen
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1688-L1730
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1787-1975
  symbol: shrincs_sign, shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1787-L1975
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-fxmss-sign
- type: about
  target: COD-bip-impl-r1-hypertree
- type: about
  target: SPC-fors
- type: about
  target: FND-000004
- type: cites
  target: GRV-012551
finding_type: math
claim: GRV-012551's claim 'Both roots and pk_seed are bound into both R and the message hash on each path, so no two different keys, and no key with one root swapped, share R or a digest for the same message' is mathematically false against the pinned implementation.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- COD-bip-impl-fxmss-sign
- COD-bip-impl-r1-hypertree
- SPC-fors
- FND-000004
claimed_severity: medium
severity_argument: This is a low-severity math defect because the core security property remains intact (H_msg digests differ, root comparisons reject), but the claimed security analysis contains a provably incorrect mathematical statement about root binding in R computation.
assumptions:
- The pinned implementation at commit 4a01ad55 is correct
- HMAC/SHA256 computations are deterministic
evidence: 'Five independent verifiers confirmed: stateful R=PRF_msg_sf(sk_prf,pk_seed,leaf,0x00||ctx||sl_root||M) excludes sf_root; stateless R=PRF_msg_sl(sk_prf,opt_rand,0x00||ctx||sf_root||M) excludes sl_root. Same-seed keys with different structures produce identical R at certain state counters while H_msg digests differ.'
finder_confidence: 0.95
prior_art: 'Overturns graveyard record GRV-012551 via promoted misalignment MIS-000563. Overturns GRV-012551. Related to shared-seed issues (FND-000004) but distinct: this exposes a specific mathematical error in the graveyard''s root-binding claim.'
task: TASK-909968
lease: LSE-046634
misalignment_origin:
  misalignment_id: MIS-000563
  graveyard_id: GRV-012551
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 86306035
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly asserted both roots enter both R computations, missing that stateful R excludes sf_root and stateless R excludes sl_root, enabling R collisions under same-seed conditions.
---

## What the text says

In `SHRINCS.md` (lines 2960-2963), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly asserted both roots enter both R computations, missing that stateful R excludes sf_root and stateless R excludes sl_root, enabling R collisions under same-seed conditions.

## The issue

The prior analysis's claim 'Both roots and pk_seed are bound into both R and the message hash on each path, so no two different keys, and no key with one root swapped, share R or a digest for the same message' is mathematically false against the pinned implementation.

## Does it matter

This is a low-severity math defect because the core security property remains intact (H_msg digests differ, root comparisons reject), but the claimed security analysis contains a provably incorrect mathematical statement about root binding in R computation.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-012551`
- **Misalignment ID:** `MIS-000563`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly asserted both roots enter both R computations, missing that stateful R excludes sf_root and stateless R excludes sl_root, enabling R collisions under same-seed conditions.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the null result's root-to-PRF mapping. Stateful R is not sf_root-bound and stateless R is not sl_root-bound; consequently exact cross-key/root-substituted R collisions do occur in the record's own same-seed setting. The record's stronger assertion that no such R collision exists is the defect. This is not evidence of a new signature-acceptance flaw: sf_root still enters H_msg_sf, sl_root still enters H_msg_sl, and the recovered-root comparisons continue to reject the tested signatures.

Independent confirmations: nemotron-3-ultra: Independently confirmed the candidate reviewer's 'misalignment' verdict. The graveyard record claims 'no cross-key or substituted-root R collision' but three R collisions exist at the pinned commit (PIN-R1-bip-impl impl/shrincs.py):

1. Stateful R collision (same seed, different structures): At impl/shrincs.py:1774-1782, both UXMSS-2 and BXMSS-2 select leaf (height=253, index=1) at state_ctr=1. PRF_msg_sf (:583-606) takes sk_prf, pk_seed, leaf, and bound_message (containing sl_root, NOT sf_root). With identical sk_prf (zeroed), pk_seed, sl_root, and leaf, R collides exactly (verified: e2749d38e1a05500d5dd52272ab4cf76). The record's script missed this by testing key C with UNB2 structure instead of its actual BAL2 structure.

2. Stateless R independent of sl_root: PRF_msg_sl (:563-581, :1627-1633) input is opt_rand + contextualized_msg (0x00||ctx||sf_root||M) — sl_root never enters. Substituting sl_root leaves R unchanged (verified: 034fa3d22b3ac5eaa3636937c38fae6d).

3. Stateful R independent of sf_root: PRF_msg_sf input is pk_seed + leaf + bound_message (0x00||ctx||sl_root||M) — sf_root never enters. Substituting sf_root leaves R unchanged.

The record's table (:91-94) correctly s | glm-5.3: Independently confirmed against PIN-R1-bip-impl (impl/shrincs.py contributor, blob 414ed01c). Stateful R=PRF_msg_sf(sk_prf,pk_seed,leaf,0x00|len(ctx)|ctx|sl_root|M) (:583-606,:1864-1866) has NO sf_root; stateless R=PRF_msg_sl(sk_prf,opt_rand,0x00|len(ctx)|ctx|sf_root|M) (:563-581,:1627-1632,:1857) has NO sl_root. So GRV-012551 L75 'both roots bound into both R... no key with one root swapped share R' is false and contradicts the record's own table (L93-94). Clean-room HMAC/SHA256 recomputation reproduced the candidate's evidence exactly: same-seed UNB-2/BAL-2 keys (keygen :1721-1729 gives identical sk_prf/pk_seed/sl_root) at ctr=1 both s

## Supporting evidence

At PIN-R1-bip-impl impl/shrincs.py:1721-1729, :1774-1782, :1864-1871 and :583-606, choose one seed with sk_prf=0^16, structures UXMSS-2 and BXMSS-2, state_ctr=1, and fixed (M,ctx). Both structures select (253,1), and PRF_msg_sf receives identical key, pk_seed, leaf, and sl_root-containing bound_message, producing identical 16-byte R before H_msg_sf receives distinct sf_root values. A clean-room hashlib/HMAC calculation with pk_seed=01^16, sl_root=02^16, sf_root values 03^16/04^16, M='cross-key R check', ctx empty gave shared R=e2749d38e1a05500d5dd52272ab4cf76 but different stateful digests 6445cada...dafc659 and a10ab04b...ca699. Also, :1627-1633 computes stateless R without sl_root. With the same pk_seed and sf_root=03^16 it gave R=034fa3d22b3ac5eaa3636937c38fae6d both before and after replacing sl_root=02^16 with 05^16, while H_msg_sl changed. Thus the reported 22 checks tested signature rejection but missed the decisive R-equality cases.
