---
id: FND-065268
type: finding
title: TRUC child counter bound miscalculated for multi-signature P2MR inputs
summary: The graveyard record's unconditional bound of 'at most four counters' per TRUC parent rebuild is false. It assumes single-signature inputs, but the spec supports multi_mr(k,KEY_1,...,KEY_n) leaves, allowing a valid child to require more than four stateful signatures.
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
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 36-48
  symbol: Store-then-Sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L36-L48
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 177-186
  symbol: Fresh Addresses, the RBF edge case
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L177-L186
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 8-21
  symbol: 'Problems: the counter and the cost of reuse'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L8-L21
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 349-377
  symbol: 'Rationale: does FXMSS have a big enough signature budget?'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L349-L377
- pin: PIN-R1-net-node
  path: doc/p2mr-pqc.md
  blob: 3b020bd70810c933a4b8315e2915e1bd0ffa10ea
  lines: 33-48
  symbol: the P2MR output and the witness that spends it
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/doc/p2mr-pqc.md#L33-L48
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-node
- type: about
  target: CON-bitcoin-state-reuse
- type: about
  target: SPC-budget
- type: about
  target: SPC-docs-state-md
- type: cites
  target: GRV-013660
finding_type: math
claim: The claim 'one rebuild of a TRUC parent costs at most four counters on the child side' (GRV-013660) is falsified by a valid P2MR child transaction using a multi_mr(5,K1,...,K5) leaf, which can require five distinct stateful SHRINCS signatures and still fit within the TRUC_CHILD_MAX_VSIZE=1000 vB limit.
targets:
- PIN-R1-bip
- PIN-R1-net-node
- CON-bitcoin-state-reuse
- SPC-budget
- SPC-docs-state-md
claimed_severity: high
severity_argument: 'This is a medium severity defect per policy/severity.yaml: it is a measurable loss of security margin (the claimed bound on stateful counter consumption is wrong) but the core unforgeability property remains intact.'
assumptions:
- The pinned descriptor format multi_mr is a valid and supported script template.
- A 5-of-5 multi_mr leaf with five distinct SHRINCS keys is a plausible, spec-compliant construction.
- The weight calculation for such a child transaction is correct and fits within TRUC policy limits.
evidence: Evidence from PIN-R1-net-miniscript shows multi_mr(k,KEY_1,...,KEY_n) is supported with n up to 999. A clean-room weight calculation for a 5-of-5 multi_mr child with five stateful signatures yields 859 vB, under the 1000 vB TRUC child limit, consuming five counters on parent rebuild.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-013660 via promoted misalignment MIS-000606. Overturns GRV-013660. No existing FND-* covers this specific miscalculation of the TRUC cascade bound for multi-signature inputs.
task: TASK-910033
lease: LSE-047389
misalignment_origin:
  misalignment_id: MIS-000606
  graveyard_id: GRV-013660
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 1171516
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (GRV-013660) falsely claimed an unconditional bound of 'at most four counters' per TRUC parent rebuild, derived from a weight model assuming only single-signature P2MR inputs. It ignored the supported multi_mr descriptor leaf, which allows a single input to require multiple stateful signatures.
---

## What the text says

In `docs/state.md` (lines 36-48), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (the prior analysis) falsely claimed an unconditional bound of 'at most four counters' per TRUC parent rebuild, derived from a weight model assuming only single-signature P2MR inputs. It ignored.

## The issue

The claim 'one rebuild of a TRUC parent costs at most four counters on the child side' (the prior analysis) is falsified by a valid P2MR child transaction using a multi_mr(5,K1,...,K5) leaf, which can require five distinct stateful SHRINCS signatures and still fit within the TRUC_CHILD_MAX_VSIZE=1000 vB limit.

## Does it matter

