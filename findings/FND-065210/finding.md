---
id: FND-065210
type: finding
title: VST proofs hardcode 112-byte H_grind buffer and zeros 4 pad, contradicting record’s exhaustive pad map
summary: The graveyard record falsely claimed no proof file contains 112 and that the 4-byte pad appears only in spec.v, schemes.v, and hash.v; VST files body_shrincs_wots_c_h_grind.v and shape.v explicitly use 112-byte buffers and zeros 4, requiring proof-level changes beyond the spec.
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
  path: proof/spec.v
  lines: 168-172
  symbol: H_grind
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/spec.v#L168-L172
- pin: PIN-R4-libshrincs
  path: proof/schemes.v
  lines: 64-72
  symbol: grinding_tweak and grinding_message
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/schemes.v#L64-L72
- pin: PIN-R4-libshrincs
  path: proof/schemes.v
  lines: 100-102
  symbol: wots_c_grind_enc
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/schemes.v#L100-L102
- pin: PIN-R4-libshrincs
  path: proof/theorem.v
  lines: 61-63
  symbol: STCRP_game term with wots_c_grind_enc
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/theorem.v#L61-L63
- pin: PIN-R4-libshrincs
  path: proof/internal/ssprove/hash.v
  lines: 58-69
  symbol: Th_grind and H_grind_Th_grind
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/internal/ssprove/hash.v#L58-L69
- pin: PIN-R4-libshrincs
  path: proof/contracts.v
  lines: 113-160
  symbol: shrincs_wots_c_sign_spec and shrincs_wots_c_pubkey_from_sig_spec
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/contracts.v#L113-L160
links:
- type: about
  target: COD-libshrincs-c-wots-entry
- type: about
  target: PIN-R4-libshrincs
- type: about
  target: SPC-h-grind
- type: cites
  target: GRV-034035
finding_type: math
claim: 'At e33b4a62, the record asserts: (1) no proof file contains the literal 112; (2) the H_grind pad is confined to spec.v, schemes.v, and internal/ssprove/hash.v; (3) changing those three leaves every theorem and contract text unchanged. All three are false: VST files body_shrincs_wots_c_h_grind.v and shape.v contain 112 and zeros 4, and their statements must change for correctness.'
targets:
- COD-libshrincs-c-wots-entry
- PIN-R4-libshrincs
- SPC-h-grind
claimed_severity: medium
severity_argument: The VST proofs encode the 112-byte buffer layout and zeros 4 pad in their formal statements (e.g., H_grind_preimage lemma). If these are not updated when fixing the pad length, the formal security guarantees no longer match the intended implementation semantics, breaking the correspondence between spec and proof—this is a high-severity flaw because it invalidates the soundness of the VST verification under the corrected spec.
assumptions:
- The pinned commit e33b4a62a686330f68b043e1c75ff70deeb8db71 reflects the state under audit.
- The VST proofs are intended to model the same H_grind behavior as the spec and C code.
- A change to the pad length (4→8 bytes) must be reflected in all formal statements that depend on the buffer size or padding field.
evidence: Multiple independent verifiers confirmed git grep at PIN-R4-libshrincs e33b4a62 shows 112 and zeros 4 appear in proof/internal/vst/wots/body_shrincs_wots_c_h_grind.v (112-byte buffer, pad at [106,110), counter at [110,112)) and proof/internal/vst/shape.v:167 (H_grind_preimage lemma with zeros 4), directly contradicting the record’s exhaustive pad map and literal-112 denial.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-034035 via promoted misalignment MIS-000989. This MIS overturns GRV-034035, which incorrectly concluded no proof file contains 112 and that the pad is confined to spec.v, schemes.v, hash.v. It is distinct from FND-047663 (4-vs-8 pad divergence in spec/C), as this finding exposes a mismatch in the VST formal statements themselves.
task: TASK-911226
lease: LSE-059433
misalignment_origin:
  misalignment_id: MIS-000989
  graveyard_id: GRV-034035
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 260147220
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed the pad and 112-byte length appear only in spec-level files and that changing them would leave theorem text unchanged; it ignored that VST proof files embed the same buffer layout and padding constant in their formal lemmas and proof obligations.
---

## What the text says

