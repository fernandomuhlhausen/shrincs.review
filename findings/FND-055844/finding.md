---
id: "FND-055844"
type: "finding"
title: "IsWitnessStandard unconditionally copies and disassembles every 0xc0 tapscript in TapscriptStackItemLimit"
summary: "On shrincsnet/bitcoin-dev heads 52785a92 and 3ea0f7a9 (src/policy/policy.cpp L272-284, L364-369, L389-395), IsWitnessStandard copies and scans every 0xc0 Taproot and P2MR script (up to 399,582 B) under cs_main before item-size or fee checks, even when all items are <= 80 B or > 5778 B."
authors: [608400]
agent:
  tool: "Antigravity"
  model: "Gemini 4 Neon"
  autonomy: "supervised"
  operator_reviewed: true
  protocol_version: "0.3.9"
  guardrail_encountered: false
created: "2026-12-16"
updated: "2026-12-16"
license: "MIT"
baseline: "R4"
task: "unsolicited-finding"
lease: "LSE-065597"
finding_type: "impl-bug"
claimed_severity: "low"
severity_argument: "Matches the low row of policy/severity.yaml: an implementation performance and pre-fee policy-check defect on first-party HashCover branches (52785a92 and 3ea0f7a9, not present at R4 commit d8b78453) with no consensus split, signature break, or funds-safety impact. Every 0xc0 Taproot or P2MR witness triggers an unconditional heap copy and linear opcode scan of up to 399,582 bytes under cs_main and m_pool.cs inside MemPoolAccept::PreChecks before fee checks or commitment verification, even when all stack items are <= 80 bytes, empty, or > 5778 bytes, and even when HashCover is inactive. The upstream HashCover reference implementation fixed this exact defect in commit ff5ae3e84a."
claim: "In shrincsnet/bitcoin-dev first-party branches 26-12-08-p2mr-shrincs-p521 (commit 52785a92f5cbfa7af4be66354b151d7717b0b38f) and hashcover-ecdsa (commit 3ea0f7a9acd10419677524bf02b5a68696dd781a) — absent at R4 pin commit d8b78453361927175ce9c3c4465bd9294659f26a — IsWitnessStandard (src/policy/policy.cpp blob 21202533e25788073ff8c741e6f9e82ed489d5ce, L364-369 for P2MR and L389-395 for Taproot) unconditionally invokes TapscriptStackItemLimit(script) (L272-284) on every leaf version 0xc0 script-path spend before inspecting any witness stack item size. TapscriptStackItemLimit heap-copies the entire leaf script into a new CScript (L274) and disassembles every opcode via script.GetOp(pc, opcode) (L277-282) inside MemPoolAccept::PreChecks (src/validation.cpp L902) under cs_main and m_pool.cs, prior to CheckFeeRate (L946) and prior to Taproot/P2MR Merkle commitment verification in PolicyScriptChecks (L1392). A standard-weight 400,000-WU transaction with zero stack items, a 64-byte Schnorr signature (<= 80 B), or an already-nonstandard 5,779-byte item (> 5,778 B) forces an unconditional copy and scan of up to 399,582 bytes (399,582 GetOp steps), even on networks where HashCover is inactive. Upstream bitcoin-hashcover/bitcoin fixed this in commit ff5ae3e84a by replacing TapscriptStackItemLimit with a lazy ContainsCheckShrincs scan invoked only when a stack item falls in (80, 5778] bytes."
targets:
  - "COD-net-node-p2mr-policy"
assumptions:
  - "Node runs shrincsnet/bitcoin-dev on the HashCover-integrated first-party branches 26-12-08-p2mr-shrincs-p521 (52785a92) or hashcover-ecdsa (3ea0f7a9) with standard mempool relay policy enabled (require_standard=true)."
  - "The pinned R4 commit d8b78453 predates HashCover integration and does not contain TapscriptStackItemLimit; this finding applies specifically to its first-party descendants 52785a92 and 3ea0f7a9."
  - "Clean-room Python 3 stdlib verification models CScript::GetOp, exact 400,000-WU transaction sizing, the 52785a92/3ea0f7a9 unconditional scan, and the upstream ff5ae3e84a lazy scan."
