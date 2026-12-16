---
id: FND-065511
type: finding
title: Confirm_keys reciprocal tag check prevents singleton honest-only abort sets
summary: The graveyard record falsely claimed a corrupt node can cause any non-empty set of honest nodes to abort naming only other honest nodes. Reciprocal tag checks force any honest-honest key mismatch to implicate both parties, making singleton abort sets naming only an honest node…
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
  path: node/src/net.rs
  lines: 261-339
  symbol: key_setup, confirm_keys
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/net.rs#L261-L339
- pin: PIN-R1-impl-mpc
  path: node/src/lib.rs
  lines: 61-147
  symbol: run
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/lib.rs#L61-L147
- pin: PIN-R1-impl-mpc
  path: node/src/bin/shrincs-node.rs
  lines: 40-43
  symbol: main
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/bin/shrincs-node.rs#L40-L43
- pin: PIN-R1-impl-mpc
  path: OVERVIEW.md
  lines: '27'
  symbol: security with abort
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/OVERVIEW.md#L27
links:
- type: about
  target: COD-mpc-node-service
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: IMP-impl-mpc
- type: about
  target: FND-022645
- type: cites
  target: GRV-015490
finding_type: math
claim: In the SHRINCS-MPC confirm_keys protocol, a single corrupt node cannot cause a singleton abort set where only one honest node aborts and names another honest node as the cause.
targets:
- COD-mpc-node-service
- PIN-R1-impl-mpc
- IMP-impl-mpc
- FND-022645
claimed_severity: medium
severity_argument: This is a low severity defect because it corrects an overstatement in a security analysis (the reachable abort sets) but does not break any claimed security property. The protocol's abort behavior remains intact, and the core classification of split blame (FND-022645) is unaffected.
assumptions:
- The protocol follows the pinned implementation at PIN-R1-impl-mpc node/src/net.rs:310-337.
- There is exactly one corrupt node.
- All honest nodes follow the protocol.
evidence: The confirm_keys function computes tag(p) over shares m where m != id && m != p. For two honest nodes A and B, tag(A→B) and tag(B→A) cover the identical share set. If their keys differ, both tags mismatch, causing mutual blame. Independent enumeration of 442,368 strategies confirmed only pairs and the full triple of honest nodes appear as abort sets, never singletons.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-015490 via promoted misalignment MIS-000675. Overturns false claim in GRV-015490. Related to FND-022645 (split blame) but addresses a distinct reachability assertion.
task: TASK-910141
lease: LSE-048593
misalignment_origin:
  misalignment_id: MIS-000675
  graveyard_id: GRV-015490
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 86306035
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-015490 claimed 'any non-empty set of honest nodes can be made to abort this way'. This is false because reciprocal tag checks force any honest-honest key mismatch to implicate both nodes, making singleton abort sets naming only an honest node unreachable.
---

## What the text says

In `node/src/net.rs` (lines 261-339), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'any non-empty set of honest nodes can be made to abort this way'. This is false because reciprocal tag checks force any honest-honest key mismatch to implicate both.

## The issue

In the SHRINCS-MPC confirm_keys protocol, a single corrupt node cannot cause a singleton abort set where only one honest node aborts and names another honest node as the cause.

## Does it matter

This is a low severity defect because it corrects an overstatement in a security analysis (the reachable abort sets) but does not break any claimed security property. The protocol's abort behavior remains intact, and the core classification of split blame (the prior analysis) is unaffected.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015490`
- **Misalignment ID:** `MIS-000675`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-015490 claimed 'any non-empty set of honest nodes can be made to abort this way'. This is false because reciprocal tag checks force any honest-honest key mismatch to implicate both nodes, making singleton abort sets naming only an honest node unreachable.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The core FND-022645 duplicate classification and printed enumeration totals are correct, but the assertion that one corrupt node can create any non-empty honest-only-blame abort set is false. Pairwise reciprocal tag checks force every honest-on-honest key mismatch to implicate at least two honest holders; singleton aborts can name the corrupt sender or be anonymous/stalled, not name only another honest node. The reachable only-honest-named sets are exactly the pairs and the full triple shown by the model, not singletons.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a false claim in the graveyard record. At PIN-R1-impl-mpc node/src/net.rs:310-337, confirm_keys computes tag(p) over shares m != id && m != p, sends all tags, then checks in peer index order. For any two honest nodes A and B, tag(A→B) and tag(B→A) cover the identical share set {m | m≠A, m≠B}. If their keys differ on any shared share, both tags mismatch reciprocally: A blames B and B blames A. A singleton abort {A} blaming B is therefore impossible. The record's own model output (lines 108-113) confirms this: for each corrupt node C, only pairs and the full triple of honest nodes appear as abort sets with only honest nodes named — no singletons. The claim "any non-empty set of honest nodes can be made to abort this way" (line 92, section 'Why the corrupt node can always stay unnamed') is materially overbroad. The core classification (split blame is FND-022645, zero key splits) remains correct, but the reachability assertion is false. | glm-5.3: Verified at PIN-R1-impl-mpc (431a014): node/src/net.rs:262-305 and :308-339 match the record's protocol reading (index-order reads, anonymous 'bad key setup message' :291-293, 'peer gone' naming no node, blame 'share keys disagree with node {p}' :334-336). My independent clean-room enumeration of all 442,368 strategies reproduced every printed count (72 all-OK, 40 swapped all-OK, 3,216 splits, 89,031 C-unnamed, 40,751 honest-named, 14,887 only-honest-named, 0 key splits) and cases A-E. The reachable only-honest-named abort sets are exactly the three pairs plus the triple per C, no singletons. This confirms the reviewer's reciprocity argument: tag(p) at net.rs:310-315 commits to the same share set in both directions, so honest h blaming honest h' implies their shared keys differ, hence h''s check of h fails too and h'

## Supporting evidence

At PIN-R1-impl-mpc node/src/net.rs:310-320, tag(p) commits to every share held by both endpoints; :321-337 sends tags then checks each peer directly and returns 'share keys disagree with node {p}' on mismatch. For C=3, honest draws plus a garbage tag only to P0 gives {P0 ERR_BLAME(3), P1 OK, P2 OK}: a singleton abort, but it names C. To seek {P0} naming P1, C must instead make their common keys differ (e.g. alter its share-2 contribution to P0 only at key_setup); net.rs:334-336 then makes P0 blame P1 and P1 blame P0, while P2 passes, so the abort set is {P0,P1}, not {P0}. The same reciprocal argument excludes every singleton. Independent enumeration reproduced GRV-015490's listed sets at lines 108-113: for C=3 only (0,1), (0,1,2), (0,2), (1,2), with analogous pairs/triple for other C.
