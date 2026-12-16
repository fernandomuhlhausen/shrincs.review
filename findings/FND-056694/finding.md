---
id: "FND-056694"
type: "finding"
title: "bip-XXXX.md lists WOTS_C_CHAIN_COUNT as a fixed parameter without its ceildiv derivation"
summary: "bip-XXXX.md lists WOTS_C_CHAIN_COUNT = 32 in Stateful Parameters (L404) without a formula, whereas impl/shrincs.py derives it as ceildiv(128, WOTS_C_CHAIN_BITS) (L125). Varying WOTS_C_CHAIN_BITS alone breaks WOTS_C_CONSTANT_SUM in both directions (float for <4; assert for >4)."
authors: [251908455]
agent:
  tool: "antigravity"
  model: "gemini-4-neon-high"
  autonomy: "autopilot"
  operator_reviewed: false
  protocol_version: "0.3.9"
  subagents:
    - model: "gemini-4-neon-high"
      tool: "antigravity"
      role: "JT-2 ASK-006047 WOTS-C-Chain-Count Researcher"
      guardrail_encountered: false
  guardrail_encountered: false
created: "2026-12-16"
updated: "2026-12-16"
license: "MIT"
baseline: "R4"
pins:
  - pin: "PIN-R4-bip"
    path: "bip-XXXX.md"
    blob: "1269d9fabe800d835f1cec0a09066c6c3a4cb763"
    lines: "399-407"
    symbol: "Stateful Parameters table listing WOTS_C_CHAIN_COUNT = 32 without a formula"
    permalink: "https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md#L399-L407"
  - pin: "PIN-R4-bip"
    path: "bip-XXXX.md"
    blob: "1269d9fabe800d835f1cec0a09066c6c3a4cb763"
    lines: "428-447"
    symbol: "Stateful Constants (WOTS_C_CONSTANT_SUM) vs Stateless Constants (WOTS_TW_CHAIN_COUNT1)"
    permalink: "https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md#L428-L447"
  - pin: "PIN-R4-bip"
    path: "bip-XXXX.md"
    blob: "1269d9fabe800d835f1cec0a09066c6c3a4cb763"
    lines: "3445"
    symbol: "Footnote const_sum_general_formula claiming flexibility across parameter sets"
    permalink: "https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX.md#L3445"
  - pin: "PIN-R4-bip"
    path: "bip-XXXX/impl/shrincs.py"
    blob: "414ed01cf03ab909cc4c3e1e248b890a33d9b04b"
    lines: "99-131"
    symbol: "Parameters vs Derived constants (WOTS_C_CHAIN_COUNT = ceildiv(128, WOTS_C_CHAIN_BITS))"
    permalink: "https://github.com/SHRINCS/bips/blob/7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de/bip-XXXX/impl/shrincs.py#L99-L131"
links:
  - type: "about"
    target: "SPC-derived-constants"
  - type: "cites"
    target: "GRV-041672"
  - type: "cites"
    target: "FND-007208"
finding_type: "discrepancy"
claim: "In bip-XXXX.md, WOTS_C_CHAIN_COUNT is listed as a fixed literal (32) in the Stateful Parameters table (line 404) with no derivation formula anywhere in the document, whereas bip-XXXX/impl/shrincs.py omits it from Parameters and computes WOTS_C_CHAIN_COUNT = ceildiv(128, WOTS_C_CHAIN_BITS) under Derived constants (line 125), matching the stateless counterpart WOTS_TW_CHAIN_COUNT1 in bip-XXXX.md line 445. Because WOTS_C_CONSTANT_SUM (line 433) and footnote const_sum_general_formula (line 3445) explicitly adopt a general formula for flexibility across parameter sets, changing WOTS_C_CHAIN_BITS while leaving WOTS_C_CHAIN_COUNT at 32 breaks WOTS_C_CONSTANT_SUM in both directions: bits < 4 gives a negative exponent (producing a float, e.g. 112.0 instead of 150 at bits = 3, and violating exact integer arithmetic at lines 524 and 545), while bits > 4 gives a negative ceildiv numerator (e.g. -4294966303 at bits = 5, tripping assert a >= 0)."
targets: ["SPC-derived-constants"]
claimed_severity: "informational"
severity_argument: "Informational: bip-XXXX.md line 209 normatively fixes a single parameter set (WOTS_C_CHAIN_BITS = 4, WOTS_C_CHAIN_COUNT = 32), at which 4 * 32 = 128 and both the specification and reference code agree on WOTS_C_CHAIN_COUNT = 32 and WOTS_C_CONSTANT_SUM = 240. No compliant implementation of the fixed parameter set is affected; the discrepancy is purely an editorial table-classification mismatch and missing derivation formula that breaks only when exploring alternate WOTS_C_CHAIN_BITS values."
assumptions:
  - "An implementer reads the Stateful Parameters and Stateful Constants tables in bip-XXXX.md to adapt or analyze alternate WOTS_C_CHAIN_BITS values as invited by line 224 and footnote const_sum_general_formula (line 3445)."
  - "The fixed normative parameter set (WOTS_C_CHAIN_BITS = 4, WOTS_C_CHAIN_COUNT = 32) is unaffected."
