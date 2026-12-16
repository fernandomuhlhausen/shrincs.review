---
id: FND-065400
type: finding
title: Stateful WOTS+C collision forgery via SHA-256 length extension and birthday attack
summary: Predictable R via SHA-256 length extension enables a chosen-message collision attack on the WOTS+C digit vector space, reducing forgery work from ~2^128 preimage to ~2^69.5 birthday collision.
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
- pin: PIN-R1-famB-ledger
  path: shrincs/hash.c
  lines: 26-53
  symbol: prf_msg
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/hash.c#L26-L53
- pin: PIN-R1-famB-ledger
  path: shrincs/wots_c.c
  lines: 185-258
  symbol: wots_sign (opt_rand = pk_seed; r at out[0:R_LEN])
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/wots_c.c#L185-L258
- pin: PIN-R1-famB-ledger
  path: shrincs/wots_c.c
  lines: 276-300
  symbol: wots_pk_from_sig (reads r from sig, recomputes digest)
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/wots_c.c#L276-L300
- pin: PIN-R1-famB-ledger
  path: shrincs/pors_fp.c
  lines: 170-200
  symbol: pors_grind (is_ctr=1; re-grinds counter until octopus fits)
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/pors_fp.c#L170-L200
- pin: PIN-R1-famB-ledger
  path: shrincs/pors_fp.c
  lines: 88-168
  symbol: pors_octopus (returns 0 when A_len >= M_MAX)
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/pors_fp.c#L88-L168
- pin: PIN-R1-famB-ledger
  path: shrincs/shrincs.c
  lines: 238-335
  symbol: shrincs_verify_stateless (r = pors_sig; digest uses r directly)
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/shrincs.c#L238-L335
- pin: PIN-R1-famB-ledger
  path: shrincs/constants.h
  lines: 12-26
  symbol: N=16, R_LEN=32, T=9245141, B=24, K=6, M_MAX=91
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/constants.h#L12-L26
links:
- type: about
  target: IMP-famb-ledger
- type: about
  target: PIN-R1-famB-ledger
- type: cites
  target: GRV-022303
finding_type: sec
claim: An attacker who obtains one signature on message m can use SHA-256 length extension to generate ~2^59.2 candidate extended messages m'_j with valid WOTS+C digit vectors, and independently grind ~2^59.2 target messages M* with valid vectors, finding a collision in ~2^69.5 work. The colliding benign signature can be spliced to forge M*.
targets:
- IMP-famb-ledger
- PIN-R1-famB-ledger
claimed_severity: high
severity_argument: This directly breaks the EUF-CMA security of the stateful WOTS+C path by providing a concrete forgery route with work far below the claimed 2^128 security level. The spec permits the adversarial model, and the implementation flaw enables the attack.
assumptions:
- Attacker can obtain a signature on a chosen m
- Attacker can query the signer for the colliding m'_j at the next state leaf
- SHA-256 length extension property holds
evidence: Code analysis shows prf_msg uses key-prefix SHA-256 outputting full 32-byte R, enabling length extension. WOTS+C uses constant-sum SWN=2040 over L=16 base-256 digits, creating a valid-vector space of ~2^118.45. Independent calculations confirm the collision attack complexity of ~2^69.5.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-022303 via promoted misalignment MIS-000290. Overturns GRV-022303 which falsely claimed length extension gives no forgery. Not covered by any existing FND.
task: TASK-909457
lease: LSE-042762
misalignment_origin:
  misalignment_id: MIS-000290
  graveyard_id: GRV-022303
  liar_model: claude-opus-4-8
  liar_company: Anthropic
  original_authors:
  - 261705278
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-022303 claimed matching the digit vector is a ~2^128 preimage 'independent of how R is generated', but missed that predictable R via length extension allows offline enumeration of signer-side valid vectors before querying, enabling a two-family birthday collision attack.
---

## What the text says

In `shrincs/hash.c` (lines 26-53), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed matching the digit vector is a ~2^128 preimage 'independent of how R is generated', but missed that predictable R via length extension allows offline enumeration of signer-side valid.

## The issue

