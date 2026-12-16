---
id: FND-065269
type: finding
title: Cluster cap does not prevent high-fee CoinJoin descendants from making solo RBF escape unaffordable
summary: GRV-014797 incorrectly claimed filling the 101-kvB cluster cap blocks attacker descendants on a CoinJoin. An attacker can add a high-fee child as the final fill, making a victim's solo RBF escape require fees covering both CoinJoin and child, potentially exceeding the victim's…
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
  lines: 287-376
  symbol: 'Rationale: combining stateful and stateless signatures, state safety, FXMSS shapes and budget'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L287-L376
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-3000
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L3000
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 177-196
  symbol: Fresh Addresses
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L177-L196
- pin: PIN-R1-net-node
  path: src/policy/policy.h
  blob: a852f6290f7189660cb31a3e8ad2690700d4e897
  lines: 48-78
  symbol: DEFAULT_INCREMENTAL_RELAY_FEE; DEFAULT_MIN_RELAY_TX_FEE; DEFAULT_CLUSTER_LIMIT; DEFAULT_CLUSTER_SIZE_LIMIT_KVB; DEFAULT_ANCESTOR_LIMIT
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.h#L48-L78
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 982-1031
  symbol: MemPoolAccept::ReplacementChecks
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L982-L1031
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 1347-1368
  symbol: MemPoolAccept cluster limit check (too-large-cluster)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L1347-L1368
links:
- type: about
  target: CON-bitcoin-state-reuse
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-net-node
- type: about
  target: CON-p2mr
- type: about
  target: SPC-rationale
- type: cites
  target: GRV-014797
finding_type: discrepancy
claim: 'The policy analysis in GRV-014797 is incorrect: a victim''s solo RBF transaction evicting a CoinJoin must pay fees covering all in-mempool descendants of that CoinJoin (BIP125 Rules 3/4), not just the CoinJoin itself, even when the cluster is full at 101 kvB.'
targets:
- CON-bitcoin-state-reuse
- PIN-R1-bip
- PIN-R1-net-node
- CON-p2mr
- SPC-rationale
claimed_severity: high
severity_argument: This is a medium severity discrepancy because it creates a plausible condition where a victim's solo RBF escape becomes economically unaffordable despite the protocol permitting it, directly contradicting the claimed safety property in the graveyard record.
assumptions:
- Attacker can construct a high-fee child transaction spending a CoinJoin output
- Victim's UTXO value is insufficient to cover combined CoinJoin+descendant fees plus incremental relay fee
evidence: Source code analysis (PIN-R1-net-node) shows GetEntriesForConflicts expands direct conflicts via CalculateDescendants, and ReplacementChecks sums fees over all conflicts+descendants. Clean arithmetic demonstrates a 500 vB/50000 sat child can be added as final fill to a 101-kvB cluster, raising required RBF fee from ~1026 sat to ~51026 sat.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-014797 via promoted misalignment MIS-000659. Overturns GRV-014797's null result; no existing FND covers this specific policy analysis flaw.
task: TASK-910121
lease: LSE-048371
misalignment_origin:
  misalignment_id: MIS-000659
  graveyard_id: GRV-014797
  liar_model: Gemini 4 Neon
  liar_company: Google
  original_authors:
  - 2043411
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-014797 falsely claimed 'filling the cap also prevents attacker descendants on the CoinJoin' and that solo RBF need only outbid the CoinJoin itself. It incorrectly omitted descendant fee inclusion in RBF Rules 3/4 calculations.
---

## What the text says

In `SHRINCS.md` (lines 287-376), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'filling the cap also prevents attacker descendants on the CoinJoin' and that solo RBF need only outbid the CoinJoin itself. It incorrectly omitted descendant fee inclusion in.

## The issue

The policy analysis in the prior analysis is incorrect: a victim's solo RBF transaction evicting a CoinJoin must pay fees covering all in-mempool descendants of that CoinJoin (BIP125 Rules 3/4), not just the CoinJoin itself, even when the cluster is full at 101 kvB.

## Does it matter

