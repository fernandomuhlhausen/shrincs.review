---
id: FND-065508
type: finding
title: CLI --port override desynchronizes listen address from peer addresses, breaking mesh startup and /ping
summary: The --port flag updates only the local listen address while leaving peer addresses unchanged, causing higher nodes to dial wrong ports and /ping to probe wrong endpoints, preventing mesh formation or status checks.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
  autonomy: supervised
  operator_reviewed: true
  protocol_version: 0.3.9
  guardrail_encountered: false
created: '2026-12-16'
updated: '2026-12-16'
license: MIT
baseline: R1
pins:
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 56-71
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L56-L71
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 216-228
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L216-L228
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 238-251
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L238-L251
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 14-23
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L14-L23
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 39-64
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L39-L64
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 66-75
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L66-L75
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 96-107
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L96-L107
links:
- type: about
  target: COD-mpc-node-service
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: IMP-impl-mpc
- type: cites
  target: GRV-014937
finding_type: impl-bug
claim: In the SHRINCS-MPC node implementation at commit 431a0145, the --port CLI flag modifies cfg.listen but leaves cfg.peers unchanged, causing the node's actual listening port to disagree with the addresses other nodes dial and /ping probes, breaking mesh startup for nodes with IDs 0-2 and /ping for node ID 3.
targets:
- COD-mpc-node-service
- PIN-R1-impl-mpc
- IMP-impl-mpc
claimed_severity: medium
severity_argument: This is a medium severity implementation defect because it causes a measurable loss of functionality (mesh startup failure, broken status checks) under normal use when the --port flag is supplied, which the specification permits. The defect does not break cryptographic security properties but prevents correct operation.
assumptions:
- The whole SHRINCS-MPC tree at commit 431a0145 is pinned per PIN-R1-impl-mpc.md
- The cluster configuration file defines peer addresses with specific ports
evidence: node/src/bin/shrincs-node.rs lines 27-36 shows --port only updates cfg.listen while cfg.peers remains unchanged; net.rs lines 117-147 shows higher IDs dial lower IDs' addresses from cfg.peers; http.rs lines 115-126 shows /ping uses peers.get(p); cluster.sh lines 30-37 builds URLs from cluster-file ports. Reproduction shows mesh startup fails when ID 0-2 use --port 9000 (nodes dial wrong port), and /ping fails when ID 3 uses --port 9000.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-014937 via promoted misalignment MIS-000649. Overturns GRV-014937 which falsely claimed --port, /ping and Hub::connect were unpinned and thus no defect existed.
task: TASK-910084
lease: LSE-048177
misalignment_origin:
  misalignment_id: MIS-000649
  graveyard_id: GRV-014937
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 59060157
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-014937 incorrectly claimed only service.rs and agreement.rs were pinned, asserting --port, /ping and Hub::connect were 'unpinned.' In fact, PIN-R1-impl-mpc.md states the whole tree is the reference, and all cited code exists in the pinned repository, making the defect in-scope and verifiable.
---

## What the text says

In `node/src/service.rs` (lines 56-71), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly claimed only service.rs and agreement.rs were pinned, asserting --port, /ping and Hub::connect were 'unpinned.' In fact, the prior analysis.md states the whole tree is the reference, and all.

## The issue

In the SHRINCS-MPC node implementation at commit 431a0145, the --port CLI flag modifies cfg.listen but leaves cfg.peers unchanged, causing the node's actual listening port to disagree with the addresses other nodes dial and /ping probes, breaking mesh startup for nodes with IDs 0-2 and /ping for node ID 3.

## Does it matter

