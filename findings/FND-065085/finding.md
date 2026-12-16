---
id: FND-065085
type: finding
title: Counter insertion at byte 66 yields stateless-spendable key, contradicting unspendable claim
summary: GRV-002929 falsely claimed any counter inserted before byte 82 yields an unspendable key. Insertion at byte 66 preserves seeds and sl_root, allowing stateless signatures under the tampered sf_root, contradicting the blanket unspendability claim.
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
  lines: 482-510
  symbol: 'Value Types: Bytes[n] is exactly n bytes, sizes are normative'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L482-L510
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2190-2193
  symbol: Serialized key carries the tree structure but not the state counter
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2190-L2193
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2933-2963
  symbol: 'SHRINCS Keys: public and secret key layouts and key-integrity MUSTs'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2933-L2963
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-2998
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L2998
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3047-3087
  symbol: shrincs_keygen and shrincs_pubkey_from_seckey
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3047-L3087
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3192-3205
  symbol: 'shrincs_sign: secret-key slices and structure check'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3192-L3205
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3283-3298
  symbol: 'shrincs_verify: public-key slices and root comparison'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3283-L3298
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 199-207
  symbol: Bytes annotation (metadata only, no runtime length check)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L199-L207
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1688-1742
  symbol: shrincs_keygen and shrincs_pubkey_from_seckey
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1688-L1742
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1837-1850
  symbol: 'shrincs_sign: secret-key slices and structure check'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1837-L1850
links:
- type: about
  target: SPC-pubkey-from-seckey
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-shrincs-keygen
- type: about
  target: COD-bip-impl-shrincs-sign
- type: about
  target: SPC-keygen-inputs
- type: cites
  target: GRV-002929
finding_type: sec
claim: The graveyard record's blanket statement that any counter insertion before byte 82 yields a key 'nobody can sign for' is falsified by insertion at byte 66 (and 67-81), which preserves seeds and sl_root while only tampering sf_root, allowing stateless signatures under the tampered sf_root.
targets:
- SPC-pubkey-from-seckey
- PIN-R1-bip
- PIN-R1-bip-impl
- COD-bip-impl-shrincs-keygen
- COD-bip-impl-shrincs-sign
- SPC-keygen-inputs
claimed_severity: medium
severity_argument: 'The graveyard record''s false claim about unspendability creates a spec discrepancy: it mischaracterizes the security properties of non-conforming keys. While the import-equality rule still rejects such keys, the record''s blanket unspendability statement is materially wrong and could mislead implementers about the protocol''s behavior.'
assumptions:
- The secret key is a valid 82-byte keygen output
- The counter insertion occurs at byte offset 66-81
- The signer uses stateless path (state_ctr=None)
evidence: Multiple verifiers confirmed that inserting an 8-byte counter at byte 66 preserves sk_seed, sk_prf, pk_seed, sl_root, and sf_structure. The signer reads intact seeds and sl_root, signs under tampered sf_root, and verification accepts with matching public key extraction.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-002929 via promoted misalignment MIS-000170. Overturns GRV-002929. Related to GRV-001470/001044/000913 on sf_root tampering behavior.
task: TASK-908589
lease: LSE-038741
misalignment_origin:
  misalignment_id: MIS-000170
  graveyard_id: GRV-002929
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 209363718
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed any counter insertion before byte 82 yields a key 'nobody can sign for'. This is false for offsets 66-81 where seeds and sl_root remain intact, allowing stateless signatures under tampered sf_root.
---

## What the text says

In `SHRINCS.md` (lines 482-510), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed any counter insertion before byte 82 yields a key 'nobody can sign for'. This is false for offsets 66-81 where seeds and sl_root remain intact, allowing stateless signatures.

## The issue

The graveyard record's blanket statement that any counter insertion before byte 82 yields a key 'nobody can sign for' is falsified by insertion at byte 66 (and 67-81), which preserves seeds and sl_root while only tampering sf_root, allowing stateless signatures under the tampered sf_root.

## Does it matter