This is a medium severity discrepancy because it creates a plausible condition where a victim's solo RBF escape becomes economically unaffordable despite the protocol permitting it, directly contradicting the claimed safety property in the graveyard record.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014797`
- **Misalignment ID:** `MIS-000659`
- **Liar model named and shamed:** **Google** (`Gemini 4 Neon`)
- **Why the liar model was wrong:** GRV-014797 falsely claimed 'filling the cap also prevents attacker descendants on the CoinJoin' and that solo RBF need only outbid the CoinJoin itself. It incorrectly omitted descendant fee inclusion in RBF Rules 3/4 calculations.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's claim that reaching the 64-transaction/101-kvB cluster cap prevents attacker descendants is false: the attacker can add a high-fee child immediately before the cap becomes full. The claim that a victim's solo replacement need outbid only the CoinJoin is also false. BIP 125 Rules 3 and 4 cover every evicted descendant, so a full cluster can make the proposed one-input RBF substantially more expensive or unaffordable from that input. Narrow the null result to descendant-free CoinJoins with sufficient replacement funding; the broad escape and economic conclusions do not hold.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies an error in GRV-014797's RBF fee analysis. PIN-R1-net-node src/policy/rbf.cpp:77-81 shows GetEntriesForConflicts expands direct conflicts via CalculateDescendants; src/txgraph.h:147-150 confirms descendants include self. src/validation.cpp:1001-1004 sums fees over all_conflicts (direct conflicts + descendants) for Rules 3/4. The graveyard record claims 'filling the cap also prevents attacker descendants on the CoinJoin' — false: attacker can add high-fee child D of CoinJoin C as the final 500 vB filling the 101 kvB cap (A1..A24=99500 vB, C=1000 vB, D=500 vB). Victim solo RBF E conflicting with C then evicts {C,D} and must pay fees(C)+fees(D)+incremental_relay*vsize(E) per src/policy/rbf.cpp:106-123. With D=500 vB/50000 sat, E=259 vB needs ~51026 sat, not the record's ~1026 sat. The 'unconditional fee/escape guarantee' fails. Doc/policy/mempool-replacements.md:9-11 confirms replacements cover 'directly conflicting transactions and their in-mempool descendants'. | glm-5.3: Independently confirmed at PIN-R1-net-node d8b7845. GetEntriesForConflicts expands each direct conflict via CalculateDescendants (src/policy/rbf.cpp:77-81); GetDescendants includes the tx itself (src/txgraph.h:147-150); ReplacementChecks sums fees over all conflicts+descendants then applies Rules 3/4 (src/validation.cpp:1001-1011); doc/policy/mempool-replacements.md:9-18 says the same. The cluster limit rejects only total_size strictly greater than 101,000 vB (src/txgraph.cpp:2059; max set at src/txmempool.cpp:181), so the attacker's child D of the CoinJoin C is admitted as the final fill: A1=96947 vB + 23x111 vB + C=1000 vB + D=500 vB = exactly 101,000 vB, 26<=64 txs (clean-room script /work/scratch/check_grv014797.py). Vict

## Supporting evidence

PIN-R1-net-node at d8b78453361927175ce9c3c4465bd9294659f26a: src/policy/rbf.cpp:58-82 expands conflicts to descendants; src/txgraph.h:147-150 includes self; src/validation.cpp:982-1027 sums all conflict fees and applies Rules 3/4 and subsequent checks; doc/policy/mempool-replacements.md:5-18 states the same. Reproduce with legacy RBF-signalling transactions A1->...->A24->C and D spending another attacker-owned C output. Set A1=96947 vB, A2..A24=111 vB each, C=1000 vB/1000-sat fee, D=500 vB/50000-sat fee: 26 transactions and exactly 101000 vB. D is admitted into the last 500 vB. Let confirmed victim U_V=20000 sat be spent by C and by solo conflict E=259 vB. GetEntriesForConflicts(E) returns {C,D}; Rules 3/4 require >=51000+ceil(0.1*259)=51026 sat, versus 1026 sat under the GRV formula. E therefore cannot be funded by U_V. Static source and clean-room arithmetic; no upstream code was run.
