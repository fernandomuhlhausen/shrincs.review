---
id: FND-065360
type: finding
title: Two bundled reference signers omit reserved FXMSS shape validation, routing to stateless fallback
summary: GSR and Rue reference implementations lack shape validation for reserved FXMSS bytes 0x02..0xff, causing them to route to SLH-DSA stateless fallback instead of rejecting, contradicting spec and other implementations.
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
  symbol: key-integrity MUSTs on import and signing
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2960-L2963
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3195-3212
  symbol: shrincs_sign structure rejection before stateless branch
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3195-L3212
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1714-1719
  symbol: shrincs_keygen shape check
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1714-L1719
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1845-1858
  symbol: shrincs_sign shape check before stateless fallback
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1845-L1858
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 168-174
  symbol: Structure::from_bytes
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L168-L174
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 433-443
  symbol: SecretKey::from_bytes import gate
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L433-L443
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 560-595
  symbol: sign_with_limit taking validated &SecretKey
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L560-L595
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 125-176
  symbol: ShrincsSigner::stateless and ShrincsSigner::new
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L125-L176
- pin: PIN-R1-net-node
  path: test/functional/test_framework/crypto/shrincs.py
  blob: 7077d4e78af987a3c97d4c58acf4e73be20c3ff8
  lines: 1771-1792
  symbol: test-framework shrincs_sign shape check before stateless path
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/test/functional/test_framework/crypto/shrincs.py#L1771-L1792
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 129-135
  symbol: Structure::from_bytes
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L129-L135
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 280-312
  symbol: Shrincs::sign_with_limit
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L280-L312
- pin: PIN-R1-impl-yuvadm
  path: src/keygen.rs
  lines: 36-44
  symbol: TreeStructure::from_bytes
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/keygen.rs#L36-L44
- pin: PIN-R1-impl-yuvadm
  path: src/sign.rs
  lines: 172-201
  symbol: sign_with_max_balanced_depth
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/sign.rs#L172-L201
- pin: PIN-R1-impl-mpc
  path: shrincs/src/stateful.rs
  lines: 12-25
  symbol: 'Structure { balanced: bool, depth: u8 }'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/stateful.rs#L12-L25
- pin: PIN-R1-impl-mpc
  path: node/src/op.rs
  lines: 60-68
  symbol: Op::decode w[2] <= 1 shape check
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/op.rs#L60-L68
- pin: PIN-R1-impl-flockroot
  path: src/signer.rs
  lines: 35-60
  symbol: StatefulSecretKey::parse
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/signer.rs#L35-L60
links:
- type: about
  target: SPC-shrincs-keys
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-000437
finding_type: impl-bug
claim: The GSR (impl/shrincs.py) and Rue (reference/shrincs.py) bundled reference signers, when called with sk[64] in 0x02..0xff, perform no shape validation and fall through to slh_dsa_sign, violating the spec's MUST reject requirement.
targets:
- SPC-shrincs-keys
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-wallet
- PIN-R1-net-node
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-yuvadm
- PIN-R1-impl-mpc
- PIN-R1-impl-flockroot
- SPC-fxmss-shapes
- IMP-bip-impl
- IMP-net-wallet
- IMP-impl-appliedpqc
- IMP-impl-yuvadm
- IMP-impl-mpc
- IMP-impl-flockroot
claimed_severity: medium
severity_argument: This is a spec discrepancy where two reference implementations deviate from the mandated validation, creating a potential interoperability and security-margin issue. While the Rust drivers for these projects correctly reject, the bundled Python references do not, creating a mixed implementation result.
assumptions:
- The pinned commits for GSR and Rue are accurate.
- The Python reference modules are indeed used for signing in these projects as evidenced by imports and test fixtures.
evidence: GSR's impl/shrincs.py lines 1480-1493 and Rue's reference/shrincs.py lines 1668-1681 show no shape check; shrincs_sf_leaf_select returns None for reserved shapes, leading to slh_dsa_sign. Both are imported and used for signing in their respective projects.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-000437 via promoted misalignment MIS-000010. Overturns GRV-000437 which falsely claimed uniform rejection across all shipped Family-A signers and misclassified GSR/Rue as verifier-only.
task: TASK-907047
lease: LSE-034802
misalignment_origin:
  misalignment_id: MIS-000010
  graveyard_id: GRV-000437
  liar_model: gemini-4-carbon-high
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-000437 claimed 'every shipped Family-A signer rejects reserved FXMSS shape bytes' and classified GSR/Rue as 'verifier-only'. Both claims are false; the bundled Python references lack validation and are used for signing.
---

