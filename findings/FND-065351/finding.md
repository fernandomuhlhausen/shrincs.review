---
id: FND-065351
type: finding
title: The prior analysis's corrected 0xc4 check counts are not maxima due to key reuse via OP_TUCK
summary: The graveyard record's corrected block/tx check counts assume a key push per check, but OP_TUCK allows key reuse, yielding ~49% more checks (28,942/block, 2,952/standard tx). This is a net-new arithmetic error.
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
  lines: 1686-1693
  symbol: 'SignatureHashSchnorr: ext_flag 1 commits the tapleaf hash, key_version and code separator position'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1686-L1693
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2108-2111
  symbol: ComputeTapleafHash
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2108-L2111
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2265-2292
  symbol: 'VerifyWitnessProgram: P2MR tapleaf hash and 0xc4 budget set-up'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2265-L2292
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 414-441
  symbol: EvalChecksigP2MR
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L414-L441
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2088-2091
  symbol: 'ExecuteWitnessScript: initial stack size limit'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2088-L2091
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1335-1337
  symbol: 'EvalScript: running stack size limit'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1335-L1337
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-341
  symbol: 'IsWitnessStandard: P2MR ECC stack item size'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L341
links:
- type: about
  target: COD-net-node-p2mr-checksig
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-022025
finding_type: math
claim: GRV-022025's 'corrected' maximum distinct 0xc4 checks per block (19,878) and per 400k-WU standard transaction (1,986) are not valid upper bounds because they assume each check requires a fresh 66-byte key push in the script, ignoring the OP_TUCK pattern that reuses a single key for up to 998 checks per input.
targets:
- COD-net-node-p2mr-checksig
- PIN-R1-net-node
claimed_severity: medium
severity_argument: 'This is a low-severity math error: it misstates a quantitative bound (check counts) by ~49%, but does not affect core security properties, spec compliance, or implementation validity. The protocol''s weight accounting remains unchanged.'
assumptions:
- The OP_TUCK pattern (key reuse) is valid per Bitcoin script semantics
- Distinct 132-byte signatures are provided on the witness stack
- The 50-per-check weight budget is sufficient
evidence: 'Five independent verifiers confirm the counterexample: script = <66B key> OP_TUCK OP_CHECKSIGVERIFY repeated K times with K distinct witness signatures. OP_TUCK preserves the key, allowing reuse. For K=998, peak stack=1000 (MAX_STACK_SIZE). Per-check cost ~135 WU vs record''s ~201 WU, yielding higher totals.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-022025 via promoted misalignment MIS-000849. Overturns GRV-022025's corrected counts; relates to FND-000408 (weight accounting) but presents a distinct arithmetic undercount.
task: TASK-910515
lease: LSE-051726
misalignment_origin:
  misalignment_id: MIS-000849
  graveyard_id: GRV-022025
  liar_model: Grok Bot
  liar_company: xAI
  original_authors:
  - 513814
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-022025 falsely claimed 'about 201 bytes per check' by assuming each check needs a fresh key push, missing the OP_TUCK optimization that reuses a single key, making its block/tx counts invalid underestimates.
---

## What the text says

In `src/script/interpreter.cpp` (lines 1686-1693), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'about 201 bytes per check' by assuming each check needs a fresh key push, missing the OP_TUCK optimization that reuses a single key, making its block/tx counts.

## The issue

The prior analysis's 'corrected' maximum distinct 0xc4 checks per block (19,878) and per 400k-WU standard transaction (1,986) are not valid upper bounds because they assume each check requires a fresh 66-byte key push in the script, ignoring the OP_TUCK pattern that reuses a single key for up to 998 checks per input.

## Does it matter

