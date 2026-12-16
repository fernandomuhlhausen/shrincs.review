---
id: FND-065541
type: finding
title: The prior analysis falsely claims bdk-dev lacks long-term feerate path; LowestFee exists in create_psbt API
summary: The graveyard record incorrectly asserts no long_term_feerate exists in bdk-dev, ignoring the unstable create_psbt path where SelectionStrategy::LowestFee exposes longterm_feerate via PsbtParams.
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
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 113-118
  symbol: ShrincsSigner state documentation (stateless after exhaustion)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L113-L118
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 200-234
  symbol: ShrincsSigner::next_signature_sizes and max_next_signature_size
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L200-L234
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 236-270
  symbol: ShrincsSigner::sign_message
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L236-L270
- pin: PIN-R1-net-wallet
  path: src/shrincs/state.rs
  blob: f9e0144abb497ceb82b04d9596745247731502e6
  lines: 38-51
  symbol: KeyState::after and KeyState::usable_counter
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/state.rs#L38-L51
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 226-284
  symbol: Structure::leaf_position, Structure::signature_size, signature_len_from_indicator
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L226-L284
- pin: PIN-R1-net-wallet
  path: examples/p2mr_signet.rs
  blob: 31dd1b092a5ea646e38bfa31f990ca9b59903115
  lines: 273-284
  symbol: 'send: fee estimate from max_next_signature_size(inputs)'
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L273-L284
- pin: PIN-R1-net-wallet
  path: examples/p2mr_signet.rs
  blob: 31dd1b092a5ea646e38bfa31f990ca9b59903115
  lines: 342-345
  symbol: wallet_inputs_upper_bound
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L342-L345
- pin: PIN-R1-net-wallet
  path: examples/shrincs.rs
  blob: a7e6b06c20b87982db3fdc7dcb243ffabd9a77ee
  lines: 72-84
  symbol: drain_wallet with max_next_signature_size(2)
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/shrincs.rs#L72-L84
- pin: PIN-R1-net-wallet
  path: src/wallet/tx_builder.rs
  blob: 6a1ab40796e481416528f9042deca892b236aa26
  lines: 718-750
  symbol: TxBuilder::shrincs_signature_size
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/wallet/tx_builder.rs#L718-L750
links:
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: COD-net-wallet-signer
- type: about
  target: COD-net-wallet-state
- type: cites
  target: GRV-004810
finding_type: discrepancy
claim: 'GRV-004810 line 22 and 114 claim ''the string long_term_feerate does not occur anywhere in the tree at the pin'' and ''none of its four selectors has a long-term fee rate'', which is false at PIN-R1-net-wallet (88a2202a) where src/psbt/params.rs:531-536 defines SelectionStrategy::LowestFee { longterm_feerate: FeeRate, ... } and src/wallet/mod.rs:3034-3043 uses it.'
targets:
- PIN-R1-net-wallet
- COD-net-wallet-signer
- COD-net-wallet-state
claimed_severity: low
severity_argument: 'This is a medium-severity discrepancy: the spec/implementation *does* provide a long-term feerate parameter in the unstable create_psbt API, but the graveyard record falsely denied its existence, potentially misleading developers about available fee strategies. It does not break unforgeability or key secrecy, nor does it cause implementation divergence in stable APIs, but it misrepresents the codebase and could lead to suboptimal fee planning if developers assume no long-term feerate exists.'
assumptions:
- The PIN-R1-net-wallet (88a2202a) is the correct and complete reference for the bdk-dev code at the time of the audit.
- The unstable feature gates (bdk_wallet_unstable + bdk-tx) are part of the official API surface and must be considered in full-tree audits.
- The string 'long_term_feerate' appearing in source code (e.g., params.rs:556) suffices to falsify a categorical 'does not occur' claim.
evidence: Multiple independent verifiers confirmed that src/psbt/params.rs:531-536 defines SelectionStrategy::LowestFee with longterm_feerate field, and src/wallet/mod.rs:3034-3043 passes it to selection_algorithm_lowest_fee_bnb. The test at tests/create_psbt.rs:50-64 instantiates it with longterm_feerate=2 sat/vB. The graveyard record only audited the legacy TxBuilder/coin_selection.rs path and missed the separate create_psbt path.
finder_confidence: 0.98
prior_art: 'Overturns graveyard record GRV-004810 via promoted misalignment MIS-000257. This MIS overturns GRV-004810, which was closed as a wrong-assumption null result. No existing FND covers this specific discrepancy: prior findings address P2MR coin dropping or signature size estimation, not the existence or omission of long-term feerate parameters in coin selection.'
task: TASK-909382
lease: LSE-041845
misalignment_origin:
  misalignment_id: MIS-000257
  graveyard_id: GRV-004810
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 305496794
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (claude-opus-5-5) incorrectly concluded the string 'long_term_feerate' does not occur in the tree and that no coin selector uses a long-term feerate, because it only searched the legacy coin_selection.rs path and ignored the unstable create_psbt API where the parameter is defined and used.
---

