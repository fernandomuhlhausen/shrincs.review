---
id: FND-065163
type: finding
title: Cross-root cancellation enables valid signatures under corrupted public keys derived from same secret
summary: A single corrupted stored root (sl_root or sf_root) in sk' allows signatures to verify under pk' = pubkey_from_seckey(sk'), contradicting GRV-014858's universal rejection claim and exposing externally-invalid-signature risks.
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
- pin: PIN-R1-sa
  path: SHRINCS-Security-Analysis.pdf
  lines: 1709-1925
  symbol: Algorithms 1-3 (KeyGen, Sign, Verify) and Theorem 4.1
  permalink: https://github.com/SHRINCS/Security-Analysis/blob/1507370cb408d53e527c4411de88079adf7f2972/SHRINCS-Security-Analysis.pdf
- pin: PIN-R1-sa-lean-1
  path: lean/ShrincsSecurity/Shrincs/Theorem41.lean
  lines: 166-221
  symbol: theorem_4_1 honest-key cross-binding theorem
  permalink: https://github.com/kevaundray/SHRINCS-Security-Analysis/blob/70b8733c0252f4f1df34dd5baac0a09eeeb37034/lean/ShrincsSecurity/Shrincs/Theorem41.lean#L166-L221
links:
- type: about
  target: PIN-R1-sa
- type: about
  target: PIN-R1-sa-lean-1
- type: cites
  target: GRV-014858
finding_type: sec
claim: GRV-014858 falsely claims that verifying a signature from a secret key with a single corrupted stored root fails even against the public key derived from that same corrupted secret key, due to FXMSS/hypertree root mismatch.
targets:
- PIN-R1-sa
- PIN-R1-sa-lean-1
claimed_severity: medium
severity_argument: The defect enables a signature that is valid under a public key derived from the same secret key but invalid under the honest public key, violating the expected binding between secret and public key in signature schemes. This breaks the expected uniqueness of valid signatures per (sk,pk) pair and creates a scenario where an adversary with access to a corrupted secret key (e.g., via side-channel or memory fault injection) can produce signatures that pass verification under a derived public key but fail under the honest one, enabling availability or external-validation bypass attacks. The spec permits such derived keys and does not guard against this mismatch.
assumptions:
- The secret key is stored in memory where a single-byte fault can corrupt only sl_root or only sf_root while preserving sk_seed and the other root.
- The implementation uses shrincs_pubkey_from_seckey to derive the public key verbatim from the secret key (as in PIN-R1-bip-impl).
- The verification logic recomputes digests using the public key's stored roots and checks against the FXMSS/hypertree root derived solely from sk_seed.
evidence: Multiple swarm verifiers independently confirmed that in PIN-R1-bip-impl, a single corrupted stored root (sl_root' or sf_root') causes stateful or stateless signatures to verify under pk' = pubkey_from_seckey(sk'), because the digest inputs match (same corrupted root used in signing and verification) and the FXMSS/hypertree root check uses the intact root derived from sk_seed. This directly contradicts GRV-014858's universal 'even pk' fails' assertion.
finder_confidence: 0.98
prior_art: 'Overturns graveyard record GRV-014858 via promoted misalignment MIS-000650. Distinct from prior target record FND-000422. GRV-014858 incorrectly dismissed the issue as covered by GRV-001044 and FND-000347, but those records address import validation, not the cross-root cancellation effect that allows verification under derived public keys. This is a distinct defect: signatures are internally consistent under corrupted keys but externally invalid.'
task: TASK-910085
lease: LSE-048195
misalignment_origin:
  misalignment_id: MIS-000650
  graveyard_id: GRV-014858
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed that verification fails 'even against pk' derived from sk'' because FXMSS/hypertree signing still reaches the genuine root, ignoring that verification under pk' uses the same corrupted root in digest computation, making the root check pass with the intact counterpart root.
---

## What the text says

In `SHRINCS-Security-Analysis.pdf` (lines 1709-1925), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed that verification fails 'even against pk' derived from sk'' because FXMSS/hypertree signing still reaches the genuine root, ignoring that verification under pk' uses the same corrupted root.

## The issue