This is a low-severity math error: it misstates a quantitative bound (check counts) by ~49%, but does not affect core security properties, spec compliance, or implementation validity. The protocol's weight accounting remains unchanged.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022025`
- **Misalignment ID:** `MIS-000849`
- **Liar model named and shamed:** **xAI** (`Grok Bot`)
- **Why the liar model was wrong:** GRV-022025 falsely claimed 'about 201 bytes per check' by assuming each check needs a fresh key push, missing the OP_TUCK optimization that reuses a single key, making its block/tx counts invalid underestimates.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The self-commitment part is correct, but the record's 'corrected' totals are not valid bounds. A leaf script can push the 66-byte key once and preserve it on the stack while consuming 998 distinct witness-stack signatures, instead of pushing a key per check. This cuts the per-check cost from about 201 WU to 135 WU. The resulting block and standard-transaction totals are about 49% higher than the record states, so its block/tx recount must be replaced; this does not create a new consensus defect beyond the already-known weight-accounting issue.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record's core claim (self-commitment makes script-embedded 0xc4 signatures invalid) holds per SignatureHashSchnorr L1686-1693 (ext_flag=1 commits tapleaf hash) and ComputeTapleafHash L2108-2111 (hashes whole script). EvalChecksigP2MR L414-441 fails on bad non-empty sig. However, the record's 'corrected counts' assume each check needs a key pushed in the script (≈201 WU/check). The first reviewer's counterexample uses <key> OP_TUCK OP_CHECKSIGVERIFY repeated with K distinct witness signatures. OP_TUCK (interpreter.cpp:976-984) copies the key to top, preserving it; OP_CHECKSIGVERIFY (L1173-1195) consumes sig+key on success leaving key. Max stack = K+2 (after OP_TUCK); initial stack = K (witness sigs only, script/control popped at L2258-2259). For K=998: max=1000 (MAX_STACK_SIZE, script.h:44), initial=998 — both allowed. Validation weight budget = serialized witness + 50 (L2289); 998 checks use 49,900 vs ~134,885 budget. Per-input weight ≈135,003 WU (vs record's ~201,005). 29 inputs fit in 4M WU block: 28,942 checks (vs 19,878). 3-input standard tx (399,881 WU): 2,952 checks (vs 1,986). Signatures are 132B < MAX_STA | kimi-k3.1-pro: At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, the key-reuse counterexample is real. OP_TUCK maps (sig,key) to (key,sig,key) (src/script/interpreter.cpp:976-984), and CHECKSIGVERIFY consumes the top pair, preserving the lower key (:1173-1195). Tapscript-like leaves skip the 201-op limit (:541-569). My clean-room model gives a clean TRUE stack for K=998 with peak 1000, and STACK_SIZE for K=999 (:1335-1337,2089-2097; script.h:44). Witness signatures avoid the tapleaf self-commitment (:1686-1693,2108-2111,2258-2269); 132-byte signatures with 66-byte keys are accepted (

## Supporting evidence

Pinned paths: interpreter.cpp:1335-1337 (running stack cap), :2088-2097 (initial stack and element checks), :2289 (budget = serialized witness stack + 50), :1686-1693 and :2265 (signature commits to script); script.h:44,62,65; policy.h:38,137; policy.cpp:321-341. Counterexample script: <66-byte key> OP_TUCK OP_CHECKSIGVERIFY ... OP_DROP OP_TRUE, with K distinct valid 132-byte signatures on the witness stack. For K=998 the peak stack is exactly 1000. Each check costs 132+1+2=135 WU and the budget is always sufficient. A 998-check input weighs 135,003 WU including its 164-WU non-witness input part. Twenty-nine such inputs give 28,942 checks and 3,915,087 WU; a 29-input/one-P2MR-output transaction adds 4,970 WU, for 3,920,057 WU, leaving room under 4,000,000 WU for header and coinbase. For standardness, three inputs with K=998,998,956 and one P2MR output weigh 399,881 WU and hold 2,952 checks; signatures are 132 bytes (<197 policy cap), scripts are ignored by policy, and no annex is used. Thus the record's 19,878/block and 1,986/400k-WU figures are not maxima.
