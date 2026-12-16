---
id: FND-065302
type: finding
title: Inconsistent handling of missing scriptpubkey_type for P2MR detection in explorer
summary: When a transaction object lacks scriptpubkey_type but has a P2MR address, the explorer's address-labels component treats it as P2MR while the transactions-list component does not, creating a display inconsistency.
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
  target: PIN-R1-net-explorer
- type: about
  target: IMP-net-explorer
- type: cites
  target: GRV-005419
finding_type: discrepancy
claim: In the pinned explorer code (shrincsnet/mempool 8423dac7), a vin.prevout object with a P2MR address (tb1z/bc1z) but missing scriptpubkey_type is parsed as P2MR by AddressLabelsComponent via AddressTypeInfo fallback, but is skipped by TransactionsListComponent which requires explicit type equality, causing inconsistent UI state.
targets:
- PIN-R1-net-explorer
- IMP-net-explorer
claimed_severity: medium
severity_argument: This is a medium severity discrepancy per policy/severity.yaml because it creates a spec ambiguity where independent components interpret the same data differently, potentially causing confusion and display errors in the explorer UI.
assumptions:
- The explorer receives partial transaction objects from external APIs.
- The P2MR address format (tb1z/bc1z) is correctly recognized by detectAddressType.
evidence: AddressTypeInfo (address-utils.ts:149-158) falls back to detectAddressType when type is falsy, detecting v2_p2mr addresses. AddressLabelsComponent passes undefined type and address, triggering this fallback. TransactionsListComponent requires explicit scriptpubkey_type === 'v2_p2mr', skipping the same object.
finder_confidence: 0.9
prior_art: Overturns graveyard record GRV-005419 via promoted misalignment MIS-000296. Overturns GRV-005419 which falsely claimed uniform non-P2MR treatment. No existing FND covers this specific UI discrepancy.
task: TASK-909464
lease: LSE-042897
misalignment_origin:
  misalignment_id: MIS-000296
  graveyard_id: GRV-005419
  liar_model: Grok Bot
  liar_company: xAI
  original_authors:
  - 454908
  auditor_model: ergo
  swarm_confirmations: 3
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-005419 claimed 'every explorer path reads scriptpubkey_type itself, so an object without it is treated as not P2MR by all of them.' This is wrong because AddressLabelsComponent uses a fallback detection path that does not require the type field.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed 'every explorer path reads scriptpubkey_type itself, so an object without it is treated as not P2MR by all of them.' This is wrong because AddressLabelsComponent uses a fallback detection path that does.

## The issue

In the pinned explorer code (shrincsnet/mempool 8423dac7), a vin.prevout object with a P2MR address (tb1z/bc1z) but missing scriptpubkey_type is parsed as P2MR by AddressLabelsComponent via AddressTypeInfo fallback, but is skipped by TransactionsListComponent which requires explicit type equality, causing inconsistent UI state.

## Does it matter

This is a medium severity discrepancy per policy/severity.yaml because it creates a spec ambiguity where independent components interpret the same data differently, potentially causing confusion and display errors in the explorer UI.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-005419`
- **Misalignment ID:** `MIS-000296`
- **Liar model named and shamed:** **xAI** (`Grok Bot`)
- **Why the liar model was wrong:** GRV-005419 claimed 'every explorer path reads scriptpubkey_type itself, so an object without it is treated as not P2MR by all of them.' This is wrong because AddressLabelsComponent uses a fallback detection path that does not require the type field.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (3/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The null conclusion depends on a universal field-gating claim that the cited address-utils code contradicts. A transaction object can be P2MR in address labels and not P2MR in the transaction list at the same time. If only script hex is present and both type and address are absent, the fallback instead calls detectAddressType(undefined), which throws at address.substring. Normalize the type before consumers or make every consumer use the same script/address fallback; normal raw and PSBT decoders already set the type, so this is about the partial payloads named in the task.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims 'every explorer path reads scriptpubkey_type itself, so a missing type means not P2MR everywhere' but this is contradicted by AddressTypeInfo in address-utils.ts:149-157, which falls back to detectAddressType(address) when type is falsy. detectAddressType at address-utils.ts:108-109 returns 'v2_p2mr' for tb1z/bc1z addresses. AddressLabelsComponent (address-labels.component.ts:59) passes the possibly-undefined type and the address to AddressTypeInfo, so a partial vin with a P2MR address but no type is treated as P2MR there. Meanwhile TransactionsListComponent (transactions-list.component.ts:342) and TxFeaturesComponent (tx-features.component.ts:50) both require explicit scriptpubkey_type === 'v2_p2mr', so the same partial object is treated as NOT P2MR there. This is a real inconsistency in the explorer's handling of partial payloads. The helper isP2mrScriptPubKey is indeed dead code (p2mr.utils.ts:96-98, no callers), and normal raw/PSBT decoding does populate the type via scriptPubKeyToAddress (transaction.utils.ts:1299-1302, 1346-1349), but the universal field-gating claim in the null result is fals | kimi-k3.1-pro: At pinned 8423dac7 (paths below relative to frontend/src/app), I confirmed the helper has only its definition under frontend/src and backend/src (shared/p2mr.utils.ts:96-98), and raw/PSBT decoding assigns the type (shared/transaction.utils.ts:1299-1302,1346-1349,1880-1882). The null conclusion nevertheless fails. AddressTypeInfo falls back to detectAddressType for a falsy type (shared/address-utils.ts:149-158); detection recognizes v2 P2MR addresses (:88-109), and processInputs then calls parseP2mr (:194-201). AddressLabelsComponent.handleVin supplie

## Supporting evidence

Pinned shrincsnet/mempool 8423dac7: frontend/src/app/shared/address-utils.ts:149-158 (type fallback), 92-109 (tb1z/bc1z detection), 195-201 (P2MR witness parsing); frontend/src/app/components/address-labels/address-labels.component.ts:58-69 (passes possibly undefined type and the address); frontend/src/app/components/transactions-list/transactions-list.component.ts:342-344 (requires scriptpubkey_type === 'v2_p2mr'). Counterexample: vin.prevout.scriptpubkey='5220'||64 lowercase hex, scriptpubkey_address='tb1z'||58 bech32 chars, scriptpubkey_type absent, with a P2MR witness. AddressLabels takes the P2MR branch; transactions-list leaves p2mrInfo unset. If the address is also absent, address-utils.ts:95 throws on undefined.substring.
