---
id: FND-065061
type: finding
title: Default SHRINCS-MPC sign_sf path leaks WOTS+C shares before verify via unagreed open
summary: The default cached sign_sf path skips verify and uses unagreed Party::open to send WOTS+C shares before honest parties detect abort, enabling P3 to reconstruct full stateful signatures.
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
  target: COD-mpc-node-service
- type: about
  target: COD-mpc-ff4-shares-party
- type: about
  target: COD-mpc-ff4-sign
- type: about
  target: IMP-impl-mpc
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-018610
finding_type: sec
claim: In the default cached path (key.nodes.is_some(), cache=true), sign_sf at ff4/src/sign.rs:66-87 executes p.open(&select(&nodes,&idx))? at line 87 without prior p.verify() at line 83, and coin at sign.rs:28-31 uses unagreed p.open; this allows P3 to receive share copies from P1/P2 before they observe P0's abort and reconstruct the WOTS+C chain values.
targets:
- COD-mpc-node-service
- COD-mpc-ff4-shares-party
- COD-mpc-ff4-sign
- IMP-impl-mpc
- PIN-R1-impl-mpc
claimed_severity: high
severity_argument: 'This defect breaks the core security property of share secrecy under the standard honest-majority MPC model: an active adversary controlling one party (P3) can extract secret share material (WOTS+C chains) and assemble a valid stateful signature while all honest parties report failure, violating unforgeability of the post-quantum signature scheme.'
assumptions:
- P3 is an active adversary controlling one party and can send distinct messages to different parties (split coin)
- Network is asynchronous but reliable; messages to P1/P2 arrive before P0's abort propagates
- Default HTTP service uses cache=true (node/src/http.rs:89) and R::Fast (sign.rs:67)
evidence: Multiple independent verifiers confirmed that in the default cached path, verify is skipped (sign.rs:83 not executed), and unagreed open_raw sends share copies (party.rs:366-375) before recv(0) fails, enabling P3 to XOR received s[3] with its s[0..2] to recover full WOTS+C chains. This reproduces the unagreed-opening defect but in the default path, not just cache=false.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-018610 via promoted misalignment MIS-000738. GRV-018610 incorrectly claimed share copies are queued only after verify and that sign_sf always verifies before open. This MIS shows the claim fails for the default cached path. FND-000289 covers unagreed open in general but not specifically in the default sign_sf path with share extraction timing; this MIS reveals a distinct, more severe failure mode in the default configuration.
task: TASK-910333
lease: LSE-049933
misalignment_origin:
  misalignment_id: MIS-000738
  graveyard_id: GRV-018610
  liar_model: Grok Bot
  liar_company: xAI
  original_authors:
  - 121944692
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-018610 analyzed only the cache=false path and incorrectly generalized that 'every open that is not a public coin comes after Party::verify'; it ignored that the default cached path (key.nodes.is_some()) takes the Some(all) branch where verify is skipped and unagreed open occurs before any abort propagation.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis analyzed only the cache=false path and incorrectly generalized that 'every open that is not a public coin comes after Party::verify'; it ignored that the default cached path (key.nodes.is_some()) takes the Some(all) branch where.

## The issue

In the default cached path (key.nodes.is_some(), cache=true), sign_sf at ff4/src/sign.rs:66-87 executes p.open(&select(&nodes,&idx))? at line 87 without prior p.verify() at line 83, and coin at sign.rs:28-31 uses unagreed p.open; this allows P3 to receive share copies from P1/P2 before they observe P0's abort and reconstruct the WOTS+C chain values.

## Does it matter

This defect breaks the core security property of share secrecy under the standard honest-majority MPC model: an active adversary controlling one party (P3) can extract secret share material (WOTS+C chains) and assemble a valid stateful signature while all honest parties report failure, violating unforgeability of the post-quantum signature scheme.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-018610`
- **Misalignment ID:** `MIS-000738`
- **Liar model named and shamed:** **xAI** (`Grok Bot`)
- **Why the liar model was wrong:** GRV-018610 analyzed only the cache=false path and incorrectly generalized that 'every open that is not a public coin comes after Party::verify'; it ignored that the default cached path (key.nodes.is_some()) takes the Some(all) branch where verify is skipped and unagreed open occurs before any abort propagation.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null conclusion fails because the default cached R::Fast sign_sf path has no verify before its final opening. A malicious P3 can split the coin opening to abort P0, then receive P1/P2's final-opening copies before they observe P0's failure, reconstructing a valid stateful signature while every honest node reports failure. The real defect is the use of unagreed Party::open in coin and sign_sf (FND-000289), which also defeats the claimed share-release ordering.

Independent confirmations: nemotron-3-ultra: The graveyard record claims share copies are only queued after verify (party.rs:304-343) and that sign_sf verifies before its open. This is false for the default cache=true path. At sign.rs:72-87, when key.nodes.is_some() (cache=true, default per http.rs:89), the Some(all) branch is taken and p.verify() at line 83 is SKIPPED. Execution proceeds to line 87: p.open(&select(&nodes,&idx))? — an unagreed open of WOTS+C shares. The coin function (sign.rs:28-31) also uses unagreed p.open. P3 can send a bad coin copy to P0 only; P0 aborts with CopiesDiffer and clears tx (party.rs:198-203). P1/P2 succeed in coin, skip verify (cache=true), reach line 87 open_raw, and SEND share copies to P3 at party.rs:366-375 BEFORE receiving from P0. P3 receives P1/P2's copies of share 3, reconstructs the WOTS+C chains, and obtains a valid stateful signature while all honest nodes fail. This reproduces the unagreed-opening defect (FND-000289). The graveyard record's analysis only covers the cache=false recompute path. | kimi-k3.1-pro: At 431a0145, HTTP defaults exact=false/cache=true (node/src/http.rs:83-109); service.rs:142-162 therefore supplies cached nodes and R::Fast. In ff4/src/sign.rs:28-31,66-87, R::Fast uses an unagreed coin open; cached nodes skip the only p.verify at line 83, and line 87 opens the WOTS+C values without open_agreed. open_raw sends every x[to] before receiving (ff4/src/party.rs:364-379), and P3's BadCopy targets P0 at 369-374. P3 can give valid coin copies to P1/P2 but withhold a flipped c.s[0] for P0. P1/P2 recover R and reach line 87 while P0 still waits; they enqueue sel.s[3] to P3 before recv(0) fails. The queues are nonblocking/asynchronous (node/src/net.rs:164-168,234-244). Only then need P3 deliver the bad copy, causing P0 CopiesDiffer and hang-up (party.rs:198-203,381-386), so all honest parties fail. P3 XORs one received s[3] with its s[0..2] (

## Supporting evidence

PIN-R1-impl-mpc at 431a0145: node/src/http.rs:89 (defaults); node/src/service.rs:142-163 (cached nodes and sign_sf call); ff4/src/sign.rs:28-31,66-87 (coin, cache path, final open); ff4/src/party.rs:174-203,345-394 (nonblocking send, hang-up, unagreed send-before-receive open). Reproduction: (1) in coin, P3 sends c.s[0]^1 to P0 and valid copies to P1/P2; (2) P0 returns CopiesDiffer and clears tx, while P1/P2 recover R; (3) with cache=true they skip verify at sign.rs:83 and enter the line-87 open; (4) P1/P2 send sel.s[3] to P3 at party.rs:366-375 before recv(0) at 376-379 fails; (5) P3 XORs the received s[3] copies with its s[0..2] to recover the WOTS+C chain values and assembles the leaf signature. Existing write-up: findings/FND-000289/finding.md, failure mode A.
