---
id: FND-065173
type: finding
title: The prior analysis omitted TVS-000037 as second string-encoded UInt64 boundary set
summary: GRV-020356 falsely claimed only TVS-000007 preserves UInt64 boundaries via JSON strings; TVS-000037 (created before GRV) encodes all 323 input.state_ctr values as strings including 2^64-1, making it a second such set.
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
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3080-3135
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3080-L3135
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1744-1790
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1744-L1790
links:
- type: about
  target: SPC-value-types
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: SPC-leaf-select
- type: about
  target: COD-bip-impl-r1-value-types
- type: cites
  target: GRV-020356
finding_type: vector-gap
claim: Across all 43 non-TVS-000036 vector sets, only TVS-000007 uses strings for >2^53-1 UInt64 fields.
targets:
- SPC-value-types
- PIN-R1-bip
- PIN-R1-bip-impl
- SPC-leaf-select
- COD-bip-impl-r1-value-types
claimed_severity: medium
severity_argument: 'The error is a measurable loss of empirical accuracy in the vector inventory: it misrepresents which sets preserve the max-UInt64 boundary under binary64 JSON parsing, which could mislead implementers about which test vectors are safe from float coercion. This does not break unforgeability but introduces ambiguity in interpreting boundary coverage.'
assumptions:
- The repository state at commit 4a01ad55578d83931ffa4b29f6a8931691725a12 is the canonical reference.
- JSON parsing with binary64 semantics (e.g., Python float) is the relevant model for Bitcoin Core P2MR/CHECKSIGMUX integration.
- String encoding is the only reliable way to preserve 2^64-1 as a distinct value in JSON-based test vectors.
evidence: Multiple independent verifiers confirmed TVS-000037 (created 2026-12-13, before GRV-020356 on 2026-12-14) encodes all 323 input.state_ctr values as decimal strings, including '18446744073709551615' on every line, with no raw numbers >2^53-1. Full scans of all 43 non-TVS-000036 sets show 7 sets use strings for large UInt64 fields, not just TVS-000007.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-020356 via promoted misalignment MIS-000787. GRV-020356 was a null-result graveyard record claiming completeness; MIS-000787 overturns it by showing an omitted vector set (TVS-000037) contradicts the 'only TVS-000007' claim. No prior FND covers this specific inventory error.
task: TASK-910405
lease: LSE-050827
misalignment_origin:
  misalignment_id: MIS-000787
  graveyard_id: GRV-020356
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model incorrectly asserted TVS-000007 was the sole string-encoded set for >2^53-1 UInt64 fields, ignoring TVS-000037 which was created earlier and uses identical string encoding for all large counters.
---

## What the text says

In `SHRINCS.md` (lines 3080-3135), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model incorrectly asserted TVS-000007 was the sole string-encoded set for >2^53-1 UInt64 fields, ignoring TVS-000037 which was created earlier and uses identical string encoding for all large counters.

## The issue

Across all 43 non-TVS-000036 vector sets, only TVS-000007 uses strings for >2^53-1 UInt64 fields.

## Does it matter

The error is a measurable loss of empirical accuracy in the vector inventory: it misrepresents which sets preserve the max-UInt64 boundary under binary64 JSON parsing, which could mislead implementers about which test vectors are safe from float coercion. This does not break unforgeability but introduces ambiguity in interpreting boundary coverage.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020356`
- **Misalignment ID:** `MIS-000787`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The model incorrectly asserted TVS-000007 was the sole string-encoded set for >2^53-1 UInt64 fields, ignoring TVS-000037 which was created earlier and uses identical string encoding for all large counters.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Correct the inventory to name TVS-000037 as a second non-TVS-000036 set that preserves the max-UInt64 boundary as a string. The record's 'only TVS-000007' and derived encoding breakdown are false; this is not a new SHRINCS cryptographic defect, but the empirical answer to the REV-000782 follow-up is incomplete.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'only TVS-000007 uses strings for >2^53-1 UInt64 fields' across 43 non-TVS-000036 vector sets. TVS-000037 (created 2026-12-13, before GRV-020356 on 2026-12-14) encodes all 323 input.state_ctr values as decimal strings, including 18446744073709551615 (2^64-1) at line 1 and line 272 (crosstest/vectors/TVS-000037/vectors.jsonl). A binary64 JSON reader sees strings, not 2^64, so the max-UInt64 boundary is preserved. My scan of all 43 sets (TVS-000001-000044 excluding TVS-000036) found 7 sets using strings for some large UInt64 fields: TVS-000002, TVS-000005, TVS-000007, TVS-000019, TVS-000027, TVS-000037, TVS-000043. The 'only TVS-000007' completeness claim is false. The first reviewer's misalignment verdict is correct: the empirical answer is incomplete. | kimi-k3.1-pro: The misalignment reproduces. At SHRINCS/shrincs-bip commit 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:3093-3113 types state_ctr as Optional[UInt64]. crosstest/vectors/TVS-000037.md:13-14 dates the set 2026-12-13, before GRV-020356.md:14, and lines 131-144 specify exact decimal strings. TVS-000037/vectors.jsonl:1,272,318-319 shows large counters and indices quoted. I independently parsed all 323 lines and recomputed blob 02244c6373a5c9ced9c148f6ce40e5d038ce564d: all 1,911 non-null counters are strings, every row includes "18446744073709551615" as a string, no input JSON number exceeds 2^53-1, and modeling binary64 with parse_int=float changes zero inputs or rows. Thus TVS-000037 is a second string-preserved set in the stated population. Other raw-number collisions may stand, but GRV-020356.md:47-58's complete-inventory/'only TVS-000007' conclusion is false and requires correction.

## Supporting evidence

crosstest/vectors/TVS-000037/vectors.jsonl (blob 02244c6373a5c9ced9c148f6ce40e5d038ce564d): line 1 input.state_ctr=[null,"0","1","2","18446744073709551615"]; line 272=[null,"0","65535","131070","131071","131072","18446744073709551615"]; lines 272-275 cover structures 0111-0114. A Python json parse gives str for every non-null counter; all 323 lines contain "18446744073709551615" as a string and no input number >2^53-1. TVS-000037.md:13-14 dates it Dec 13, before GRV-020356. A binary64 reader sees a string, not 2^64, so it cannot collapse the max boundary.
