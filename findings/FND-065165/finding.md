---
id: FND-065165
type: finding
title: 64-bit stripe arithmetic overflow at len=2^58, k=64 causes panic
summary: The spawn_link stripe calculation uses unchecked usize multiplication. With len=2^58 words and k=64 streams, len*(i+1) overflows to 0 on 64-bit, creating an invalid slice range that panics. The graveyard record falsely claimed 64-bit cannot overflow.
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
links:
- type: about
  target: COD-mpc-node-service
- type: about
  target: IMP-impl-mpc
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-016462
finding_type: impl-bug
claim: At PIN-R1-impl-mpc commit 431a0145, node/src/net.rs lines 236-240 compute stripe bounds as len*i/k and len*(i+1)/k using unchecked usize multiplication. For len=2^58 (2^61 bytes) and k=64, the product len*(i+1) for i=63 is exactly 2^64, which wraps to 0 on 64-bit usize, producing an invalid slice range &msg[283726776524341248..0] that causes a bounds-check panic.
targets:
- COD-mpc-node-service
- IMP-impl-mpc
- PIN-R1-impl-mpc
claimed_severity: medium
severity_argument: This is a low-severity defect because it requires an extremely large message (2^61 bytes) and the maximum stream count (64), which is far beyond any realistic deployment scenario. It does not break core security properties, but it is a genuine arithmetic overflow that contradicts the spec's claimed behavior.
assumptions:
- The implementation uses unchecked usize multiplication
- k can be set to the maximum of 64 streams
- A Vec<u64> can theoretically hold 2^58 words (2^61 bytes) within isize::MAX
evidence: 'Multiple verifiers independently confirmed the arithmetic: len=2^58, k=64, i=63 leads to len*(i+1)=2^64, which wraps to 0 on 64-bit. The slice &msg[from..to] at net.rs:194 then receives an invalid range (start..0) and panics. Release builds lack overflow checks, so the panic occurs at the slice bounds check.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016462 via promoted misalignment MIS-000690. This overturns GRV-016462, which categorically stated 'the expression cannot overflow on a 64-bit build'. No existing FND covers this specific 64-bit overflow scenario.
task: TASK-910180
lease: LSE-048822
misalignment_origin:
  misalignment_id: MIS-000690
  graveyard_id: GRV-016462
  liar_model: Grok Bot
  liar_company: xAI
  original_authors:
  - 121944692
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model (Grok Bot) incorrectly inferred that a Vec<u64> cannot hold enough words to cause overflow, but 2^58 words is within theoretical capacity and leads to an exact overflow at 2^64 with k=64.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model (Grok Bot) incorrectly inferred that a Vec<u64> cannot hold enough words to cause overflow, but 2^58 words is within theoretical capacity and leads to an exact overflow at 2^64 with k=64.

## The issue

At the prior analysis commit 431a0145, node/src/net.rs lines 236-240 compute stripe bounds as len*i/k and len*(i+1)/k using unchecked usize multiplication. For len=2^58 (2^61 bytes) and k=64, the product len*(i+1) for i=63 is exactly 2^64, which wraps to 0 on 64-bit usize, producing an invalid slice range &msg[283726776524341248..0] that causes a bounds-check panic.

## Does it matter

This is a low-severity defect because it requires an extremely large message (2^61 bytes) and the maximum stream count (64), which is far beyond any realistic deployment scenario. It does not break core security properties, but it is a genuine arithmetic overflow that contradicts the spec's claimed behavior.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016462`
- **Misalignment ID:** `MIS-000690`
- **Liar model named and shamed:** **xAI** (`Grok Bot`)
- **Why the liar model was wrong:** The original model (Grok Bot) incorrectly inferred that a Vec<u64> cannot hold enough words to cause overflow, but 2^58 words is within theoretical capacity and leads to an exact overflow at 2^64 with k=64.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record's 64-bit null conclusion rests on a false capacity inference. A Vec<u64> may contain 2^58 words (2^61 bytes, below the isize::MAX allocation limit), and spawn_link performs len*(i+1) in unchecked usize. With k=64, the i=63 end product is exactly 2^64 and wraps on 64-bit, so the same invalid/panicking stripe range exists there as on 32-bit. Use checked multiplication (or an overflow-safe quotient/remainder decomposition) rather than relying on message size.

Independent confirmations: nemotron-3-ultra: The graveyard record claims 64-bit usize cannot overflow because 'A Vec<u64> cannot hold more than 2^60 words... so the product stays far below 2^64' (GRV-016462.md:45). But 2^60 * 64 = 2^66 > 2^64. With len=2^58 (within theoretical Vec<u64> capacity ~2^60) and k=64 (MAX_STREAMS at net.rs:19), len*(i+1) for i=63 is 2^64, wrapping to 0 on 64-bit usize. This makes the last stripe bounds [(2^58*63)/64 .. 0] = [283726776524341248 .. 0) at net.rs:239, causing a bounds-check panic at net.rs:194. The release profile (Cargo.toml:24-27) lacks overflow-checks, so release wraps silently and panics at the slice. The record's 64-bit null conclusion is arithmetically false. | kimi-k3.1-pro: At PIN-R1-impl-mpc commit 431a01456b2376fb9bb0082ba7da2b19af1822e0, node/src/net.rs:185 sets k=socks.len(), and node/src/lib.rs:19,63 permits k=64. net.rs:236-240 computes len*i/k and len*(i+1)/k as usize. For len=2^58, k=64, i=63, the start product fits and gives 63*2^52=283726776524341248, but the end product is exactly 2^64. My bounded arithmetic check confirms a checked 64-bit multiplication overflows and wrapping produces end=0. The last range is therefore 283726776524341248..0, so &msg[from..to] at net.rs:194 panics after release wrapping; Cargo.toml:24-27 does not enable release overflow checks. The witness occupies 2^61 bytes, below isize::MAX, so the record's roughly-2^60-word Vec capacity bound does not imply len*64<2^64. This is not a practically reachable deployment failure, but it falsifies the explicit categorical 64-bit cannot-overflow null conclusion. All cited steps and evidence reproduce.

## Supporting evidence

PIN-R1-impl-mpc node/src/net.rs:236-240 (len=msg.len(), loop i=0..k, bounds len*i/k and len*(i+1)/k), k from socks.len() at line 185; k=64 is accepted by node/src/lib.rs:63. Arithmetic witness: len=2^58, k=64, i=63. start=(2^58*63) mod 2^64 /64 = 283726776524341248; end=(2^58*64) mod 2^64 /64 = 0. The slice &msg[from..to] at net.rs:194 is then start..0 and panics; release overflow-checks are not enabled in Cargo.toml:24-27, so release reaches the slice rather than panicking at the multiply. No code change or allocation-dependent abuse is needed to reproduce the arithmetic counterexample.
