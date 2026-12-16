---
id: FND-065209
type: finding
title: CAVS parser silently accepts duplicate MD lines due to missing Len/Msg/MD state tracking
summary: The SHA256 CAVS test parser lacks state tracking for Len/Msg/MD triplets, allowing duplicate MD lines to reuse the previous message buffer and digest, incrementing the count without error. The caller only checks return code and count>0, not the expected vector count.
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
baseline: R4
pins:
- pin: PIN-R4-libshrincs
  path: test/sha256/sha256.c
  blob: 2ce79dabf4e3fa496ef82b2d31197e6399d08d51
  lines: 67-167
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/sha256/sha256.c#L67-L167
links:
- type: about
  target: IMP-libshrincs
- type: about
  target: PIN-R4-libshrincs
- type: about
  target: COD-libshrincs-ctgrind-tests
- type: cites
  target: GRV-034439
finding_type: impl-bug
claim: The CAVS parser in test/sha256/sha256.c (PIN-R4-libshrincs) lacks state tracking for Len/Msg/MD triplets, allowing duplicate MD lines to reuse the previous message buffer and digest, incrementing the count without error. The caller only checks return code and count>0, not the expected vector count.
targets:
- IMP-libshrincs
- PIN-R4-libshrincs
- COD-libshrincs-ctgrind-tests
claimed_severity: medium
severity_argument: This is a low-severity defect because it represents a deviation from the intended strict parsing of CAVS files, but the shipped vector files are well-formed and the test's core verification of cryptographic correctness remains intact. It creates a non-interoperability hazard for modified test files.
assumptions:
- The test harness is intended to strictly parse NIST CAVS format files
- Duplicate MD lines should be detected as malformed input
evidence: Static analysis of test/sha256/sha256.c shows persistent cur_len and msg state without seen-Len/seen-Msg tracking. MD lines hash the current buffer without requiring fresh Len/Msg. Counterexample demonstrates duplicating an MD line increments count and returns 'ok'.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-034439 via promoted misalignment MIS-000987. Overturns GRV-034439 which claimed only four silent malformed-input cases and missed this duplicate-MD acceptance case.
task: TASK-911224
lease: LSE-059508
misalignment_origin:
  misalignment_id: MIS-000987
  graveyard_id: GRV-034439
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 308190700
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-034439 incorrectly claimed only four silent malformed-input cases and stated that 'an MD with no new Msg hashes the previous message against a new digest', missing that duplicate MD lines reuse both the same message and same digest.
---

## What the text says

In `test/sha256/sha256.c` (lines 67-167), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly claimed only four silent malformed-input cases and stated that 'an MD with no new Msg hashes the previous message against a new digest', missing that duplicate MD lines.

## The issue

The CAVS parser in test/sha256/sha256.c (the prior analysis) lacks state tracking for Len/Msg/MD triplets, allowing duplicate MD lines to reuse the previous message buffer and digest, incrementing the count without error. The caller only checks return code and count>0, not the expected vector count.

## Does it matter

This is a low-severity defect because it represents a deviation from the intended strict parsing of CAVS files, but the shipped vector files are well-formed and the test's core verification of cryptographic correctness remains intact. It creates a non-interoperability hazard for modified test files.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-034439`
- **Misalignment ID:** `MIS-000987`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-034439 incorrectly claimed only four silent malformed-input cases and stated that 'an MD with no new Msg hashes the previous message against a new digest', missing that duplicate MD lines reuse both the same message and same digest.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record correctly identifies the absent triplet state but incorrectly bounds its silent malformed-input cases to four. A duplicate of an existing MD line reuses cur_len and the message buffer, so the digest comparison succeeds again and the duplicate is counted. Since run_sha256_tests checks only rc == 1 and kat_n > 0, with no expected vector count, the malformed file is reported ok. The record's exhaustive list and its implication that an MD without a new Msg is checked against a new digest do not cover this concrete accepted case.

Independent confirmations: nemotron-3-ultra: The graveyard record claims exactly four silent malformed-input cases in the CAVS parser. However, PIN-R1-libshrincs test/sha256/sha256.c L111 skips Msg decoding when cur_len==0 (Len=0), and L115-130 processes MD lines without verifying a new Len/Msg preceded them. This allows two additional silent acceptances: (1) a duplicate MD line re-hashes the same message buffer at the same cur_len, matches the same digest, and increments count again; (2) a missing or garbage Msg line on a Len=0 record is silently skipped. The caller at L159 only checks rc==1 && kat_n>0 with no expected vector count. The pinned vector files (65 and 64 strict Len/Msg/MD triplets) are well-formed so today's result is unaffected, but the record's exhaustive 'Four cases are silent' claim is false. | kimi-k3.1-pro: At e33b4a62 (the commit behind PIN-R4-libshrincs), test/sha256/sha256.c:84-85,93-131 retains cur_len/msg with no seen-Len/seen-Msg state. Every MD line at :115-130 decodes that line's digest, hashes the current buffer, and increments count on a match; no fresh Len or Msg is required. Duplicating an MD therefore reuses both the same message and the same expected digest, contrary to GRV-034439's claim that MD without a new Msg is checked against a new digest and its exhaustive 'Four cases are silent' classification. The caller accepts any rc==1,count>0 at :154-164. My clean-room Python model and hashlib checks on the pinned SHA256ShortMsg.rsp reproduced the exact counterexample: duplicating line 10 after :8-10 gives rc=1,count=66 and caller 'ok (66 vectors)'; deleting line 9 gives rc=1,count=65. Replacing line 9 with garbage also passes because :110-114 skips Msg decoding at Len=0. Independent strict parsing confirmed the unmodified files have 65 and 64 matching, ordered triplets. Crucially, TASK-033878:4

## Supporting evidence

PIN-R4-libshrincs test/sha256/sha256.c L84-85, L93-131 (persistent state and unguarded MD processing) and L154-164 (no expected count). Counterexample using test/sha256/vectors/SHA256ShortMsg.rsp: insert after line 10 another copy of line 10, `MD = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`. Line 8 sets Len = 0, line 9's Msg is skipped because cur_len == 0 (L111), the first MD hashes zero bytes and counts 1, and the duplicate hashes the same zero bytes against the same digest and counts 2. The remaining records then produce rc = 1 and count = 66, which the caller prints as `ok (66 vectors)`. Removing line 9 (Msg of Len = 0) likewise leaves rc = 1 and count = 65.
