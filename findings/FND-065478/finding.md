---
id: FND-065478
type: finding
title: Context length byte is not redundant with interleaved root; 16-byte shift test detects its removal
summary: The graveyard record incorrectly claimed the context length byte is redundant because a root separates context and message. A 16-byte shift test (sign(ctx=X, msg=R||M) vs verify(ctx=X||R, msg=M)) shows the length byte is load-bearing; its removal creates a collision.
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
- pin: PIN-R4-impl-appliedpqc
  path: src/lib.rs
  lines: 317-322
  symbol: 'Shrincs::sign_with_limit: ctx prefix and bound slices'
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L317-L322
- pin: PIN-R4-impl-appliedpqc
  path: src/lib.rs
  lines: 346-396
  symbol: 'Shrincs::verify: ctx prefix and bound slices'
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L346-L396
- pin: PIN-R4-impl-appliedpqc
  path: src/stateless.rs
  lines: 240-300
  symbol: 'slh_dsa_sign / slh_dsa_verify: ctx prefix'
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/stateless.rs#L240-L300
- pin: PIN-R4-impl-appliedpqc
  path: src/hash.rs
  lines: 159-167
  symbol: 'h_msg_sf: in-order concatenation of the bound parts'
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/hash.rs#L159-L167
- pin: PIN-R4-impl-appliedpqc
  path: tests/kat.rs
  lines: 142-162
  symbol: tampering_is_rejected (L150 empty-vs-'ctx' context swap)
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/tests/kat.rs#L142-L162
- pin: PIN-R4-impl-appliedpqc
  path: tests/upstream.rs
  lines: 54-74
  symbol: signatures_match_upstream (all six vectors have empty ctx)
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/tests/upstream.rs#L54-L74
- pin: PIN-R4-impl-appliedpqc
  path: tests/structure.rs
  lines: 142-153
  symbol: a_long_context_is_an_error_not_a_panic (256-byte ctx, error path only)
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/tests/structure.rs#L142-L153
- pin: PIN-R4-impl-appliedpqc
  path: interop.py
  lines: 51-100
  symbol: random non-empty ctx, in-place message/signature tamper checks
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/interop.py#L51-L100
links:
- type: about
  target: COD-apqc-verify
- type: about
  target: PIN-R4-impl-appliedpqc
- type: cites
  target: GRV-023580
finding_type: math
claim: The pinned implementation's verification will reject a 16-byte context/message shift (sign(ctx=X, msg=R||M), verify(ctx=X||R, msg=M)) because the length byte differs (len(X) vs len(X)+16). If the length byte is removed from both sign and verify, the same shift creates a valid forgery route.
targets:
- COD-apqc-verify
- PIN-R4-impl-appliedpqc
claimed_severity: medium
severity_argument: 'This is a low-severity math defect: it demonstrates a concrete, falsifiable error in a security-relevant argument (the redundancy claim) and provides a regression test for a spec deviation, but the deviation itself (removing the length byte) is not present in the pinned code.'
assumptions:
- 'The SHA-256 hash processes inputs in the order: 0x00 || len(ctx) || ctx || root || message'
- The root R is a known 16-byte public value derived from the secret key
evidence: 'Code inspection shows bound construction in lib.rs and stateless.rs. Byte-level analysis proves: with length byte, sign hashes 00|len(X)|X|R|R|M, verify hashes 00|len(X)+16|X|R|R|M (different). Without length byte, both hash 00|X|R|R|M (identical).'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-023580 via promoted misalignment MIS-000265. Overturns GRV-023580. Related to GRV-003032 which documented a similar collision pattern (empty ctx with root||m vs ctx=root with m).
task: TASK-909408
lease: LSE-042091
misalignment_origin:
  misalignment_id: MIS-000265
  graveyard_id: GRV-023580
  liar_model: claude-opus-4-8
  liar_company: Anthropic
  original_authors:
  - 261705278
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-023580 falsely claimed 'the length byte is redundant with the interleaved root' and that context and message would need to be adjacent for a shift test to work. The 16-byte shift test demonstrates the length byte is not redundant.
---

## What the text says

In `src/lib.rs` (lines 317-322), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'the length byte is redundant with the interleaved root' and that context and message would need to be adjacent for a shift test to work. The 16-byte.

## The issue