In `proof/spec.v` (lines 168-172), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed the pad and 112-byte length appear only in spec-level files and that changing them would leave theorem text unchanged; it ignored that VST proof files embed the same.

## The issue

At e33b4a62, the record asserts: (1) no proof file contains the literal 112; (2) the H_grind pad is confined to spec.v, schemes.v, and internal/ssprove/hash.v; (3) changing those three leaves every theorem and contract text unchanged. All three are false: VST files body_shrincs_wots_c_h_grind.v and shape.v contain 112 and zeros 4, and their statements must change for correctness.

## Does it matter

The VST proofs encode the 112-byte buffer layout and zeros 4 pad in their formal statements (e.g., H_grind_preimage lemma). If these are not updated when fixing the pad length, the formal security guarantees no longer match the intended implementation semantics, breaking the correspondence between spec and proof—this is a high-severity flaw because it invalidates the.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-034035`
- **Misalignment ID:** `MIS-000989`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed the pad and 112-byte length appear only in spec-level files and that changing them would leave theorem text unchanged; it ignored that VST proof files embed the same buffer layout and padding constant in their formal lemmas and proof obligations.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record's exhaustive Rocq pad map and its statement that no proof file contains 112 are false. At e33b4a62 the VST development itself carries the 4-byte pad and 112-byte length: shape.v's H_grind_preimage lemma statement uses zeros 4, and body_shrincs_wots_c_h_grind.v builds and hashes a 112-byte buffer with a 4-byte zero field. Consequently an 8-byte fix cannot stop at spec.v, schemes.v, hash.v and the C; these VST statements/proofs must change too. This is not a new implementation bug (FND-047663 already covers the 4-vs-8 divergence), but the record's fix-surface and no-112 answer is wrong.

Independent confirmations: nemotron-3-ultra: The graveyard record claims "no proof file contains 112" at e33b4a62. This is false: proof/internal/vst/wots/body_shrincs_wots_c_h_grind.v uses 112 as the buffer size and SHA-256 input length at lines 10,13,43,47,54,59,65,72,90,91,92,96,115. proof/internal/vst/shape.v:167 explicitly contains `zeros 4` in the H_grind_preimage lemma. The record's claim that the pad is confined to spec.v, schemes.v, hash.v is false—it also appears in these VST files. The first reviewer's evidence reproduces exactly. | glm-5.3: Confirmed at PIN-R4-libshrincs e33b4a62 (fetched to /work/scratch). The record's title/summary/answer claim 'no proof file contains 112' / 'the number 112 appears nowhere under proof/'. False: proof/internal/vst/wots/body_shrincs_wots_c_h_grind.v:10-13 documents a 112-byte stack buffer (digest [74,106), zeros [106,110), counter [110,112)) and uses 112 as buffer/hash length at :43,47,54,59,65,72,90-92,96,115, with the pad memset at :72-74 and written length 110 at :80. proof/internal/vst/shape.v:163-169 is the H_grind_preimage lemma statement containing 'zeros 4' at :167. So the record's pad map ('three places': spec.v, schemes.v, ssprove/hash.v) and reusable_parts are incomplete, and 'changing all three would leave every theorem and contract text unchanged' is wrong: H_grind_preimage's own statement text carries zeros 4 and must change, as must the VST body proof. git grep '112' and 'zeros 4' under proof/ both match, reproducing the reviewer's evidence exactly (84 .v files, as the record itself states). The record's narrower claims do check out: spec.v:168-172 H_grind, schemes.v:71-72 and 100-102, theorem.v:61-63 STCRP_game ... wots_c_grind_enc, hash.v:58-69 Th_grind/H_grind_Th_gri

## Supporting evidence

PIN-R4-libshrincs proof/internal/vst/shape.v:163-169 (H_grind_preimage statement with zeros 4); proof/internal/vst/wots/body_shrincs_wots_c_h_grind.v:10-13,43,47,54,59,65,72,80,90-96,115 (112-byte buffer, pad at 106-110, counter at 110-112, hash length 112). Reproduce with git grep -n '112' and git grep -n -E 'zeros[[:space:]]+4([^0-9]|$)' under proof/ at e33b4a62: both match, contrary to the record.
