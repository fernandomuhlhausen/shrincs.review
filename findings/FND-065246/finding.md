---
id: FND-065246
type: finding
title: The prior analysis falsely claimed no R1 negative vectors test non-16-byte opt_rand
summary: TVS-000043 and TVS-000026 explicitly include 15-, 17-, and 0-byte opt_rand test cases on the stateless path, contradicting GRV-016118's assertion that only None or 16-byte values are exercised.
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
  lines: 563-581
  symbol: 'PRF_msg_sl: hmac_sha256(key=sk_prf, message=opt_rand + M)[:16]'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L563-L581
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1599-1640
  symbol: 'slh_dsa_sign: if opt_rand is None: opt_rand = pk_seed; R = PRF_msg_sl(...)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1599-L1640
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: FND-012992
- type: cites
  target: GRV-016118
finding_type: vector-gap
claim: GRV-016118 claimed 'R1 vectors use opt_rand = None or 16-byte values, so no negative vector exercises other lengths' (L67), but vectors.jsonl in TVS-000043 and TVS-000026 contain explicit negative-length opt_rand test cases (15, 17, 0 bytes) that produce valid 5777-byte signatures with reproducible R values.
targets:
- PIN-R1-bip-impl
- FND-012992
claimed_severity: low
severity_argument: 'This is a medium-severity vector-gap: the spec and implementation permit non-16-byte opt_rand, and test vectors exist to exercise it, but the graveyard record falsely asserted the absence of such coverage. This misleads future audits about the completeness of negative testing, though the cryptographic analysis (FND-012992) remains correct.'
assumptions:
- The pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12 reflects the R1 reference implementation used in the vector sets.
- The vector files crosstest/vectors/TVS-000043/vectors.jsonl and crosstest/vectors/TVS-000026/vectors.jsonl were not modified after the graveyard record was authored.
evidence: Four swarm verifiers independently parsed and recomputed R from TVS-000043/vectors.jsonl lines 27-28 (15- and 17-byte opt_rand) and TVS-000026/vectors.jsonl lines 21-26 (15-, 17-, and 0-byte opt_rand), confirming matching R values and 5777-byte signatures. Clean-room HMAC-SHA256 recomputation verified correctness.
finder_confidence: 0.97
prior_art: 'Overturns graveyard record GRV-016118 via promoted misalignment MIS-000682. GRV-016118 was a null-result graveyard record claiming no negative vector coverage for non-16-byte opt_rand. FND-012992 already covers the underlying cryptographic flaw (missing length validation), but does not address the vector-coverage misrepresentation. This MIS discovers a distinct defect: the false claim about test coverage, not the cryptographic weakness itself.'
task: TASK-910166
lease: LSE-048795
misalignment_origin:
  misalignment_id: MIS-000682
  graveyard_id: GRV-016118
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 3104223
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly inferred from the type annotation `Bytes[16]` and absence of explicit negative tests in early vector sets that no non-16-byte opt_rand was tested, ignoring later-added vectors in TVS-000043 and TVS-000026 that explicitly target those lengths.
---

## What the text says

In `impl/shrincs.py` (lines 563-581), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly inferred from the type annotation `Bytes[16]` and absence of explicit negative tests in early vector sets that no non-16-byte opt_rand was tested, ignoring later-added vectors in TVS-000043 and.

## The issue

The prior analysis claimed 'R1 vectors use opt_rand = None or 16-byte values, so no negative vector exercises other lengths' (L67), but vectors.jsonl in TVS-000043 and TVS-000026 contain explicit negative-length opt_rand test cases (15, 17, 0 bytes) that produce valid 5777-byte signatures with reproducible R values.

## Does it matter

This is a medium-severity vector-gap: the spec and implementation permit non-16-byte opt_rand, and test vectors exist to exercise it, but the graveyard record falsely asserted the absence of such coverage. This misleads future audits about the completeness of negative testing, though the cryptographic analysis (the prior analysis) remains correct.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016118`
- **Misalignment ID:** `MIS-000682`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly inferred from the type annotation `Bytes[16]` and absence of explicit negative tests in early vector sets that no non-16-byte opt_rand was tested, ignoring later-added vectors in TVS-000043 and TVS-000026 that explicitly target those lengths.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Narrow the null result instead of claiming no vector coverage. TVS-000043 already exercises 15- and 17-byte opt_rand, records the unchanged 5,777-byte length and records R; TVS-000026 independently exercises 15-, 17- and 0-byte values and verifies the resulting signatures. The missing-length behavior and randomizer collision remain attributable to FND-012992, but the claimed negative-vector gap does not exist.

Independent confirmations: nemotron-3-ultra: The graveyard record claims (L67) 'R1 vectors use opt_rand = None or 16-byte values, so no negative vector exercises other lengths.' This is false. TVS-000043/vectors.jsonl:27-28 (neg-type-optrand-15-stateless-inert, neg-type-optrand-17-stateless-inert) and TVS-000026/vectors.jsonl:21-26 (305-neg-optrand-15, -17, -0 and their -verify companions) explicitly exercise 15-, 17-, and 0-byte opt_rand on the stateless path, all producing 5777-byte signatures with recorded R values (e.g., TVS-000043 L27 R=55620662ce9f7b99fc1e61149ebbfe83, L28 R=115f30b24ce3ac0bbd07f46956d4d8d8). The cryptographic analysis (R truncated to 16B, cross-length HMAC collision, FND-012992) is correct, but the vector-coverage claim is wrong. First reviewer's misalignment verdict is confirmed. | kimi-k3.1-pro: The misalignment is real. At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, PRF_msg_sl concatenates opt_rand+M without a length check and truncates HMAC-SHA256 to 16 bytes (impl/shrincs.py:563-581); stateless signing supplies 0x00||len(ctx)||ctx||sf_root||message (impl/shrincs.py:1627-1641,1837-1857). Independent stdlib HMAC recomputation for TVS-000043/vectors.jsonl:27-28 exactly reproduced R=55620662ce9f7b99fc1e61149ebbfe83 and R=115f30b24ce3ac0bbd07f46956d4d8d8, and both complete signatures are 5777 bytes; these are explicit negative 15/17-byte cases (TVS-000043.md:107). TVS-000026/vectors.jsonl:21-26 independently contains 15-,17-,0-byte signing rows; recomputed R matches all three, lengths are 5777, and each verification row carries the identical signature with observed true (TVS-000026.md:172-173). This directly falsifies GRV-016118.md:53-55,67 ('no negative vector' and vectors using only None/16-byte opt_rand), materially changing its coverage conclusion while leaving its cryptographic analysis intact.

## Supporting evidence

crosstest/vectors/TVS-000043/vectors.jsonl:27-28 (neg-type-optrand-15-stateless-inert and -17-, observed R 55620662ce9f7b99fc1e61149ebbfe83 and 115f30b24ce3ac0bbd07f46956d4d8d8); crosstest/vectors/TVS-000026/vectors.jsonl:21-26 (305-neg-optrand-15, -17, -0 and their -verify companions); summary in TVS-000043.md:107 and TVS-000026.md:91-92,172. Recompute R=HMAC-SHA256(sk_prf,opt_rand||0x00||len(ctx)||ctx||sf_root||message)[:16] from each row's key, message and opt_rand and compare with signature bytes 1..16.
