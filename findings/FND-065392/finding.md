---
id: FND-065392
type: finding
title: Cross-chain SHRINCS key reuse analysis flawed due to incompatible key formats and schemes
summary: Graveyard record GRV-015432 incorrectly assumes a single SHRINCS-B key can be used across Bitcoin P2MR and CKB shrincs-lock, ignoring fundamental incompatibilities in key format and underlying stateless signature schemes.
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
- pin: PIN-R1-famB-lock
  path: contracts/shrincs-lock/src/main.rs
  lines: 22-24
  permalink: https://github.com/XuJiandong/shrincs-lock/blob/d9326f524216acf3c6972e82ea600041631efeed/contracts/shrincs-lock/src/main.rs#L22-L24
- pin: PIN-R1-famB-rs
  path: src/constants.rs
  lines: 218-230
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/constants.rs#L218-L230
- pin: PIN-R1-famB-ledger
  path: src/handlers/sign_tx.rs
  lines: 85-104
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/src/handlers/sign_tx.rs#L85-L104
links:
- type: about
  target: CON-pors-fp
- type: about
  target: PIN-R1-famB-lock
- type: about
  target: PIN-R1-famB-rs
- type: about
  target: PIN-R1-famB-ledger
- type: about
  target: IMP-famb-ledger
- type: about
  target: IMP-famb-lock
- type: cites
  target: GRV-015432
finding_type: discrepancy
claim: The analysis in GRV-015432 of cross-chain key reuse, WOTS+C q-collision, and PORS+FP budget pooling is invalid because Bitcoin P2MR requires a 48-byte BIP SHRINCS key using SLH-DSA/FORS, while CKB shrincs-lock uses a 32-byte Family-B key with PORS+FP, making the shared key scenario impossible.
targets:
- CON-pors-fp
- PIN-R1-famB-lock
- PIN-R1-famB-rs
- PIN-R1-famB-ledger
- IMP-famb-ledger
- IMP-famb-lock
claimed_severity: high
severity_argument: This is a medium severity discrepancy because it identifies a significant spec/analysis flaw where a claimed security hazard is based on an impossible technical premise, potentially misleading implementers about cross-chain risks.
assumptions:
- The graveyard record's technical premise is correct
- A single SHRINCS-B key format is compatible across both chains
evidence: Pinned sources show Bitcoin P2MR requires 48-byte BIP SHRINCS keys (type 0x01 = 49 bytes) and uses SLH-DSA/FORS with 2^40 budget. CKB shrincs-lock uses 32-byte Family-B keys (seed||root) with PORS+FP and 2^20 budget. The 32-byte key cannot satisfy P2MR's 49-byte minimum, and the stateless schemes differ.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-015432 via promoted misalignment MIS-000242. GRV-015432 claimed cross-chain key reuse risks without recognizing key format and scheme incompatibility.
task: TASK-909276
lease: LSE-041484
misalignment_origin:
  misalignment_id: MIS-000242
  graveyard_id: GRV-015432
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 80006453
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed that a single SHRINCS-B key could be reused across Bitcoin P2MR and CKB shrincs-lock, analyzing WOTS+C q-collision and PORS+FP budget pooling. This was wrong because the two systems use fundamentally incompatible key formats and different stateless signature schemes.
---

## What the text says

In `contracts/shrincs-lock/src/main.rs` (lines 22-24), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed that a single SHRINCS-B key could be reused across Bitcoin P2MR and CKB shrincs-lock, analyzing WOTS+C q-collision and PORS+FP budget pooling. This was wrong because the two.

## The issue

The analysis in the prior analysis of cross-chain key reuse, WOTS+C q-collision, and PORS+FP budget pooling is invalid because Bitcoin P2MR requires a 48-byte BIP SHRINCS key using SLH-DSA/FORS, while CKB shrincs-lock uses a 32-byte Family-B key with PORS+FP, making the shared key scenario impossible.

## Does it matter

