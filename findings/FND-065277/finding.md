---
id: FND-065277
type: finding
title: P-521 mempool theft window calculation ignores key-independent precomputation
summary: GRV-000659 incorrectly scales full ECDLP runtime for P-521 mempool attacks, ignoring that half the quantum circuit can be precomputed before key exposure, reducing the theft window from 2.5-3.6h to 1.3-1.9h.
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
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 30-66
  symbol: Output, address, and spending rules
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L30-L66
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 142-166
  symbol: The ECC leaf version (0xc4)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L142-L166
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 184-210
  symbol: The Tripwire
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L184-L210
- pin: PIN-R1-net-node
  path: src/script/p2mr.cpp
  blob: 278cd0967b1820b5cfd21f2438c3ae7f04743952
  lines: 16-58
  symbol: P2MR_TRIPWIRE_NUMS_KEY; GetP2MRTripwireScript; MaySpendP2MREccLeaf
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/p2mr.cpp#L16-L58
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1891-1977
  symbol: GenericTransactionSignatureChecker::CheckP2MRSignature
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1891-L1977
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2242-2297
  symbol: VerifyWitnessProgram (P2MR dispatch)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2242-L2297
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2511-2519
  symbol: Chainstate::ConnectBlock (Tripwire flag)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2511-L2519
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 3133-3144
  symbol: Chainstate::ConnectTip (Tripwire mempool eviction)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L3133-L3144
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: SPC-net-node-p2mr-ecc-leaf
- type: about
  target: SPC-net-node-p2mr-tripwire
- type: about
  target: CON-p2mr
- type: about
  target: CON-p2mr-tripwire
- type: cites
  target: GRV-000659
finding_type: math
claim: The quantitative mempool theft window for P-521 in GRV-000659 is incorrect by a factor of ~2 because it scales the full 18-23 minute secp256k1 ECDLP runtime instead of the post-exposure 9-12 minute runtime after key-independent precomputation.
targets:
- PIN-R1-net-node
- SPC-net-node-p2mr-ecc-leaf
- SPC-net-node-p2mr-tripwire
- CON-p2mr
- CON-p2mr-tripwire
claimed_severity: medium
severity_argument: This is a low-severity math error affecting a quantitative security margin estimate. The core security property (non-PQ nature of 0xc4) remains intact, and the spec explicitly disclaims post-quantum security for this key type.
assumptions:
- Babbush et al. 2026 quantum runtime estimates are accurate
- The CRQC adversary can precompute the key-independent half of Shor's algorithm
evidence: GRV-000659 scales 18/23 min secp256k1 times by 8.43-9.51× to get 2.5-3.6h for P-521. Babbush et al. §II.2 states the first half depends only on curve parameters and can be precomputed, leaving 9/12 min post-exposure. Scaling these yields 1.3-1.9h.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-000659 via promoted misalignment MIS-000032. Overturns GRV-000659. No existing FND covers this specific quantitative error.
task: TASK-907315
lease: LSE-035492
misalignment_origin:
  misalignment_id: MIS-000032
  graveyard_id: GRV-000659
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 50266466
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-000659 falsely claimed the full quantum ECDLP runtime applies to mempool attacks, ignoring that half the algorithm can be precomputed before key exposure, materially overstating the theft window.
---

## What the text says

In `doc/p2mr-pqc.md` (lines 30-66), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the full quantum ECDLP runtime applies to mempool attacks, ignoring that half the algorithm can be precomputed before key exposure, materially overstating the theft window.

## The issue

The quantitative mempool theft window for P-521 in the prior analysis is incorrect by a factor of ~2 because it scales the full 18-23 minute secp256k1 ECDLP runtime instead of the post-exposure 9-12 minute runtime after key-independent precomputation.

## Does it matter

This is a low-severity math error affecting a quantitative security margin estimate. The core security property (non-PQ nature of 0xc4) remains intact, and the spec explicitly disclaims post-quantum security for this key type.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-000659`
- **Misalignment ID:** `MIS-000032`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-000659 falsely claimed the full quantum ECDLP runtime applies to mempool attacks, ignoring that half the algorithm can be precomputed before key exposure, materially overstating the theft window.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-000659 conflates full ECDLP runtime with time after public-key exposure. Under its own extrapolation, a CRQC primed with the cited key-independent half needs about 1.3-1.9 hours for P-521 after seeing the key, not 2.5-3.6 hours. Correct the numerical theft-window answer and derived race probabilities; retain the separately supported conclusion that the documentation admits 0xc4 is non-PQ and this omission is not itself an implementation defect.

Independent confirmations: nemotron-3-ultra: Independently confirmed the first reviewer's misalignment verdict. Babbush et al. 2026 (arXiv:2603.28846v2, §II.2) states: full from-scratch runtime is 18 min (70M Toffoli) or 23 min (90M Toffoli) at 10μs reaction + 50% Toffoli overhead, but the first half depends only on curve parameters and can be precomputed, so post-exposure on-spend time is ~9 min or ~12 min. GRV-000659 scales the full 18/23 min by 8.43-9.51× → 2.5-3.6h for P-521, but for mempool-transit theft (key revealed at broadcast) the correct scaling base is the post-exposure 9/12 min, yielding ~76-114 min (1.3-1.9h). The record's table also double-counts the +50% overhead (18/23 min already include it). The qualitative conclusion (no consensus/implementation defect; doc/p2mr-pqc.md:162-165, 201-204 explicitly disclaim 0xc4 PQ security and Tripwire as security mechanism) remains valid, but the quantitative theft-window answer is incorrect. | glm-5.3: Independently confirmed. arXiv:2603.28846v2 §II.2 states 70/90M Toffoli resolve in 18/23 min (10μs reaction, 50% per-Toffoli overhead) AND, for exactly the mempool/on-spend scenario TASK-003961 asks about, that the first half 'only depends on protocol parameters common to all addresses' and can be precomputed, so time from key revelation is 'roughly either 9 minutes or 12 minutes' (the paper uses ~9 min for on-spend throughout, e.g. Fig. 6, ~41% success vs 10-min blocks). GRV-000659 never mentions priming; its 2.5-3.6 h (record L100, L159) = full 18/23 min × its own 8.43-9.51× ratios (verified: 18×8.43/60=2.53 h, 23×9.51/60=3.64 h). Scaling the post-exposure half instead gives (18/2)×8.43=75.9 to (23/2)×9.51=109.4 min (1.3-1.9 h), reproducing the reviewer's numbers exactly. Derived figures shift materially: secp256k1 exposure 10-16% → 30-41%; '≥3 hours' congestion threshold → ~1.3-1.9 h; '~15-20×' sub-10-min speedup → ~7.6-11.4×. Pinned doc/p2mr-pqc.md:46-56, 1

## Supporting evidence

Pinned source: /work/pins/PIN-R1-net-node/doc/p2mr-pqc.md:46-56 (spend reveals script/control), 162-165 (no post-quantum 0xc4 key), 201-204 (Tripwire not a security mechanism). Decisive external source already cited by the record: arXiv:2603.28846v2, section II.2, paragraphs giving 18/23 minutes at 10 microsecond reaction time with 50% Toffoli overhead, then stating that the first half depends only on protocol parameters and can be precomputed, leaving 9/12 minutes after key revelation. Reproduce with its own ratios: (18/2)*8.43 = 75.87 minutes; (23/2)*9.51 = 109.37 minutes (or 12*9.51 = 114.12 using the paper's rounded 12-minute figure). GRV-000659 instead scales the full 18/23 minutes and presents the result as the mempool attack time; its '+50% overhead' table entry double-counts overhead already present in the source.
