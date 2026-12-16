---
id: FND-065181
type: finding
title: WOTS_C_CHAIN_BITS macro change silently bypasses base_2b KAT vectors without test failure
summary: Changing WOTS_C_CHAIN_BITS in params.h silently skips five base_2b KAT vectors while other 32 vectors pass, creating a test-coverage gap where parameter changes go undetected by test suite.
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
  path: src/wots.c
  blob: d0db3c28eadc26b2223f9b7ed020b97979503176
  lines: 132-141
  symbol: shrincs_wots_c_base_2b (high nibble, then low nibble, of each of N bytes)
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/wots.c#L132-L141
- pin: PIN-R4-libshrincs
  path: src/wots.c
  blob: d0db3c28eadc26b2223f9b7ed020b97979503176
  lines: '156'
  symbol: 'shrincs_wots_c_map_digest: the only call of shrincs_wots_c_base_2b'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/wots.c#L156
- pin: PIN-R4-libshrincs
  path: src/params.h
  blob: f2aadb630116bc79405bd92a6d8a9b3f71fb57ce
  lines: 14-20
  symbol: N 16, WOTS_C_CHAIN_BITS 4, WOTS_C_CHAIN_COUNT 32
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/params.h#L14-L20
- pin: PIN-R4-libshrincs
  path: test/wots/wots.c
  blob: c95f590331b38c33036d65324a75166d200d1ddf
  lines: 37-39
  symbol: 'enum kat_result: KAT_ABSENT for a case the C has no code for'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/wots/wots.c#L37-L39
- pin: PIN-R4-libshrincs
  path: test/wots/wots.c
  blob: c95f590331b38c33036d65324a75166d200d1ddf
  lines: 194-214
  symbol: kat_base_2b
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/wots/wots.c#L194-L214
- pin: PIN-R4-libshrincs
  path: test/wots/wots.c
  blob: c95f590331b38c33036d65324a75166d200d1ddf
  lines: 443-476
  symbol: kat_check dispatch table
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/wots/wots.c#L443-L476
- pin: PIN-R4-libshrincs
  path: test/wots/wots.c
  blob: c95f590331b38c33036d65324a75166d200d1ddf
  lines: 478-515
  symbol: 'run_wots_kat: mismatch stops the run, absent and agree counted'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/wots/wots.c#L478-L515
- pin: PIN-R4-libshrincs
  path: test/wots/wots.c
  blob: c95f590331b38c33036d65324a75166d200d1ddf
  lines: 718-727
  symbol: 'run_wots_tests: pass needs no mismatch and agree > 0'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/wots/wots.c#L718-L727
- pin: PIN-R4-libshrincs
  path: test/spec/vectors/wots_c.kat
  blob: b082d3a07d192cf5344adde03c5fe049c37ab0ed
  lines: 13-41
  symbol: the five base_2b cases (b = 4, 13, 1, 8, 7)
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/spec/vectors/wots_c.kat#L13-L41
- pin: PIN-R4-libshrincs
  path: test/spec/gen_vectors.py
  blob: a91f8b6f7d60aff34ea68d4fe578d287e63f5ef5
  lines: 113-115
  symbol: base_2b cases a to e
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/spec/gen_vectors.py#L113-L115
- pin: PIN-R4-libshrincs
  path: proof/spec.v
  blob: 448f38ad3e399b423066553b7f4d096eaab8f8c9
  lines: 88-108
  symbol: base_2b (general b and outlen); WOTS_C_CHAIN_BITS := 4
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/spec.v#L88-L108
- pin: PIN-R4-libshrincs
  path: proof/internal/vst/wots/component.v
  blob: b0b1ed98742f1c45d4d742a1b6e6b5d37ba6a38b
  lines: '42'
  symbol: solve_SF_internal body_shrincs_wots_c_base_2b
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/internal/vst/wots/component.v#L42
- pin: PIN-R4-libshrincs
  path: README.md
  blob: 8fe03e5f3c9ddaa92320cf58bb24db2ce15b9dc0
  lines: '3'
  symbol: 'First construction: WOTS+C'
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/README.md#L3
- pin: PIN-R4-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 63-96
  symbol: base_2b
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L63-L96
- pin: PIN-R4-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: '1489'
  symbol: 'fors_sign: base_2b(message_digest, SPHX_FORS_HEIGHT, SPHX_FORS_COUNT)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/aba7b302fbd97059a52f06c3feb2acde9d3f56e0/impl/shrincs.py#L1489
links:
- type: about
  target: COD-libshrincs-c-wots-grind-map
- type: about
  target: PIN-R4-libshrincs
- type: about
  target: PIN-R4-bip-impl
- type: about
  target: SPC-wots-c
- type: about
  target: SPC-h-grind
- type: cites
  target: GRV-023718
finding_type: vector-gap
claim: If WOTS_C_CHAIN_BITS macro in src/params.h is changed (e.g., to 8 or 2), the test suite will silently skip five base_2b KAT vectors (returning KAT_ABSENT) while the other 32 vectors pass, allowing the test run to succeed despite the parameter change.
targets:
- COD-libshrincs-c-wots-grind-map
- PIN-R4-libshrincs
- PIN-R4-bip-impl
- SPC-wots-c
- SPC-h-grind
claimed_severity: medium
severity_argument: 'This is low severity per policy: it creates a test-coverage gap where a parameter change bypasses validation, but production code uses hardcoded constants and the core security property remains intact.'
assumptions:
- The test suite is the primary validation mechanism for parameter changes
- The scenario involves changing only the WOTS_C_CHAIN_BITS macro without modifying other constants
evidence: src/wots.c:135-140 hardcodes nibble split; src/params.h:18-20 defines independent constants; only test/wots/wots.c:203 uses WOTS_C_CHAIN_BITS macro; changing it makes five base_2b vectors KAT_ABSENT while 32 others pass, allowing test success.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-023718 via promoted misalignment MIS-000861. Overturns GRV-023718 which falsely claimed '12 other vectors would fail' with a changed WOTS_C_CHAIN_BITS.
task: TASK-910531
lease: LSE-051997
misalignment_origin:
  misalignment_id: MIS-000861
  graveyard_id: GRV-023718
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 2301075
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-023718 incorrectly claimed changing WOTS_C_CHAIN_BITS would cause 12 indirect KAT vectors to mismatch; actually only five base_2b vectors are skipped while others pass unchanged.
---

