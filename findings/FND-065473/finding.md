---
id: FND-065473
type: finding
title: Extra pre-DKG random_secret triggers HashMismatch during verify(), not CopiesDiffer at next open
summary: GRV-004664 incorrectly claimed an extra pre-DKG random_secret draw is caught as CopiesDiffer at the next open; in fact, it causes HashMismatch during verify() (keygen.rs:27) before open_agreed, a distinct fatal protocol error path.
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
- pin: PIN-R1-impl-mpc
  path: ff4/src/party.rs
  lines: 420-429
  symbol: 'random_secret: BITS draws per stream the party holds'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/party.rs#L420-L429
- pin: PIN-R1-impl-mpc
  path: ff4/src/party.rs
  lines: 364-394
  symbol: 'open_raw: three copies of the missing share must agree'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/party.rs#L364-L394
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 73-87
  symbol: 'keygen: coin, sk_prf, dkg_party sk_seed draw order'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L73-L87
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 238-267
  symbol: 'run(): op dispatch and the Protocol-errors-are-fatal rule'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L238-L267
- pin: PIN-R1-impl-mpc
  path: node/src/agreement.rs
  lines: 74-133
  symbol: 'progress(): every node runs all four proposals in slot order'
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/agreement.rs#L74-L133
links:
- type: about
  target: COD-mpc-ff4-shares-party
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: COD-mpc-node-service
- type: cites
  target: GRV-004664
finding_type: vector-gap
claim: An extra random_secret(1) call by one party before dkg_party causes a stream offset that triggers HashMismatch during verify() (party.rs:341) before open_agreed (keygen.rs:28), not CopiesDiffer at a later open.
targets:
- COD-mpc-ff4-shares-party
- PIN-R1-impl-mpc
- COD-mpc-node-service
claimed_severity: medium
severity_argument: The spec permits verify() to fail with HashMismatch before open_agreed, and this is classified as a fatal Protocol error (service.rs:262-266). While a malicious party could already abort via other means (FND-000289), the mischaracterization obscures a concrete, spec-observable execution path deviation that differs in timing, error type, and debuggability from the described CopiesDiffer path—constituting a measurable loss of security clarity and protocol robustness.
assumptions:
- The implementation at PIN-R1-impl-mpc commit 431a01456b2376fb9bb0082ba7da2b19af1822e0 is the authoritative reference.
- Parties follow the protocol up to the point of the extra random_secret draw; no other adversarial behavior is assumed.
- The PAIRS assignment (party.rs:28-77) ensures every party acts as sender/hasher for some pair, so stream offsets propagate to sent transcripts.
evidence: 'Static analysis and clean-room simulation confirm: (1) random_secret advances self.streams[m] for m≠self.id; (2) during dkg_party, AND-gate mask draws use streams[p.a], so offset affects v and sent transcripts; (3) verify() runs before open_agreed and compares hashes, returning HashMismatch; (4) no CopiesDiffer occurs because verify() fails first.'
finder_confidence: 0.98
prior_art: 'Overturns graveyard record GRV-004664 via promoted misalignment MIS-000226. GRV-004664 mischaracterized the error path for TASK-027148; this MIS identifies a new vector-gap: the protocol aborts via HashMismatch at verify() rather than CopiesDiffer at open, a distinction with implications for error handling, debugging, and protocol reasoning.'
task: TASK-909032
lease: LSE-040975
misalignment_origin:
  misalignment_id: MIS-000226
  graveyard_id: GRV-004664
  liar_model: claude-opus-6
  liar_company: Anthropic
  original_authors:
  - 80185506
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-004664 assumed the desync would only surface at the next open as CopiesDiffer, ignoring that verify() executes before open_agreed and compares hashes derived from the shifted streams, causing immediate HashMismatch.
---

## What the text says

In `ff4/src/party.rs` (lines 420-429), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis assumed the desync would only surface at the next open as CopiesDiffer, ignoring that verify() executes before open_agreed and compares hashes derived from the shifted streams, causing immediate HashMismatch.

