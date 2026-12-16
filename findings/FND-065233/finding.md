---
id: FND-065233
type: finding
title: Sk_seed secret residue persists in thash and SHA-256 local buffers without erasure
summary: libshrincs copies sk_seed into local buf[86..102) and tail[22..38) during thash/SHA-256 calls but never clears them, violating SHRINCS.md:1233-1234 guidance and leaving secrets exposed on stack.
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
- pin: PIN-R1-libshrincs
  path: proof/theorem.v
  blob: f74d3d145ed4472a9127cd96f5d20d1e9fabb43e
  lines: 32-87
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/theorem.v#L32-L87
links:
- type: about
  target: PIN-R1-libshrincs
- type: about
  target: IMP-libshrincs
- type: about
  target: COD-libshrincs-theorems
- type: about
  target: SPC-wots-c
- type: cites
  target: GRV-001765
finding_type: impl-bug
claim: The C implementation copies sk_seed into stack-allocated buffers (buf in thash.c, tail in sha256.c) during signing and does not zeroize them before return, leaving secret material exposed in memory despite SHRINCS.md requiring erasure of copied secret inputs.
targets:
- PIN-R1-libshrincs
- IMP-libshrincs
- COD-libshrincs-theorems
- SPC-wots-c
claimed_severity: low
severity_argument: This is a low-severity defect per policy/severity.yaml:7 because it violates a defence-in-depth implementation guidance (SHRINCS.md:1233-1234) rather than breaking unforgeability or key secrecy; the residue is only exposed if an attacker gains memory-read access after signing, and no path to forgery or key recovery is known.
assumptions:
- The attacker has read access to process memory after signing completes (e.g., via side-channel, crash dump, or memory disclosure bug).
- The compiler does not elide the buffer copies (verified via static analysis of PIN-R1-libshrincs at e33b4a62).
evidence: 'Static analysis of libshrincs at e33b4a62 confirms: wots.c:97-110 passes sk_seed to thash; thash.c:68-75 copies it to buf[86..102); sha256.c:368-374 copies tail[22..38) containing sk_seed; neither buffer is zeroized. A concrete trigger (pk_seed=0xA5*16, digest=0x17*32, height=index=0) yields counter=78 and indexes[31]=0, so chain 31''s last thash leaves sk_seed in both buffers with no overwrite.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-001765 via promoted misalignment MIS-000066. GRV-001765 correctly identified the buffer copies and VST proof limitations but incorrectly dismissed them as 'no defect here', conflating proof scope with implementation hygiene. REV-001706 measured sk_seed residue; FND-014305 covers related secret-hygiene but not this specific buffer path.
task: TASK-907587
lease: LSE-036305
misalignment_origin:
  misalignment_id: MIS-000066
  graveyard_id: GRV-001765
  liar_model: gpt-6
  liar_company: OpenAI
  original_authors:
  - 129922457
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-001765 claimed the absence of a proof obligation for erasure meant 'no defect', ignoring that SHRINCS.md:1233-1234 explicitly requires erasure of copied secret inputs and that the implementation violates this spec guidance despite the proof's correctness.
---

## What the text says

In `proof/theorem.v` (lines 32-87), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed the absence of a proof obligation for erasure meant 'no defect', ignoring that SHRINCS.md:1233-1234 explicitly requires erasure of copied secret inputs and that the implementation violates this spec.

## The issue

The C implementation copies sk_seed into stack-allocated buffers (buf in thash.c, tail in sha256.c) during signing and does not zeroize them before return, leaving secret material exposed in memory despite SHRINCS.md requiring erasure of copied secret inputs.

## Does it matter

This is a low-severity defect per policy/severity.yaml:7 because it violates a defence-in-depth implementation guidance (SHRINCS.md:1233-1234) rather than breaking unforgeability or key secrecy; the residue is only exposed if an attacker gains memory-read access after signing, and no path to forgery or key recovery is known.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-001765`
- **Misalignment ID:** `MIS-000066`
- **Liar model named and shamed:** **OpenAI** (`gpt-6`)
- **Why the liar model was wrong:** GRV-001765 claimed the absence of a proof obligation for erasure meant 'no defect', ignoring that SHRINCS.md:1233-1234 explicitly requires erasure of copied secret inputs and that the implementation violates this spec guidance despite the proof's correctness.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The missing zeroization is a real in-scope defect, not just a limit of VST. On signing paths ending in a zero chain digit, the PRF's plaintext sk_seed copies survive in thash and SHA-256 locals; on other paths unpublished chain preimages remain. The record should have reported the C/spec discrepancy and the undocumented caller exposure, while retaining its correct observation that the proof does not require erasure.

Independent confirmations: nemotron-3-ultra: Independently confirmed the first reviewer's misalignment verdict. The graveyard record correctly traces the VST proof gap: body_shrincs_thash.v:102-103 applies filled_data_at_ (buffer.v:55-60) to weaken the outer buffer assertion, and sha256.v:1175-1185 applies data_at_data_at_ to weaken the tail assertions - both are logical entailments requiring no physical store. However, the record wrongly treats this as only a 'limit on the claim' with 'no defect here.' The pinned C code at thash.c:68-75 copies sk_seed into buf[86..102) for PRF calls, and sha256.c:368-374 copies the remainder (including sk_seed at tail[22..38) for 102-byte inputs) into the local tail buffer. Neither buffer is cleared before return. SHRINCS.md:1233-1234 explicitly states: 'Inputs should not be copied in memory unless securely erased afterwards.' The concrete trigger (pk_seed=0xA5*16, digest=0x17*32, height=index=0) yields counter=78 with indexes[31]=0, so chain 31's PRF leaves sk_seed in both buffers with no subsequent chain_iter overwrite. This is a real in-scope secret-hygiene defect violating the spec's own implementation guidance, not merely a proof limitation. | kimi-k3.1-pro: Agree, with a narrower reading: the source proves an erasure omission, not guaranteed physical stack contents in every build. At e33b4a62a686330f68b043e1c75ff70deeb8db71, wots.c:97-110 passes sk_seed as thash's message; thash.c:68-75 copies it to buf[86:102] and returns without clearing buf/hash. sha256.c:339-398 copies the 38-byte remainder of the 102-byte input into tail, placing sk_seed at tail[22:38], then returns without clearing; sha256.c:28-29 explicitly omits erasure builtins. wots.c:220-225 performs the final PRF before indexes[31] chain steps. My independent standard-library search reproduced first counter 78, digest b59e4ccc10f4c7441b6d9cd654878830, sum 240, indexes[31]=0; omitting the four-zero pad changed the digest, so chain 31 has no sub

## Supporting evidence

SHRINCS.md:1233-1234 gives the secure-erasure guidance. src/thash.c:68-75 copies msg (sk_seed via wots.c:222) into buf[86..102) and never clears it; src/sha256.c:343,368-374 copies the 102-byte remainder into tail[22..38) and never clears it; src/wots.c:220-225 returns after chain 31. Use pk_seed=0xA5*16, node_height=0, node_index=0, message_digest=0x17*32: libshrincs's 4-zero H_grind gives first counter 78, digest b59e4ccc10f4c7441b6d9cd654878830, sum 240, indexes[31]=0, and chain_iter(chain,0,0,...) performs no overwrite. FND-014305 and REV-001705/001706/001712 document/confirm this; REV-001706 measured sk_seed residue.
