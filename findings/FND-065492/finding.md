---
id: FND-065492
type: finding
title: Fresh next_signature_sizes overrides under-budget P2MR signatures by one weight unit
summary: The documented workflow using next_signature_sizes(1)[0] directly as shrincs_signature_size under-budgets each P2MR input by exactly 1 WU because raw sizes omit the mandatory sighash byte, while the estimator expects sizes including it.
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
- pin: PIN-R1-net-wallet
  path: src/wallet/tx_builder.rs
  blob: 6a1ab40796e481416528f9042deca892b236aa26
  lines: 720-750
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/tx_builder.rs#L720-L750
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 200-235
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L200-L235
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 434-438
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L434-L438
links:
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-budget
- type: about
  target: SPC-leaf-select
- type: about
  target: CON-fxmss
- type: cites
  target: GRV-008834
finding_type: discrepancy
claim: A caller following the documented API—passing next_signature_sizes(1)[0] (e.g., 5777 for stateless) directly to TxBuilder::shrincs_signature_size—under-budgets each P2MR SHRINCS witness element by exactly 1 weight unit, even with a fresh, non-stale counter, because next_signature_sizes returns raw sizes without the sighash byte while shrincs_signature_size expects sizes including it.
targets:
- PIN-R1-net-wallet
- PIN-R1-bip
- SPC-budget
- SPC-leaf-select
- CON-fxmss
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin: each P2MR input is under-budgeted by 1 WU (0.25 vB), which the spec permits and the implementation does not guard against. While the property of unforgeability remains intact, the discrepancy creates a consistent, avoidable feerate shortfall that violates the documented budgeting contract and could compound in multi-input transactions.'
assumptions:
- 'Callers follow the documented API: use max(next_signature_sizes(n)) as shrincs_signature_size argument'
- P2MR descriptors are used (where sighash byte is unconditionally pushed)
- No additional weight padding or safety margin is applied by the caller
evidence: 'Static analysis of pinned code confirms: signer.rs returns raw signature_size (no +1), doc directs its max into shrincs_signature_size, which expects size including sighash; mr.rs subtracts 1 then adds 1 back, so estimator prices element at passed size; p2mr/mod.rs unconditionally pushes sighash byte, making actual element raw+1 bytes. Independent verifiers reproduced this chain.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-008834 via promoted misalignment MIS-000411. GRV-008834 falsely claimed reduced feerate occurs only with stale overrides; MIS-000411 shows it occurs with any fresh documented override. No existing FND covers this exact API mismatch and 1-WU shortfall per P2MR input.
task: TASK-909681
lease: LSE-044514
misalignment_origin:
  misalignment_id: MIS-000411
  graveyard_id: GRV-008834
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 251908455
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-008834 incorrectly attributed the underpayment solely to stale overrides, ignoring that the documented fresh-size workflow itself omits the sighash byte in next_signature_sizes while the estimator expects it, causing a 1-WU shortfall regardless of counter freshness.
---

## What the text says

In `src/wallet/tx_builder.rs` (lines 720-750), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly attributed the underpayment solely to stale overrides, ignoring that the documented fresh-size workflow itself omits the sighash byte in next_signature_sizes while the estimator expects it, causing a 1-WU.

## The issue

A caller following the documented API—passing next_signature_sizes(1)[0] (e.g., 5777 for stateless) directly to TxBuilder::shrincs_signature_size—under-budgets each P2MR SHRINCS witness element by exactly 1 weight unit, even with a fresh, non-stale counter, because next_signature_sizes returns raw sizes without the sighash byte while shrincs_signature_size expects sizes including it.

## Does it matter

This is a measurable loss of security margin: each P2MR input is under-budgeted by 1 WU (0.25 vB), which the spec permits and the implementation does not guard against. While the property of unforgeability remains intact, the discrepancy creates a consistent, avoidable feerate shortfall that violates the documented budgeting contract and could compound in multi-input.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008834`
- **Misalignment ID:** `MIS-000411`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** GRV-008834 incorrectly attributed the underpayment solely to stale overrides, ignoring that the documented fresh-size workflow itself omits the sighash byte in next_signature_sizes while the estimator expects it, causing a 1-WU shortfall regardless of counter freshness.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-008834 wrongly restricts underpayment to stale counter estimates. The documented fresh-size workflow is already undersized: next_signature_sizes omits the mandatory sighash byte, while TxBuilder::shrincs_signature_size expects it. The safe 5,778-byte default remains correct, but an explicit override need not be stale to reduce the feerate.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'Reduced feerate occurs only if a caller explicitly supplies a stale shrincs_signature_size override.' This is false. The documented workflow in ShrincsSigner::next_signature_sizes (signer.rs:200-205) returns raw signature sizes WITHOUT the sighash byte and explicitly directs callers to 'Use the largest of them with TxBuilder::shrincs_signature_size.' However, TxBuilder::shrincs_signature_size (tx_builder.rs:718-720) expects the size INCLUDING the sighash byte. For Mr descriptors, the budget flow is: Descriptor::max_weight_to_satisfy_with_shrincs_sig_size subtracts 1 (mod.rs:372-373), Mr::max_weight_to_satisfy_with_shrincs_sig_size expects size without sighash (mr.rs:990-996), and MrKey::max_sig_size adds 1 back (mr.rs:434). If a caller follows the documented API and passes next_signature_sizes(1)[0] (5777 for stateless) to shrincs_signature_size, the budget computes 5777 bytes for the signature witness element, but the actual signature produced is 5778 bytes (5777 raw + 1 sighash). This 1 WU (0.25 vB) per-input shortfall occurs even with a fresh, non-stale override. The correct method is max_next_signature_size which adds 1 (signer.rs:226-234), but next | glm-5.3: Reproduced the chain at the pinned commits. signer.rs:206-224 next_signature_sizes returns structure.signature_size, raw sizes without the sighash byte (crates/shrincs/src/lib.rs:251-261; 5777/548/4619 verified via lib.rs:88-90), and its doc at signer.rs:203-205 directs the largest value into TxBuilder::shrincs_signature_size, whose parameter includes the sighash byte (tx_builder.rs:718-719). It flows via Wallet::satisfaction_weight (wallet/mod.rs:1807-1808) to Descriptor::max_weight_to_satisfy_with_shrincs_sig_size, which for Mr subtracts 1 (net-miniscript descriptor/mod.rs:372-373) before MrKey::max_sig_size adds 1 back (mr.rs:432-434), so the element is priced at exactly the passed size. The actual P2MR element is raw+1 (p2mr/mod.rs:459 unconditional sighash push; :523-528 mandatory

## Supporting evidence

PIN-R1-net-wallet src/shrincs/signer.rs:200-224 returns structure.signature_size(counter) without +1 and lines 203-205 direct its maximum into TxBuilder; src/wallet/tx_builder.rs:718-740 defines that argument as including sighash. PIN-R1-net-miniscript src/descriptor/mod.rs:362-374 subtracts one for MR and src/descriptor/mr.rs:432-442 adds one to the raw signature bound. Witness: with an up-to-date counter whose next raw signature is r bytes, pass next_signature_sizes(1)[0] == r directly to shrincs_signature_size as documented. The MR estimator prices the witness element at r bytes, while the actual P2MR element is r+1 bytes (raw signature plus mandatory nonzero hash type), a 1-WU shortfall without any stale state. FND-014965 records this same counterexample.
