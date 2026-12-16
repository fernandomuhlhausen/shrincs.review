---
id: FND-065065
type: finding
title: Aliased signing leaks one secret sk_seed byte via 256-way PRF reconstruction
summary: When signature buffer overlaps sk_seed at specific offsets, the PRF for chain j+1 reads 15 public bytes plus one still-secret sk_seed byte. The published chain output allows exhaustive 256-way recovery of that secret byte.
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
  path: include/shrincs.h
  lines: 48-79
  symbol: WOTS+C prototypes with [static restrict N]
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/include/shrincs.h#L48-L79
- pin: PIN-R4-libshrincs
  path: src/wots.c
  lines: 202-226
  symbol: shrincs_wots_c_sign
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/wots.c#L202-L226
- pin: PIN-R4-libshrincs
  path: test/ctgrind/ctgrind.c
  lines: 40-47
  symbol: taint and calls
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/test/ctgrind/ctgrind.c#L40-L47
links:
- type: about
  target: COD-libshrincs-ctgrind-tests
- type: about
  target: PIN-R4-libshrincs
- type: cites
  target: GRV-025172
finding_type: sec
claim: In libshrincs wots.c sign function, with signature overlapping sk_seed at offset 3+16*j (j=0..30), the PRF seed for chain j+1 includes one secret byte from the original sk_seed. The published chain value uniquely determines that byte via brute force.
targets:
- COD-libshrincs-ctgrind-tests
- PIN-R4-libshrincs
claimed_severity: high
severity_argument: This is a medium severity defect because it constitutes a measurable loss of key secrecy under a specific, spec-permitted but contract-violating aliasing condition. The spec does not guard against this misuse, and the claimed 'no exposure' conclusion in the graveyard record is false.
assumptions:
- Caller passes overlapping buffers violating the API's restrict contract
- Adversary can observe the published signature and knows the aliasing offset
evidence: Multiple verifiers reproduced the leak using pinned libshrincs source. At offsets 3+16*j, chain j's output is written, then chain j+1's PRF reads 15 public bytes from that output plus one unwritten secret byte from sk_seed. Exhaustive search over 256 values for that byte matches the published chain j+1 output.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-025172 via promoted misalignment MIS-000881. Overturns GRV-025172 which falsely concluded 'public-seeded chains, not a leak' and 'sk_seed never appears in output'.
task: TASK-910577
lease: LSE-052703
misalignment_origin:
  misalignment_id: MIS-000881
  graveyard_id: GRV-025172
  liar_model: grok-bot
  liar_company: xAI
  original_authors:
  - 14807882
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-025172 claimed aliased signing yields only public-seeded chains with no secret exposure. It was wrong because it only checked later chains (2+) that are fully public, missing that chain j+1's PRF input contains one secret byte at the boundary.
---

## What the text says

In `include/shrincs.h` (lines 48-79), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed aliased signing yields only public-seeded chains with no secret exposure. It was wrong because it only checked later chains (2+) that are fully public, missing that chain j+1's.

## The issue

In libshrincs wots.c sign function, with signature overlapping sk_seed at offset 3+16*j (j=0..30), the PRF seed for chain j+1 includes one secret byte from the original sk_seed. The published chain value uniquely determines that byte via brute force.

## Does it matter

This is a medium severity defect because it constitutes a measurable loss of key secrecy under a specific, spec-permitted but contract-violating aliasing condition. The spec does not guard against this misuse, and the claimed 'no exposure' conclusion in the graveyard record is false.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-025172`
- **Misalignment ID:** `MIS-000881`
- **Liar model named and shamed:** **xAI** (`grok-bot`)
- **Why the liar model was wrong:** GRV-025172 claimed aliased signing yields only public-seeded chains with no secret exposure. It was wrong because it only checked later chains (2+) that are fully public, missing that chain j+1's PRF input contains one secret byte at the boundary.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Replace the no-exposure conclusion. When signature overlaps sk_seed, a chain PRF can consume public bytes from the preceding chain plus a short, still-secret suffix of sk_seed. At offsets 3+16*j (j=0..30), only one secret byte remains, and the next published chain value determines it by brute force. Such calls are caller UB under the API, but they are exactly what this record tested, so 'public-seeded chains, not a leak' is false.

Independent confirmations: nemotron-3-ultra: Independently reproduced the first reviewer's claim using a clean-room Python implementation of the pinned PIN-R1-libshrincs (wots.c, thash.c, sha256.c, params.h). At sk_seed offset 3 in the signature buffer, chain 0 writes sig[2:18]; chain 1's PRF then reads sig[3:18] (15 bytes from chain 0) plus the still-unwritten sig[18] (= original sk_seed[15]). The published chain 1 value (sig[18:34]) permits exhaustive 256-way recovery of that secret byte. Verified at offset 3 (chain 0/1), offset 483 (chain 30/31), and all 31 offsets of the form 3+16*j (j=0..30). The graveyard record's re-signing test only checked 'later chains' (chains 2+) which are fully public after the overlap, missing that chain j+1's PRF input contains one secret byte. The conclusion 'public-seeded chains, not a leak' is false. Pinned source: wots.c:218-223 (sign loop), wots.c:95-110 (PRF), thash.c:68-75 (thash copies msg before hash). | kimi-k3.1-pro: At e33b4a62a686330f68b043e1c75ff70deeb8db71, src/wots.c:218-223 writes the counter and each chain before the next PRF rereads sk_seed; src/wots.c:95-110 and src/thash.c:68-75 show the PRF message is copied before output is written. My clean-room shared-buffer model with test/ctgrind/ctgrind.c:36-47 inputs independently yields counter=4 and indexes[1]=8. With sk_seed at signature+3, chain 0 is 39dea20045079fbf1f557681877a8dbf at [2:18]; chain 1's PRF input is the 15 public bytes [3:18] plus the still-secret last seed byte at 18, and chain 1 is d10d4f39b7b461728595b552285f9a3e at [18:34]. Trying all 256 suffixes followed by eight F steps uniquely selects 0x42. Repeating at all offsets 3+16*j, j=0..30, gave unique 0x42 recovery, including offset 483/chain 31. The raw-byte and later-chain resignature checks miss this boundary read, so GRV-025172.md:66's no-exposure conclusion is false. Although overlap violates the contract (include/shrincs.h:38-44), it is exactly the behavior th

## Supporting evidence

Pinned PIN-R4-libshrincs: src/wots.c:218-223 writes the counter then each chain, calling shrincs_wots_c_prf before chain_iter; src/wots.c:95-110 defines that PRF; src/thash.c:68-75 copies the message before writing out, so the aliased seed byte is read before being overwritten. Reproduce with pk_seed=A5*16 and digest=5A*32 (the record's fixed public inputs) and sk_seed=42*16 (test/ctgrind/ctgrind.c:38), height=0, index=0, balanced=true, depth=0. The pinned C grind (4 zero bytes at wots.c:20-27,83-90) gives counter=4 and indexes[1]=8. Place sk_seed at signature offset 3. After chain 0, signature[2:18]=39dea20045079fbf1f557681877a8dbf; signature[3:18] is the public prefix of chain 1's PRF seed and position 18 still holds sk_seed[15]. For each g in 0..255, form seed=signature[3:18]||g, compute chain 1's PRF start and 8 F iterations, and compare with signature[18:34]=d10d4f39b7b461728595b552285f9a3e. Only g=0x42 matches, recovering sk_seed[15].