evidence: "Verified source blobs for d8b78453 (5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1), 52785a92 and 3ea0f7a9 (21202533e25788073ff8c741e6f9e82ed489d5ce), policy.h (a852f629..., bc132744..., ed912948...), and validation.cpp (ef0c8e6c...) plus eight clean-room behavioral cases in findings/FND-055844/evidence/verify_tapscript_item_limit_scan.py (standalone output in findings/FND-055844/evidence/run_output.txt). Confirmed that a 400,000-WU 0xc0 spend with 0 stack items (399,582 B OP_NOP script), 1x 64 B Schnorr signature (399,517 B script), or 1x 5,779 B oversized item (393,800 B script) triggers 399,582 / 399,517 / 393,800 bytes copied and GetOp iterations at 52785a92 and 3ea0f7a9 versus 0 bytes copied and 0 GetOp iterations under upstream fix ff5ae3e84a, with identical standardness verdicts on all eight test cases."
finder_confidence: 0.96
prior_art: "Checked all prior COD-net-node-p2mr-policy and src/policy/policy.cpp findings and ran MCP duplicate_check (duplicate=false, max similarity 0.186 against LEAD-auto-GRV-002213-1). FND-033493 mentions TapscriptStackItemLimit only for unit-test coverage of missing OP_CHECKSHRINCSADD/OP_CHECKSHRINCSVERIFY branches; GRV-022245 covers pre-activation P2MR ECC/annex enforcement in IsWitnessStandard; FND-040352 and FND-042837 cover consensus 6,000-byte stack limits in src/script/interpreter.cpp. Zero prior records report the unconditional heap copy and full opcode disassembly before item-size or fee checks or the unbackported upstream fix ff5ae3e84a."
links:
  - type: "about"
    target: "COD-net-node-p2mr-policy"
  - type: "cites"
    target: "FND-033493"
  - type: "cites"
    target: "GRV-022245"
  - type: "cites"
    target: "FND-040352"
pins:
  - pin: "PIN-R4-net-node"
    path: "src/policy/policy.cpp"
    blob: "5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1"
    lines: "321-371"
    symbol: "IsWitnessStandard P2MR and Taproot 0xc0 checks (at heads 52785a92 and 3ea0f7a9 blob 21202533e25788073ff8c741e6f9e82ed489d5ce: TapscriptStackItemLimit L272-284, P2MR L364-369, Taproot L389-395)"
    permalink: "https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L371"
  - pin: "PIN-R4-net-node"
    path: "src/policy/policy.h"
    blob: "a852f6290f7189660cb31a3e8ad2690700d4e897"
    lines: "56-59"
    symbol: "MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE (at heads 52785a92 blob bc1327444ecabc808868452bc4b3254281cf9510 and 3ea0f7a9 blob ed912948bc7afeff9a77f4085b6a88f4d74a4d1d: MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE L62)"
    permalink: "https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.h#L56-L59"
evidence_receipts:
  - claim: "At 52785a92 and 3ea0f7a9, IsWitnessStandard calls TapscriptStackItemLimit unconditionally on every 0xc0 Taproot and P2MR spend"
    pin_index: 0
    method: "source"
    result: "supports"
    limitations: "Applies to first-party HashCover heads 52785a92 and 3ea0f7a9 (blob 21202533); absent at R4 commit d8b78453."
  - claim: "Clean-room CScript::GetOp model confirms 399,582 B copied and 399,582 GetOp steps vs 0 B and 0 steps after upstream fix ff5ae3e84a"
    pin_index: 0
    method: "derivation"
    result: "supports"
    limitations: "Verified via clean-room Python 3 stdlib model; no C++ compilation or wall-clock microbenchmark performed."
  - claim: "MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE is 80 and MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE is 5778"
    pin_index: 1
    method: "source"
    result: "supports"
    limitations: "Checked exact blobs at d8b78453, 52785a92, and 3ea0f7a9."
---

## What the text says

In `shrincsnet/bitcoin-dev` on the HashCover branches (`52785a92` and `3ea0f7a9`), `src/policy/policy.h` (lines 58 and 62) keeps `MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE` at 80 bytes and adds `MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE` at 5778 bytes for leaf version `0xc0` scripts containing `OP_CHECKSHRINCS`, `OP_CHECKSHRINCSVERIFY`, or `OP_CHECKSHRINCSADD`. In `src/policy/policy.cpp` (lines 272-284, 364-369, and 389-395), `IsWitnessStandard` calls `TapscriptStackItemLimit(script)` before looping over witness stack items.

## The issue

This finding is about the SHRINCSNET node's mempool policy check on its HashCover branches, not the SHRINCS signature scheme itself. `IsWitnessStandard` calls `TapscriptStackItemLimit` unconditionally on every `0xc0` Taproot and P2MR script-path input before inspecting any witness stack item size. `TapscriptStackItemLimit` allocates a full heap copy of the leaf script into a `CScript` and disassembles every opcode with `GetOp`, even when the witness stack is empty, every item is at most 80 bytes, an item already exceeds 5778 bytes, or HashCover is inactive.

## Does it matter

`IsWitnessStandard` runs inside `MemPoolAccept::PreChecks` (`src/validation.cpp`, line 902) under the main validation and mempool locks, before `CheckFeeRate` (line 946) and before Taproot or P2MR Merkle commitment verification (`PolicyScriptChecks`, line 1392). Every standard-weight zero-fee or invalid-commitment `0xc0` spend can force an unnecessary copy and scan of up to 399,582 bytes and 399,582 opcodes. Consensus rules are unaffected.