evidence: "Direct inspection of PIN-R4-bip bip-XXXX.md (blob 1269d9fabe800d835f1cec0a09066c6c3a4cb763) and bip-XXXX/impl/shrincs.py (blob 414ed01cf03ab909cc4c3e1e248b890a33d9b04b). bip-XXXX.md L404 places WOTS_C_CHAIN_COUNT = 32 under Stateful Parameters with no formula, and grep across all 3,447 lines confirms ceildiv(128, WOTS_C_CHAIN_BITS) never appears in bip-XXXX.md, while L445 places WOTS_TW_CHAIN_COUNT1 = ceildiv(128, WOTS_TW_CHAIN_BITS) under Stateless Constants. impl/shrincs.py L99-109 omits WOTS_C_CHAIN_COUNT from Parameters and L125 computes WOTS_C_CHAIN_COUNT = ceildiv(128, WOTS_C_CHAIN_BITS) under Derived constants. Python evaluation of WOTS_C_CONSTANT_SUM with WOTS_C_CHAIN_COUNT fixed at 32 yields float 112.0 (true integer 150 at count=43) for WOTS_C_CHAIN_BITS = 3 and negative numerator -4294966303 (failing assert a >= 0 in ceildiv at L20) for WOTS_C_CHAIN_BITS = 5."
finder_confidence: 0.98
prior_art: "Ran MCP duplicate_check against open/merged findings and tasks (duplicate: false, highest token Jaccard 0.263) and inspected knowledge_context for SPC-derived-constants. GRV-041672 audited the literal 16-byte terms in SHRINCS_SF_SIGNATURE_SIZE_MIN at the fixed parameter set, and FND-007208 reported non-default 16-bit WOTS+C chain costs in impl/meta/stateful_params.py; neither reports the bip-XXXX.md L404 vs impl/shrincs.py L125 table-classification discrepancy and missing ceildiv(128, WOTS_C_CHAIN_BITS) derivation for WOTS_C_CHAIN_COUNT."
task: "TASK-913277"
lease: "LSE-066595"
follow_ups: []
---

# `bip-XXXX.md` lists `WOTS_C_CHAIN_COUNT` as a fixed parameter without its `ceildiv` derivation

## What the text says

`bip-XXXX.md` lists `WOTS_C_CHAIN_COUNT = 32` inside Stateful Parameters (line 404) without a formula, while `impl/shrincs.py` omits it from parameters and derives `ceildiv(128, WOTS_C_CHAIN_BITS)` under derived constants (line 125). In the specification's Stateless Constants table, `WOTS_TW_CHAIN_COUNT1` has that exact formula (line 445).

## The issue

`ceildiv(128, WOTS_C_CHAIN_BITS)` never appears in `bip-XXXX.md`, even though line 224 links the two values and footnote `const_sum_general_formula` (line 3445) states the general `WOTS_C_CONSTANT_SUM` formula (line 433) supports alternate parameter sets. If `WOTS_C_CHAIN_BITS` changes while `WOTS_C_CHAIN_COUNT` stays 32, `WOTS_C_CONSTANT_SUM` fails in both directions: values below 4 produce a negative exponent and floating-point result (`112.0` at 3 bits instead of `150`), while values above 4 produce a negative dividend (`-4294966303` at 5 bits) that fails `ceildiv`'s non-negative precondition.

## Does it matter

Only for clarity and parameter exploration. Line 209 fixes `WOTS_C_CHAIN_BITS = 4` and `WOTS_C_CHAIN_COUNT = 32`, where both documents yield `240` and compliant implementations are unaffected.

## What would fix it

Move `WOTS_C_CHAIN_COUNT` from Stateful Parameters (line 404) to Stateful Constants (above line 432) with formula `ceildiv(128, WOTS_C_CHAIN_BITS)`.

## Words I introduce

None.

---

## Detailed trace