This is a medium severity defect per policy/severity.yaml: it is a measurable loss of security margin (the claimed bound on stateful counter consumption is wrong) but the core unforgeability property remains intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013660`
- **Misalignment ID:** `MIS-000606`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model (GRV-013660) falsely claimed an unconditional bound of 'at most four counters' per TRUC parent rebuild, derived from a weight model assuming only single-signature P2MR inputs. It ignored the supported multi_mr descriptor leaf, which allows a single input to require multiple stateful signatures.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Do not use the 1,000-vB child limit as a four-counter bound. It limits transaction weight, while each input can require multiple stateful signatures. State the four-input result only for one signature per input, or derive a bound over multi_mr satisfaction. The witness/txid reasoning and no-cascade result for an unchanged parent need not change.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. The graveyard record claims a TRUC parent rebuild cascades 'at most four' child counters, based on a weight model of single-signature inputs (4 × 200.75 vB = 803 vB). However, PIN-R1-net-miniscript src/descriptor/mr.rs:37-42,523-546 explicitly supports multi_mr(k,KEY_1,...,KEY_n) with n up to 999. A 5-of-5 multi_mr with five distinct type-0x01 SHRINCS keys, each with a minimum 548-byte stateful signature plus mandatory hash-type byte (549 B), yields 552-byte witness items. The script is 5×(1+49+1)+2 = 257 B (mr.rs:560-575,600-613). With a 33-B control block and 94-B base transaction, clean-room calculation gives 3433 WU = 859 vB, well under TRUC_CHILD_MAX_VSIZE=1000 (PIN-R1-net-node src/policy/truc_policy.h:33). When the parent's txid changes, all five signatures must be regenerated, consuming five fresh stateful counters — falsifying 'at most four'. The witness/txid reasoning (mid-vector failure in an unchanged parent does not cascade) remains sound. | glm-5.3: Confirmed. The record's figures reproduce (803/4874/6032 WU marginal inputs; 4 single-sig inputs max = 3426 WU/857 vB), but its unconditional bound - one rebuild of a TRUC parent costs at most four counters, one fresh counter per stateful child input (summary, S3, S4, reusable_parts) - is false for multi-signature inputs. multi_mr(k,K1..Kn) is a pinned leaf template (PIN-R1-net-miniscript src/descriptor/mr.rs:40-41; MrLeaf::multi 527-546; MR_MAX_KEYS=999 at mr.rs:127; script = 5*(1+49+1)+2 = 257 B, mr.rs:560-575,600-613). A 5-of-5 all-shrincs 0xc2 child: 549-B signature elements (548-B minimum stateful + mandatory hash byte, PIN-R1-net-node doc/p2mr-pqc.md:101-111), 3-B varints, 33-B control block (P2MR_CONTROL_BASE_SIZE=1, src/script/interpreter.h:261), 94-B base: 4*94+2+1+5*552+260+34 = 3433 WU = 859 vB <= TRUC_CHILD_MAX_VSIZE=1000 (src/policy/truc_policy.h:33-34, enforced src/policy/truc_policy.cpp:222-226). Sigop-adjusted vsize equals plain vsize (WitnessSi

## Supporting evidence

Witness input: version-3 child, one P2MR input satisfying multi_mr(5,K1,K2,K3,K4,K5), five distinct type-0x01 SHRINCS keys, every signature a minimum stateful 548 B plus the required hash-type byte, one 34-B witness-v2 output and a two-leaf tree (33-B control block). multi_mr is the pinned template at PIN-R1-net-miniscript src/descriptor/mr.rs:37-42, with n up to 999 at 523-546. Its script is 5*(1-byte push+49-byte key+1-byte opcode)+OP_5+OP_NUMEQUAL = 257 B (560-575,600-613). Each signature stack item is 3+549=552 B; script and control encodings are 260 and 34 B; witness item count is one. Base transaction is 94 B and SegWit marker/flag adds 2 WU, so weight is 376+2+1+2760+260+34=3433 WU (859 vB), accepted by the <=4000-WU child rule at PIN-R1-net-node src/policy/truc_policy.h:29-34 and checked at truc_policy.cpp:222-226. Re-signing this valid 859-vB child after the parent's txid changes consumes five counters, contradicting the asserted maximum of four. Independent clean-room calculation used /work/scratch/check_truc_multi.py; no upstream code was executed.
