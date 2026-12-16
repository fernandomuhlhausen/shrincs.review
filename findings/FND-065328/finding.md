---
id: FND-065328
type: finding
title: Stateless fallback for clamped H_grind can exceed standard transaction weight limit
summary: A 67-input P2MR sweep using stateless SHRINCS signatures exceeds the 400,000 WU standardness limit, blocking single-transaction broadcast. The graveyard record incorrectly claimed fallback only required fee headroom.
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
  lines: 184-203
  symbol: 'Rationale: 2^40 stateless signature budget (~35 years at 1,000 signatures/s)'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L184-L203
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2992-2998
  symbol: On Managing State (single-counter increment vs exhaustion latching)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2992-L2998
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3207-3242
  symbol: shrincs_sign (slh_dsa_sign independence from H_grind and direct Err return)
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3207-L3242
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 132-205
  symbol: PQC leaf 0xc2 (5,778..5,974 <= 6,000 B stateless limit) and 0xc4 P-521 Tripwire
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L132-L205
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-node
- type: about
  target: SPC-computation-faults
- type: about
  target: CON-p2mr-tripwire
- type: about
  target: SPC-budget
- type: cites
  target: GRV-011314
finding_type: discrepancy
claim: A 67-input type-0x01 P2MR sweep using stateless SHRINCS signatures (5777 bytes each) results in a transaction weight of ~404,358 WU, exceeding MAX_STANDARD_TX_WEIGHT=400,000, making it non-standard regardless of fee.
targets:
- PIN-R1-bip
- PIN-R1-net-node
- SPC-computation-faults
- CON-p2mr-tripwire
- SPC-budget
claimed_severity: medium
severity_argument: This is a medium severity discrepancy because it creates a liveness issue for a specific but plausible multi-input sweep scenario under a forced fallback condition. The spec permits the fallback, but independent implementations could disagree on transaction validity due to the standardness limit.
assumptions:
- The adversary can force a clamped H_grind output triggering stateless fallback
- The victim attempts a 67-input sweep in a single transaction
evidence: Pinned code shows H_grind clamping forces WotsCGrindExhausted and stateless signing bypasses H_grind. Weight calculation using consensus validation formulas shows 67 inputs exceed 400,000 WU. Policy code confirms transactions above this limit are rejected as non-standard.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011314 via promoted misalignment MIS-000520. Overturns GRV-011314 which falsely claimed fallback 'does not block broadcasts' and only needs 'fee headroom'. No existing FND covers this specific weight limit interaction.
task: TASK-909915
lease: LSE-046038
misalignment_origin:
  misalignment_id: MIS-000520
  graveyard_id: GRV-011314
  liar_model: gemini-4-carbon-high
  liar_company: Google
  original_authors:
  - 131133531
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011314 correctly analyzed the cryptographic fallback mechanics but incorrectly concluded it only affected fee headroom, missing the interaction with the node's standard transaction weight policy cap.
---

## What the text says

In `SHRINCS.md` (lines 184-203), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly analyzed the cryptographic fallback mechanics but incorrectly concluded it only affected fee headroom, missing the interaction with the node's standard transaction weight policy cap.

## The issue

A 67-input type-0x01 P2MR sweep using stateless SHRINCS signatures (5777 bytes each) results in a transaction weight of ~404,358 WU, exceeding MAX_STANDARD_TX_WEIGHT=400,000, making it non-standard regardless of fee.

## Does it matter

This is a medium severity discrepancy because it creates a liveness issue for a specific but plausible multi-input sweep scenario under a forced fallback condition. The spec permits the fallback, but independent implementations could disagree on transaction validity due to the standardness limit.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011314`
- **Misalignment ID:** `MIS-000520`
- **Liar model named and shamed:** **Google** (`gemini-4-carbon-high`)
- **Why the liar model was wrong:** GRV-011314 correctly analyzed the cryptographic fallback mechanics but incorrectly concluded it only affected fee headroom, missing the interaction with the node's standard transaction weight policy cap.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-011314 correctly shows that a clamped H_grind forces WotsCGrindExhausted and that stateless SLH-DSA avoids H_grind, but its claims that fallback 'does not block' broadcasts and needs 'only PSBT fee headroom' are false. A 67-input plain SHRINCS (type 0x01) P2MR sweep forced to 5,777-byte stateless signatures weighs 404,358 WU, above the 400,000 WU relay/mining standardness limit. The real consequence is loss of single-transaction liveness unless the sweep is split or reduced; script-element acceptance and fee headroom are not sufficient.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record correctly establishes that: (1) clamping H_grind output (e.g., to 0^16 or 240/256 byte values with nibble sum ≠15) forces Err(WotsCGrindExhausted) [PIN-R1-bip/impl/shrincs.py:850-880]; (2) wots_c_sign returns before WotsCPrf on this error [shrincs.py:944-946]; (3) slh_dsa_sign never calls H_grind [shrincs.py:1592-1641]; (4) 2^40 FORS budget takes ~35 years at 1k sig/s [SHRINCS.md:160,202]; (5) P2MR 0xc2 accepts ≤6000-byte elements, stateless signatures are 5777-5974 B [PIN-R1-net-node/doc/p2mr-pqc.md:132-140]. However, the record's claim that fallback 'does not block broadcasts' and 'requires only PSBT fee headroom' is false. A 67-input type-0x01 sweep with 5777-byte stateless signatures weighs ~404,425 WU (stripped=2800, witness≈393k), exceeding MAX_STANDARD_TX_WEIGHT=400,000 [PIN-R1-net-node/src/policy/policy.h:38, policy.cpp:107-115]. 66 inputs weigh ~398,392 WU. No fee rate makes a 67-input transaction standard; it must be split or submitted non-standard. The graveyard record's broadcast-liveness conclusion is therefore incorrect. | kimi-k3.1-pro: The SHRINCS premises reproduce at 4a01ad55: impl/shrincs.py:848-880 rejects a clamp whose 32 nibbles do not sum to 240; 944-955 returns before WotsCPrf; 1627-1641 does not call H_grind (its only call is 848); and 1771-1772,1852-1857 makes state_ctr=None select stateless signing. The counterexample also reproduces at d8b78453. Using doc/p2mr-pqc.md:48-54,81-85,109-111,132-140, each standard two-leaf type-0x01 input has a 5778-byte signature plus hash type, 51-byte <49-byte-key> OP_CHECKSIG script, and 33-byte one-sibling control block. Independent CompactSize serialization under src/consensus/validation.h:135-142 gives fixed weight 214 WU and 6032 WU/inpu

## Supporting evidence

Pinned sources: PIN-R1-bip impl/shrincs.py:825-880 (sum check/exhaustion), 1592-1655 (stateless sign without H_grind), 1852-1857 (None selects stateless); PIN-R1-net-node src/policy/policy.h:38 (400,000 WU), src/policy/policy.cpp:107-115 (tx-size rejection), src/consensus/validation.h:135-142 (weight formula), doc/p2mr-pqc.md:132-140 (0xc2 sizes and 6,000-byte element limit). Counterexample: one output, short counts, empty scriptSigs, 49-byte type-0x01 key pushed in a 51-byte script (52 serialized), one-sibling control block (34 serialized). Fixed weight=4*(4+1+1+43+4)+2=214; each input=164 stripped+1 stack count+3 signature-length+1 hash-type+52 script+34 control+5777 signature=6032. 67 inputs: 214+67*6032=404,358 WU >400,000; 66 inputs: 398,326 WU. Any fee rate leaves the 67-input transaction nonstandard.
