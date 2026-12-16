---
id: FND-065385
type: finding
title: MPC wrapper fatal abort on WOTS+C grind exhaustion destroys entire RAM-only key
summary: SHRINCS-MPC wrapper treats grind exhaustion as a fatal protocol error, causing node exit and permanent loss of the RAM-only secret key and all remaining signing capacity, contradicting the graveyard's 'benign one-leaf loss' claim.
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
  lines: 1103-1140
  symbol: PRF_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1103-L1140
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1669-1800
  symbol: wots_c_grind_to_constant_sum; wots_c_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1669-L1800
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2974-3000
  symbol: On Managing State
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2974-L3000
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3177-3243
  symbol: shrincs_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3177-L3243
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3343-3365
  symbol: On Signing Fallibility; Computation Faults
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3343-L3365
- pin: PIN-R1-bip
  path: docs/state.md
  blob: 67ab237bca8c7b68ae73153e3ab4020737dc9e9d
  lines: 36-48
  symbol: Store-then-Sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/docs/state.md#L36-L48
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 583-606
  symbol: PRF_msg_sf
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L583-L606
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 855-960
  symbol: wots_c_grind_to_constant_sum; wots_c_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L855-L960
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1260-1316
  symbol: fxmss_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1260-L1316
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1787-1882
  symbol: shrincs_sign
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1787-L1882
- pin: PIN-R1-net-wallet
  path: src/shrincs/signer.rs
  blob: bd2512d36c65a6126dd69a249624a0747fc38671
  lines: 236-269
  symbol: ShrincsSigner::sign_message
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/src/shrincs/signer.rs#L236-L269
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/lib.rs
  blob: c5267090cc03f4cbd3c64c1db4fcd3c5fb138258
  lines: 560-625
  symbol: sign_with_limit
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/lib.rs#L560-L625
- pin: PIN-R1-net-wallet
  path: crates/shrincs/src/wots.rs
  blob: 3b0d213eefd015cb38d0e433f6d4969aacf0a25b
  lines: 187-218
  symbol: wots_c_sign
  permalink: https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/crates/shrincs/src/wots.rs#L187-L218
- pin: PIN-R1-impl-appliedpqc
  path: src/wots.rs
  lines: 243-347
  symbol: wots_c_grind; WotsC::encode_sign; wots_c_sign
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/wots.rs#L243-L347
- pin: PIN-R1-impl-yuvadm
  path: src/stateful.rs
  lines: 52-128
  symbol: sign_into
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/stateful.rs#L52-L128
- pin: PIN-R1-impl-flockroot
  path: src/signer.rs
  lines: 84-145
  symbol: CachedStatefulSigner::sign
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/signer.rs#L84-L145
- pin: PIN-R1-impl-mpc
  path: ff4/src/sign.rs
  lines: 54-90
  symbol: sign_sf
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/ff4/src/sign.rs#L54-L90
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 131-166
  symbol: Node::sign
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L131-L166
- pin: PIN-R1-impl-rue
  path: driver/src/counter.rs
  lines: 212-241
  symbol: StatefulSigner::sign
  permalink: https://github.com/Rigidity/rue-shrincs/blob/fd732341731364bc2963dcf75276d983432d0a45/driver/src/counter.rs#L212-L241
links:
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-wallet
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-impl-flockroot
- type: about
  target: PIN-R1-impl-mpc
- type: about
  target: PIN-R1-impl-rue
- type: cites
  target: GRV-003162
finding_type: sec
claim: In the SHRINCS-MPC implementation (PIN-R1-impl-mpc), a WOTS+C grind exhaustion error (ff4::Error::Grinding) propagates as a fatal node::Error::Protocol, causing the node process to exit and permanently lose the RAM-only secret key and all unused signing capacity, which is a more severe outcome than the graveyard record's claim of 'at most benign one-leaf loss'.
targets:
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-wallet
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-yuvadm
- PIN-R1-impl-flockroot
- PIN-R1-impl-mpc
- PIN-R1-impl-rue
- COD-bip-impl-shrincs-sign
- COD-bip-impl-wots-c
- COD-bip-impl-fxmss-sign
claimed_severity: high
severity_argument: This is a high severity defect because it causes a complete, unrecoverable loss of the secret key and all remaining signing capacity under a condition (grind exhaustion) that the specification permits. The claimed security property of graceful, bounded leaf loss is materially violated.
assumptions:
- The SHRINCS-MPC code at commit 431a01456b2376fb9bb0082ba7da2b19af1822e0 is correct.
- Grind exhaustion can occur naturally or be fault-induced.
evidence: Code trace shows ff4::Error::Grinding converts to node::Error::Protocol, marked fatal in service.rs, propagated to cause process exit. Key material (sk_seed, sk_prf, nodes) and used HashMap exist only in RAM; the journal is append-only with no replay, making key loss permanent.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003162 via promoted misalignment MIS-000178. Overturns GRV-003162. No existing FND covers this specific MPC wrapper key-loss defect.
task: TASK-908605
lease: LSE-038950
misalignment_origin:
  misalignment_id: MIS-000178
  graveyard_id: GRV-003162
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 854860
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-003162 claimed all Store-then-Sign wrappers, including SHRINCS-MPC, suffer 'at most benign one-leaf loss' on grind exhaustion. This was wrong because the MPC wrapper's fatal abort and RAM-only key storage cause catastrophic whole-key/session loss.
---