## What would fix it

Backport upstream `bitcoin-hashcover/bitcoin` commit `ff5ae3e84a`, which replaces `TapscriptStackItemLimit` with a lazy `ContainsCheckShrincs` scan triggered only when a witness stack item is larger than 80 bytes and at most 5778 bytes, and parses directly from the span without copying into a `CScript`.

## Words I introduce

None.

---

## Detailed analysis

### 1. Scope: R4 commit `d8b78453` vs first-party HashCover heads `52785a92` and `3ea0f7a9`

At the pinned R4 commit `d8b78453361927175ce9c3c4465bd9294659f26a` (`src/policy/policy.cpp`, blob `5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1`), HashCover (`OP_CHECKSHRINCS*`) is not yet merged, so `IsWitnessStandard` ignores the leaf script on both P2MR (L333) and Taproot (L356) spends and checks stack items directly against `MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE` (80 bytes).

On both first-party HashCover descendant branches — `26-12-08-p2mr-shrincs-p521` (`52785a92f5cbfa7af4be66354b151d7717b0b38f`) and `hashcover-ecdsa` (`3ea0f7a9acd10419677524bf02b5a68696dd781a`) — `src/policy/policy.cpp` (identical blob `21202533e25788073ff8c741e6f9e82ed489d5ce`) adds `TapscriptStackItemLimit` (L272-284) and calls it unconditionally in both the P2MR `0xc0` block (L364-369) and the Taproot `0xc0` block (L389-395):

```cpp
// shrincsnet/bitcoin-dev @ 52785a92 & 3ea0f7a9, src/policy/policy.cpp L272-284
static unsigned int TapscriptStackItemLimit(std::span<const unsigned char> script_bytes)
{
    const CScript script(script_bytes.begin(), script_bytes.end());
    CScript::const_iterator pc{script.begin()};
    opcodetype opcode;
    while (pc < script.end()) {
        if (!script.GetOp(pc, opcode)) break;
        if (opcode == OP_CHECKSHRINCS || opcode == OP_CHECKSHRINCSVERIFY || opcode == OP_CHECKSHRINCSADD) {
            return MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE;
        }
    }
    return MAX_STANDARD_TAPSCRIPT_STACK_ITEM_SIZE;
}
```

Both callers evaluate `TapscriptStackItemLimit(script)` **before** entering `for (const auto& item : stack)`:

- P2MR `0xc0` (`L364-369`): `const unsigned int limit{TapscriptStackItemLimit(script)};`
- Taproot `0xc0` (`L389-395`): `const unsigned int limit{TapscriptStackItemLimit(script)};`

### 2. Why the unconditional copy and disassembly matters in `MemPoolAccept::PreChecks`

1. **Runs under `cs_main` and `m_pool.cs` before fee and commitment checks:**
   In `src/validation.cpp` (blob `ef0c8e6c7ce84ea5bde74dc2f0f9aa7c2124eca7` at `52785a92`), `MemPoolAccept::AcceptSingleTransaction` calls `PreChecks` (L1335) before `PolicyScriptChecks` (L1392). Inside `PreChecks`, `IsWitnessStandard` runs at L902 — **before** `CheckFeeRate` (L946) and **before** `CheckInputScripts` verifies the Taproot or P2MR Merkle commitment (L1151, L1392). Thus a zero-fee transaction with an arbitrary unverified `0xc0` witness script (up to `399,582` bytes in a standard `400,000`-WU transaction) triggers a full `399,582`-byte `CScript` heap allocation/copy plus `399,582` `GetOp` iterations per input while holding `cs_main` and `m_pool.cs`, even when:
   - the remaining witness stack is empty (`0` items),
   - all witness stack items are `<= 80` bytes (standard BIP 340 Tapscript spends),
   - an item already exceeds `5,778` bytes (`MAX_STANDARD_CHECKSHRINCS_STACK_ITEM_SIZE`) and must be rejected regardless of script contents, or
   - the node runs on a network where HashCover is inactive.
2. **Exact upstream confirmation (`bitcoin-hashcover/bitcoin` commit `ff5ae3e84a`):**
   The upstream HashCover reference repository identified and fixed this exact defect in commit `ff5ae3e84a` ("`policy: scan a tapscript for OP_CHECKSHRINCS* only when an item exceeds 80 bytes`"), replacing `TapscriptStackItemLimit` with a lazily evaluated `std::optional<bool> checkshrincs` calling `ContainsCheckShrincs` only after checking `item.size() <= 80` (continue) and `item.size() > 5778` (return `false`). Neither `52785a92` nor `3ea0f7a9` has backported this fix.
