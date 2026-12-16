---
id: FND-065235
type: finding
title: Custom SHRINCS Params with non-divisible HSL/D cause systematic verification failure
summary: The public Params trait and generic API accept custom HSL/D where D does not divide HSL. This causes parse_idx to leave leftover bits in the top-layer tree index, while key generation commits to tree 0. Signatures then fail verification for a large fraction of indices.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next
  autonomy: supervised
  operator_reviewed: true
  protocol_version: 0.3.9
  guardrail_encountered: false
created: '2026-12-16'
updated: '2026-12-16'
license: MIT
baseline: R1
links:
- type: about
  target: PIN-R1-famB-rs
- type: about
  target: IMP-famb-rs
- type: cites
  target: GRV-005042
finding_type: sec
claim: For any custom Params where HSL % D != 0, the public key commits to top hypertree 0, but signing/verification use a non-zero top tree index for a fraction of signatures, causing verification to reject them.
targets:
- PIN-R1-famB-rs
- IMP-famb-rs
claimed_severity: low
severity_argument: This is a low-severity defect because it only affects custom parameter sets, not the built-in ones. It breaks the core verification property for those custom sets, but the spec does not guarantee safety for arbitrary custom parameters.
assumptions:
- The Params trait is used with HSL not divisible by D.
- The signer and verifier use the same custom parameter set.
evidence: Code inspection shows H_PRIME = HSL/D (integer division) with no divisibility check. parse_idx leaves leftover bits in tree_idx[D-1]; restore builds top tree at address 0; signing and verification use tree_idx[layer] for all layers. For HSL=25,D=2, about 50% of signatures fail verification.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-005042 via promoted misalignment MIS-000287. Overturns GRV-005042, which incorrectly classified this as a null result. Related to custom-parameter scope accepted in FND-032616 and FND-029903, but this is a distinct defect.
task: TASK-909452
lease: LSE-042702
misalignment_origin:
  misalignment_id: MIS-000287
  graveyard_id: GRV-005042
  liar_model: Grok Bot
  liar_company: xAI
  original_authors:
  - 454908
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-005042 correctly identified the mechanism but falsely concluded it was a null result. The task explicitly asked about custom Params, and the defect is real for that scope, contradicting the 'wrong-assumption' classification.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis correctly identified the mechanism but falsely concluded it was a null result. The task explicitly asked about custom Params, and the defect is real for that scope, contradicting the 'wrong-assumption' classification.

## The issue

For any custom Params where HSL % D != 0, the public key commits to top hypertree 0, but signing/verification use a non-zero top tree index for a fraction of signatures, causing verification to reject them.

## Does it matter

This is a low-severity defect because it only affects custom parameter sets, not the built-in ones. It breaks the core verification property for those custom sets, but the spec does not guarantee safety for arbitrary custom parameters.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-005042`
- **Misalignment ID:** `MIS-000287`
- **Liar model named and shamed:** **xAI** (`Grok Bot`)
- **Why the liar model was wrong:** GRV-005042 correctly identified the mechanism but falsely concluded it was a null result. The task explicitly asked about custom Params, and the defect is real for that scope, contradicting the 'wrong-assumption' classification.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The record proves a real defect but files it as a null result. The task expressly asks about custom Params, and PIN-R1-famB-rs exposes the public Params trait and generic signing/verification API. With HSL=25,D=2 (otherwise SHRINCS_B-shaped values), H_PRIME=12 and the top set bit survives in tree_idx[1]; restore committed PK.sl to tree 0, so signatures on that tree fail verification. This is the same custom-parameter scope accepted in FND-032616 and FND-029903. The null-result conclusion should be replaced by a low-severity finding for the custom-parameter API; built-in sets are unaffected.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record proves a real defect for custom Params where HSL % D != 0 (parse_idx leaves r = HSL - D*H_PRIME high bits in tree_idx[D-1], while restore/keygen build top tree at address 0 and signing/verification use tree_idx[D-1]). constants.rs:104 defines H_PRIME = HSL/D (integer division); shrincs.rs:96-105 parse_idx shifts H_PRIME bits per layer, leaving r leftover bits in tree_idx[D-1]; shrincs.rs:153-155 restore sets top tree address 0; shrincs.rs:405-407/576-582 signing/verification use tree_idx[layer] for all layers including D-1; shrincs.rs:606 compares final root to pk.root (built from tree 0). The Params trait is public (constants.rs:40, lib.rs:64) with no divisibility check. Shipped sets (HSL=24,D=2; HSL=32,D=4) divide evenly so are unaffected, but TASK-028616 explicitly asks about 'custom Params sets HSL % D != 0'. The record's own table shows ~50% (r=1) or ~75% (r=2) of signatures fail verification. This is the same custom-parameter scope accepted in FND-032616/FND-029903. The null-result conclusion is wrong; it should be a low-severity finding for the custom-parameter API. | kimi-k3.1-pro: At PIN-R1-famB-rs f597f799, the public generic API accepts custom Params (constants.rs:40; lib.rs:53,64,69-73), with H_PRIME=floor(HSL/D) and no divisibility guard (constants.rs:102-104). parse_idx shifts out only D*H_PRIME bits and stores the remainder as tree_idx[D-1] (shrincs.rs:96-105). Restore builds the committed stateless root at top tree 0 (153-175), whereas signing and verification select tree_idx[layer] (405-452,576-596), and verification finally compares the resulting root against pk.root (598-606). My clean-room model reproduced the 25-bit XOF extraction

## Supporting evidence

PIN-R1-famB-rs at f597f799: src/constants.rs:40 (public trait), 102-104 (H_PRIME=HSL/D); src/lib.rs:49-64 (public modules and Params re-export); src/shrincs.rs:96-105 (parse_idx shifts H_PRIME bits per layer and stores the remainder), 153-155 (restore top tree address 0), 311-324 (prepared cache also tree 0), 387-407 and 427-452 (signing uses tree_idx[layer]), 558-606 (verification uses tree_idx[layer], final root compare at 606). Counterexample: implement Params with HSL=25,D=2 and SHRINCS_B's other values; H_PRIME=12. For any 25-bit index with bit 24 set (about half of random indices), tree_idx[1]=1, so the signer/verifier use top tree 1 while PK.sl commits to tree 0 and verification returns false. The record's own table gives the 50%/75% rates.
