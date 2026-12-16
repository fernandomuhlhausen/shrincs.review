---
id: FND-065529
type: finding
title: Flockroot carrier transaction weight miscalculation leads to incorrect reorg relay conclusion
summary: The graveyard record incorrectly claimed all Flockroot proof carriers exceed Bitcoin's 400,000 WU relay limit, but the 64-spend smoke test carrier weighs only 175,334 WU and would not be dropped for excess weight after a reorg.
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
- pin: PIN-R1-impl-flockroot
  path: src/block.rs
  lines: 84-180
  symbol: validate_flockroot_block
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/block.rs#L84-L180
- pin: PIN-R1-impl-flockroot
  path: docs/construction.md
  lines: 109-124
  symbol: Block proof carrier
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/docs/construction.md#L109-L124
- pin: PIN-R1-impl-flockroot
  path: docs/implementation.md
  lines: 104-110
  symbol: Validation and transaction model
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/docs/implementation.md#L104-L110
- pin: PIN-R1-impl-flockroot
  path: docs/benchmarks.md
  lines: 28-40
  symbol: proof size
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/docs/benchmarks.md#L28-L40
links:
- type: about
  target: COD-flockroot-block
- type: about
  target: PIN-R1-impl-flockroot
- type: about
  target: IMP-impl-flockroot
- type: cites
  target: GRV-020744
finding_type: discrepancy
claim: GRV-020744's universal claim that Flockroot witness-carrier transactions 'weigh well above the 400,000 WU standard limit' and are dropped after a reorg is false for the 64-spend smoke test (175,334 WU), contradicting the record's own cited 175-731 KB proof size range.
targets:
- COD-flockroot-block
- PIN-R1-impl-flockroot
- IMP-impl-flockroot
claimed_severity: medium
severity_argument: This is a low severity discrepancy because it corrects a factual error in relay analysis but does not affect core security properties. The error could mislead implementers about reorg behavior for small proofs, but the overall relay analysis remains mostly intact.
assumptions:
- Benchmark proof sizes are accurate
- Bitcoin Core's 400,000 WU standard weight limit applies
- Carrier transaction construction follows the pinned implementation
evidence: Proof size of 174,976 bytes from benchmarks.md, carrier adds 9 header bytes, transaction construction from benchmark.rs yields total weight of 175,334 WU (61*4 + 175,090 witness bytes), which is below the 400,000 WU limit in Bitcoin Core policy.h.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-020744 via promoted misalignment MIS-000828. Overturns GRV-020744's universal reorg claim; no existing FND covers this specific weight miscalculation.
task: TASK-910478
lease: LSE-051279
misalignment_origin:
  misalignment_id: MIS-000828
  graveyard_id: GRV-020744
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 23396902
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed all Flockroot carriers exceed the 400,000 WU limit, but the smallest proof (175 KB) yields a carrier under that limit, invalidating the universal reorg-eviction rationale.
---

## What the text says

In `src/block.rs` (lines 84-180), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed all Flockroot carriers exceed the 400,000 WU limit, but the smallest proof (175 KB) yields a carrier under that limit, invalidating the universal reorg-eviction rationale.

## The issue

The prior analysis's universal claim that Flockroot witness-carrier transactions 'weigh well above the 400,000 WU standard limit' and are dropped after a reorg is false for the 64-spend smoke test (175,334 WU), contradicting the record's own cited 175-731 KB proof size range.

## Does it matter

This is a low severity discrepancy because it corrects a factual error in relay analysis but does not affect core security properties. The error could mislead implementers about reorg behavior for small proofs, but the overall relay analysis remains mostly intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020744`
- **Misalignment ID:** `MIS-000828`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed all Flockroot carriers exceed the 400,000 WU limit, but the smallest proof (175 KB) yields a carrier under that limit, invalidating the universal reorg-eviction rationale.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's reorg conclusion rests on the claim that the carrier version is far above Bitcoin Core's 400,000 WU standard transaction weight. That is false at the low end of the record's own cited 175-731 KB range. A 174,976-byte proof plus the 9-byte carrier header is witness data, so it contributes about 175k WU, not 4x that. The 64-spend smoke carrier transaction is about 175,334 WU and is not dropped for excess weight. Weight therefore does not establish that the carrier cannot re-enter a mempool after a reorg; a Flockroot-specific policy or validity reason would be needed. Larger 435,361- and 731,493-byte proofs are overweight, so the error is the universal claim, not the whole relay analysis.

Independent confirmations: nemotron-3-ultra: The graveyard record claims the carrier transaction is 'far above the 400,000 WU standard limit and is dropped' after a reorg. The pinned benchmarks.md:156 records a 174,976-byte proof for the 64-spend smoke test. block.rs:61-66 shows the carrier adds 9 bytes (8 magic + 1 version). benchmark.rs:149-172,206-207 builds a 1-input/1-output transaction with 96-byte payload plus carrier. Weight calculation: base tx 61 bytes = 244 WU; witness = marker(1)+flag(1)+count(1)+payload_len(1)+96+carrier_len(5)+174,985 = 175,090 WU; total = 175,334 WU < 400,000 WU. The record's universal reorg claim is false at the low end of its own cited 175-731 KB range. Only 435 KB and 731 KB proofs are overweight. The first reviewer's misalignment verdict is correct. | kimi-k3.1-pro: At flockroot 246f2559, docs/benchmarks.md:148-160 gives a 174,976-byte proof. src/bin/benchmark.rs:149-162 defines the 61-byte stripped one-input/one-output transaction; lines 170-172 and 206-207 supply its 96-byte first witness item and append the carrier, while src/block.rs:61-65 adds 9 carrier-header bytes. Thus the carrier is 174,985 bytes with a 5-byte CompactSize prefix, witness data plus marker/flag is 2+1+97+5+174,985=175,090 bytes, and total weight is 61*4+175,090=175,334 WU. This is below the 400,000-WU maximum at net-node d8b7845 src/policy/policy.h:37-38; policy.cpp:111-115 rejects only greater weight. The same calculation gives 435,719 and 731,851 WU for the larger proofs. Therefore weight cannot support GRV-020744's universal reorg-eviction rationale (record lines 50, 81, 97-100): that conclusion must be limited to sufficiently large carriers or justif

## Supporting evidence

docs/benchmarks.md:155-159 gives proof size 174,976 bytes for the 64-spend smoke block. src/bin/benchmark.rs:149-173 builds one-input/one-output transactions and lines 206-207 append the carrier to the first witness; src/block.rs:61-65 adds the 8-byte magic and 1-byte version. For that transaction shape: base serialization is 61 bytes => 244 WU; witness serialization is 2 (marker/flag) + 1 (item count) + 1 + 96 (payload) + 5 + 174,985 (carrier) = 175,090 bytes, i.e. 175,090 WU; total 175,334 WU < 400,000 WU. The 175 KB carrier is not overweight, contradicting the record's reorg rationale.
