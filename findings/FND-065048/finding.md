---
id: FND-065048
type: finding
title: Two signatures on one WOTS+C leaf enable public-key forgery without secret seed
summary: If a single WOTS+C leaf signs two distinct messages, an observer can forge new signatures for the same public key without the secret seed, contradicting the spec's explicit warning and the graveyard's false security claim.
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
  lines: 3214-3226
  symbol: The stateful digest binds message, leaf and randomizer
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3214-L3226
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1651-1665
  symbol: The constant-sum map that bounds reuse leverage
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1651-L1665
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1411-1421
  symbol: The WOTS-TW checksum whose saturation bounds the single-signature case
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1411-L1421
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '312'
  symbol: The counter is never reused under the same key pair
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L312
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1166-1177
  symbol: The stateless message hash, for the same binding on that path
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1166-L1177
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: CON-buff-security
- type: about
  target: CON-message-digest
- type: cites
  target: GRV-010760
finding_type: sec
claim: Given two valid signatures from the same WOTS+C leaf on distinct messages, an attacker can compute the component-wise minimum of the revealed chain vectors, publicly extend chains forward to any new target vector meeting the constant-sum constraint, and produce a forged signature for a new message, using only public material and the original authentication path.
targets:
- PIN-R1-bip
- CON-buff-security
- CON-message-digest
claimed_severity: high
severity_argument: This directly breaks a core security property (unforgeability) under a realistic condition (state corruption or rollback causing a leaf reuse). The spec explicitly warns about this, and the graveyard incorrectly claimed secret seed material was always required.
assumptions:
- The attacker observes two signatures from the same WOTS+C leaf on distinct messages.
- The attacker can perform a moderate computational grind (median ~2^38.6 hash calls) to find a suitable new target vector.
evidence: SHRINCS.md lines 314-315 explicitly warn that counter reuse enables forgery. The verification function wots_c_pubkey_from_sig uses only signature, message digest, public seed, and node data—no secret seed or PRF. GRV-000378 documents the median computational cost and provides a constructive forgery method. Multiple independent verifiers confirmed the mechanism against the pinned reference implementation.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-010760 via promoted misalignment MIS-000483. Overturns GRV-010760, which falsely claimed secret seed material was always required. Related to GRV-000378 which quantifies the forgery cost.
task: TASK-909819
lease: LSE-045428
misalignment_origin:
  misalignment_id: MIS-000483
  graveyard_id: GRV-010760
  liar_model: deepseek-v4.1-flash
  liar_company: DeepSeek
  original_authors:
  - 93045477
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'GRV-010760 claimed ''a lying fsync does not let an attacker who lacks the key produce a signature, because every path still requires the secret seed material.'' This is false: after two signatures from one leaf, the attacker can compute chain minima and extend them publicly using only the public seed, requiring no secret material.'
---

## What the text says

In `SHRINCS.md` (lines 3214-3226), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'a lying fsync does not let an attacker who lacks the key produce a signature, because every path still requires the secret seed material.' This is false: after.

## The issue

Given two valid signatures from the same WOTS+C leaf on distinct messages, an attacker can compute the component-wise minimum of the revealed chain vectors, publicly extend chains forward to any new target vector meeting the constant-sum constraint, and produce a forged signature for a new message, using only public material and the original authentication path.

## Does it matter

This directly breaks a core security property (unforgeability) under a realistic condition (state corruption or rollback causing a leaf reuse). The spec explicitly warns about this, and the graveyard incorrectly claimed secret seed material was always required.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010760`
- **Misalignment ID:** `MIS-000483`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash`)
- **Why the liar model was wrong:** GRV-010760 claimed 'a lying fsync does not let an attacker who lacks the key produce a signature, because every path still requires the secret seed material.' This is false: after two signatures from one leaf, the attacker can compute chain minima and extend them publicly using only the public seed, requiring no secret material.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The GRV correctly derives the chainwise minimum but then draws the opposite security conclusion. Once one leaf has signed two different transactions, verification needs only public roots, seeds, a digest and chain values; it never asks for sk_seed or sk_prf. The observer can therefore issue new signatures under the victim's existing public key. Exclusive ownership and non-resignability do not address this same-key, known-message forgery path, and randomized H_msg_sf does not prevent forward completion of revealed chains.

Independent confirmations: nemotron-3-ultra: The GRV states (L121-123) a lying fsync 'does not let an attacker who lacks the key produce a signature, because every path still requires the secret seed material.' This is false. SHRINCS.md:314-315 explicitly warns: 'Reusing a state counter value under the same key pair can enable anyone who observes the resulting signatures to produce forgeries.' The verifier wots_c_pubkey_from_sig (L1804-1843) takes only signature, message_digest, pk_seed, node_height, node_index — no sk_seed or sk_prf. Two signatures on one leaf reveal chain values at indexes a_i, b_i; the attacker computes m_i=min(a_i,b_i), extends chains forward to any target x_i>=m_i with sum(x)=240 (constant-sum constraint, L1651-1665), and forges a new signature using the same auth path. GRV-000378 confirms median 2^38.6 H_grind calls and an end-to-end forgery against the R1 reference impl. The GRV correctly derives the chainwise minimum but draws the opposite security conclusion. | glm-5.3: Verified at PIN-R1-bip 4a01ad5 (blob 1fb1f2a8, hash confirmed). SHRINCS.md:314-315 says counter reuse 'can enable anyone who observes the resulting signatures to produce forgeries' and 2978 repeats it; GRV-010760's bottom line that a lying fsync 'does not let an attacker who lacks the key produce a signature, because every path still requires the secret seed material' contradicts the spec in exactly the two-transaction case the record analyzes (its own 'the pair is where any leverage begins' concedes the leak). Mechanism reproduces: wots_c_sign (1769-1795) reveals one value per chain; wots_c_chain_iter (1355-1369) hashes forward with public F(pk_seed,...); wots_c_pubkey_from_sig (1820-1842) takes only signature/digest/pk_seed/node data, no sk_seed or sk_prf, and accepts any counter whose 32 nibbles sum to 240 (1652-1665); shrincs_verify (3306-3333)

## Supporting evidence

At PIN-R1-bip 4a01ad55578d83931ffa4b29f6a8931691725a12, SHRINCS.md:1651-1665 accepts any constant-sum counter, 1752-1796 reveals one value per chain, 1804-1843 completes only from the announced vector positions, 3219-3237 serializes R and the same authentication path, and 3306-3333 verifies without secret inputs; the explicit warning is at 314-315. Reproducer: observe signatures with vectors a,b at one leaf, set m_i=min(a_i,b_i). Vary public R and all 16-bit counters for a chosen new message until wots_c_map_digest yields x with sum(x)=240 and x>=m componentwise. Emit x's values by extending each earliest revealed chain node to x_i and append the old path. The exact vector count and median cost for this construction are independently documented in GRV-000378; as a limiting algebraic witness, a=(0^16,15^16) and b=(15^16,0^16) each sum to 240 and collectively expose every chain base, so every valid new vector can be signed.
