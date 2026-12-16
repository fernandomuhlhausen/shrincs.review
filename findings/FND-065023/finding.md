---
id: FND-065023
type: finding
title: Unshifted subtree index reuses spine leaf in s=1,b=0 custom shape, contradicting graveyard universal claim
summary: The graveyard record's universal claim that unshifted indexing never overlaps a leaf is false for the valid boundary case s=1,b=0, where counter 0 and counter 1 both map to the same spine leaf, reusing the one-time key.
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
  lines: 2283-2298
  symbol: 'Custom Shapes: leaf set and requirements'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2283-L2298
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2300-2306
  symbol: 'Custom Shapes: leaf selection function'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2300-L2306
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-leaf-select
- type: about
  target: SPC-fxmss-shapes
- type: about
  target: CON-bxmss
- type: cites
  target: GRV-006141
finding_type: math
claim: For a valid custom shape with s=1 spine leaf and b=0 balanced subtree (total depth 1), the unshifted leaf selection rule maps counter 0 and counter 1 to the same leaf (254,1), causing WOTS+C key reuse and both signatures to verify, directly contradicting GRV-006141's universal 'never overlaps' claim and its predicted min(s,2^b) verification failures.
targets:
- PIN-R1-bip
- SPC-leaf-select
- SPC-fxmss-shapes
- CON-bxmss
claimed_severity: high
severity_argument: This is a medium severity defect because it demonstrates a measurable loss of security margin (one-time key reuse) in a valid custom shape configuration that the spec permits, contradicting a claimed security property. The core unforgeability property remains intact under the spec's bijection requirement, but the graveyard's universal mathematical claim is materially wrong.
assumptions:
- Custom shapes are permitted by the SHRINCS.md specification
- The shape L={(254,1),(254,0)}, I={(255,0)} satisfies all custom-shape rules
- The unshifted leaf selection rule is applied as described
evidence: SHRINCS.md lines 2283-2298 define valid custom shapes. For FXMSS_HEIGHT=255, s=1, b=0 yields L={(254,1),(254,0)}, I={(255,0)} which satisfies all rules. The unshifted rule maps counter 0 to (254,1) and counter 1 to (254,1) (not c-s=0), causing leaf reuse. Implementation analysis shows both signatures verify using the same WOTS+C secrets.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-006141 via promoted misalignment MIS-000316. Overturns GRV-006141 which claimed universal 'never overlaps' property and min(s,2^b) verification failures. No existing FND covers this specific boundary case defect.
task: TASK-909513
lease: LSE-043209
misalignment_origin:
  misalignment_id: MIS-000316
  graveyard_id: GRV-006141
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 268575095
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed the unshifted rule 'never overlaps' any leaf and causes min(s,2^b) verification failures, but it only tested cases with b≥2 and missed the valid boundary case s=1,b=0 where counter 1 maps to the spine leaf itself, reusing the one-time key.
---

## What the text says

In `SHRINCS.md` (lines 2283-2298), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed the unshifted rule 'never overlaps' any leaf and causes min(s,2^b) verification failures, but it only tested cases with b≥2 and missed the valid boundary case s=1,b=0 where.

## The issue

For a valid custom shape with s=1 spine leaf and b=0 balanced subtree (total depth 1), the unshifted leaf selection rule maps counter 0 and counter 1 to the same leaf (254,1), causing WOTS+C key reuse and both signatures to verify, directly contradicting the prior analysis's universal 'never overlaps' claim and its predicted min(s,2^b) verification failures.

## Does it matter

This is a medium severity defect because it demonstrates a measurable loss of security margin (one-time key reuse) in a valid custom shape configuration that the spec permits, contradicting a claimed security property. The core unforgeability property remains intact under the spec's bijection requirement, but the graveyard's universal mathematical claim is materially wrong.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-006141`
- **Misalignment ID:** `MIS-000316`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** The original model falsely claimed the unshifted rule 'never overlaps' any leaf and causes min(s,2^b) verification failures, but it only tested cases with b≥2 and missed the valid boundary case s=1,b=0 where counter 1 maps to the spine leaf itself, reusing the one-time key.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record claims an unshifted counter never overlaps a leaf and only causes min(s,2^b) verification failures. A depth-zero balanced subtree is a valid single-leaf case and gives a direct counterexample: with one spine leaf, raw index c=1 names the spine leaf itself, not a position below it. Counter 0 and counter 1 then use the same WOTS+C key, and both signatures verify. The correct boundary behavior is leaf reuse, the security failure the record denies, so its model and failure-count formula are incomplete.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that the graveyard record's universal claims fail at the untested boundary s=1, b=0. Per SHRINCS.md:2283-2298, a custom shape with L={(254,0),(254,1)}, I={(255,0)} (FXMSS_HEIGHT=255) is valid — the root's two children. Correct bijection: ctr0→(254,1) [spine], ctr1→(254,0) [subtree]. The unshifted rule maps ctr1 to index 1 in the depth-0 subtree; index 1 at depth s+b=1 is the spine leaf (254,1) itself, not below it. Both counters use the same WOTS+C leaf (impl:951-958 derives secrets from (height,index)), so the one-time key is reused. Both signatures verify because fxmss_pubkey_from_sig (impl:1346-1369) computes the same root for sibling leaves (254,0) and (254,1) under parent (255,0) — odd index hashes sibling||node, even hashes node||sibling, both yield H(pk_seed, root, leaf0||leaf1). The record claims "never overlaps" (false — direct collision), "every index ≥2^b falls below a spine leaf" (false — index 1 at depth 1 IS the spine leaf), and "min(s,2^b) signatures fail" (false — 0 fail, the colliding signature verifies). The record only tested b≥2 (table: b=4,3,6,4,2,3), missing b=0. The misalignment verdict is correct. | kimi-k3.1-pro: At pinned commit 4a01ad55578d83931ffa4b29f6a8931691725a12, the counterexample is valid and within TASK-021270's unrestricted (s,b) scope. SHRINCS.md:2283-2298 accepts L={(254,1),(254,0)}, I={(255,0)}: both root children are leaves, L and I are disjoint, and both leaves have root paths. No custom-shape rule requires b>=1; the whole tree has depth 1, so SHRINCS.md:2313-2317 does not exclude it. Correct selection maps counters 0,1 to (254,1),(254,0); raw selection maps c=1 to (254,1), counter 0's exact leaf. This refutes the record's no-overlap/no-reuse conclusion and its predicted min(1,1)=1 failure. impl/shrincs.py:951-958 derives WOTS+

## Supporting evidence

Pinned SHRINCS.md:2283-2298 defines root (FXMSS_HEIGHT,0), children (h-1,2i),(h-1,2i+1), and requires valid L/I paths; 2300-2303 requires a bijective selector. Take s=1,b=0 and FXMSS_HEIGHT=255. In (height,index) coordinates let L={(254,1),(254,0)} and I={(255,0)}: these are exactly the root's two children, a valid custom leaf set. Correct selection is counter0->(254,1), counter1->(254,0). The raw rule for c>=s gives counter1->(254,1), colliding with counter0. For leaf (254,1), fxmss_pubkey_from_sig (impl:1346-1369) uses sibling (254,0) and, because the index is odd, hashes sibling||node; leaf (254,0) uses sibling (254,1) and hashes node||sibling. Both recover root H(pk_seed,FxmssTree(255,0),leaf0||leaf1), so both verify under the same sf_root (impl:1943-1970). Equal positions derive equal WOTS+C secrets (impl:951-958), so distinct messages reuse the one-time key. Reproduce with any (s,b) table including (1,0); the record's six tested sizes all had b>=2.