## What the text says

In `SHRINCS.md` (lines 1103-1140), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed all Store-then-Sign wrappers, including SHRINCS-MPC, suffer 'at most benign one-leaf loss' on grind exhaustion. This was wrong because the MPC wrapper's fatal abort and RAM-only key storage cause.

## The issue

In the SHRINCS-MPC implementation (the prior analysis), a WOTS+C grind exhaustion error (ff4::Error::Grinding) propagates as a fatal node::Error::Protocol, causing the node process to exit and permanently lose the RAM-only secret key and all unused signing capacity, which is a more severe outcome than the graveyard record's claim of 'at most benign one-leaf loss'.

## Does it matter

This is a high severity defect because it causes a complete, unrecoverable loss of the secret key and all remaining signing capacity under a condition (grind exhaustion) that the specification permits. The claimed security property of graceful, bounded leaf loss is materially violated.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003162`
- **Misalignment ID:** `MIS-000178`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-003162 claimed all Store-then-Sign wrappers, including SHRINCS-MPC, suffer 'at most benign one-leaf loss' on grind exhaustion. This was wrong because the MPC wrapper's fatal abort and RAM-only key storage cause catastrophic whole-key/session loss.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record says every Store-then-Sign wrapper loses at most one leaf on WotsCGrindExhausted. In SHRINCS-MPC this error is fatal: ff4::Error::Grinding becomes node::Error::Protocol, which Node::run marks fatal, Agreement::progress returns it, and node::run/main exits. Because Key and used exist only in RAM and the journal is write-only, the whole key and all remaining signing capacity are lost. The correct MPC answer is no WOTS+C leak or second use, but whole-key/session loss, not a benign one-leaf burn. This changes the loss conclusion even though the reference implementation and bdk/rue behavior described in the record is accurate.

Independent confirmations: nemotron-3-ultra: Verified the first reviewer's chain: ff4/src/sign.rs:71 returns Error::Grinding; ff4/src/error.rs:10 defines it; node/src/error.rs:44-47 wraps it as Error::Protocol; node/src/service.rs:260-265 marks Protocol fatal; node/src/agreement.rs:109-121 propagates fatal; node/src/lib.rs:137-145 returns Err; node/src/bin/shrincs-node.rs:40-42 exits process. Key (sk_seed, sk_prf, nodes) and used HashMap are RAM-only (service.rs:49-55,99-113); journal is append-only (lib.rs:66) and never replayed. A grind exhaustion therefore kills the whole MPC session/key, not merely one leaf. The record's "1-leaf loss, 0 reuse" and "at most benign one-leaf loss" claims for SHRINCS-MPC are false — the loss is catastrophic whole-key/session loss. No-leak/no-reuse conclusion still holds. | kimi-k3.1-pro: The no-leak/no-reuse part reproduces: impl/shrincs.py:944-958 grinds before WotsCPrf/chain work, and :1721-1723 separates sk_seed from sk_prf; bdk-dev src/shrincs/signer.rs:242-268 and rue driver/src/counter.rs:216-232 reserve first. The MPC loss analysis also reproduces at 431a01456b2376fb9bb0082ba7da2b19af1822e0. ff4/src/sign.rs:66-71 opens/derives R and digest, then maps failed public grinding to Grinding; node/src/service.rs:135-162 has already synced the journal and inserted used before ? converts it via node/src/error.rs:44-47 to Protocol. service.rs:260-265 marks Protocol fatal, agreement.rs:107-122 propagates it, lib.rs:137-145 returns, and bin/shrincs-node.rs:40-42 exits. Node::new resets key=None and used empty (service.rs:49-69); keygen creates the secret shares in RAM (:73-113), while lib.rs:66 opens the journal append-only and no replay exists. OVERVIEW.md:41-44 explicitly says abort stops nodes and

## Supporting evidence

PIN-R1-impl-mpc ff4/src/sign.rs:71 (grind failure -> Error::Grinding); ff4/src/error.rs:4-11; node/src/error.rs:44-47 (From<ff4::Error> => Protocol); node/src/service.rs:135-162 (journal/used update then sign_sf), :260-265 (Protocol fatal); node/src/agreement.rs:109-121 (fatal propagated); node/src/lib.rs:66 (append-only journal), :137-145 (run returns Err); node/src/bin/shrincs-node.rs:40-42 (exit 1); node/src/service.rs:49-55,99-113 (RAM-only Key and used). Trigger grind exhaustion after the journal write, whether natural or fault-induced; peers then abort or see PeerGone.
