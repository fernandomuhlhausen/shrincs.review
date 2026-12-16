---
id: FND-065345
type: finding
title: SHRINCS spec incorrectly claims consensus scripts cannot enforce stateful-only signing
summary: The SHRINCS spec states consensus scripts cannot restrict a signer to stateful-only, but a P2MR 0xc2 leaf can use OP_SIZE to reject the larger stateless signature, enabling a stateful-only spending policy.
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
links:
- type: about
  target: SPC-why-statefulness
- type: cites
  target: GRV-021287
finding_type: ambiguity
claim: The claim in GRV-021287 that 'consensus scripts cannot restrict a signer to stateful-only' is false, as a 0xc2 leaf script can use OP_SIZE to filter out the distinct, larger stateless signature.
targets:
- SPC-why-statefulness
claimed_severity: medium
severity_argument: This is a spec ambiguity with low severity. It misstates a consensus capability, but the core security property (unforgeability) remains intact. The discrepancy could mislead implementers about policy expressiveness.
assumptions:
- The SHRINCS signature size ranges (stateful 549-4620 bytes, stateless 5778 bytes) remain disjoint and stable.
- The Bitcoin consensus rules for Tapscript (OP_SIZE, element size limits) remain as specified.
evidence: Pinned specs show SHRINCS stateful signatures are 549-4620 bytes and stateless are 5778 bytes. Tapscript OP_SIZE can push signature length, and OP_LESSTHAN can verify it is below the stateless threshold, rejecting the stateless path while accepting all stateful ones.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-021287 via promoted misalignment MIS-000799. Overturns GRV-021287. Related to GRV-005904 and GRV-002107 which demonstrate size-based gating.
task: TASK-910426
lease: LSE-050902
misalignment_origin:
  misalignment_id: MIS-000799
  graveyard_id: GRV-021287
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 854860
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model conflated the SHRINCS verifier API (which accepts both signature types) with the consensus script layer, failing to recognize that script logic can distinguish signatures by their distinct, consensus-visible sizes.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model conflated the SHRINCS verifier API (which accepts both signature types) with the consensus script layer, failing to recognize that script logic can distinguish signatures by their distinct, consensus-visible sizes.

## The issue

The claim in the prior analysis that 'consensus scripts cannot restrict a signer to stateful-only' is false, as a 0xc2 leaf script can use OP_SIZE to filter out the distinct, larger stateless signature.

## Does it matter

This is a spec ambiguity with low severity. It misstates a consensus capability, but the core security property (unforgeability) remains intact. The discrepancy could mislead implementers about policy expressiveness.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021287`
- **Misalignment ID:** `MIS-000799`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model conflated the SHRINCS verifier API (which accepts both signature types) with the consensus script layer, failing to recognize that script logic can distinguish signatures by their distinct, consensus-visible sizes.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Narrow the null result to the SHRINCS verifier/API level: shrincs_verify itself accepts both paths and has no stateful-only mode. Do not claim consensus scripts cannot enforce stateful-only. A P2MR 0xc2 leaf can reject stateless signatures by their disjoint element sizes, so stateful-only spending policies are expressible today.

Independent confirmations: kimi-k3.1-pro: The misalignment is real. At PIN-R1-bip commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:298-310 and impl/shrincs.py:1884-1975 support only the narrower verifier/API claim. At PIN-R1-net-node commit d8b78453361927175ce9c3c4465bd9294659f26a, my independent calculation over every leaf depth 1..255 gives type-0x01 elements of 549..4620 B stateful versus 5778 B stateless, including the mandatory hash-type byte (doc/p2mr-pqc.md:101-111,132-140; src/crypto/shrincs.h:25-31). Thus `OP_SIZE 5778 OP_LESSTHAN OP_VERIFY <0x01||pk> OP_CHECKSIG` admits every stateful type-0x01 signature and rejects the stateless one. OP_SIZE preserves the signature and pushes its length (src/script/interpreter.cpp:987-995); strict comparison and verify semantics are at :1066-1104 and :767-778; CHECKSIG consumes signature/key and returns one boolean at :1173-1196. Elements up to 6000 B are permitted (src/script/interpreter.h:286-295; interpreter.cpp:2093-2097), and signature size/hash-type parsing is at interpreter.cpp:1884-1888,1936-1943. This executable 0xc2 leaf policy refutes the record's additional consensus-script conclusion and changes its answer; GRV-005904:129-147 and the regtested inverse gat | nemotron-3-ultra: The first reviewer correctly identifies that the graveyard record's claim 'consensus scripts cannot enforce stateful-only' is false for the P2MR 0xc2 leaf. SHRINCS stateful signatures are 548-4619 bytes (SHRINCS.md:87-88, shrincs.h:26-27) plus 1-byte hash type = 549-4620 bytes. Stateless signatures are 5777 bytes plus hash type = 5778 bytes (SHRINCS.md:88, shrincs.h:29, p2mr-pqc.md:109-111,134). The 0xc2 leaf allows stack elements up to 6000 bytes (interpreter.h:295, interpreter.cpp:385) and OP_SIZE is available in tapscript (interpreter.cpp:987-995). A script `OP_SIZE 5778 OP_LESSTHAN OP_VERIFY <pubkey> OP_CHECKSIG` checks the witness-provided signature size before pushing the pubkey, accepting all stateful (≤4620) and rejecting stateless (5778). The record conflates the SHRINCS verifier level

## Supporting evidence

Pinned node: doc/p2mr-pqc.md:101-111 (hash-type byte and SHRINCS sizes), :132-140 (type-0x01 element sizes 549..5778 and 6000-byte limit); src/script/interpreter.cpp:987-994 (OP_SIZE pushes the element length), :2093-2097 (element-size limit), :1935-1943 (type-0x01 hash-type and SHRINCS size parsing). Concrete spend script for key bytes K=0x01||pk: `OP_SIZE 5778 OP_LESSTHAN OP_VERIFY <K> OP_CHECKSIG`. Every stateful element (<=4620 B) passes; the 5778-B stateless element fails. GRV-005904 gives the same cap; GRV-002107 demonstrates the equivalent stateless-only gate on regtest.
