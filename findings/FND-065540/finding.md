---
id: FND-065540
type: finding
title: Shrincs_verify_stateless leaks 8 buffers on root OOM, not 9 as claimed
summary: 'GRV-015611 incorrectly counted 9 live raw new[] allocations at the root allocation; static analysis confirms exactly 8: 7 fixed buffers plus one surviving XMSS output, as pors_pk is freed in layer 0 and msg/sl alias one allocation.'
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
- pin: PIN-R1-famB-cpp
  path: src/shrincs.cpp
  lines: 279-415
  symbol: 'verify_stateless: raw new[] for adrs, sf, digest, A, xof_out, tree_idx, leaf_idx, pors_pk, msg; root = new unsigned char[N] at L400; deletes at the end'
  permalink: https://github.com/BlockstreamResearch/shrincs-cpp/blob/7643d9530c568f8671b21b9502e51bd9722b2e8d/src/shrincs.cpp#L279-L415
links:
- type: about
  target: PIN-R1-famB-cpp
- type: about
  target: FND-004045
- type: about
  target: FND-007057
- type: cites
  target: GRV-015611
finding_type: impl-bug
claim: At src/shrincs.cpp:400 in shrincs_verify_stateless, exactly 8 owning raw new[] allocations are live (adrs, sf, digest, xof_out, A, tree_idx, leaf_idx, final XMSS output), not 9; pors_pk is freed in layer 0 and msg/sl are aliases of one allocation.
targets:
- PIN-R1-famB-cpp
- FND-004045
- FND-007057
claimed_severity: low
severity_argument: 'The OOM leak itself is already covered by FND-004045/FND-007057, but the miscount constitutes a spec/implementation documentation discrepancy: the code''s actual live allocation count is misreported in a graveyard null-result, which could mislead future audits or formal verification efforts about the scope of exception-safety gaps.'
assumptions:
- The pinned commit PIN-R1-famB-cpp (7643d953) reflects the code under audit.
- D is always 2 or 4 per include/constants.h:22,34,46, so the XMSS layer loop always executes at least once.
- msg and sl are aliases (sl = msg at L396) and refer to the same allocation.
evidence: 'Five independent verifiers confirmed via static inspection of PIN-R1-famB-cpp that exactly 8 raw new[] allocations are live at line 400: 7 fixed buffers (adrs, sf, digest, xof_out, A, tree_idx, leaf_idx) plus one final XMSS output; pors_pk is freed in layer 0 (L379), and msg/sl alias one buffer.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-015611 via promoted misalignment MIS-000219. GRV-015611 claimed 9 live buffers and cited FND-004045/FND-007057 as covering the leak; this MIS shows GRV-015611's enumeration was wrong, but the underlying OOM leak is already reported—however, the miscount itself is a distinct documentation/spec discrepancy not addressed by prior findings.
task: TASK-908929
lease: LSE-040728
misalignment_origin:
  misalignment_id: MIS-000219
  graveyard_id: GRV-015611
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 3104223
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely listed pors_pk and msg as separate live buffers at line 400, ignoring that pors_pk was freed in layer 0 and msg/sl alias one allocation, leading to an overcount of one.
---

## What the text says

In `src/shrincs.cpp` (lines 279-415), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely listed pors_pk and msg as separate live buffers at line 400, ignoring that pors_pk was freed in layer 0 and msg/sl alias one allocation, leading to an overcount.

## The issue

At src/shrincs.cpp:400 in shrincs_verify_stateless, exactly 8 owning raw new[] allocations are live (adrs, sf, digest, xof_out, A, tree_idx, leaf_idx, final XMSS output), not 9; pors_pk is freed in layer 0 and msg/sl are aliases of one allocation.

## Does it matter

The OOM leak itself is already covered by the prior analysis/the prior analysis, but the miscount constitutes a spec/implementation documentation discrepancy: the code's actual live allocation count is misreported in a graveyard null-result, which could mislead future audits or formal verification efforts about the scope of exception-safety gaps.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015611`
- **Misalignment ID:** `MIS-000219`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely listed pors_pk and msg as separate live buffers at line 400, ignoring that pors_pk was freed in layer 0 and msg/sl alias one allocation, leading to an overcount of one.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-015611 double-counts the PORS/XMSS result chain. The correct answer to whether all nine earlier buffers leak is no: eight owning allocations leak. The initial pors_pk and intermediate XMSS outputs have already been freed, while msg and sl are two names for the same final allocation. The raw-pointer OOM leak itself is real and remains covered by the existing exception-safety findings.

Independent confirmations: nemotron-3-ultra: Verified at PIN-R1-famB-cpp src/shrincs.cpp:279-417. The function allocates 7 fixed buffers (adrs L281, sf L282, digest L309, xof_out L313, A L317, tree_idx L342, leaf_idx L343) plus pors_pk at L352. pors_pk is assigned to msg at L366, but the first XMSS loop iteration (layer=0) deletes msg at L379 and replaces it at L380. After D=2 or D=4 layers, only the final XMSS output remains in msg/sl (L396). At L400, exactly 8 owning new[] allocations are live: adrs, sf, digest, xof_out, A, tree_idx, leaf_idx, and the final XMSS output. A bad_alloc at L400 bypasses deletes at L409-L417 for those eight. The GRV record's claim of 'nine' double-counts pors_pk and msg as separate live buffers. The first reviewer's count of eight is correct; the misalignment verdict stands. | glm-5.3: Verified against PIN-R1-famB-cpp at 7643d953. Every step of the first reviewer's argument reproduces. Live owned new[] allocations at the root allocation (src/shrincs.cpp:400) are eight, not nine: adrs (281), sf (282), digest (309), xof_out (313), A (317), tree_idx (342), leaf_idx (343), plus one surviving PORS/XMSS-chain buffer. pors_pk (allocated in pors_pk_from_sig, pors_fp.cpp:338/444) is aliased to msg at shrincs.cpp:366 and delete[]-ed at 379 in layer 0; the layer loop always runs (D=2 or 4, include/constants.h:22,34,46) and each later layer frees the prior XMSS output at 379. sl at 396 is an alias of msg, not another allocation. L400 is outside any try and the deletes at 409-417 are skipped on bad_alloc, so exactly those eight leak; the OOM leak itself is real. But GRV-015611's title, summary and where_it_broke assert the function 'holds/about nine' buffers at L400 including pors_pk, and its delivered answer is 'Yes ... leak all nine'; what_was_tried claims to have listed every allocation alive at the root allocation, and that listing is wrong (pors_pk was already freed; msg and sl are one buffer). The miscount is the record's own enumeration, not just the

## Supporting evidence

PIN-R1-famB-cpp src/shrincs.cpp:281,282,309,313,317,342,343 allocate seven fixed buffers. Lines 349-366 add pors_pk, but lines 368-380 run for D>=2 (include/constants.h:16-52), deleting the old msg each layer. Consequently pors_pk is freed in layer 0 and every intermediate XMSS result in the next layer. Line 396 aliases sl=msg. Immediately before line 400 the live set is therefore adrs, sf, digest, xof_out, A, tree_idx, leaf_idx, and one final XMSS output: 8 total for both D=2 and D=4. A bad_alloc at line 400 bypasses deletes at 409-417 for exactly those eight.
