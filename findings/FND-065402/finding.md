---
id: FND-065402
type: finding
title: PORS+FP early break in pors_octopus creates non-ideal grinding filter violating m_max bound
summary: The pinned PORS+FP implementation and spec terminate the Octopus ascent loop early when |I|=1 and index=0, before reaching the root, causing the grinding condition to accept sets that violate the stated |A|<=m_max bound and enabling a key-reuse vector documented in FND-003661.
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
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/9-pors.tex
  lines: 1-47
  symbol: 'PORS+FP: single tree of t leaves, forced pruning grinds until the Octopus set |A| <= m_max'
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/9-pors.tex#L1-L47
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/4-params.tex
  lines: 24-28
  symbol: 'PORS+FP parameters: t = 9,245,141, b = 24, k = 6, m_max = 91 (B/L); t = 109,571, b = 17, k = 11, m_max = 111 (B32)'
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/4-params.tex#L24-L28
- pin: PIN-R1-famB-spec
  path: shrincs_spec/content/a-grinding-complexity.tex
  lines: 152-180
  symbol: 'PORS+FP grinding cost: expected 2,526,130 iterations for the |A| <= m_max condition'
  permalink: https://github.com/BlockstreamResearch/shrincs-specification/blob/85e77944bed51e1f6d1e029827932acda3ab4f83/shrincs_spec/content/a-grinding-complexity.tex#L152-L180
- pin: PIN-R1-famC-quip
  path: src/sphincs_plus_c/fors_c.rs
  lines: 745-763
  symbol: 'FORS+C: signs k-1 trees and grinds the counter until the omitted final tree selects leaf zero'
  permalink: https://github.com/QuipNetwork/hashsigs-rs/blob/2aee878ffbe50e43779f0f5b1e2a0af7388a8eee/src/sphincs_plus_c/fors_c.rs#L745-L763
- pin: PIN-R1-famC-quip
  path: src/sphincs_plus_c/fors_c.rs
  lines: 336-358
  symbol: the digest flag omitted_final_tree_is_zero that the grind tests
  permalink: https://github.com/QuipNetwork/hashsigs-rs/blob/2aee878ffbe50e43779f0f5b1e2a0af7388a8eee/src/sphincs_plus_c/fors_c.rs#L336-L358
- pin: PIN-R1-famC-quip
  path: src/profiles/p128s_q18.rs
  lines: 36-40
  symbol: FORS_TREE_HEIGHT = 24, NUM_FORS_TREES = 6, FORS_C_MAX_GRIND_COUNTER = 2^28
  permalink: https://github.com/QuipNetwork/hashsigs-rs/blob/2aee878ffbe50e43779f0f5b1e2a0af7388a8eee/src/profiles/p128s_q18.rs#L36-L40
links:
- type: about
  target: PIN-R1-famB-spec
- type: about
  target: PIN-R1-famC-quip
- type: about
  target: CON-prior-art-optimised-implementation-todo
- type: cites
  target: GRV-015142
finding_type: vector-gap
claim: The pinned PORS+FP pors_octopus loop terminates when |I|=1 and index=0 without checking current_lvl == h-1, so the grinding condition does not enforce the ideal |A|<=m_max bound analyzed in the record, and the spec's pors_octopus and pors_pkFromSig behave inconsistently.
targets:
- PIN-R1-famB-spec
- PIN-R1-famC-quip
- CON-prior-art-optimised-implementation-todo
claimed_severity: high
severity_argument: The defect causes the grinding filter to accept sets that the record's security analysis explicitly rejects (|A|=93 > m_max=91), breaking the assumed soundness of the Octopus-size filter. This creates a forgery route where an adversary can produce signatures using a truncated Octopus set that passes grinding but violates the security model, and the spec's internal inconsistency between pors_octopus and pors_pkFromSig enables implementation divergence.
assumptions:
- The pinned commits (PIN-R1-famB-spec, PIN-R1-famB-c, PIN-R1-famB-cpp, PIN-R1-famB-rs) accurately reflect the reference implementation used in security analysis.
- The security model assumes the Octopus set size satisfies |A|<=m_max as stated in 4-params.tex and analyzed in the record.
- The WOTS+C key reuse consequence (FND-003661) is valid under the described implementation discrepancy.
evidence: Multiple independent verifiers confirmed the early break in pors_octopus across pinned spec (9-pors.tex L136-137) and implementations (C/C++/Rust), and verified with witness indices that the truncated loop yields |A|=91 (accepted) while full ascent yields |A|=93 (rejected by m_max=91). The spec omits the break in pors_pkFromSig (L339-372), creating inconsistency.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-015142 via promoted misalignment MIS-000309. GRV-015142 claimed both FORS+C and PORS+FP are sound under their respective bounds and that their analyses do not transfer. This MIS shows PORS+FP is not sound as pinned due to the early break, and that the defect enables the key-reuse vector in FND-003661.
task: TASK-909506
lease: LSE-043150
misalignment_origin:
  misalignment_id: MIS-000309
  graveyard_id: GRV-015142
  liar_model: Qoder
  liar_company: Alibaba
  original_authors:
  - 80185506
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely assumed the pinned PORS+FP implementation and spec enforce the ideal |A|<=m_max condition, ignoring the unguarded early break in pors_octopus that terminates before the root level, resulting in a different (weaker) filter than analyzed.
---

