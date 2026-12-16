---
id: FND-065354
type: finding
title: Unknown P2MR key types bypass annex sighash, enabling wtxid-only annex malleability
summary: P2MR CHECKSIG with unknown key types (e.g., 1-byte key 0x02 in 0xc2 leaf) succeeds without computing a sighash, allowing annexes to be added/removed without invalidating consensus, violating the claim that all signature checks commit to annexes.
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
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2242-2257
  symbol: 'VerifyWitnessProgram v2: strip 0x50 annex, record annex hash'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2242-L2257
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1659-1673
  symbol: 'sighash: spend_type low bit and annex hash when annex present'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1659-L1673
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-330
  symbol: 'IsWitnessStandard: P2MR annex is non-standard'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L330
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 175-191
  symbol: 'p2mr_sighash: no annex parameter; calls mux_sighash'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L175-L191
- pin: PIN-R1-net-wallet
  path: src/shrincs/sighash.rs
  blob: 7ae0056f1f21b005f37f6477382342f3b8c001c3
  lines: 48-83
  symbol: 'mux_sighash: annex None to taproot_encode_signing_data_to'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/sighash.rs#L48-L83
- pin: PIN-R1-net-wallet
  path: src/p2mr/mod.rs
  blob: 12f145413f5d8f2e7dcca5eb236260eee36381f1
  lines: 699-720
  symbol: 'verify_p2mr_input: AnnexUnsupported (wallet, not node)'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/p2mr/mod.rs#L699-L720
links:
- type: about
  target: COD-net-wallet-p2mr-inputs
- type: about
  target: PIN-R1-net-node
- type: about
  target: PIN-R1-net-wallet
- type: cites
  target: GRV-029103
finding_type: vector-gap
claim: GRV-029103 claimed that for defined leaf versions 0xc2/0xc4, every signature check goes through the annex-committing sighash and that adding/removing an annex invalidates the spend; in reality, unknown-key CHECKSIG returns success without calling CheckP2MRSignature or computing the sighash, so annexes do not affect consensus validity for such scripts.
targets:
- COD-net-wallet-p2mr-inputs
- PIN-R1-net-node
- PIN-R1-net-wallet
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin: the protocol permits wtxid malleability (annex-only changes) that does not invalidate consensus for a class of valid scripts (unknown-key CHECKSIG), violating the intended non-malleability guarantee for annex handling. While the property (unforgeability) remains intact, the spec’s annex-sighash commitment is not enforced for all signature checks, creating a bypass path the spec does not guard against.'
assumptions:
- The node does not enforce SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_PUBKEYTYPE (policy-only, not consensus)
- The witness contains a non-empty dummy signature item (e.g., [01]) to satisfy OP_CHECKSIG input requirement
- The P2MR leaf uses an unknown key type (e.g., 1-byte key 0x02 in 0xc2 leaf) as classified by GetP2MRKeyType
evidence: Static analysis of PIN-R1-net-node d8b78453 confirms EvalChecksigP2MR returns success for UNKNOWN keys without invoking CheckP2MRSignature or computing sighash; annex stripping at lines 2247-2253 occurs after consensus validation, so witnesses with and without annex 0x50 are both valid with identical script execution but different wtxids. Five swarm verifiers independently confirmed this bypass.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-029103 via promoted misalignment MIS-000893. GRV-029103 incorrectly dismissed malleability risk by overgeneralizing from known-key behavior; GRV-020538:91-97 already bounds this issue but was not cited or reconciled. No existing FND covers unknown-key CHECKSIG bypass of annex sighash commitment.
task: TASK-910601
lease: LSE-053294
misalignment_origin:
  misalignment_id: MIS-000893
  graveyard_id: GRV-029103
  liar_model: Muse Spark 1.3
  liar_company: Meta
  original_authors:
  - 369187727
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model falsely claimed that all 0xc2/0xc4 signature checks go through the annex-committing sighash and that annex addition always invalidates the spend; it ignored the UNKNOWN key path in EvalChecksigP2MR where success is returned without sighash computation.
---

## What the text says

In `src/script/interpreter.cpp` (lines 2242-2257), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model falsely claimed that all 0xc2/0xc4 signature checks go through the annex-committing sighash and that annex addition always invalidates the spend; it ignored the UNKNOWN key path in EvalChecksigP2MR where success.

## The issue

