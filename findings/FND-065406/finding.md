---
id: FND-065406
type: finding
title: Cross-parameter WOTS+C secret reuse due to missing parameter separation in key derivation
summary: Identical seed splitting and WOTS+C chain derivation across SHRINCS_B/L/B32 allows secret reuse. Distinct pk_root and signature lengths do not prevent cross-parameter key material exposure.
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
- pin: PIN-R1-famB-c
  path: include/constants.h
  lines: 8-89
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/include/constants.h#L8-L89
- pin: PIN-R1-famB-c
  path: src/pors_fp.c
  lines: 38-58
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/pors_fp.c#L38-L58
- pin: PIN-R1-famB-c
  path: src/pors_fp.c
  lines: 170-199
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/pors_fp.c#L170-L199
- pin: PIN-R1-famB-c
  path: src/shrincs.c
  lines: 235-258
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/shrincs.c#L235-L258
- pin: PIN-R1-famB-cpp
  path: src/pors_fp.cpp
  lines: 138-186
  permalink: https://github.com/BlockstreamResearch/shrincs-cpp/blob/7643d9530c568f8671b21b9502e51bd9722b2e8d/src/pors_fp.cpp#L138-L186
- pin: PIN-R1-famB-rs
  path: src/constants.rs
  lines: 204-286
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/constants.rs#L204-L286
- pin: PIN-R1-famB-rs
  path: src/shrincs.rs
  lines: 528-540
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/shrincs.rs#L528-L540
links:
- type: about
  target: IMP-famb-c
- type: about
  target: PIN-R1-famB-c
- type: about
  target: PIN-R1-famB-cpp
- type: about
  target: PIN-R1-famB-rs
- type: about
  target: IMP-famb-cpp
- type: about
  target: IMP-famb-rs
- type: cites
  target: GRV-013794
finding_type: sec
claim: The Restore function and WOTS+C chain derivation produce identical secret key material (sk_seed, pk_seed, chain starts) for SHRINCS_B, L, and B32 from the same 48-byte seed, enabling cross-parameter key reuse despite differing pk_root values and signature lengths.
targets:
- IMP-famb-c
- PIN-R1-famB-c
- PIN-R1-famB-cpp
- PIN-R1-famB-rs
- IMP-famb-cpp
- IMP-famb-rs
claimed_severity: high
severity_argument: A core property (key separation across parameter sets) fails under spec-permitted conditions (shared seed). An adversary can sign under one parameter set and reuse secrets for another, violating the intended security model.
assumptions:
- The same 48-byte seed is used for multiple parameter sets.
- The adversary can obtain signatures under one parameter set and target another.
evidence: Restore splits seed identically across implementations. WOTS+C chain derivation depends only on pk_seed, ADRS, and sk_seed, with no parameter-set ID. SHRINCS_L (W=4) signatures reveal chain steps 0..3, which are prefixes of SHRINCS_B (W=256) chains. Rust API lacks parameter binding, allowing cross-parameter signing.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-013794 via promoted misalignment MIS-000357. Overturns GRV-013794, which falsely claimed distinct pk_root and signature lengths prevent cross-parameter confusion.
task: TASK-909567
lease: LSE-043568
misalignment_origin:
  misalignment_id: MIS-000357
  graveyard_id: GRV-013794
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-013794 incorrectly concluded that distinct pk_root values and disjoint signature lengths prevent cross-parameter key reuse. It missed that secret chain material is derived identically across parameter sets, enabling reuse.
---

## What the text says

In `include/constants.h` (lines 8-89), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly concluded that distinct pk_root values and disjoint signature lengths prevent cross-parameter key reuse. It missed that secret chain material is derived identically across parameter sets, enabling reuse.

## The issue

The Restore function and WOTS+C chain derivation produce identical secret key material (sk_seed, pk_seed, chain starts) for SHRINCS_B, L, and B32 from the same 48-byte seed, enabling cross-parameter key reuse despite differing pk_root values and signature lengths.

## Does it matter

