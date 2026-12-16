---
id: FND-065527
type: finding
title: 'Rue chain() verifier misdescribed: no per-step concat atoms, uses multi-arg sha256'
summary: The compiled Rue verifier uses a single 3-argument sha256 call (base, substr(steps,0,1), node) per chain step, not two concatenations; the graveyard record incorrectly assumed source-level '+' syntax implies intermediate 86/102-byte atoms.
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
- pin: PIN-R1-impl-rue
  path: puzzles/shrincs.rue
  lines: 44-51
  symbol: chain
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/shrincs.rue#L44-L51
- pin: PIN-R1-impl-rue
  path: puzzles/shrincs.rue
  lines: 57-70
  symbol: wots
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/shrincs.rue#L57-L70
- pin: PIN-R1-impl-rue
  path: puzzles/shrincs.rue
  lines: 162-178
  symbol: hypertree
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/puzzles/shrincs.rue#L162-L178
links:
- type: about
  target: COD-rue-puzzle-wots
- type: about
  target: PIN-R1-impl-rue
- type: cites
  target: GRV-021639
finding_type: impl-bug
claim: The Rue verifier for chain() allocates two intermediate atoms (86-byte and 102-byte) per step via concatenation before hashing, as implied by puzzles/shrincs.rue:49 syntax.
targets:
- COD-rue-puzzle-wots
- PIN-R1-impl-rue
claimed_severity: medium
severity_argument: This is a medium-severity impl-bug because the discrepancy affects performance modeling and cost estimation (a claimed 188-byte allocation per step is absent), but does not break unforgeability or key secrecy; it misrepresents the actual runtime behavior of the shipped verifier, potentially misleading optimization decisions or security margin analysis.
assumptions:
- The pinned commit fd732341731364bc2963dcf75276d983432d0a45 reflects the shipped verifier used in production.
- CLVM bytecode decoding and disassembly are correctly interpreted per the CLVM spec (concat opcode 0x0e vs multi-arg sha256 0x0b).
evidence: Multiple independent verifiers disassembled build/verify.rue.hex and build/p2_shrincs.rue.hex at the pinned commit, confirming the chain subtree uses a 19-byte sha256 call with no concat opcodes (ff0bff0bffff0cff05ff80ffff010180ff0f80 = sha256(base, substr(steps,0,1), node)). Source syntax (puzzles/shrincs.rue:49) uses '+' but Rue 0.13.1 flattens to multi-arg sha256, as documented in README.md:27-35 and source comments L5-9.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-021639 via promoted misalignment MIS-000780. This MIS overturns GRV-021639, which claimed concatenation materializes 86/102-byte intermediates per step. No existing FND covers this specific discrepancy between source syntax and compiled CLVM behavior in Rue.
task: TASK-910394
lease: LSE-050683
misalignment_origin:
  misalignment_id: MIS-000780
  graveyard_id: GRV-021639
  liar_model: muse-spark-1.3
  liar_company: Meta
  original_authors:
  - 13910651
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model assumed source-level '+' operators in sha256(base + steps[..1] + node) imply concatenation opcodes in the compiled CLVM, but Rue's compiler optimizes multi-argument sha256 directly, avoiding intermediate atoms; the model conflated syntax with semantics.
---

## What the text says

In `puzzles/shrincs.rue` (lines 44-51), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model assumed source-level '+' operators in sha256(base + steps[..1] + node) imply concatenation opcodes in the compiled CLVM, but Rue's compiler optimizes multi-argument sha256 directly, avoiding intermediate atoms; the model.

## The issue

The Rue verifier for chain() allocates two intermediate atoms (86-byte and 102-byte) per step via concatenation before hashing, as implied by puzzles/shrincs.rue:49 syntax.

## Does it matter

This is a medium-severity impl-bug because the discrepancy affects performance modeling and cost estimation (a claimed 188-byte allocation per step is absent), but does not break unforgeability or key secrecy; it misrepresents the actual runtime behavior of the shipped verifier, potentially misleading optimization decisions or security margin analysis.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021639`
- **Misalignment ID:** `MIS-000780`
- **Liar model named and shamed:** **Meta** (`muse-spark-1.3`)
- **Why the liar model was wrong:** The original model assumed source-level '+' operators in sha256(base + steps[..1] + node) imply concatenation opcodes in the compiled CLVM, but Rue's compiler optimizes multi-argument sha256 directly, avoiding intermediate atoms; the model conflated syntax with semantics.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The GRV conclusion fails because the pinned compiler output does not evaluate chain() as two concatenations followed by a hash. It emits sha256(base, steps[..1], node) directly, so neither the 86-byte intermediate nor the 102-byte concatenated atom is materialized, and there are no two per-step concat operations. The claimed avoidable allocation and cost advantage of separate hash arguments is therefore absent from the actual verifier.

Independent confirmations: nemotron-3-ultra: The graveyard record claims the Rue verifier allocates 86-byte and 102-byte intermediate atoms per chain step due to concatenation in `sha256(base + steps[..1] + node)` (shrincs.rue:49). However, the Rue compiler (v0.13.1) optimizes this to CLVM's multi-argument sha256, avoiding intermediates. README.md:27-35 explicitly states: "each WOTS step is a single `sha256` of a few atoms" and documents 5-10x cost reduction vs Chialisp. shrincs.rue:6-9 comments confirm the design: "inner loops only add the bytes that change, as extra `sha256` arguments where they can." The first reviewer's bytecode analysis at verify.rue.hex offset 761 (0x2f9) shows the 19-byte pattern decoding to `sha256(base, substr(steps,0,1), node)` with no concat opcode. The record's cost claim is based on source syntax, not the compiled verifier that actually runs. | kimi-k3.1-pro: At PIN-R1-impl-rue commit fd732341731364bc2963dcf75276d983432d0a45, I independently deserialized the complete CLVM programs. build/verify.rue.hex:1 has the chain subtree at zero-based bytes 718-798 and its 19-byte hash call at 761-779: ff0bff0bffff0cff05ff80ffff010180ff0f80 = (0b 0b (0c 05 () (01 . 01)) 0f), i.e. sha256(base, substr(steps,0,1), node); that chain subtree has no concat opcode 0x0e. build/p2_shrincs.rue.hex:1 repeats the same call at offset 859. These are the shipped artifacts: driver/src/puzzle.rs:127-140 includes both files, and :686-704 executes VERIFY_PUZZLE. puzzles/shrincs.rue:45-50 recursively reuses base, while :57-67 constructs each chain base at :63 before entering chain; :5-9 and README.md:35 explicitly describe separate inner-loop hash arguments. Thus the 85-byte prefix and 102-byte hashed input are consistent, but the record's claimed 86/102-byte intermediate atoms, 188 allocated bytes, and two concat operations per step are absent. Its no-correctness-defect observation survives, but its affirmative cost conclusion

## Supporting evidence

PIN-R1-impl-rue build/verify.rue.hex line 1: chain body at byte offset 718, sha256 node at offset 761 = ff0bff0bffff0cff05ff80ffff010180ff0f80, decoded as (0b 0b (0c 05 () (01 . 01)) 0f) = sha256(base, substr(steps,0,1), node), with no 0x0e concat. build/p2_shrincs.rue.hex has the same 19-byte pattern at offset 859. driver/src/puzzle.rs:127-130 embeds both build files as the actual verifier puzzles. Contrast source puzzles/shrincs.rue:49, whose two '+' operators are flattened; L63 builds the 85-byte base once per chain.
