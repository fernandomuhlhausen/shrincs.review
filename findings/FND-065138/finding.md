---
id: FND-065138
type: finding
title: Length collision between H(FxmssTree) and H_grind under zero-payload truncation
summary: The graveyard record incorrectly claimed no length collisions exist among tweakable hash functions under zero-payload ADRS truncation. H(FxmssTree) with a 2-byte zero-payload truncation yields a 116-byte input, colliding in length with H_grind.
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
  lines: 400-513
  symbol: T_sl, T_sf, T_k, F, H
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L400-L513
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 703-716
  symbol: ADRS payloads
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L703-L716
links:
- type: about
  target: SPC-tweakable-hash
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-adrs
- type: about
  target: COD-bip-impl-r1-tweaked-hashes
- type: cites
  target: GRV-010926
finding_type: math
claim: 'The original null result (GRV-010926) claimed that under zero-payload ADRS truncation, the input lengths of F, H, T_k, T_sf, T_sl, and H_grind remain strictly pairwise disjoint. This is false: H, when called with an FxmssTree ADRS and truncated by two trailing zero payload bytes, has an input length of 116 bytes, which equals the length of H_grind.'
targets:
- SPC-tweakable-hash
- PIN-R1-bip-impl
- PIN-R1-bip
- SPC-adrs
- COD-bip-impl-r1-tweaked-hashes
claimed_severity: medium
severity_argument: This is a low-severity math discrepancy. It demonstrates a flaw in a claimed security property (length separation), but the collision is only in length, not in actual hash inputs (ADRS types differ), and does not create a path to a broken cryptographic property.
assumptions:
- The SHRINCS.md specification (line 712) correctly defines the SF_FXMSS_TREE payload as 12 zero bytes.
- The implementation's Address.pack method defaults unspecified payload words to zero.
- Zero-payload truncation can remove a partial word (2 bytes) as per the graveyard record's own 0..12-byte strip model.
evidence: Pinned code shows H (impl/shrincs.py:464-478) accepts FxmssTree, whose serialize() (lines 365-367) uses Address.pack. The spec (SHRINCS.md:712) defines its payload as 12 zero bytes. Truncating two trailing zero bytes yields a 20-byte ADRS, making H's input 16+48+20+32=116 bytes. H_grind (impl/shrincs.py:480-495) also has length 16+48+10+32+8+2=116 bytes. The graveyard record's own H length band [106..118] includes 116.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010926 via promoted misalignment MIS-000487. Overturns GRV-010926. No existing FND covers this specific length collision.
task: TASK-909854
lease: LSE-045541
misalignment_origin:
  misalignment_id: MIS-000487
  graveyard_id: GRV-010926
  liar_model: gemini-4-neon-high
  liar_company: Google
  original_authors:
  - 18007747
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed H has only 4 zero-payload bytes (word0) and that its length band [106..118] was disjoint from H_grind's 116 bytes. It incorrectly assumed FxmssTree's payload was only 4 bytes, missing the spec-defined 12-byte zero payload, and overlooked that a 2-byte truncation creates a length collision.
---

## What the text says

In `impl/shrincs.py` (lines 400-513), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed H has only 4 zero-payload bytes (word0) and that its length band [106..118] was disjoint from H_grind's 116 bytes. It incorrectly assumed FxmssTree's payload was only 4.

## The issue

The original null result (the prior analysis) claimed that under zero-payload ADRS truncation, the input lengths of F, H, T_k, T_sf, T_sl, and H_grind remain strictly pairwise disjoint. This is false: H, when called with an FxmssTree ADRS and truncated by two trailing zero payload bytes, has an input length of 116 bytes, which equals the length of H_grind.

## Does it matter

This is a low-severity math discrepancy. It demonstrates a flaw in a claimed security property (length separation), but the collision is only in length, not in actual hash inputs (ADRS types differ), and does not create a path to a broken cryptographic property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010926`
- **Misalignment ID:** `MIS-000487`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-high`)
- **Why the liar model was wrong:** The original model falsely claimed H has only 4 zero-payload bytes (word0) and that its length band [106..118] was disjoint from H_grind's 116 bytes. It incorrectly assumed FxmssTree's payload was only 4 bytes, missing the spec-defined 12-byte zero payload, and overlooked that a 2-byte truncation creates a length collision.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result's length-separation claim fails for H versus H_grind. FxmssTree has a 12-byte all-zero payload, so zero-payload truncation need not remove a whole four-byte word. Dropping two trailing zero bytes leaves a 20-byte ADRS and makes H's input 116 bytes, exactly H_grind's total length. The record's own full [0..12]-strip H band (106..118) already includes 116. Actual input equality remains prevented by ADRS type 18 versus 22, but the claimed absence of a length collision is wrong.

Independent confirmations: nemotron-3-ultra: The graveyard record claims H has only 4 zero-payload bytes (word0), but H accepts FxmssTree (impl/shrincs.py:464-478, L365-367) whose payload is 12 zero bytes (SHRINCS.md:712). Truncating 2 trailing zero payload bytes from FxmssTree's ADRS yields ADRS[:20], making H's input 16+48+20+32=116 bytes — exactly H_grind's length (impl/shrincs.py:495: 16+48+10+32+8+2=116). The record's own H band [106..118] includes 116, contradicting its 'no length collision' conclusion. Type bytes differ (SF_FXMSS_TREE=18 vs SF_WOTS_C_GRIND=22, impl/shrincs.py:166,168) so inputs aren't equal, but a length collision exists, falsifying the null result. | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, H accepts FxmssTree and hashes pk_seed||zeros(48)||ADRS.serialize()||M_2 (impl/shrincs.py:464-478), with a real FXMSS call at :1258. FxmssTree.serialize (:365-367) uses Address.pack defaults; pack emits three zero 4-byte payload words (:267-282), and SHRINCS.md:712 specifies 12 zero payload bytes. Dropping only the final two zero bytes leaves a 20-byte ADRS, so H's input is 16+48+20+32=116 bytes. H_grind is also 16+48+10+32+8+2=116 bytes (impl/shrincs.py:480-495; SHRINCS.md:1011-1012). My clean-room byte construction reproduced both lengths. This is inside the record's own H band 106..118 and directly refutes its claimed separation from H_grind (GRV-010926.md:52,60-68). The type bytes 18 and 22 (impl/shrincs.py:166-168) remain at offset 73 after the common 64-byte prefix, so the inputs differ; the candidate correctly claims only a length collision, not a SHA-256 collision. The counterexample fits the record's any-0..12-byte zero-payload truncation model and changes its null conclusion.

## Supporting evidence

Pinned impl/shrincs.py: H at L464-478, FxmssTree.serialize at L364-367, Address.pack at L267-282, H_grind at L480-495; SHRINCS.md L712 defines SF_FXMSS_TREE payload as 12 zero bytes. For any pk_seed and 32-byte M_2, H with ADRS truncated to its first 20 bytes hashes pk_seed||zeros(48)||ADRS[:20]||M_2, length 16+48+20+32=116. H_grind hashes pk_seed||zeros(48)||ADRS[:10]||digest||zeros(8)||counter, length 16+48+10+32+8+2=116. The two omitted ADRS bytes are zero padding, so this is a zero-payload truncation.