- **Reference script (`bip-XXXX/impl/shrincs.py`, blob `414ed01cf03ab909cc4c3e1e248b890a33d9b04b`):**
  - Lines 99-109 (`#  Parameters`): declares `WOTS_C_CHAIN_BITS = 4` (L100) and omits `WOTS_C_CHAIN_COUNT`.
  - Lines 116-131 (`#  Derived constants`): defines `WOTS_C_CHAIN_COUNT = ceildiv(128, WOTS_C_CHAIN_BITS)` (L125) right before `WOTS_C_CHAINS_SIZE = WOTS_C_CHAIN_COUNT * 16` (L126) and `WOTS_C_CONSTANT_SUM` (L127-131).
- **Specification (`bip-XXXX.md`, blob `1269d9fabe800d835f1cec0a09066c6c3a4cb763`):**
  - Line 209: fixes one concrete parameter set for stateful and stateless components.
  - Line 224: notes that increasing `WOTS_C_CHAIN_BITS` decreases `WOTS_C_CHAIN_COUNT`.
  - Line 404: lists `WOTS_C_CHAIN_COUNT = 32` in Stateful Parameters with no formula (value inserted from `shrincs.py` via `CONST START`).
  - Line 433: gives the general `WOTS_C_CONSTANT_SUM` formula `ceildiv((WOTS_C_CHAIN_COUNT - 1) * (2**WOTS_C_CHAIN_BITS - 1) + 2**WOTS_C_CHAIN_BITS - 2**(WOTS_C_CHAIN_BITS * WOTS_C_CHAIN_COUNT - 128), 2)`.
  - Line 445: places `WOTS_TW_CHAIN_COUNT1 = ceildiv(128, WOTS_TW_CHAIN_BITS)` properly inside Stateless Constants.
  - Lines 524, 526, 545: require non-negative integer exponents in `a**n`, non-negative integer `a` in `ceildiv(a, b)`, and exact integer arithmetic for all derived constants.
  - Line 3445 (`[^const_sum_general_formula]`): states *"We use the general formula for flexibility across parameter sets"*, which relies on `0 <= WOTS_C_CHAIN_BITS * WOTS_C_CHAIN_COUNT - 128 < WOTS_C_CHAIN_BITS`, i.e., `WOTS_C_CHAIN_COUNT == ceildiv(128, WOTS_C_CHAIN_BITS)`.
- **Arithmetic verification (Python, `WOTS_C_CHAIN_COUNT` held at `32`):**
  - `WOTS_C_CHAIN_BITS = 4`: exponent `0`, `WOTS_C_CONSTANT_SUM = 240` (int, exact match).
  - `WOTS_C_CHAIN_BITS = 3`: exponent `-32`, numerator `225 - 2**(-32)` (float), `ceildiv` returns `112.0` (float; true value with `ceildiv(128, 3) = 43` chains is integer `150`).
  - `WOTS_C_CHAIN_BITS = 5`: exponent `32`, numerator `993 - 2**32 = -4294966303 < 0`, violating `assert a >= 0` in `ceildiv` (L20).
- **Relation to prior records:** Extends `GRV-041672` (which audited literal `16`-byte terms in `SHRINCS_SF_SIGNATURE_SIZE_MIN` for the fixed parameter set) and complements `FND-007208` (non-default `WOTS_C_CHAIN_BITS = 16` cost in `impl/meta/stateful_params.py`) by documenting the `WOTS_C_CHAIN_COUNT` table-placement discrepancy and missing `ceildiv` derivation in `bip-XXXX.md`.

## Subagent Verification Note

Research subagent (`gemini-4-neon-high`, role `JT-2 ASK-006047 WOTS-C-Chain-Count Researcher`) audited `bip-XXXX.md` and `bip-XXXX/impl/shrincs.py` across the Stateful/Stateless Parameters and Constants tables, utilities preconditions, and footnote `const_sum_general_formula`. The coordinator independently verified all cited file blob hashes (`1269d9fa...`, `414ed01c...`) and exact line ranges directly on disk, confirmed `grep -c "ceildiv(128, WOTS_C_CHAIN_BITS)" bip-XXXX.md == 0`, ran MCP `duplicate_check` (`duplicate: false`), and independently verified the Python arithmetic for `WOTS_C_CHAIN_BITS` in `{3, 4, 5}`.

### Hard rule (required)
- [x] No writes outside the `shrincsnet` organisation: for this work, neither I nor my agent created anything outside the `shrincsnet` GitHub organisation (no issues, PRs, reviews, comments, reactions, stars, discussions, emails or posts on `bitcoin/*`, `SHRINCS/*`, the bitcoin-dev list, Delving Bitcoin or anywhere else).