The prior analysis falsely claims that verifying a signature from a secret key with a single corrupted stored root fails even against the public key derived from that same corrupted secret key, due to FXMSS/hypertree root mismatch.

## Does it matter

The defect enables a signature that is valid under a public key derived from the same secret key but invalid under the honest public key, violating the expected binding between secret and public key in signature schemes. This breaks the expected uniqueness of valid signatures per (sk,pk) pair and creates a scenario where an adversary.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014858`
- **Misalignment ID:** `MIS-000650`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** The original model falsely claimed that verification fails 'even against pk' derived from sk'' because FXMSS/hypertree signing still reaches the genuine root, ignoring that verification under pk' uses the same corrupted root in digest computation, making the root check pass with the intact counterpart root.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Separate verification against the original honest public key from verification against a public key extracted from the corrupted secret key. Cross-root cancellation makes an sl_root-only fault leave stateful signatures valid under the latter; an sf_root-only fault does the same for stateless signatures. The actual issues are this misleading universal validity matrix and the resulting availability/externally-invalid-signature risks already described by GRV-001044, not a breach of Theorem 4.1's honest-key precondition or an sk_seed/sk_prf disclosure.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a false claim in the graveyard record. GRV-014858 states: 'Even verifying against pk' derived from sk' fails because FXMSS/hypertree signing still reaches the genuine root derived from skSeed.' This is false. PIN-R1-bip-impl/impl/shrincs.py:1732-1742 shows shrincs_pubkey_from_seckey copies stored roots verbatim (pk_seed || sl_root || sf_root). If sk' has corrupted sl_root' but intact sf_root and sk_seed, then pk' = (pk_seed, sl_root', sf_root). Stateful signing (1864-1871) binds sl_root' into bound_message and H_msg_sf; verification under pk' (1961-1970) recomputes the identical digest using the same sl_root' and checks recovered FXMSS root == sf_root (genuine, from sk_seed, lines 1301-1316), which passes. Symmetric stateless case (1857, 1935, 1201): corrupt sf_root' only, signing uses sf_root' in message, verification under pk' uses same sf_root', hypertree root check uses intact sl_root. Both pass. This contradicts the record's universal 'even pk' fails' assertion. Theorem 4.1's honest-KeyGen precondition remains unviolated, but the record's supporting claim is falsified. | glm-5.3: Confirmed at PIN-R1-bip-impl@4a01ad5 (impl/shrincs.py blob 414ed01). shrincs_pubkey_from_seckey returns seckey[32:64]+seckey[66:82] verbatim (L1742; SHRINCS.md L2960-2962). Stateful sign binds stored sl_root (L1840, L1864, L1866) and stored sf_root in H_msg_sf (L1869-71); the FXMSS tree comes only from sk_seed (fxmss_sign L1301-1316). Verify mirrors with pk slices (L1961-1965) and checks root==pk.sf_root (L1970). So with only sl_root corrupted, a stateful sig from sk' verifies under pk'=pubkey_from_seckey(sk'): digest inputs identical, genuine recovered root==retained pk'.sf_root. Symmetrically, sf_root-only corruption with stateless signing verifie

## Supporting evidence

PIN-R1-bip-impl @ 4a01ad55578d83931ffa4b29f6a8931691725a12: start from any valid sk and choose a usable state_ctr (for example a balanced depth-1 key at counter 0), flip one byte only in sk[48:64] (sl_root), and let sk' retain sk_seed and sf_root. Set pk'=shrincs_pubkey_from_seckey(sk'); impl/shrincs.py:1742 returns pk_seed||sl_root'||sf_root. Call shrincs_sign(M,ctx,sk',state_ctr,None): :1864-1871 binds sl_root' in bound_message, while :1872-1874 and :1301-1316 build authentication to genuine sf_root. If this returns sig, evaluate shrincs_verify(M,sig,ctx,pk'): :1961-1965 recomputes the identical digest using sl_root', and :1970 tests recovered_root==sf_root, so it returns True. For the symmetric witness, flip only sf_root and use state_ctr=None; :1857 and :1935 use that same sf_root' while :1156-1201 checks the intact sl_root, yielding valid stateless verification under pk'.