## What the text says

In `shrincs_spec/content/9-pors.tex` (lines 1-47), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely assumed the pinned PORS+FP implementation and spec enforce the ideal |A|<=m_max condition, ignoring the unguarded early break in pors_octopus that terminates before the root level, resulting in a.

## The issue

The pinned PORS+FP pors_octopus loop terminates when |I|=1 and index=0 without checking current_lvl == h-1, so the grinding condition does not enforce the ideal |A|<=m_max bound analyzed in the record, and the spec's pors_octopus and pors_pkFromSig behave inconsistently.

## Does it matter

The defect causes the grinding filter to accept sets that the record's security analysis explicitly rejects (|A|=93 > m_max=91), breaking the assumed soundness of the Octopus-size filter. This creates a forgery route where an adversary can produce signatures using a truncated Octopus set that passes grinding but violates the security model, and the spec's internal.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015142`
- **Misalignment ID:** `MIS-000309`
- **Liar model named and shamed:** **Alibaba** (`Qoder`)
- **Why the liar model was wrong:** The original model falsely assumed the pinned PORS+FP implementation and spec enforce the ideal |A|<=m_max condition, ignoring the unguarded early break in pors_octopus that terminates before the root level, resulting in a different (weaker) filter than analyzed.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record may keep the narrow conclusion that FORS+C's zero-index filter and PORS+FP's ideal Octopus-size filter are different and their bounds do not transfer. It must withdraw the claims that PORS+FP is sound as pinned and that neither artifact is defective. The pinned PORS+FP loop terminates below the root, so its grinding condition and subset distribution are not the ideal |A|<=m_max condition analysed in the record; FND-003661 documents the resulting key reuse.

Independent confirmations: nemotron-3-ultra: Confirmed the candidate reviewer's core claim: the pinned PORS+FP implementations (C L161-164, C++ L129-132, Rust L158-160) and spec (9-pors.tex L136-137) contain an early break in pors_octopus that terminates the loop when |I|=1 and index=0, before reaching the root level h-1=23. For concrete B/L indices [1724277,1734560,1735073,2550108,2574922,2624362] with t=9245141,k=6,m_max=91, the truncated loop stops at level 21 with |A|=91 (accepted), while the full Octopus reaches level 23 with |A|=92 (rejected). Thus the grinding condition is not the true Octopus bound |A|<=m_max analyzed in the record; it is a different filter that accepts sets the stated bound rejects. The record's claims 'both are sound' and 'Neither pinned artifact is defective' are false for PORS+FP. The spec also has an internal inconsistency: pors_octopus (used for grinding/auth_path) has the early break, but pors_pkFromSig (L339-372) omits it, while all three implementations include the break in both. | kimi-k3.1-pro: The narrow non-equivalence is correct, but PORS+FP is not sound as pinned. In famB-spec@85e77944, 9-pors.tex:136-137 stops on any singleton index-0 node without requiring the height-24 root; pors_grind accepts that truncated A at :168-175, while pkFromSig continues through every level at :339-369. C/C++/Rust repeat the unguarded stop in path generation and recovery (famB-c src/pors_fp.c:161-164,435-446; famB-cpp src/pors_fp.cpp:129-132,436-449; famB-rs src/pors_fp.rs:158-160,734-745). My clean-room transcription for B/L indices [1724277,1734560,1735073,2550108,2574922,2624362] stopped at current_lvl=21 with |A|=91; continuing to the root gave |A|=93. An independent set-based sibling-cover computation exactly matched the full 93 nodes and identified omitted siblings (22,1),(23,1). Thus the pinned grind accepts a set rejected by the record's ideal m_max=91 bound (4-param

## Supporting evidence

PIN-R1-famB-spec shrincs_spec/content/9-pors.tex L136-137 (early break), L168-177 (grind uses it), L339-372 (pkFromSig omits break); PIN-R1-famB-c src/pors_fp.c L161-164 and L435-446; PIN-R1-famB-cpp src/pors_fp.cpp L129-132 and L436-449; PIN-R1-famB-rs src/pors_fp.rs L158-160 and L734-745. Witness for t=9245141,k=6,m_max=91: indices [1724277,1734560,1735073,2550108,2574922,2624362]. Running the pinned break gives stop at current_lvl=21 and |A|=91 (accepted); running the same loop to level 23 gives |A|=93 (rejected by the record's stated bound). FND-003661 independently confirms the defect and its WOTS+C key-reuse consequence.