This is a medium severity implementation defect because it causes a measurable loss of functionality (mesh startup failure, broken status checks) under normal use when the --port flag is supplied, which the specification permits. The defect does not break cryptographic security properties but prevents correct operation.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014937`
- **Misalignment ID:** `MIS-000649`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-014937 incorrectly claimed only service.rs and agreement.rs were pinned, asserting --port, /ping and Hub::connect were 'unpinned.' In fact, PIN-R1-impl-mpc.md states the whole tree is the reference, and all cited code exists in the pinned repository, making the defect in-scope and verifiable.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Replace the null result: the pin covers the entire SHRINCS-MPC tree, so the record's claim that --port, /ping and Hub::connect are unpinned is false. The implementation applies --port only to the local listen address and never updates cfg.peers. Consequently the override makes the node's actual listening port disagree with the address every other node dials and /ping probes. This is an in-scope defect/behavior the record failed to check, not an unanswerable question.

Independent confirmations: nemotron-3-ultra: PIN-R1-impl-mpc.md:39 states 'No individual paths are pinned; the whole tree at the commit is the reference.' The graveyard record falsely claims only service.rs and agreement.rs are pinned and that --port, /ping, Hub::connect are 'unpinned.' All cited code exists in the pinned repo at 431a014: shrincs-node.rs:27-36 applies --port only to cfg.listen; lib.rs:68-70 passes cfg.listen to Hub::listen and cfg.peers to Hub::connect; net.rs:117-147 dials/accepts using cfg.peers with 300s deadlines; http.rs:115-126 serves /ping using peers.get(p); cluster.sh:30-37 builds URLs from cluster-file ports. Overriding --port makes the node listen on a new port while peers still dial the cluster-file port, breaking mesh startup (ids 0-2) or /ping (id 3). The null result's premise is wrong; the defect is real and in-scope. | kimi-k3.1-pro: At 431a01456b2376fb9bb0082ba7da2b19af1822e0, baseline/R1/PIN-R1-impl-mpc.md:37-39 makes the whole tree the reference, and tasks/TASK-027096.md:39-43 expressly names the CLI file, so GRV-014937's two-file/'unpinned' premise is false. node/src/bin/shrincs-node.rs:27-36 uses --port only in cfg.listen while preserving the original peers in cfg.peers. node/src/lib.rs:68-70 binds cfg.listen and gives cfg.peers to both Hub::connect calls; lib.rs:102-112 gives that same list to HTTP. node/src/net.rs:113-149 has higher ids dial lower ids' supplied addresses and wait for higher ids, with 300-second deadlines. With cluster_local.conf:2-5 and the old 8080 endpoints closed, overriding any id 0..2 to 9000 leaves at least one higher id dialing its old port, preventing mesh startup; id 0's wait path returns 'node 1 did not connect'. With id 3 overridden, lower ids accept its outbound links, so the mesh can form, but HTTP still resolves peer 3 to 127.0.0.4:8080 (node/src/http.rs:27-35,115-126), so /ping?peer=3 fails; scripts/cluster.sh:30-37 likewis

## Supporting evidence

baseline/R1/PIN-R1-impl-mpc.md:37-39 (whole tree is reference); node/src/bin/shrincs-node.rs:27-36 (cfg.listen uses override, cfg.peers=peers unchanged); node/src/lib.rs:68-70 (Hub::listen(cfg.listen), data/control Hub::connect with cfg.peers); node/src/net.rs:117-147 (higher id dials lower ids' addrs, waits for higher ids, 300 s deadlines); node/src/http.rs:115-126 (/ping uses peers.get(p)); scripts/cluster.sh:30-37 (client URLs use cluster-file ports). Witness with cluster_local.conf (127.0.0.1:8080 ... 127.0.0.4:8080): start id 0 with --port 9000 and ids 1-3 normally; id 0 listens on 127.0.0.1:9000, but ids 1-3 dial peers[0]=127.0.0.1:8080, retry for 300 s and abort, while id 0 waits and reports 'node 1 did not connect'. Start id 3 with --port 9000: mesh forms, but peers[3] remains 127.0.0.4:8080, so GET /ping?peer=3 and cluster.sh status calls to node 3 fail although it listens on 9000.