## What the text says

In `SHRINCS.md` (lines 2960-2963), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'every shipped Family-A signer rejects reserved FXMSS shape bytes' and classified GSR/Rue as 'verifier-only'. Both claims are false; the bundled Python references lack validation and are used for.

## The issue

The GSR (impl/shrincs.py) and Rue (reference/shrincs.py) bundled reference signers, when called with sk[64] in 0x02..0xff, perform no shape validation and fall through to slh_dsa_sign, violating the spec's MUST reject requirement.

## Does it matter

This is a spec discrepancy where two reference implementations deviate from the mandated validation, creating a potential interoperability and security-margin issue. While the Rust drivers for these projects correctly reject, the bundled Python references do not, creating a mixed implementation result.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-000437`
- **Misalignment ID:** `MIS-000010`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-000437 claimed 'every shipped Family-A signer rejects reserved FXMSS shape bytes' and classified GSR/Rue as 'verifier-only'. Both claims are false; the bundled Python references lack validation and are used for signing.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV conclusion of uniform rejection across every shipped Family-A signer is wrong. Two pinned repositories contain reference signing entry points that route sk[64] in 0x02..ff to SLH-DSA instead of rejecting before fallback. The narrower table for the seven enumerated high-level/current signers can remain, but the classification of GSR and Rue as verifier-only and the 'only depth=0 splits' conclusion must be corrected to a mixed implementation result.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict of 'misalignment' is correct. GRV-000437 claims 'every shipped Family-A signer rejects reserved FXMSS shape bytes 0x02..=0xff before reaching the stateless fallback' and classifies PIN-R1-impl-gsr and PIN-R1-impl-rue as 'verifier-only and never parse sf_structure' (GRV-000437.md:141). Both claims are false. In PIN-R1-impl-gsr (commit 83ec6cc), impl/shrincs.py:1480-1493 has no shape check; shrincs_sf_leaf_select returns None for reserved shapes (L1435-1437), causing shrincs_sign to fall through to slh_dsa_sign at L1491-1493. This module is imported by gsr/verifiers.py:30-34 and called for signing by gsr/fixtures.py:72-76. In PIN-R1-impl-rue (commit fd73234), reference/shrincs.py:1668-1681 has identical behavior: no shape validation, shrincs_sf_leaf_select returns None for unknown shapes (L1623-1625), routing to stateless fallback at L1679-1681. The Rue README.md:20 identifies this as 'That reference, pinned'. While Rue's Rust driver (keys.rs:217) does reject reserved shapes at import via TreeConfig::from_bytes, the bundled Python reference does not. The GRV's universal claim and verifier-only classification are incorrect. | glm-5.3: Confirmed at the pinned commits. PIN-R1-impl-gsr (83ec6cc7): impl/shrincs.py shrincs_sign L1480-1493 has no shape check (only len==82); shrincs_sf_leaf_select returns None for state_ctr=None (L1416-1417) and unknown shape (L1435-1437), so sk[64]=0x02 reaches slh_dsa_sign at L1493 (keygen's L1379 assert is the only gate). Live shipped code, not a dead file: gsr/verifiers.py L30-34 imports it; gsr/fixtures.py L62-76 keys and signs via ref.shrincs_sign; measure.py L103/L112 and test_verifiers.py L163/L172/L183 sign statelessly through it. PIN-R1-impl-rue (fd732341): reference/shrincs.py L1668-1681 same unvalidated path, L1604-1625 None paths; README.md L19-20 pins that reference; its Rust driver does reject r

## Supporting evidence

At PIN-R1-impl-gsr commit 83ec6cc7f2028736796c44b8cb67019930792ebb, take any otherwise valid 82-byte key, set byte 64 to 0x02, and call impl/shrincs.py::shrincs_sign(message, b'', sk, None, None). Lines 1480-1488 perform no shape check; lines 1416-1417 return None and 1490-1493 invoke slh_dsa_sign. An integer counter also reaches None for unknown shape at 1435-1437. The module is imported by gsr/verifiers.py:30-34 and called for signing by gsr/fixtures.py:62-75. Independently, at PIN-R1-impl-rue commit fd732341731364bc2963dcf75276d983432d0a45, reference/shrincs.py:1668-1681 plus 1604-1625 gives the identical counterexample for state_ctr=None or an unknown shape. Rue README.md:19-20 identifies this bundled reference. Static paths suffice; no upstream execution is needed.