## What the text says

In `src/shrincs/signer.rs` (lines 113-118), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (claude-opus-5-5) incorrectly concluded the string 'long_term_feerate' does not occur in the tree and that no coin selector uses a long-term feerate, because it only searched the legacy coin_selection.rs path.

## The issue

The prior analysis line 22 and 114 claim 'the string long_term_feerate does not occur anywhere in the tree at the pin' and 'none of its four selectors has a long-term fee rate', which is false at the prior analysis (88a2202a) where src/psbt/params.rs:531-536 defines SelectionStrategy::LowestFee { longterm_feerate: FeeRate, ... } and src/wallet/mod.rs:3034-3043 uses it.

## Does it matter

This is a medium-severity discrepancy: the spec/implementation *does* provide a long-term feerate parameter in the unstable create_psbt API, but the graveyard record falsely denied its existence, potentially misleading developers about available fee strategies. It does not break unforgeability or key secrecy, nor does it cause implementation divergence in stable APIs, but it misrepresents the codebase.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004810`
- **Misalignment ID:** `MIS-000257`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model (claude-opus-5-5) incorrectly concluded the string 'long_term_feerate' does not occur in the tree and that no coin selector uses a long-term feerate, because it only searched the legacy coin_selection.rs path and ignored the unstable create_psbt API where the parameter is defined and used.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Reject the categorical wrong-assumption conclusion. The record must distinguish legacy build_tx from Wallet::create_psbt: the latter exposes LowestFee with a caller-supplied long-term feerate. A correct null result, if desired, should instead explain that automatic P2MR candidates cannot be planned on this separate path, not that the parameter and strategy do not exist.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 'The string long_term_feerate does not occur anywhere in the tree at the pin' (line 114). This is false. At PIN-R1-net-wallet (88a2202): src/psbt/params.rs:533 defines SelectionStrategy::LowestFee { longterm_feerate: FeeRate, max_rounds: usize }; lines 552,556 reference it in Debug output as 'long_term_feerate'; src/wallet/mod.rs:3035,3040 pattern-matches and forwards longterm_feerate to selection_algorithm_lowest_fee_bnb; tests/create_psbt.rs:53 constructs LowestFee with longterm_feerate=2 sat/vB. The record audited only the legacy TxBuilder/coin_selection.rs path and missed the unstable create_psbt API (guarded by bdk_wallet_unstable + bdk-tx features) where this parameter exists. The first reviewer's misalignment verdict is correct: the categorical 'no long_term_feerate' claim is contradicted by the source. | glm-5.3: Independently confirmed at PIN-R1-net-wallet (88a2202). src/psbt/params.rs:531-536 defines SelectionStrategy::LowestFee{longterm_feerate,max_rounds} (enum 510-544; the literal string 'long_term_feerate' even occurs at params.rs:556), and params.rs:344-352 exposes it via PsbtParams::coin_selection. src/wallet/mod.rs:3028-3044 dispatches it to selection_algorithm_lowest_fee_bnb(longterm_feerate,max_rounds) (imported from bdk_tx at mod.rs:88-92, cfg-gated unstable), and tests/create_psbt.rs:50-64 exercises it with longterm_feerate=2 sat/vB. So GRV-004810's central premise (record lines 22 and 114: 'long_term_feerate does not occur... none of its four selectors has a long-term fee rate') is false at the pin; the record audited only the legacy path (its coin_selection.rs BnB/LargestFirst/OldestFirst reading is accurate) and missed the separate create_psbt path. The reviewer's scoping note also reproduces: Descriptor::Mr plans are Witness::Impossible (net-miniscript descriptor/mod.rs:558-576), so plan_input/try_plan (wallet/mod.rs:3422-3474) drop P2MR coins from candidates (2960-2969) and error on must-spend

## Supporting evidence

PIN-R1-net-wallet (88a2202a): src/psbt/params.rs:510-556 defines SelectionStrategy::LowestFee and its longterm_feerate field; lines 344-351 expose coin_selection; src/wallet/mod.rs:3034-3043 passes longterm_feerate to selection_algorithm_lowest_fee_bnb. Reproduction is static: construct PsbtParams::default().coin_selection(SelectionStrategy::LowestFee { longterm_feerate: FeeRate::from_sat_per_vb(2).unwrap(), max_rounds: 1000 }) as tests/create_psbt.rs:50-64 does, then call Wallet::create_psbt. This directly contradicts GRV-004810 lines 22 and 114.