The graveyard record's false claim about unspendability creates a spec discrepancy: it mischaracterizes the security properties of non-conforming keys. While the import-equality rule still rejects such keys, the record's blanket unspendability statement is materially wrong and could mislead implementers about the protocol's behavior.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-002929`
- **Misalignment ID:** `MIS-000170`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed any counter insertion before byte 82 yields a key 'nobody can sign for'. This is false for offsets 66-81 where seeds and sl_root remain intact, allowing stateless signatures under tampered sf_root.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's conclusion that every counter placement before byte 82 produces a key nobody can sign for is wrong. Insertion at byte 66 (and likewise 67..81) leaves the seeds, sl_root and structure intact and changes only the stored/extracted sf_root, for which the stateless path remains valid under the extracted key. That is the same sf_root-tamper behavior stated in the record's own cited GRV-001470/001044/000913. The correct statement is that appended counters are ignored, while shifted layouts are non-keygen caller formats whose spendability depends on which fields they preserve; the import-equality MUST still rejects them.

Independent confirmations: nemotron-3-ultra: Candidate's misalignment verdict is correct. The graveyard record claims (line 116, 128, 130) that any counter insertion before byte 82 yields a key 'nobody can sign for' and funds are 'lost'. This is false for offsets 66-81. At offset 66: B = K[:66] || C || K[66:] (90 bytes). shrincs_pubkey_from_seckey (impl:1742) extracts P' = pk_seed || sl_root || C || sf_root[0:8]. shrincs_sign (impl:1837-1857) reads intact sk_seed, sk_prf, pk_seed, sl_root, sf_structure and corrupted sf_root = C || sf_root[0:8]; stateless path (impl:1857) signs sf_root'||M under true sl_root. shrincs_verify (impl:1923-1935) reads same pk_seed, sl_root, and same corrupted sf_root from P'; stateless verify (impl:1935) accepts. The record's table (line 122-127) only checks offsets 82, 0, 48 — it misses 66-81. The import-equality MUST (SHRINCS.md:2961-2963) still rejects such keys, but the record's unspendability claim is wrong. Evidence reproduces at pinned commit PIN-R1-bip-impl impl/shrincs.py:1742,1837-1857,1923-1935 and PIN-R1-bip SHRINCS.md:2961-2963. | kimi-k3.1-pro: At pinned 4a01ad55578d83931ffa4b29f6a8931691725a12, let K be a valid 82-byte key, |C|=8, and B=K[:66]||C||K[66:]. My clean-room slice replay gives B[:66]=K[:66], sf_root'=B[66:82]=C||K[66:74], and extractor output P'=K[32:64]||sf_root'. Thus impl/shrincs.py:1837-1850 reads intact seeds, pk_seed, sl_root and valid structure; with state_ctr=None, :1854-1857 returns a stateless signature on sf_root'||M. Extraction at :1742 gives exactly P'. Verification parses the same fields at :1923-1925 and calls slh_dsa_verify(sf_root'||M,...,pk_seed,sl_root) at :1932-1935. The sign/verify trace at :1592-1641 and :1643-1683 uses matching messages and roots, ending in co

## Supporting evidence

Pinned impl/shrincs.py:1742 (extractor), 1837-1857 (signer fields and stateless call), 1923-1935 (verifier), with annotations inert at 199-207; SHRINCS.md:2961-2963 (import rule). Witness: let K=sk_seed||sk_prf||pk_seed||sl_root||sf_structure||sf_root be valid keygen output and C any 8 bytes (for example, eight zero bytes). Form B=K[:66]||C||K[66:]. Then pubkey_from_seckey(B)=pk_seed||sl_root||C||sf_root[0:8]=P'. Calling shrincs_sign(M,ctx,B,None,opt_rand) reads the intact seeds/sl_root/structure and sf_root'=C||sf_root[0:8], and returns a stateless signature. shrincs_verify(M,sig,ctx,P') takes the same sf_root' and sl_root, recovers the true sl_root from the intact seeds, and accepts. A concrete state counter may be any 8-byte string here because sf_structure remains K[64:66].