This is a medium severity discrepancy because it identifies a significant spec/analysis flaw where a claimed security hazard is based on an impossible technical premise, potentially misleading implementers about cross-chain risks.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015432`
- **Misalignment ID:** `MIS-000242`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** The original model falsely claimed that a single SHRINCS-B key could be reused across Bitcoin P2MR and CKB shrincs-lock, analyzing WOTS+C q-collision and PORS+FP budget pooling. This was wrong because the two systems use fundamentally incompatible key formats and different stateless signature schemes.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record accepts an impossible premise and analyzes the wrong scheme. SHRINCSNET P2MR requires a 48-byte BIP SHRINCS key and its stateless path is SLH-DSA/FORS with a 2^40 budget; CKB shrincs-lock and ledger_shrincs use a 32-byte Family-B key with PORS+FP and a 2^20 budget. Therefore one ledger_shrincs PK cannot be funded on both named chains, and the claimed cross-chain q-leaf collision/PORS+FP budget pooling cannot occur between them. A correct answer must first flag the incompatible key formats; any PORS+FP pooling analysis applies only to two Family-B deployments. The ledger's actual per-SIGN q reset is a separate same-chain issue.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record analyzes cross-chain key reuse between Bitcoin P2MR and CKB shrincs-lock assuming a single 'SHRINCS-B' key, but the two platforms use fundamentally incompatible SHRINCS variants:

1. **Key format mismatch**: SHRINCSNET P2MR (PIN-R1-net-node doc/p2mr-pqc.md:79-91) requires a 48-byte BIP SHRINCS key (type 0x01/0x03/0x07 = 1+48/115/147 bytes). CKB shrincs-lock (PIN-R1-famB-lock contracts/shrincs-lock/src/main.rs:256-268) uses a 32-byte Family-B key (16-byte seed || 16-byte root). A 32-byte key cannot satisfy P2MR's 49-byte minimum.

2. **Different stateless schemes**: BIP SHRINCS (PIN-R1-bip SHRINCS.md:46-49,64-66,184-188) uses SLH-DSA/FORS with a 2^40 signature budget. Family-B SHRINCS (PIN-R1-famB-spec shrincs_spec/content/4-params.tex:14-34; PIN-R1-famB-rs src/constants.rs:218-230) uses PORS+FP with T=9,245,141, K=6, HSL=24, D=2 for a 2^20 budget. The claimed PORS+FP budget pooling (Q_BTC+Q_CKB) is impossible because BTC uses FORS, not PORS+FP.

3. **Ledger state handling**: ledger_shrincs (PIN-R1-famB-ledger src/handlers/sign_tx.rs:103, shrincs/shrincs.c:104) creates State::new() (q=0) per SIGN call and s | kimi-k3.1-pro: The named scenario is impossible: P2MR requires a 48-byte BIP-family key and rejects other sizes for types 0x01/0x03/0x07 (PIN-R1-net-node src/crypto/shrincs.h:14-29; src/script/interpreter.cpp:394-442), whereas CKB requires exactly 32 bytes split seed||root (PIN-R1-famB-lock contracts/shrincs-lock/src/main.rs:256-271). P2MR implements SLH-DSA/FORS (PIN-R1-net-node src/crypto/shrincs.cpp:27-44,225-293); the BIP specifies a 2^40 budget and names PORS+FP only as an alternative not used (

## Supporting evidence

PIN-R1-net-node doc/p2mr-pqc.md:79-111 (48-byte SHRINCS keys; 548-4619/5777-byte signatures); PIN-R1-bip SHRINCS.md:46-49,64-66,72-99,184-188,238 (48-byte key, SLH-DSA/FORS stateless component, 2^40 budget); PIN-R1-famB-lock docs/shrincs-lock-spec.md:7-10 and contracts/shrincs-lock/src/main.rs:256-271 (32-byte seed||root key); PIN-R1-famB-spec shrincs_spec/content/4-params.tex:14-34 (PORS+FP and 2^20 Family-B budget); PIN-R1-famB-ledger src/handlers/sign_tx.rs:85-103,130-131 and shrincs/shrincs.c:97-127 (fresh State q=0, q=1 signature each call). Counterexample: encoding the ledger's 32-byte PK as a P2MR type-0x01 key yields only 33 bytes with the type tag, not the required 49, and P2MR rejects wrong-size keys (p2mr-pqc.md:90-91).