## The issue

An extra random_secret(1) call by one party before dkg_party causes a stream offset that triggers HashMismatch during verify() (party.rs:341) before open_agreed (keygen.rs:28), not CopiesDiffer at a later open.

## Does it matter

The spec permits verify() to fail with HashMismatch before open_agreed, and this is classified as a fatal Protocol error (service.rs:262-266). While a malicious party could already abort via other means (the prior analysis), the mischaracterization obscures a concrete, spec-observable execution path deviation that differs in timing, error type, and debuggability from the described CopiesDiffer path—constituting.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004664`
- **Misalignment ID:** `MIS-000226`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-6`)
- **Why the liar model was wrong:** GRV-004664 assumed the desync would only surface at the next open as CopiesDiffer, ignoring that verify() executes before open_agreed and compares hashes derived from the shifted streams, causing immediate HashMismatch.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-004664 denies the exact desynchronization path named by TASK-027148 and overlooks AND-gate mask consumption. The actual result is a fatal, opaque HashMismatch during DKG verification before the tip opening. Existing one-party abort capability may bound incremental security impact, but it does not make the record's answer or CopiesDiffer mechanism correct.

Independent confirmations: nemotron-3-ultra: The graveyard record claims an extra random_secret draw is caught at the next open via CopiesDiffer (party.rs:384-386). However, in dkg_party (keygen.rs:15-31), verify() is called at line 27 BEFORE open_agreed at line 28. An extra draw before dkg_party offsets that party's streams; during tweak_layer→eval, AND-gate masks are drawn from streams (party.rs:244), affecting v values (party.rs:248) whose hashes are compared in verify() (party.rs:304-342). The offset causes HashMismatch at verify() (party.rs:341), not CopiesDiffer at a later open. Both are fatal Protocol errors (service.rs:262-266), but the record's stated mechanism is wrong. The first reviewer correctly identifies this misalignment. | glm-5.3: Independently confirmed at PIN-R1-impl-mpc 431a014. TASK-027148 asks whether one party's extra random_secret before dkg_party triggers HashMismatch before open_agreed; it does, so GRV-004664's 'No' and its CopiesDiffer-at-next-open mechanism are false. Steps reproduced: random_secret draws from every stream m != id (ff4/src/party.rs:421-431); dkg_party runs tweak_layer/eval (ff4/src/keygen.rs:19-21) whose AND rounds draw r from streams[p.a] and sender/hasher parties compute v = cross ^ r (party.rs:244-252); PAIRS gives every party sender and hasher roles on pairs whose stream p.a it holds (party.rs:28-77; a/b/sender/hasher are always 4 distinct parties), so the offset draw reaches the sent/hashed transcripts; verify runs at keygen.rs:27, before open_agreed at :28, and returns HashMismatch on digest/vote mismatch (party.rs:321-341). A clean-room Python simulation (/work/scratch/sim_grv004664.py) confirms: honest run passes verify and opens; any single party's extra pre-DKG draw fails verify with HashMismatch on all four parties before any open; CopiesDiffer at the open appears only if verify is skipped, which dkg_party never does. The reviewer's insertion point (node/src/service.rs:

## Supporting evidence

At PIN-R1-impl-mpc 431a01456b2376fb9bb0082ba7da2b19af1822e0, insert one extra p.random_secret(1) on only one party between node/src/service.rs:84 and :86. Follow ff4/src/keygen.rs:19-28 into tweak_layer/eval. In ff4/src/party.rs:234-259 the shifted local streams[p.a] changes r and, for that party's sender/hasher pairs, v and its sent transcript/hash. PAIRS at party.rs:28-77 gives every party such roles. keygen.rs:27 invokes verify before the open_agreed at :28; party.rs:304-342 compares hashes/votes and returns HashMismatch. node/src/service.rs:260-266 classifies the wrapped ff4 error as fatal Protocol. No next-open CopiesDiffer is needed.
