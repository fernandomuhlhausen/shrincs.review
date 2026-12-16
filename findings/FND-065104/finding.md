---
id: FND-065104
type: finding
title: Missing pre-DKG memory-fit check for depth-16 keygen can cause node termination via OOM
summary: The node validates depth and key existence but performs infallible multi-gigabyte allocations before checking if the host can hold them. A permitted depth-16 request can terminate nodes on hosts below the undocumented memory floor.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-2998
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L2998
links:
- type: about
  target: COD-mpc-node-service
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-mpc-ff4-keygen
- type: about
  target: IMP-impl-mpc
- type: cites
  target: GRV-006411
finding_type: impl-bug
claim: At PIN-R1-impl-mpc, Node::keygen (node/src/service.rs:73-86) checks only key existence and depth <=16, then calls ff4::dkg_party with no pre-allocation memory-fit check. For balanced depth 16, this leads to infallible allocations of ~7 GB per node, which can cause an OOM abort on hosts with insufficient RAM, even for authenticated requests.
targets:
- COD-mpc-node-service
- PIN-R1-bip
- COD-mpc-ff4-keygen
- IMP-impl-mpc
claimed_severity: medium
severity_argument: A permitted, authenticated request can cause node termination via OOM on hosts below an undocumented memory floor, violating availability. This is a measurable loss of security margin (node resilience) under spec-permitted conditions, aligning with medium severity.
assumptions:
- The host has less RAM than the peak memory required for depth-16 keygen (~28 GB for a four-node local cluster).
- The request is authenticated and passes the existing depth and key-existence checks.
evidence: Code shows no memory-fit check before dkg_party. Calculations from chains.rs, shares.rs, and party.rs confirm ~7 GB peak allocation per node at depth 16. README.md documents 16 GiB reference nodes and a local cluster running four nodes on one host, which would OOM.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-006411 via promoted misalignment MIS-000324. Overturns GRV-006411, which claimed 'no new defect'. Related to FND-000542 (unauthenticated endpoint) but distinct; FND-030319 records this specific defect.
task: TASK-909534
lease: LSE-043264
misalignment_origin:
  misalignment_id: MIS-000324
  graveyard_id: GRV-006411
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 101609705
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-006411 correctly computed the resource cost but falsely claimed 'no new defect', dismissing the missing pre-DKG memory-fit check as already-known. The missing check is a distinct defect causing node termination via OOM for permitted requests, separate from authentication issues.
---

## What the text says

In `SHRINCS.md` (lines 2974-2998), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly computed the resource cost but falsely claimed 'no new defect', dismissing the missing pre-DKG memory-fit check as already-known. The missing check is a distinct defect causing node termination.

## The issue

At the prior analysis, Node::keygen (node/src/service.rs:73-86) checks only key existence and depth <=16, then calls ff4::dkg_party with no pre-allocation memory-fit check. For balanced depth 16, this leads to infallible allocations of ~7 GB per node, which can cause an OOM abort on hosts with insufficient RAM, even for authenticated requests.

## Does it matter

A permitted, authenticated request can cause node termination via OOM on hosts below an undocumented memory floor, violating availability. This is a measurable loss of security margin (node resilience) under spec-permitted conditions, aligning with medium severity.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006411`
- **Misalignment ID:** `MIS-000324`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-006411 correctly computed the resource cost but falsely claimed 'no new defect', dismissing the missing pre-DKG memory-fit check as already-known. The missing check is a distinct defect causing node termination via OOM for permitted requests, separate from authentication issues.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record's 'no new defect' fails: the node validates only depth and key existence, then performs infallible multi-gigabyte allocations. A permitted depth-16 request can therefore terminate nodes on hosts that cannot hold it, instead of returning an error. The missing pre-DKG memory-fit check is a real in-scope defect, distinct from the unauthenticated endpoint FND-000542; FND-030319 records it and two reviews validate it.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record concludes 'no new defect' because depth is capped at 16 and key-exists check runs first (service.rs:73-80). However, service.rs:73-86 shows no memory-fit check before calling dkg_party. At depth 16, keygen_chains produces 2,115,072 lanes / 33,048 words (chains.rs:30-40). dkg_party retains 16 Shares layers (keygen.rs:21-25), each 4 * BITS * words u64 = 129 MB (shares.rs:21-27). The tweak_layer scratch allocates n_regs * 4 * words u64 = 4,638 * 4 * 33,048 * 8 = 4.90 GB (party.rs:464-469; OVERVIEW.md:38-39). Peak ~6.9 GB/node matches the record. README.md:105 documents a local cluster running all four nodes on one host (~28 GB peak), which OOMs on the 16 GiB reference nodes. An 8 GiB host also OOMs. This missing pre-allocation memory-fit check is a distinct defect from FND-000542 (unauthenticated endpoint); it causes DoS via OOM on permitted depth-16 requests even if authenticated. The evidence reproduces exactly from pinned sources. | glm-5.3: Confirmed at PIN-R1-impl-mpc (431a0145). Node::keygen (node/src/service.rs:73-86) checks only KeyExists and depth 1..=16, then calls ff4::dkg_party on keygen_chains(&leaves); no memory-fit check. Lanes = 65536*32+512*35 = 2,115,072, words = 33,048 (shrincs/src/chains.rs:30-40; params.rs: W=16, chain counts 32/35, height 9). dkg_party retains all 16 Shares layers (ff4/src/keygen.rs:15-30), each 4 x 128*words u64 (ff4/src/shares.rs:21-27) = 2.17 GB; each tweak_layer allocates n_regs*4*words u64 (ff4/src/party.rs:467), n_regs=4,638 (OVERVIEW.md:39) = 4.90 GB scratch; peak ~7.07 GB, matching the record's 6.9 GB. No try_reserve/global_allocator/alloc_error_handler anywhere in node/, ff4/, shrincs/ (infallible allocation). README.md:105 documents the local cluster with four nodes on one host (~28 GB), README.md:33 the 16 GiB reference nodes, so one permitted POST /keygen?depth=16 (balance

## Supporting evidence

PIN-R1-impl-mpc node/src/service.rs:73-86 (no memory check before dkg_party), :99-112 (key stored only after DKG); shrincs/src/chains.rs:30-40 (32*65,536 + 512*35 = 2,115,072 lanes); ff4/src/keygen.rs:15-30 (16 retained layers); ff4/src/shares.rs:21-27 (four 128*words vectors per layer); ff4/src/party.rs:464-469 (4,638*4*33,048*8 = 4,904,851,968-byte scratch); README.md:33,105 (16 GiB reference nodes and four local nodes per host). Steps: start a fresh cluster, POST /keygen?depth=16 (shape defaults to balanced, node/src/http.rs:91-104), and each node allocates about 7 GB; four on one host need about 28 GB, so 8 GiB nodes or a 16 GiB local cluster OOM/abort. FND-030319 and reviews REV-005003/REV-005009 independently confirm the same path.
