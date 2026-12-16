---
id: FND-065411
type: finding
title: Sequential prebuilt transactions cross UXMSS-255 exhaustion, causing fee underpayment
summary: Fee estimation uses a snapshot; two PSBTs built from it and signed sequentially cross the UXMSS-255 exhaustion boundary. The second signature is stateless (5,778B) but was budgeted for a stateful one (4,620B), causing a 1,158B fee shortfall.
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
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 200-235
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L200-L235
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 226-262
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L226-L262
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2985-2994
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2985-L2994
links:
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-budget
- type: about
  target: CON-fxmss
- type: about
  target: SPC-leaf-select
- type: cites
  target: GRV-008427
finding_type: sec
claim: When a signer at counter 255 builds two PSBTs using max_next_signature_size(1)=4620 and signs them sequentially, the second signature will be a 5,778-byte stateless signature, resulting in a 1,158-byte fee underpayment.
targets:
- PIN-R1-net-wallet
- PIN-R1-bip
- SPC-budget
- CON-fxmss
- SPC-leaf-select
claimed_severity: high
severity_argument: This is a high severity defect because a core property (fee sufficiency) fails under spec-permitted sequential signing. The spec's ban on concurrent signing does not prevent this scenario, leading to a large, predictable fee shortfall.
assumptions:
- The signer is at UXMSS counter 255 (Next(255)).
- Two PSBTs are built from the same counter snapshot before any signing.
- Signing is performed sequentially, not concurrently.
evidence: Code review shows next_signature_sizes reads a snapshot and reserves nothing. sign_message reserves a counter only at signing. At counter 255, the first signature is stateful (4,619B), exhausting the key. The second signature becomes stateless (5,777B raw +1 sighash). Both PSBTs were budgeted at 4,620B.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-008427 via promoted misalignment MIS-000396. Overturns GRV-008427, which falsely claimed the +1,158B jump was fully covered. Not covered by any existing FND.
task: TASK-909666
lease: LSE-044317
misalignment_origin:
  misalignment_id: MIS-000396
  graveyard_id: GRV-008427
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 251908455
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-008427 claimed max_next_signature_size accurately covered the exhaustion jump and dismissed the issue as only relevant for concurrent signing. It was wrong because sequential prebuilding and signing, which is not banned, also causes the state to advance between estimation and signing.
---

## What the text says

In `src/shrincs/signer.rs` (lines 200-235), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed max_next_signature_size accurately covered the exhaustion jump and dismissed the issue as only relevant for concurrent signing. It was wrong because sequential prebuilding and signing, which is not banned.

## The issue

When a signer at counter 255 builds two PSBTs using max_next_signature_size(1)=4620 and signs them sequentially, the second signature will be a 5,778-byte stateless signature, resulting in a 1,158-byte fee underpayment.

## Does it matter

This is a high severity defect because a core property (fee sufficiency) fails under spec-permitted sequential signing. The spec's ban on concurrent signing does not prevent this scenario, leading to a large, predictable fee shortfall.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008427`
- **Misalignment ID:** `MIS-000396`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** GRV-008427 claimed max_next_signature_size accurately covered the exhaustion jump and dismissed the issue as only relevant for concurrent signing. It was wrong because sequential prebuilding and signing, which is not banned, also causes the state to advance between estimation and signing.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV correctly computes the immediate projection but incorrectly treats concurrent signing as the only way for state to advance between estimation and signing. Two transactions can both be built from one counter snapshot and then signed strictly sequentially. The real defect is that next_signature_sizes reserves nothing and signing does not verify its priced size, so the second transaction crosses exhaustion and is underpriced by exactly the 1158-byte jump the record says is covered.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims max_next_signature_size accurately covers the UXMSS-255 +1,158B jump and that SHRINCS.md:2991's concurrent-signing ban disposes of stale estimates. However, sequential prebuilt transactions (not concurrent) also cross the boundary: at counter 255, max_next_signature_size(1) returns 4,620B (signer.rs:227-234 simulates counter 255→4,619B +1 sighash). Building two PSBTs from this snapshot and signing them sequentially causes the first sign_message (signer.rs:254-256) to reserve counter 255 via store.reserve (state.rs:151-165), advancing state to Exhausted (KeyState::after at state.rs:38-42). The second sign_message then reserves None and emits a 5,778B stateless signature (lib.rs:252-260: leaf_position(256)=None → STATELESS_SIGNATURE_SIZE=5,777 +1 sighash). Both PSBTs were budgeted at 4,620B; the second is underpriced by exactly 1,158B. SHRINCS.md:2991 only forbids concurrent signing ("Implementations must not allow concurrent signing"), not sequential prebuilding. The graveyard record's conclusion is wrong; the defect is real and in scope. | glm-5.3: Independently confirmed. (1) Snapshot: next_signature_sizes (src/shrincs/signer.rs:206-224 at 88a2202) reads store.state() and projects n sizes in memory, reserving nothing; max_next_signature_size (227-234) = max+1. (2) Reserve-at-sign: sign_message (242-269) calls store.reserve only when signing and never compares against any priced size; sign_psbt_input (288-363) carries no estimate. (3) Exhaustion: for unbalanced(255), leaf_position(256)=None (crates/shrincs/src/lib.rs:226-249), so KeyState::after(255) = Exhausted (state.rs:38-43); the next reserve returns None (state.rs:151-165, 326-346) and sign_with_limit(counter=None) takes the stateless path (lib.rs:562-584) = 5777B (+1 sighash = 5778). (4) Clean-

## Supporting evidence

PIN-R1-net-wallet src/shrincs/signer.rs:206-234 reads a snapshot and reserves nothing; :254-268 reserves the current counter when signing. src/shrincs/state.rs:36-51,293-345 advances the last UXMSS counter to Exhausted, and crates/shrincs/src/lib.rs:226-260 maps counters 254/255 to 4619 and no usable counter to 5777. Reproduction: start at Next(255); call max_next_signature_size(1)=4620 for PSBT A and again for PSBT B before either signs; sign A (4619 raw, state becomes Exhausted), then B (reserve None, 5777 raw). Both add one sighash byte, giving B 5778 rather than the budgeted 4620. SHRINCS.md:2991 does not exclude this because signing calls are sequential.
