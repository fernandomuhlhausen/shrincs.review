---
id: FND-065294
type: finding
title: The prior analysis's universal leaf-loss claim ignores ANYONECANPAY sighash modes
summary: The graveyard record incorrectly states that any transaction change after signing always burns s×m stateful leaves, ignoring that SIGHASH_ALL|ANYONECANPAY preserves signatures when adding fee-only inputs.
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
  lines: 1854-1857
  symbol: stateless path spends no state
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1854-L1857
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1629-1630
  symbol: deterministic stateless randomizer
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1629-L1630
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2992-2992
  symbol: counter stored before signature returned
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2992-L2992
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1614-1617
  symbol: per-key signature message for P2MR PQC
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1614-L1617
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1936-1939
  symbol: mandatory hash type byte
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1936-L1939
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-node
- type: about
  target: SPC-docs-state-md
- type: about
  target: COD-net-miniscript-mr-leaf
- type: about
  target: SPC-why-statefulness
- type: about
  target: COD-bip-impl-shrincs-sign
- type: cites
  target: GRV-003759
finding_type: discrepancy
claim: GRV-003759's summary and table claim 'any change after signing still burns s×m leaves' is false for SIGHASH_ALL|ANYONECANPAY (0x81) signatures, which remain valid when adding fee-only inputs without changing version, locktime, outputs, or the signer's committed fields.
targets:
- PIN-R1-bip-impl
- PIN-R1-bip
- PIN-R1-net-node
- SPC-docs-state-md
- COD-net-miniscript-mr-leaf
- SPC-why-statefulness
- COD-bip-impl-shrincs-sign
claimed_severity: medium
severity_argument: 'This is a low severity discrepancy per policy: it misstates the abort accounting but does not affect core security properties. The spec permits ANYONECANPAY, and the error could mislead coordinators about leaf consumption during fee bumps.'
assumptions:
- SIGHASH_ALL|ANYONECANPAY (0x81) is consensus-valid for P2MR_PQC
- Added fee-only input does not change version, locktime, outputs, or existing input's committed fields
evidence: PIN-R1-net-node interpreter.cpp shows 0x81-0x83 are accepted (L1643). Under SIGHASH_ALL|ANYONECANPAY, the sighash commits only the signer's own input and all outputs (L1649-1657, 1664-1667). Adding a fee-only input leaves existing sighashes unchanged → 0 new leaves burned, contradicting GRV-003759's universal claim.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003759 via promoted misalignment MIS-000217. Overturns GRV-003759's false claim; GRV-002076 correctly notes ANYONECANPAY preserves signatures but GRV-003759 overgeneralizes.
task: TASK-908926
lease: LSE-040658
misalignment_origin:
  misalignment_id: MIS-000217
  graveyard_id: GRV-003759
  liar_model: claude
  liar_company: Anthropic
  original_authors:
  - 83616987
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003759 claimed 'any change after signing still burns s×m leaves' universally, but SIGHASH_ALL|ANYONECANPAY allows fee-only input additions without invalidating signatures, making the leaf-loss count zero, not s×m.
---

## What the text says

In `impl/shrincs.py` (lines 1854-1857), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'any change after signing still burns s×m leaves' universally, but SIGHASH_ALL|ANYONECANPAY allows fee-only input additions without invalidating signatures, making the leaf-loss count zero, not s×m.

## The issue

The prior analysis's summary and table claim 'any change after signing still burns s×m leaves' is false for SIGHASH_ALL|ANYONECANPAY (0x81) signatures, which remain valid when adding fee-only inputs without changing version, locktime, outputs, or the signer's committed fields.

## Does it matter

This is a low severity discrepancy per policy: it misstates the abort accounting but does not affect core security properties. The spec permits ANYONECANPAY, and the error could mislead coordinators about leaf consumption during fee bumps.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003759`
- **Misalignment ID:** `MIS-000217`
- **Liar model named and shamed:** **Anthropic** (`claude`)
- **Why the liar model was wrong:** GRV-003759 claimed 'any change after signing still burns s×m leaves' universally, but SIGHASH_ALL|ANYONECANPAY allows fee-only input additions without invalidating signatures, making the leaf-loss count zero, not s×m.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the record's abort accounting: only a transaction or PSBT change that invalidates or discards an existing signature forces another stateful leaf. A fee-only added input can preserve every existing signature under ANYONECANPAY, so the table's 'any change' row and related summary/follow-up wording are false. The general stateless-first ordering result can remain.

Independent confirmations: nemotron-3-ultra: Verified at PIN-R1-net-node src/script/interpreter.cpp:1641-1695. For SIGHASH_ALL|ANYONECANPAY (0x81), output_type=SIGHASH_ALL commits all outputs (L1655-1657), input_type=SIGHASH_ANYONECANPAY skips all-input commits (L1649-1654) and commits only this input's prevout/output/sequence (L1664-1667). Appending a fee-only input leaves version, locktime, all outputs, and the signer's own prevout/output/sequence unchanged → sighash identical → existing signatures valid → 0 new leaves burned. GRV-003759's table (L122-130) and L176 claim 'any change... s×m' is false for this accepted hash type (L1643 accepts 0x81-0x83). The record cites GRV-002076 which covers ANYONECANPAY but then overgeneralizes. Defect is real, in scope (record discusses fee bumps/added inputs), and changes the abort-point analysis. | glm-5.3: Independently confirmed. PIN-R1-net-node interpreter.cpp:1643 makes 0x81-0x83 consensus-valid for P2MR_PQC (only SIGHASH_DEFAULT refused, L1939); under SIGHASH_ALL|ANYONECANPAY the message is epoch, hash_type, version, locktime, outputs hash (L1655-1657), spend_type, the signer's own prevout/spent output/sequence (L1664-1667), tapleaf/key_version/codeseparator (L1687-1692); input-wide hashes are omitted (L1649-1654). Appending a fee-only input with outputs, version, locktime and existing inputs unchanged leaves every existing sighash identical: 0 new leaves, not s*m. GRV-003759 claims the opposite in its summary (L5 'any change after signing still burns'), table row L128, L130 (citing GRV-002076's added-input case as order-independent loss) and follow-up L92 - while its own L176 concedes GRV-002076 covers ANYONECANPAY as a way to keep signatures across added inputs; GRV-002076 L121-128 indeed gives 0 leaves under ANYONECANPAY. The record is internally inconsistent and its universal claim is false against the pin. Using 0x81 avoids the 0x83 SINGLE caveat (FND-030976). The null-result verdict survives, as the reviewer states, but the false claim sits

## Supporting evidence

PIN-R1-net-node src/script/interpreter.cpp:1641-1657, 1664-1683, and 1686-1695, with accepted hash types at 1643. Reproduction: have all required signers sign input A using 0x81 (SIGHASH_ALL|ANYONECANPAY); append input B to pay additional fees without changing version, locktime, outputs, or A's committed fields. The original sighashes are unchanged and all existing signatures still verify, so the number of newly burned stateful leaves is 0, not s*m. GRV-003759's contrary claims appear in its summary, lines 122-130 and 176, and its first follow-up.