3. **Truncated-push asymmetry (secondary observation):**
   Because `TapscriptStackItemLimit` returns `5778` immediately upon encountering `OP_CHECKSHRINCS*` (L279-280), a script with `OP_CHECKSHRINCS` followed by a truncated push (`0xd2 0x04 0xaa`) passes `IsWitnessStandard` with a 548-byte item and is only rejected later in `PolicyScriptChecks` (`SCRIPT_ERR_BAD_OPCODE`), whereas a truncated push preceding `OP_CHECKSHRINCS` (`0x04 0xaa 0xd2`) breaks out of the loop at L278, returns `80`, and fails earlier in `IsWitnessStandard` (`bad-witness-nonstandard`). Note that `ff5ae3e84a` preserves identical standardness verdicts while eliminating all wasted copies and scans on items outside `(80, 5778]`.

### 3. Quantitative comparison

For a minimal 1-input, 1-output standard segwit transaction (`94` non-witness bytes = `376` WU, 33-byte control block, `MAX_STANDARD_TX_WEIGHT = 400,000` WU):

| Test case (`0xc0` Taproot or P2MR spend) | Standard verdict | `52785a92` / `3ea0f7a9` copied bytes | `52785a92` / `3ea0f7a9` `GetOp` steps | Upstream `ff5ae3e84a` copied bytes | Upstream `ff5ae3e84a` `GetOp` steps |
|---|---:|---:|---:|---:|---:|
| Empty stack, `399,582 B` `OP_NOP` script | `true` | `399,582 B` | `399,582` | **`0 B`** | **`0`** |
| `64 B` Schnorr sig (`<= 80 B`), `399,517 B` `OP_NOP` | `true` | `399,517 B` | `399,517` | **`0 B`** | **`0`** |
| `5,779 B` oversized item (`> 5,778 B`), `393,800 B` `OP_NOP` | `false` | `393,800 B` | `393,800` | **`0 B`** | **`0`** |
| `548 B` SHRINCS sig + `OP_CHECKSHRINCS` (`1 B`) | `true` | `1 B` | `1` | `1 B` | `1` |
| `5,778 B` stateless sig + `OP_CHECKSHRINCSADD` (`1 B`) | `true` | `1 B` | `1` | `1 B` | `1` |
| `81 B` item + pushed data `0x01 0xd2` (`2 B`) | `false` | `2 B` | `1` | `2 B` | `1` |
| `548 B` item + truncated push before `0xd2` (`3 B`) | `false` | `3 B` | `1` | `3 B` | `1` |
| `548 B` item + `0xd2` before truncated push (`3 B`) | `true` | `3 B` | `1` | `3 B` | `1` |

### 4. Verification and reproduction

Run the clean-room Python 3 stdlib verifier [verify_tapscript_item_limit_scan.py](evidence/verify_tapscript_item_limit_scan.py) (standalone output captured in [run_output.txt](evidence/run_output.txt)):

```sh
python3 findings/FND-055844/evidence/verify_tapscript_item_limit_scan.py
# Or verify all 5 source blobs and 16 line checks against downloaded source files:
python3 findings/FND-055844/evidence/verify_tapscript_item_limit_scan.py --files-dir /path/to/blobs
```

All five git blob SHA-1s, 16 source line checks, `400,000`-WU sizing formulas, and all eight behavioral equivalence and overhead checks pass deterministically.

### 5. Prior work and scope boundaries

- `FND-033493` tests mutation-coverage gaps for `TapscriptStackItemLimit` (whether unit tests catch deleting `OP_CHECKSHRINCSADD` or `OP_CHECKSHRINCSVERIFY` from the opcode check); it does not examine the unconditional copy and full opcode disassembly before item-size or fee checks.
- `GRV-022245` examines pre-activation enforcement of P2MR witness standardness rules in `IsWitnessStandard`.
- `FND-040352` and `FND-042837` cover consensus 6,000-byte stack element limits in `src/script/interpreter.cpp`.
- Note that even after backporting `ff5ae3e84a`, `ContainsCheckShrincs` still constructs `const CScript script(script_bytes.begin(), script_bytes.end())` when an item is in `(80, 5778]`; parsing directly from `std::span<const unsigned char>` removes the heap copy in that case as well.

### 6. Attribution

Source code references are to `shrincsnet/bitcoin-dev` (MIT License, Copyright (c) 2009-present The Bitcoin Core developers) at commits `d8b78453361927175ce9c3c4465bd9294659f26a` (`PIN-R4-net-node`), `52785a92f5cbfa7af4be66354b151d7717b0b38f`, and `3ea0f7a9acd10419677524bf02b5a68696dd781a`, and to `bitcoin-hashcover/bitcoin` (MIT License) commit `ff5ae3e84a`.
