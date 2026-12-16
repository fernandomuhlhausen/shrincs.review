---
id: FND-065279
type: finding
title: Tripwire eviction heuristic falsely evicts consensus-valid P2A transactions under -acceptnonstdtxn=1
summary: The MaySpendP2MREccLeaf detector is shape-only and matches P2A witnesses with a 33-byte control block ending in 0xc4/0xc5. Under -acceptnonstdtxn=1, these transactions enter mempool, are evicted at tripwire, but remain consensus-valid.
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
- pin: PIN-R1-net-node
  path: src/script/p2mr.cpp
  blob: 278cd0967b1820b5cfd21f2438c3ae7f04743952
  lines: 45-60
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/p2mr.cpp#L45-L60
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 1136-1142
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L1136-L1142
- pin: PIN-R1-net-node
  path: src/policy/policy.h
  blob: a852f6290f7189660cb31a3e8ad2690700d4e897
  lines: 118-131
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.h#L118-L131
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 3130-3142
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L3130-L3142
links:
- type: about
  target: COD-net-node-tripwire-eviction
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-checksig
- type: cites
  target: GRV-000755
finding_type: discrepancy
claim: Under -acceptnonstdtxn=1 on regtest, a consensus-valid P2A spend with witness [empty, 33-byte 0xc5...] enters mempool, matches MaySpendP2MREccLeaf shape heuristic, and is evicted at tripwire, contradicting GRV-000755's claim that only genuine P2MR ECC spends are evicted.
targets:
- COD-net-node-tripwire-eviction
- PIN-R1-net-node
- COD-net-node-p2mr-checksig
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because the eviction is a false-positive under a non-default policy flag, the transaction remains consensus-valid and can be rebroadcast, and the spec documents this shape-based heuristic as a trade-off.
assumptions:
- -acceptnonstdtxn=1 is set on regtest
- P2MR is active
- A valid Tripwire block is connected
evidence: 'Multiple verifiers confirmed at PIN-R1-net-node: MaySpendP2MREccLeaf matches any witness with >=2 items where last item size%32==1 and first byte masked to 0xc4. P2A spends are accepted unconditionally by interpreter.cpp:2297-2298. Under -acceptnonstdtxn=1, IsWitnessStandard is skipped, allowing entry. Validation.cpp:3135-3142 evicts all matches at tripwire.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-000755 via promoted misalignment MIS-000038. Overturns GRV-000755's claim 'Only genuine P2MR ECC spends are evicted'. No existing FND covers this specific P2A false-positive case.
task: TASK-907369
lease: LSE-035759
misalignment_origin:
  misalignment_id: MIS-000038
  graveyard_id: GRV-000755
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 86735675
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-000755 tested only P2TR 0xc4 (rejected by discouragement flag) and genuine P2MR ECC, missing that P2A spends with matching witness shape can enter mempool under -acceptnonstdtxn=1 and be evicted.
---

## What the text says

In `src/script/p2mr.cpp` (lines 45-60), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis tested only P2TR 0xc4 (rejected by discouragement flag) and genuine P2MR ECC, missing that P2A spends with matching witness shape can enter mempool under -acceptnonstdtxn=1 and be evicted.

## The issue

Under -acceptnonstdtxn=1 on regtest, a consensus-valid P2A spend with witness [empty, 33-byte 0xc5...] enters mempool, matches MaySpendP2MREccLeaf shape heuristic, and is evicted at tripwire, contradicting the prior analysis's claim that only genuine P2MR ECC spends are evicted.

## Does it matter

This is a low-severity discrepancy because the eviction is a false-positive under a non-default policy flag, the transaction remains consensus-valid and can be rebroadcast, and the spec documents this shape-based heuristic as a trade-off.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-000755`
- **Misalignment ID:** `MIS-000038`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-000755 tested only P2TR 0xc4 (rejected by discouragement flag) and genuine P2MR ECC, missing that P2A spends with matching witness shape can enter mempool under -acceptnonstdtxn=1 and be evicted.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The graveyard correctly shows why its tested P2TR 0xc4 spend cannot enter, but wrongfully generalizes that result to every non-P2MR input. The real behavior is an overbroad shape-based eviction of a consensus-valid P2A transaction (and potentially descendants) on -acceptnonstdtxn=1 nodes. It is intentional under the helper's documented false-positive allowance and can be rebroadcast, so the conclusion should be narrowed to standard-policy inputs rather than claiming no reachable eviction.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that the graveyard's claim "Only genuine P2MR ECC spends are evicted" is false under its own test config (-acceptnonstdtxn=1 on regtest). At PIN-R1-net-node d8b7845: (1) IsWitnessStandard rejects non-empty P2A witnesses (policy.cpp:283-285) but only when require_standard is true; (2) mempool_args.cpp:101-104 sets require_standard=false on test chains with -acceptnonstdtxn=1; (3) interpreter.cpp:2297-2298 accepts P2A spends unconditionally (consensus-valid); (4) MaySpendP2MREccLeaf (p2mr.cpp:45-56) matches any witness whose last item is a 33-byte control block with first byte 0xc4/0xc5 (size%32==1, byte&0xfe==0xc4); (5) validation.cpp:3135-3142 evicts all such matches at tripwire. A P2A spend with witness [empty, <33-byte 0xc5...>] enters mempool, matches heuristic, is evicted at trip, but remains consensus-valid post-trip (P2A unaffected by tripwire). The graveyard only tested P2TR 0xc4 (rejected by SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_TAPROOT_VERSION) and P2MR ECC, missing this P2A false-positive case. | glm-5.3: Independently confirmed at PIN-R1-net-node d8b7845. MaySpendP2MREccLeaf (src/script/p2mr.cpp:45-57) is shape-only; witness [[],[0xc5]] matches: 2 items (no annex strip, needs >=3), control size 1 (1%32==P2MR_CONTROL_BASE_SIZE), 0xc5&0xfe==0xc4==P2MR_LEAF_ECC. A v1 [4e73] prevout (src/script/script.cpp:207-222) hits the P2A branch at src/script/interpreter.cpp:2297-2298, which returns true unconditionally, before the DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM check (2300) and without inspecting the witness, so PolicyScriptChecks (validation.cpp:1140, STANDARD flags unconditional) cannot reject it. The only rejection of a non-empty P2A witness is IsWitnessStandard (policy.cpp:282-285), called only when require_standard (validation.cpp:901-904); -acceptnonstdtxn=1 clears that on regtest (

## Supporting evidence

At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a: start regtest with P2MR active, a test Tripwire key, and -acceptnonstdtxn=1. Fund and confirm the P2A script OP_1 <4e73> (src/script/script.cpp:207-222). Spend it with empty scriptSig and witness items [empty, 0xc5]. Admission skip: validation.cpp:901-904 plus node/mempool_args.cpp:101-104. Script success: interpreter.cpp:2297-2298. Detector match: p2mr.cpp:45-56 (two items; size(0xc5)%32==1; 0xc5&0xfe==0xc4). Before tripping, the transaction is in the mempool; connect a valid Tripwire block and the scan at validation.cpp:3135-3142 removes it. It remains valid post-trip because P2A returns before P2MR leaf handling and can be accepted again/mined. Default policy instead rejects it at policy.cpp:283-285.
