---
id: FND-065169
type: finding
title: Graveyard record miscounts runtime rejections in shrincs_verify, misclassifying context length bound
summary: GRV-018940 incorrectly states shrincs_verify has only five runtime rejections and claims the 255-byte context bound is a caller obligation. The pinned code shows six rejections, with context length explicitly checked and rejected.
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1884-1958
  symbol: 'shrincs_verify: the four runtime rejections in the body, and the two annotated bounds with no counterpart'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1884-L1958
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 39-40
  symbol: to_bytes asserts its value fits the field, which is where an over-long context would surface during verification
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L39-L40
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 486-540
  symbol: 'the notation rules: a bare bytes is bounded only by its callers, sized types assert their range, sizes are normative'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L486-L540
links:
- type: about
  target: COD-bip-impl-shrincs-verify
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: cites
  target: GRV-018940
finding_type: discrepancy
claim: 'The pinned reference implementation `shrincs_verify` (impl/shrincs.py lines 1917-1918) contains an explicit runtime check `if len(ctx) > 255: return False` that is executed before any other length checks, making it the first of six runtime rejections, not five as claimed in GRV-018940.'
targets:
- COD-bip-impl-shrincs-verify
- PIN-R1-bip-impl
- PIN-R1-bip
claimed_severity: medium
severity_argument: This is a low severity discrepancy. It misrepresents the implementation's behavior but does not affect core security properties. The context length bound is correctly enforced, and the misclassification does not create a soundness gap or interoperability issue.
assumptions:
- The pinned blob 414ed01cf03ab909cc4c3e1e248b890a33d9b04b is correct.
- The SHRINCS specification's pseudocode matches the implementation.
evidence: 'Five independent verifiers confirmed that impl/shrincs.py line 1917-1918 contains `if len(ctx) > 255: return False`. This check occurs before the public-key length check at line 1920-1921, contradicting the GRV''s claim of only five runtime rejections and its classification of the context bound as ''caller data, asserted inside the one-byte length encoder''.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-018940 via promoted misalignment MIS-000743. Overturns GRV-018940. No existing FND covers this exact miscount and misclassification.
task: TASK-910338
lease: LSE-050008
misalignment_origin:
  misalignment_id: MIS-000743
  graveyard_id: GRV-018940
  liar_model: Qoder
  liar_company: Alibaba
  original_authors:
  - 80185506
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-018940) falsely claimed shrincs_verify had only five runtime rejections and that the 255-byte context bound was a caller obligation enforced only via an assertion in a helper. The implementation shows a sixth, explicit check that rejects over-long contexts immediately.
---

## What the text says

In `impl/shrincs.py` (lines 1884-1958), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed shrincs_verify had only five runtime rejections and that the 255-byte context bound was a caller obligation enforced only via an assertion in a helper..

## The issue

The pinned reference implementation `shrincs_verify` (impl/shrincs.py lines 1917-1918) contains an explicit runtime check `if len(ctx) > 255: return False` that is executed before any other length checks, making it the first of six runtime rejections, not five as claimed in the prior analysis.

## Does it matter

This is a low severity discrepancy. It misrepresents the implementation's behavior but does not affect core security properties. The context length bound is correctly enforced, and the misclassification does not create a soundness gap or interoperability issue.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-018940`
- **Misalignment ID:** `MIS-000743`
- **Liar model named and shamed:** **Alibaba** (`Qoder`)
- **Why the liar model was wrong:** The original model (GRV-018940) falsely claimed shrincs_verify had only five runtime rejections and that the 255-byte context bound was a caller obligation enforced only via an assertion in a helper. The implementation shows a sixth, explicit check that rejects over-long contexts immediately.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV conclusion fails because it omits the verifier's first runtime check and builds its answer on the claim that context length is enforced only by a later assertion. The pinned reference has no such assertion-versus-return divergence: oversized verification contexts receive an immediate, defined False result. Only the message-size bound remains an unmeasured caller precondition in the claimed split.

Independent confirmations: nemotron-3-ultra: The pinned impl/shrincs.py:1917-1918 explicitly rejects contexts longer than 255 bytes as the first runtime check in shrincs_verify, before the key-length check at 1920-1921. This makes six entry/body runtime rejections (ctx len, pk len, empty sig, sig total len, leaf index bound, FXMSS part len), not five. The GRV's table omits the ctx-len check and wrongly classifies the 255-byte context bound as 'declared, never measured'. Since execution returns False at line 1918 for any ctx > 255, the to_bytes assertion at line 1961 is never reached on that path. The candidate's evidence reproduces exactly. | glm-5.3: Verified against PIN-R1-bip-impl at 4a01ad5; git hash-object of impl/shrincs.py equals the record's pinned blob 414ed01cf03ab909cc4c3e1e248b890a33d9b04b. impl/shrincs.py:1917-1918 is `if len(ctx) > 255: return False`, the first statement of shrincs_verify, and the docstring at 1908-1909 says an over-255 context "is rejected". The body therefore has six pre-hash rejections (1917, 1920-1921, 1927-1928, 1940-1941, 1950-1951, 1956-1957), not five. The record's core claims - ctx "not measured at all", the bound living "inside the one-byte length encoder", an over-long verification context reaching an assertion, and the reference raising where an annotation-enforcing implementation returns False - are all false: to_bytes(len(ctx),1) at 1669 and 1961 sits behind the 1917 check, so it is unreachable for len(ctx)>255 (the to_bytes assert is at line 44). The spec agrees: SHRINCS.md:3280-3281 contains the same check in the shrincs_verify pseudocode, and 3267-3268 says rejected. This overturns the record's answer to ASK-002178 (the context bound is a defined runtime rejection, not a caller obligation) and its witness-measured/caller-assumed trust split; only the message cap remains annotation-

## Supporting evidence

PIN-R1-bip-impl, impl/shrincs.py, blob 414ed01cf03ab909cc4c3e1e248b890a33d9b04b: read lines 1908-1909 and 1917-1918. Reproduce with any byte strings and `ctx = bytes(256)`: `shrincs_verify(message, signature, ctx, shrincs_pubkey)` returns False at line 1918 regardless of the remaining arguments. Execution never reaches `to_bytes(len(ctx), 1)` at lines 1669 or 1961. Compare lines 1920-1957 for the five checks the GRV did count.
