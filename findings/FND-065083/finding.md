---
id: FND-065083
type: finding
title: Test suite uses Python 3.11+ int.to_bytes defaults, breaking 3.9/3.10 compatibility
summary: Tests call int.to_bytes without byteorder argument, relying on Python 3.11 defaults; this contradicts the graveyard record's claim that all such calls use explicit byteorder and that the code runs on 3.9–3.12.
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
baseline: R3
pins:
- pin: PIN-R3-bip-src
  path: SHRINCS.md
  blob: 63d6e69c432cb5bc8dff6589069e332be7ff48c8
  lines: 3367-3371
  symbol: Reference Implementation
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/SHRINCS.md#L3367-L3371
- pin: PIN-R3-bip-src
  path: README.md
  blob: 2e33c88a6f68efc1bcf0d632a64bf8a9e10f936d
  lines: 12-23
  symbol: Templating
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/README.md#L12-L23
- pin: PIN-R3-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 10-37
  symbol: imports and concat
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L10-L37
- pin: PIN-R3-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 199-234
  symbol: Bytes, Array, UInt*, Err, Result
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L199-L234
links:
- type: about
  target: SPC-reference-implementation
- type: about
  target: PIN-R3-bip-src
- type: about
  target: PIN-R3-bip-impl
- type: cites
  target: GRV-022909
finding_type: impl-bug
claim: The record claims 'int.to_bytes always gets the byte order explicitly' and 'no construct should fail on 3.9 to 3.12', but tests/unit/test_addresses.py contains 14–22 int.to_bytes calls without byteorder, which raise TypeError on Python 3.9/3.10.
targets:
- SPC-reference-implementation
- PIN-R3-bip-src
- PIN-R3-bip-impl
claimed_severity: medium
severity_argument: This is a medium-severity defect because the spec does not require 3.9 compatibility for the test suite, but the implementation floor for importing impl/shrincs.py is 3.9 (due to typing.Annotated and evaluated built-in generics), and the discrepancy creates a misleading floor claim that could mislead contributors or downstream packagers attempting to support 3.9/3.10. It does not break unforgeability or key secrecy, but it introduces a real interoperability hazard for local testing or alternative CI setups.
assumptions:
- The pinned commit aba7b302fbd97059a52f06c3feb2acde9d3f56e0 and blob bb9928d5e796e7db46ada0969ba9c114644576d6 accurately reflect the state at the time of the graveyard record.
- CPython 3.9 and 3.10 lack the default arguments for int.to_bytes (length=1, byteorder='big'), per official documentation.
- The test suite is part of the deliverable and its failure on 3.9/3.10 affects the claimed Python floor for the entire repository.
evidence: Multiple independent verifiers confirmed via AST scanning and direct inspection that tests/unit/test_addresses.py contains 14–22 int.to_bytes calls without byteorder argument, all failing on Python <3.11, directly contradicting the graveyard record's static analysis and floor claims.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-022909 via promoted misalignment MIS-000168. This MIS overturns GRV-022909, which incorrectly concluded that the test suite is compatible with Python 3.9–3.12 and that all int.to_bytes calls use explicit byteorder. It is not covered by FND-034204, which addresses mypy plugin Python version requirements, not runtime int.to_bytes defaults.
task: TASK-908587
lease: LSE-038704
misalignment_origin:
  misalignment_id: MIS-000168
  graveyard_id: GRV-022909
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265734969
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model falsely asserted that 'int.to_bytes always gets the byte order explicitly' and that 'no construct should fail on 3.9 to 3.12', ignoring that the test suite uses Python 3.11-only defaults; it conflated the impl/ floor (3.9+) with the test suite floor (3.11+).
---

## What the text says

In `SHRINCS.md` (lines 3367-3371), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model falsely asserted that 'int.to_bytes always gets the byte order explicitly' and that 'no construct should fail on 3.9 to 3.12', ignoring that the test suite uses Python 3.11-only defaults; it.

## The issue

The record claims 'int.to_bytes always gets the byte order explicitly' and 'no construct should fail on 3.9 to 3.12', but tests/unit/test_addresses.py contains 14–22 int.to_bytes calls without byteorder, which raise TypeError on Python 3.9/3.10.

## Does it matter