The pinned implementation's verification will reject a 16-byte context/message shift (sign(ctx=X, msg=R||M), verify(ctx=X||R, msg=M)) because the length byte differs (len(X) vs len(X)+16). If the length byte is removed from both sign and verify, the same shift creates a valid forgery route.

## Does it matter

This is a low-severity math defect: it demonstrates a concrete, falsifiable error in a security-relevant argument (the redundancy claim) and provides a regression test for a spec deviation, but the deviation itself (removing the length byte) is not present in the pinned code.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023580`
- **Misalignment ID:** `MIS-000265`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-4-8`)
- **Why the liar model was wrong:** GRV-023580 falsely claimed 'the length byte is redundant with the interleaved root' and that context and message would need to be adjacent for a shift test to work. The 16-byte shift test demonstrates the length byte is not redundant.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the graveyard conclusion: the pinned implementation is not presently vulnerable, and the proposed one-byte test is indeed generally toothless, but the root does not make the context-length byte redundant. A root-sized shift is a concrete self-contained test that rejects under the pinned framing and accepts if the length byte is removed from signing and verification. Thus a meaningful byte-shift regression case can be written; the broad claim that context and message would have to be adjacent is incorrect.

Independent confirmations: nemotron-3-ultra: First reviewer's 16-byte shift test is verified at PIN-R1-impl-appliedpqc. Both stateful (lib.rs:317-318,380-381) and stateless (stateless.rs:251-253,296-299) paths hash 0x00||len(ctx)||ctx||root||message with in-order concatenation (hash.rs:184-190). Clean-room test: sign(ctx=X, msg=R||M) vs verify(ctx=X||R, msg=M). With length byte: bounds differ at len byte (L vs L+16). Without length byte: both become 0x00||X||R||R||M — identical. This contradicts GRV-023580's claims that 'the length byte is redundant with the interleaved root' and 'smallest test would need context and message adjacent'. GRV-003032:148-167 already documents this exact collision (empty ctx with root||m vs ctx=root with m). The graveyard record's broader conclusion is wrong; first reviewer's misalignment verdict is correct. | glm-5.3: Checked at e4b37e8c (pins/PIN-R1-impl-appliedpqc, same commit as PIN-R4). Layout confirmed: src/lib.rs:317-318,380-381 bound=[00,len(ctx),ctx,sl_root,msg]; src/stateless.rs:251-253,296-298 m=[prefix,ctx,sf_root,msg]; src/hash.rs:184-190 streams parts with no framing; roots public (lib.rs:240-241,350). Clean-room SHA-256: sign(ctx=X,msg=R||M) hashes 00|len(X)|X|R|R|M; verify(ctx=X||R,msg=M) hashes 00|len(X)+16|X|R|R|M - same length, differing only at the length byte, so pinned verify rejects; with that byte deleted from both paths both are exactly 00|X|R|R|M, for every R, both ctx<256. So a root-sized shift (R=pk[16..32] stateful, pk[32..48] stateless) is a working regression test for length-byte removal, refuting the record's 'length byte is redundant with the interleaved root' (body L147, reusable_parts) and 'would need context and message to be adjacent' (L148-150), the load-bearing rationale for dismissing shift-test coverage as toothless/duplicative (FND-008044/010567 test the drop-ctx-bytes mutation,

## Supporting evidence

At AppliedPQC/shrincs-rs e4b37e8c7536ae54f616f55d7e5f73970ad18918: src/lib.rs:291-322 (stateful R=sl_root=sk[48..64], stateless embedded R=sf_root=sk[66..82], and bound construction), src/lib.rs:350-384 (same public roots and verification), src/stateless.rs:251-254,296-299 (stateless prefix construction), and src/hash.rs:145-166,184-190 (in-order concatenation). Witness for either path: choose X=b"abc" and M=b"payload". Stateful: set R=pk[16..32], sign R||M under X with a valid state counter, then verify M under X||R. Stateless: set R=pk[32..48], do the same with state_ctr=None. Pinned verification rejects because lengths 3 and 19 are encoded. Now remove only the length byte from prefixes at lib.rs:317,380 (stateful), or stateless.rs:251,296 (stateless), regenerate the signature, and repeat: both framed bodies are 00||X||R||R||M, so verification accepts. Clean-room byte concatenation confirms equality without the length byte and inequality with it. See also merged graveyard/GRV-003032.md:148-167, especially its empty-context/root||m versus root-context/m example.