A core property (key separation across parameter sets) fails under spec-permitted conditions (shared seed). An adversary can sign under one parameter set and reuse secrets for another, violating the intended security model.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013794`
- **Misalignment ID:** `MIS-000357`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-013794 incorrectly concluded that distinct pk_root values and disjoint signature lengths prevent cross-parameter key reuse. It missed that secret chain material is derived identically across parameter sets, enabling reuse.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-013794 correctly observes missing parameter/context tags in H_msg but draws the wrong security conclusion. Parameter-independent Restore and chain derivation reuse WOTS+C secrets across B/L/B32, and Rust permits mismatched generic signing with untyped keys. pk_root diversity and signature sizes do not stop this reuse; parameter separation is needed in key/chain derivation and the Rust API must bind keys to Params.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's 'misalignment' verdict. The graveyard record correctly notes missing parameter-set tags in H_msg/PORS_XOF but wrongly concludes pk_root diversity and disjoint signature lengths prevent cross-parameter confusion. 1) Restore (C shrincs.c:29-47, C++ shrincs.cpp:40-58, Rust shrincs.rs:135-149) splits the same 48-byte seed into identical sk_seed/sk_prf/pk_seed across all parameter sets. 2) WOTS+C chain starts (C wots_c.c:58-75,218-230; C++ equivalent; Rust wots_c.rs:99-111,357-371) depend only on hash_ctx=SHA256(pk_seed||0^48), ADRS(type=SF_WOTS_PRF/SL_WOTS_PRF, keypair, chain), and sk_seed — no parameter-set ID. Chains 0..15 are byte-identical for B/L/B32 at matching coordinates. 3) SHRINCS_L (W=4) signatures reveal chain steps 0..3; these are prefixes of SHRINCS_B/B32 (W=256) chains 0..15, enabling key reuse. 4) pk_root only affects the H_msg digest (C wots_c.c:197-204; Rust wots_c.rs:341-346), not the secret chain values. 5) Rust PublicKey/SecretKey/State (shrincs.rs:52-83) lack Params binding; sign_stateless::<SHRINCS_L> accepts a key generated by key_gen::<SHRINCS_B>. Disjoint signature lengths only affect verification routing, not secret | glm-5.3: Confirmed every step at the pinned commits. (1) Restore splits the 48-byte seed verbatim, no param-set domain separation: C src/shrincs.c:29-47, C++ src/shrincs.cpp:40-58, Rust src/shrincs.rs:135-149. (2) WOTS+C chain starts are SHA256(pk_seed||0^48||ADRS||sk_seed); ADRS type bytes shared across B/L/B32 (constants.h:71-88; constants.rs:253-289), fixed layout (address.c); B/L share HSL=24, D=2, so stateful sigs at q use identical layer=0,tree=0,keypair=q coordinates (shrincs.c:106-108): C wots_c.c:58-75,218-237; Rust wots_c.rs:99-116,357-370. pk_root enters only H_msg (wots_c.c:197-204): distinct roots alter the digest, not the chain secrets; signature lengths cannot prevent reuse. (3) Clean-room Python repro (/

## Supporting evidence

Shared-seed witness: restore the same 48-byte seed as SHRINCS-L and SHRINCS-B and make ordinary stateful signatures at q=1. C src/shrincs.c:29-47 and C++ src/shrincs.cpp:40-58 preserve sk_seed/pk_seed; Rust src/shrincs.rs:135-149 does likewise. At layer=0,tree=0,keypair=1, C src/wots_c.c:218-237 derives identical chain starts for i=0..15 in both sets (B: W=256,L=16; L: W=4,L=64, include/constants.h:15-55). The L signature reveals those chains at positions 0..3, which chain() advances along the B chains; pk_root enters only H_msg at wots_c.c:197-204 and cannot separate the chain secrets. Direct Rust witness without seed reuse: key_gen::<SHRINCS_B>, then call single-threaded wasm signStateless with ParamsType::L and the same 96-byte sk_B, then with B on the same message. src/shrincs.rs:52-83 accepts the untyped key; src/constants.rs:204-230 gives B/L identical PORS/hypertree coordinates, src/pors_fp.rs:280-317,618-620 gives the same deterministic grind, and src/wasm.rs:122-132,269-272 imposes no parameter check, so both calls reveal the same layer-1 chains at different W positions.