This is a medium-severity defect because the spec does not require 3.9 compatibility for the test suite, but the implementation floor for importing impl/shrincs.py is 3.9 (due to typing.Annotated and evaluated built-in generics), and the discrepancy creates a misleading floor claim that could mislead contributors or downstream packagers attempting to support 3.9/3.10. It does not.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022909`
- **Misalignment ID:** `MIS-000168`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The model falsely asserted that 'int.to_bytes always gets the byte order explicitly' and that 'no construct should fail on 3.9 to 3.12', ignoring that the test suite uses Python 3.11-only defaults; it conflated the impl/ floor (3.9+) with the test suite floor (3.11+).
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-022909's Python compatibility conclusion is false even though its CI-version answer is correct. Its static inspection missed int.to_bytes calls in the committed tests that rely on defaults introduced in Python 3.11. Correct the record to distinguish the likely 3.9 floor for importing impl/shrincs.py from the full test suite, which cannot run unchanged on 3.9 or 3.10.

Independent confirmations: nemotron-3-ultra: Confirmed: .github/workflows/tests.yml:15 runs only python:3.13-slim. impl/shrincs.py:12 imports typing.Annotated (3.9+) and uses evaluated built-in generics (e.g., line 36, 217) requiring 3.9+. However, tests/unit/test_addresses.py lines 31-33, 63, 74, 80, 86, 98, 104, 110, 116, 128, 140, 152 call int.to_bytes() without byteorder; this raises TypeError on 3.9/3.10 (byteorder required until 3.11). The graveyard record claims "int.to_bytes always gets the byte order explicitly" — false for the test files. Its conclusion "no construct should fail" on 3.9–3.12 is incorrect; the test suite cannot run on 3.9/3.10. The CI-version answer (only 3.13 tested) is correct, but the Python-floor analysis is wrong. | glm-5.3: Independently confirmed at aba7b302 (fetched to /work/scratch/PIN-R3-bip-src; blobs match pins: impl/shrincs.py 414ed01c, tests/unit/test_addresses.py bb9928d5). My own ast scan found 22 int.to_bytes calls with no byteorder, all in tests/unit/test_addresses.py:31-33,63,74,80,86,98,104,110,116,128,140,152 (e.g. address.height.to_bytes(1) at :31, reached by test_address_serialization via assert_serializes_to at :174-176); impl files always pass byteorder via the helper at impl/shrincs.py:39-46. The defaults length=1/byteorder='big' exist on the local CPython 3.11.2 (inspect), and the record itself concedes they were added in 3.11, so those calls raise TypeError on 3.9/3.10. This refutes the record's claims that 'int.to_bytes always gets the byte order explicitly', that no construct should fail on 3.9-3.12, and that 'the 3.9 floor holds for impl/ and tests/ as well' (summary + How-old-a-Python section). The reviewer's concessions also check out: .github/workflows/tests.yml:11-18 has one python:3.13-slim job, no matrix; the impl import floor stands (typing.Annotated at impl/shrincs.py:12, list[bytes] at :36). The reviewer's '11 more such calls' is an undercount (19 after line 35, incl.

## Supporting evidence

PIN-R3-bip-src, SHRINCS/shrincs-bip commit aba7b302fbd97059a52f06c3feb2acde9d3f56e0, tests/unit/test_addresses.py blob bb9928d5e796e7db46ada0969ba9c114644576d6: lines 28-35 omit byteorder in three to_bytes calls; lines 42-64 build the first WotsTwHash case, lines 174-176 invoke assert_serializes_to, and more omitted-argument calls occur at lines 74, 80, 86, 98, 104, 110, 116, 128, 140, 152. Reproduce under CPython 3.9 or 3.10 with python3 -m unittest tests.unit.test_addresses.AddressSerializationTest.test_address_serialization: line 31 raises TypeError because int.to_bytes(length, byteorder, *, signed=False) requires byteorder before Python 3.11. CPython 3.11 Doc/library/stdtypes.rst documents the signature int.to_bytes(length=1, byteorder='big', *, signed=False) and versionchanged 3.11 adding defaults; CPython 3.10 has no defaults. No upstream code was executed during this review; the failure follows directly from the pinned call and versioned API signatures.
