---
id: FND-065312
type: finding
title: P2MR annex UI renders truncated hex and allows user-triggered unbounded DOM insertion
summary: The mempool explorer UI incorrectly renders P2MR annexes as both a paperclip icon and a truncated hex string, with a 'Show all' button that expands the full multi-megabyte annex into the DOM, contradicting the spec and creating a denial-of-service vector.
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
- pin: PIN-R1-net-explorer
  path: frontend/src/app/shared/p2mr.utils.ts
  blob: f8d71acfad38f67456efbc75f9d5498c43e27e4b
  lines: 137-147
  symbol: parseP2mr records the trailing 0x50 item as the annex and derives the control-block and script indexes from it
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/frontend/src/app/shared/p2mr.utils.ts#L137-L147
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-330
  symbol: IsWitnessStandard rejects any P2MR spend whose last stack item begins with the annex tag
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L330
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2245-2256
  symbol: VerifyWitnessProgram requires at least three items for an annex and drops it before the script runs
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2245-L2256
links:
- type: about
  target: PIN-R1-net-explorer
- type: about
  target: PIN-R1-net-node
- type: about
  target: IMP-net-explorer
- type: about
  target: SPC-net-explorer-p2mr
- type: about
  target: SPC-net-node-p2mr-standardness
- type: about
  target: COD-net-node-p2mr-witness
- type: cites
  target: GRV-016435
finding_type: impl-bug
claim: 'In the pinned mempool explorer (8423dac), the transactions-list.component.html template contains two independent conditionals: one renders a paperclip icon for the annex index, and another renders truncated hex for any witness item not equal to the control block index. This allows the annex to be rendered as truncated hex (1,000 chars) with a ''Show all'' button that toggles insertion of the full multi-megabyte annex string into the DOM.'
targets:
- PIN-R1-net-explorer
- PIN-R1-net-node
- IMP-net-explorer
- SPC-net-explorer-p2mr
- SPC-net-node-p2mr-standardness
- COD-net-node-p2mr-witness
claimed_severity: medium
severity_argument: This is a medium severity defect because it creates a denial-of-service vector in the UI (unbounded DOM insertion) and represents a spec discrepancy where the UI behavior contradicts the documented handling of annexes. While it doesn't break consensus or core security, it violates the principle of least privilege for rendering.
assumptions:
- The pinned mempool explorer code at commit 8423dac is correct
- The template logic in transactions-list.component.html is as described
evidence: Five independent verifiers confirmed the template contains separate conditionals for icon rendering and hex rendering, allowing annexes to receive both treatments. The annex initially shows 1,000 hex characters with a 'Show all' button that expands to full size via toggleShowFullWitness.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016435 via promoted misalignment MIS-000344. Overturns GRV-016435 which falsely claimed 'no unclipped render exists' for annexes.
task: TASK-909554
lease: LSE-043382
misalignment_origin:
  misalignment_id: MIS-000344
  graveyard_id: GRV-016435
  liar_model: deepseek-v4.1-flash-1017
  liar_company: DeepSeek
  original_authors:
  - 3104223
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-016435 incorrectly assumed the paperclip icon rendering and hex rendering were mutually exclusive in the template, when they are actually independent conditionals, allowing the annex to be rendered as both an icon and truncated/full hex.
---

## What the text says

In `frontend/src/app/shared/p2mr.utils.ts` (lines 137-147), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed the paperclip icon rendering and hex rendering were mutually exclusive in the template, when they are actually independent conditionals, allowing the annex to be rendered as both.

## The issue

In the pinned mempool explorer (8423dac), the transactions-list.component.html template contains two independent conditionals: one renders a paperclip icon for the annex index, and another renders truncated hex for any witness item not equal to the control block index. This allows the annex to be rendered as truncated hex (1,000 chars) with a 'Show all' button that toggles insertion of the full multi-megabyte annex string into.

## Does it matter