## What the text says

In `src/wots.c` (lines 132-141), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly claimed changing WOTS_C_CHAIN_BITS would cause 12 indirect KAT vectors to mismatch; actually only five base_2b vectors are skipped while others pass unchanged.

## The issue

If WOTS_C_CHAIN_BITS macro in src/params.h is changed (e.g., to 8 or 2), the test suite will silently skip five base_2b KAT vectors (returning KAT_ABSENT) while the other 32 vectors pass, allowing the test run to succeed despite the parameter change.

## Does it matter

This is low severity per policy: it creates a test-coverage gap where a parameter change bypasses validation, but production code uses hardcoded constants and the core security property remains intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-023718`
- **Misalignment ID:** `MIS-000861`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-023718 incorrectly claimed changing WOTS_C_CHAIN_BITS would cause 12 indirect KAT vectors to mismatch; actually only five base_2b vectors are skipped while others pass unchanged.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's claim that a changed WOTS_C_CHAIN_BITS would make 12 indirect vectors mismatch is wrong for a change to the macro in src/params.h. The library's behavior is independent of that macro, so the KAT run loses exactly the five base_2b checks and passes on the unchanged remainder. This is a test-coverage defect in the guard the task asked about, even though there is no second general-purpose C base_2b implementation.

Independent confirmations: nemotron-3-ultra: Confirmed the first reviewer's misalignment verdict. The graveyard record claims 'A changed WOTS_C_CHAIN_BITS would make 12 other vectors fail' (line 193). This is false: (1) src/wots.c:135-140 hardcodes nibble split (high/low 4 bits) and never reads WOTS_C_CHAIN_BITS (only a comment at line 132). (2) src/params.h:18-20 independently defines WOTS_C_CHAIN_COUNT=32, WOTS_C_CHAIN_MAX=15, WOTS_C_CONSTANT_SUM=240 - not derived from WOTS_C_CHAIN_BITS. (3) Only test/wots/wots.c:203 uses WOTS_C_CHAIN_BITS (in kat_base_2b). (4) Changing WOTS_C_CHAIN_BITS to 8 makes all 5 base_2b cases KAT_ABSENT; the other ~32 cases (map_digest, grind, sign, pubkey_from_sig, F, PRF, T_sf, H_grind, chain_iter) use the unchanged hardcoded constants and still agree. (5) run_wots_kat returns 0 (no mismatches), run_wots_tests:720 passes because agree>0. (6) proof/spec.v:102 has its own Definition WOTS_C_CHAIN_BITS := 4, so VST proofs also don't detect a params.h-only change. The silent-parameter-change scenario is real; the record's protection claim is wrong. | kimi-k3.1-pro: At e33b4a62a686330f68b043e1c75ff70deeb8db71, the candidate's dependency analysis is correct. src/params.h:17-20 defines chain bits independently of literal count/max/sum; production has no executable WOTS_C_CHAIN_BITS use, and src/wots.c:135-140 always splits 16 bytes into 32 nibbles. Its only executable test use is the filter at test/wots/wots.c:203-204. My clean-room parse of the 37 KAT stanzas confirms that setting this guard constant to 8 or 2 makes all five base_2b cases (test/spec/vectors/wots_c.kat:13-41) KAT_ABSENT while leaving 32 macro-independent cases unchanged, not making the 12 indirect cases mismatch. test/wots/wots.c:500-507 counts absences without failure, and :720-727 accepts agree > 0, yielding 32 agreements/5 absences and a pass. proof/spec.v:102-108 independently defines its own constants and cannot detect this C test-only macro ch

## Supporting evidence

At e33b4a62a686330f68b043e1c75ff70deeb8db71: (1) src/params.h:17 defines WOTS_C_CHAIN_BITS 4, but src/params.h:18-20 hard-code WOTS_C_CHAIN_COUNT 32, WOTS_C_CHAIN_MAX 15 and WOTS_C_CONSTANT_SUM 240. (2) grep of production C shows WOTS_C_CHAIN_BITS only in a comment at src/wots.c:132; shrincs_wots_c_base_2b always emits high/low nibbles at src/wots.c:135-140. (3) test/wots/wots.c:203 is the only test use of WOTS_C_CHAIN_BITS; all other test code uses the unchanged count/max macros. (4) test/spec/vectors/wots_c.kat:13-41 has five base_2b cases, so with the macro set to 8 or 2 each fails the b/outlen/length test at wots.c:203-204 and returns KAT_ABSENT. The other 32 cases keep identical behavior. (5) run_wots_kat returns 0 when no case mismatches (test/wots/wots.c:478-515), and run_wots_tests accepts any run with agree > 0 (test/wots/wots.c:718-727), yielding a pass with 32 agreements and 5 absences. proof/spec.v:102 independently fixes its own WOTS_C_CHAIN_BITS := 4 and cannot detect the C test-macro change.