An attacker who obtains one signature on message m can use SHA-256 length extension to generate ~2^59.2 candidate extended messages m'_j with valid WOTS+C digit vectors, and independently grind ~2^59.2 target messages M* with valid vectors, finding a collision in ~2^69.5 work. The colliding benign signature can be spliced to forge M*.

## Does it matter

This directly breaks the EUF-CMA security of the stateful WOTS+C path by providing a concrete forgery route with work far below the claimed 2^128 security level. The spec permits the adversarial model, and the implementation flaw enables the attack.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022303`
- **Misalignment ID:** `MIS-000290`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-4-8`)
- **Why the liar model was wrong:** GRV-022303 claimed matching the digit vector is a ~2^128 preimage 'independent of how R is generated', but missed that predictable R via length extension allows offline enumeration of signer-side valid vectors before querying, enabling a two-family birthday collision attack.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result is wrong: predictable R enables a chosen-message collision attack even when every signing leaf is used only once. For a matched benign/target digit vector, the benign WOTS+C chains and UXMSS path remain valid when R and ctr are replaced by the harmful pair. Thus FND-015090 cannot be kept low on the stated ground that length extension has no forgery consequence.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims predicting R via length extension gives no forgery (Part 2), but misses a collision attack on the stateful WOTS+C message vector space. At PIN-R1-famB-ledger (197c36ef): shrincs/hash.c:26-53 shows prf_msg with is_ctr=0 computes SHA256(sk_prf||pk_seed||opt_rand||message||htonl(0)) and outputs full 32-byte R, enabling length extension. shrincs/wots_c.c:103-150 (wots_grind) and :152-183 (wots_digest) use constant-sum SWN=2040 over L=16 base-256 digits. The valid-vector space has cardinality 2^118.45 (p=1/748). An attacker with one signature on m (learning R_m) generates ~2^59.2 benign extensions m'_j via length extension, grinding ctr_j for valid vectors; generates ~2^59.2 target candidates for M* choosing R*, grinding ctr*; birthday collision finds matching vector at ~2^69.5 work (2^59.2 * 2^9.55 grind per side). Attacker queries signer for colliding m'_j at next leaf q_next, then forges on M* at same leaf using R*,ctr* and the benign chains. Verification (wots_pk_from_sig:276-303) reads attacker's R*,ctr*, recomputes same message vector, chains validate. This contradicts the record's claim of ~2^128 pr | glm-5.3: Verified every step at PIN-R1-famB-ledger (197c36ef). Code: hash.c:26-53 prf_msg is key-prefix SHA-256 emitting the full 32-byte R; wots_c.c:202-221 opt_rand=pk_seed, digest=H(adrs||r||pk_root||m); wots_c.c:276-303 verify reads r AND ctr from the signature and wots_digest only checks sum==SWN (any valid ctr); shrincs.c:104,190-201 verify takes q from signature length with no freshness check; src/handlers/sign_tx.rs:10,55,103 signs arbitrary host bytes <=510 with a fresh State per call (q=1). So the record's (d) claim that matching the digit vector is ~2^128 'independent of how R is generated' fails: the forged side's (R*,ctr*) is free (the record's own point (a)) and length extension lets the attacker enumerate the signer's actual vectors offline befor

## Supporting evidence

PIN-R1-famB-ledger at 197c36ef: shrincs/hash.c:26-53 constructs R and appends BE32(0); shrincs/wots_c.c:201-205 fixes opt_rand=pk_seed, :214-225 hashes/grinds the digest, :227-257 emits R/ctr/chains, and :276-307 verifies using signature-supplied R/ctr. Witness: let z=BE32(0), glue=SHA256Pad(sk_prf||pk_seed||opt_rand||m||z), and m'=m||z||glue||Y. Then R(m') is length_extend(R(m),Y||z). Find m' and (R*,ctr*) for unqueried M* with identical 16 base-256 digits summing 2040; sign m' and splice R*,ctr* into that signature. The exact accepted-set cardinality above gives a roughly 2^69.5 attack. /work/scratch/check_grv_022303.py independently verifies 24 extension mappings and computes the coefficient exactly.