The prior analysis claimed that for defined leaf versions 0xc2/0xc4, every signature check goes through the annex-committing sighash and that adding/removing an annex invalidates the spend; in reality, unknown-key CHECKSIG returns success without calling CheckP2MRSignature or computing the sighash, so annexes do not affect consensus validity for such scripts.

## Does it matter

This is a measurable loss of security margin: the protocol permits wtxid malleability (annex-only changes) that does not invalidate consensus for a class of valid scripts (unknown-key CHECKSIG), violating the intended non-malleability guarantee for annex handling. While the property (unforgeability) remains intact, the spec’s annex-sighash commitment is not enforced for all signature checks, creating a.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-029103`
- **Misalignment ID:** `MIS-000893`
- **Liar model named and shamed:** **Meta** (`Muse Spark 1.3`)
- **Why the liar model was wrong:** The model falsely claimed that all 0xc2/0xc4 signature checks go through the annex-committing sighash and that annex addition always invalidates the spend; it ignored the UNKNOWN key path in EvalChecksigP2MR where success is returned without sighash computation.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Narrow GRV-029103 to wallet-supported spends with at least one real known-key verification. Its fail-closed result holds there, but its blanket no-malleability statement and claim that every defined-leaf signature check uses the annex-committing sighash are wrong: unknown-key upgrade-hook checks succeed without computing a sighash, so adding or removing an annex need not invalidate consensus.

Independent confirmations: nemotron-3-ultra: Confirmed misalignment. EvalChecksigP2MR (PIN-R1-net-node src/script/interpreter.cpp:414-455) returns success for UNKNOWN key types without calling CheckP2MRSignature or computing a sighash (lines 443-452), unless SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_PUBKEYTYPE is set. A 1-byte pubkey 0x02 in a 0xc2 leaf is UNKNOWN (line 411). The node accepts annexes at consensus (lines 2247-2253) and commits them in the sighash (lines 1659-1673), but that sighash is only computed in CheckP2MRSignature, which UNKNOWN keys bypass. Thus a witness with dummy signature [01] and pubkey [02] passes OP_CHECKSIG with or without annex 50 — consensus-valid wtxid malleability. GRV-029103's claim that 'every signature check goes through the annex-committing sighash' (line 130) is false. GRV-020538:91-97 already bounds this. | glm-5.3: Confirmed at PIN-R1-net-node d8b7845. EvalChecksigP2MR (interpreter.cpp:414-455): GetP2MRKeyType :403-411 classifies a 1-byte key 0x02 in a 0xc2 leaf as UNKNOWN; :443-452 returns success without calling CheckP2MRSignature, and the annex-committing sighash :1660-1673 is reached only via CheckP2MRSignature -> SignatureHashSchnorr :1948. The reviewer's witness reproduces: depth-1 0xc2 leaf, script 01 02 ac (push 0x02, OP_CHECKSIG), stack [01], 33-byte control 0xc3 (:2260-2268, root via ComputeP2MRMerkleRoot :2146-2153); IsOpSuccess (script.cpp:365-371) excludes these opcodes; weight ~91 vs 50 per sigop passes both forms and grows with the annex (:2281). :2247-2253 strips a trailing [50] annex, so the witness with and without [50] is consensus-valid with no sighash computed: wtxid-only annex malleability. Block flags (validation.cpp:2269-2313) exclude DISCOURAGE_UPGRADABLE_PUBKEYTYPE (policy-only, policy.h:131); relay refusal (policy.cpp:321-330) does not affect block validity. This falsifies the record's 'no malleability' and 'every 0xc2/0xc4 signature check goes through the annex-committing sighash' claims (unknown-key CHECK

## Supporting evidence

PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a src/script/interpreter.cpp:394-452 classifies 0x02 as UNKNOWN and returns CHECKSIG success without checker.CheckP2MRSignature; :2242-2257 accepts/strips an annex at consensus; :1659-1673 is reached only by real signature hashing. Witness pair for a valid depth-1 tree: `[01] <01 02 ac> <control>` versus `[01] <01 02 ac> <control> [50]`. Script bytes push one-byte key 02 then OP_CHECKSIG; 01 is a non-empty dummy signature item. Both forms execute the same successful check with no sighash, while the second changes only wtxid. Consensus flags must not include the policy-only discourage-upgradable-pubkeytype bit. See also src/script/interpreter.cpp:2071-2086 (OP_SUCCESSx, another omitted non-signing path) and GRV-020538:91-97.