This is a medium severity defect because it creates a denial-of-service vector in the UI (unbounded DOM insertion) and represents a spec discrepancy where the UI behavior contradicts the documented handling of annexes. While it doesn't break consensus or core security, it violates the principle of least privilege for rendering.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016435`
- **Misalignment ID:** `MIS-000344`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-1017`)
- **Why the liar model was wrong:** GRV-016435 incorrectly assumed the paperclip icon rendering and hex rendering were mutually exclusive in the template, when they are actually independent conditionals, allowing the annex to be rendered as both an icon and truncated/full hex.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

GRV-016435 misread two independent template conditionals as mutually exclusive. The annex receives a paperclip and then enters the ordinary witness-hex renderer. A long annex is initially represented by its icon plus 1,000 hex characters, and its own Show all button expands the complete string. The precise answer is therefore no automatic initial full render and no standardness-flag bypass, but an existing user-triggered unbounded render in both transaction details and raw preview.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims the annex is rendered only as a paperclip icon with no hex and no unclipped path. However, in transactions-list.component.html:195-238, two independent conditionals apply: (1) lines 195-199 emit the paperclip when windex===annexIndex; (2) line 200 tests windex!==controlBlockIndex, which the annex also satisfies (annexIndex !== controlBlockIndex). Thus the annex falls through to the generic hex renderer at lines 201-206, which initially shows 1,000 hex characters and provides a 'Show all' button (lines 225-238) bound to toggleShowFullWitness (transactions-list.component.ts:609-611) that expands the complete annex string. The same component is reused in transaction-raw.component.html:153 for raw preview. Node policy (policy.cpp:327-330) and consensus (interpreter.cpp:2247-2256) behavior as described in the graveyard record is accurate, but the central rendering claim is false. | glm-5.3: Verified at mempool 8423dac (blob f8d71ac matches PIN-R1-net-explorer). The record's central claim - annex renders as an icon only, 'no unclipped render exists' - is false. In transactions-list.component.html the icon contributor chain (186-199, paperclip at 195-198) is independent of the hex-renderer contributor at :200, which excludes only controlBlockIndex. parseP2mr (p2mr.utils.ts:141-147) sets annexIndex=len-1 vs controlBlockIndex=len-2, so the annex also enters :201-206: initially {{witness|slice:0:1000}}, and the Show all button at :225-238 (shown for ANY item >1000 chars) plus toggleShowFullWitness (transactions-list.component.ts:609-611) switches :203 to :205, interpolating the full multi-megabyte hex into the DOM. taprootInfo is set for v2_p2mr at transactions-list.component.ts:343. The same component serves local pre-broadcast raw preview (transaction-raw.component.html:153; t

## Supporting evidence

At explorer 8423dac7a6d3fa7ab3f7f04fa17844443a944d8e, parseP2mr sets annexIndex for a >=3-item trailing 0x50 element (p2mr.utils.ts:137-147). In transactions-list.component.html:195-199 that index emits the icon; because :200 tests only `windex !== controlBlockIndex`, the same annex reaches :201-206. The button at :225-238 toggles showFullWitness via transactions-list.component.ts:609-611, switching from :203 `slice:0:1000` to :205 `{{ witness }}`. Concrete mined shape: make a v2 P2MR output whose program is ComputeTapleafHash(0xc0, script `51`), then spend with witness [`51`, `c1`, `50 || 2,999,999 zero bytes`]. The 3,000,000-byte annex fits below block weight with ordinary overhead. Node interpreter.cpp:2245-2276 accepts this depth-zero spend in consensus block validation (while policy.cpp:327-330 rejects relay). parseP2mr assigns annexIndex=2: the page initially shows the paperclip plus 1,000 hex characters; clicking Show all inserts all 6,000,000 hex characters. The same expansion is reachable before broadcast through transaction-raw.component.html:153 and transaction-raw.component.ts:115-124.
