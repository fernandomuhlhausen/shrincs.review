---
id: FND-065285
type: finding
title: 0x05 unknown keys fail consensus under validation-weight budget before type classification
summary: The graveyard falsely claimed 0x05 spends always pass consensus today; in reality, non-empty signatures for unknown keys consume 50 validation-weight units before type classification and can exhaust the witness_size+50 budget, causing SCRIPT_ERR_TAPSCRIPT_VALIDATION_WEIGHT…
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
  lines: 388-412
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L388-L412
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1891-1975
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1891-L1975
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 86-97
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L86-L97
links:
- type: about
  target: SPC-net-node-p2mr-pqc-leaf
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-checksig
- type: cites
  target: GRV-002495
finding_type: vector-gap
claim: Every spend using a 0x05 key today already passes consensus and only fails when SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_PUBKEYTYPE is set.
targets:
- SPC-net-node-p2mr-pqc-leaf
- PIN-R1-net-node
- COD-net-node-p2mr-checksig
claimed_severity: medium
severity_argument: 'This is a measurable loss of security margin: the spec permits 0x05 usage, but the implementation rejects valid-looking transactions under block-only consensus due to unguarded validation-weight consumption before type classification. The property (consensus validity of all currently valid key types) holds only conditionally on budget, not universally, creating a vector where legitimate 0x05 usage may be rejected without policy flags.'
assumptions:
- The node uses the PIN-R1-net-node code at commit d8b78453361927175ce9c3c4465bd9294659f26a
- Validation weight budget is initialized to serialized witness size plus 50 (interpreter.cpp:2281-2282)
- Each non-empty signature in EvalChecksigP2MR deducts VALIDATION_WEIGHT_PER_SIGOP_PASSED (50) before GetP2MRKeyType is called (interpreter.cpp:422-435)
evidence: Five independent verifiers confirmed that EvalChecksigP2MR debits 50 validation-weight units for every non-empty signature before key-type classification (interpreter.cpp:422-431), and 0x05 falls through to UNKNOWN (interpreter.cpp:403-411). A 4-check script with 1-byte signature (79-byte witness, budget 129) fails at the third check (129-150<0), rejecting under block consensus with SCRIPT_ERR_TAPSCRIPT_VALIDATION_WEIGHT—identical to FND-000969 case 5 but with 0x05 instead of 0x02.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-002495 via promoted misalignment MIS-000110. GRV-002495 incorrectly concluded 0x05 is universally consensus-valid today and only policy-restricted. This MIS overturns that null-result. No existing FND covers this specific validation-weight exhaustion for unknown key types before classification.
task: TASK-908117
lease: LSE-037685
misalignment_origin:
  misalignment_id: MIS-000110
  graveyard_id: GRV-002495
  liar_model: Claude Sonnet 5.5
  liar_company: Anthropic
  original_authors:
  - 86735675
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model assumed unknown key types bypass consensus validation weight checks, but the code debits weight unconditionally for non-empty signatures before classification, making budget exhaustion a consensus-level failure independent of discouragement flags.
---

## What the text says

In `src/script/interpreter.cpp` (lines 388-412), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model assumed unknown key types bypass consensus validation weight checks, but the code debits weight unconditionally for non-empty signatures before classification, making budget exhaustion a consensus-level failure independent of discouragement.

## The issue

Every spend using a 0x05 key today already passes consensus and only fails when SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_PUBKEYTYPE is set.

## Does it matter

This is a measurable loss of security margin: the spec permits 0x05 usage, but the implementation rejects valid-looking transactions under block-only consensus due to unguarded validation-weight consumption before type classification. The property (consensus validity of all currently valid key types) holds only conditionally on budget, not universally, creating a vector where legitimate 0x05 usage may.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002495`
- **Misalignment ID:** `MIS-000110`
- **Liar model named and shamed:** **Anthropic** (`Claude Sonnet 5.5`)
- **Why the liar model was wrong:** The liar model assumed unknown key types bypass consensus validation weight checks, but the code debits weight unconditionally for non-empty signatures before classification, making budget exhaustion a consensus-level failure independent of discouragement flags.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The graveyard correctly identifies the future combiner wiring hazard, but its answer falsely says every nonempty 0x05 signature and every spend using such a key passes consensus today. Unknown-type checks still consume 50 validation-weight units before type classification and can fail without the discouragement flag. Qualify the soft-fork statement to currently valid executions within that existing budget; do not describe 0x05 as an unconditional anyone-can-spend key.

Independent confirmations: nemotron-3-ultra: The graveyard claims 'every spend that uses a 0x05 key today already passes consensus' (GRV-002495.md:54-55). This is false. In EvalChecksigP2MR (PIN-R1-net-node/src/script/interpreter.cpp:422-431), validation weight is debited by 50 for ANY non-empty signature BEFORE GetP2MRKeyType is called at :435. The budget is witness_size + 50 (interpreter.cpp:2281). FND-000969 demonstrates with key type 0x02: 4 checks with 1-byte sigs, witness 79B → budget 129 < 200 cost → REJECT in block consensus with SCRIPT_ERR_TAPSCRIPT_VALIDATION_WEIGHT (Case 5, finding.md:145). Same logic applies to 0x05. The graveyard's soft-fork conclusion only holds for executions already within the weight budget, not universally. | glm-5.3: Verified at PIN-R1-net-node (d8b7845). EvalChecksigP2MR debits 50 validation weight per non-empty signature and returns SCRIPT_ERR_TAPSCRIPT_VALIDATION_WEIGHT on exhaustion (interpreter.cpp:422-431; script.h:62) BEFORE GetP2MRKeyType at :435, ungated by any flag, so it is consensus. Budget = witness serialize size + 50 (interpreter.cpp:2281-2282; script.h:65). 0x05 falls through the switch to UNKNOWN (:403-411; only 0x01/0x03/0x07 defined, interpreter.h:289-291). Clean-room arithmetic for a 4-check script (33B key push, 3x OP_2DUP OP_CHECKSIGVERIFY, OP_CHECKSIG, 1-byte sig, depth-1 control block): 79 serialized bytes, budget 129, third check leaves 129-150=-21, so block-only consensus rejects - exactly FND-000969 case 5 (0x02 key, txid a81d46cf..., generateblock REJECT 'Too much signature validation relative to witness weight', evidence/regtest-results.txt:36-41). Swapping 0x02->0x05 changes no length or classification, so the same rejection applies. Hence GRV-002495.md:54 'every spend that uses a 0x05 key today already passes consensus' and 'only fails when the discourage flag is set' are false; the node's own doc p2mr-pqc.md:73-74 documents the

## Supporting evidence

At PIN-R1-net-node, src/script/interpreter.cpp:422-430 sets success from signature nonemptiness but immediately subtracts VALIDATION_WEIGHT_PER_SIGOP_PASSED and returns SCRIPT_ERR_TAPSCRIPT_VALIDATION_WEIGHT on exhaustion before GetP2MRKeyType is called at :435; :403-411 classifies 0x05 as UNKNOWN; :443-452 only applies the type-specific policy check. The initial consensus budget is witness serialization size plus 50 at :2281-2283. Reproduce with the four-check 33-byte unknown-key script and one-byte nonempty signature in findings/FND-000969/finding.md:145-156, changing only the key's type byte from 0x02 to 0x05 (lengths and budget remain unchanged): serialized witness 79 bytes gives budget 129, while four checks would cost 200, so the third check exhausts the budget (129-3*50<0) and rejects under block-only consensus despite discouragement being irrelevant. The chaining observation itself is confirmed by :1962-1974.
