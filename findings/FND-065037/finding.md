---
id: FND-065037
type: finding
title: WOTS+C base_w for W>256 uses only first digest byte, losing message binding
summary: For custom W=512 (w_log=9) with L=64, base_w loads only the first digest byte, making signatures depend solely on that byte. Two messages with identical first H_grind byte produce identical WOTS+C signatures, breaking message binding.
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
  target: PIN-R1-bip
- type: cites
  target: GRV-009226
finding_type: sec
claim: In shrincs-rs release builds with custom W=512, L=64, SWN=140, base_w's bits variable never returns to zero after initial load, causing only digest byte 0 to be consumed, making the entire WOTS+C signature depend solely on that single byte.
targets:
- PIN-R1-bip
claimed_severity: high
severity_argument: This is a high severity defect because a core security property (message binding) fails under spec-permitted custom parameters. An adversary can forge signatures for any message sharing the same first H_grind byte as a legitimately signed message.
assumptions:
- Custom W=512, L=64, SWN=140 parameters are used
- Release build with standard Rust shift masking
evidence: Four independent verifiers confirmed base_w's bits=8-9k never reaches zero, keeping in_idx=1. Clean-room simulations show identical 64-digit vectors for messages with same first H_grind byte, leading to identical WOTS+C signatures.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-009226 via promoted misalignment MIS-000420. Distinct from prior target record FND-000205. Overturns GRV-009226 which falsely claimed W>256 'panics or fails closed'. No existing FND covers this specific defect.
task: TASK-909697
lease: LSE-044717
misalignment_origin:
  misalignment_id: MIS-000420
  graveyard_id: GRV-009226
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 267078910
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-009226 incorrectly assumed W>256 would cause panic or fail-closed behavior, but release shift masking allows execution with only first byte used, creating silent message-binding loss.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed W>256 would cause panic or fail-closed behavior, but release shift masking allows execution with only first byte used, creating silent message-binding loss.

## The issue

In shrincs-rs release builds with custom W=512, L=64, SWN=140, base_w's bits variable never returns to zero after initial load, causing only digest byte 0 to be consumed, making the entire WOTS+C signature depend solely on that single byte.

## Does it matter

This is a high severity defect because a core security property (message binding) fails under spec-permitted custom parameters. An adversary can forge signatures for any message sharing the same first H_grind byte as a legitimately signed message.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-009226`
- **Misalignment ID:** `MIS-000420`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-009226 incorrectly assumed W>256 would cause panic or fail-closed behavior, but release shift masking allows execution with only first byte used, creating silent message-binding loss.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result should be a finding. In release, W>256 custom Params can silently produce valid but message-malleable WOTS+C signatures instead of panicking or failing closed. A W-only change to SHRINCS_L (W=512,L=64,SWN=140) is enough: base_w's negative shift is masked, bits never returns to zero, and only byte 0 of each H_grind digest is used. A signature for one message verifies for another message with the same first H_grind byte.

Independent confirmations: nemotron-3-ultra: Independently verified the first reviewer's analysis against pinned source at /work/pins/PIN-R1-famB-rs/src/wots_c.rs:35-52. For W=512 (w_log=9), base_w's bits variable goes 8,-1,-10... and never returns to 0 due to masked negative shifts in release (Rust i32 shift masked with 0x1F). Only message[0] is ever read (in_idx stays 1). Clean-room simulation confirms: first_byte=36 yields digit sum=140 (matching SWN for SHRINCS_L-like params), grind succeeds, and all 64 digits depend solely on that one byte. Two messages with same first H_grind byte produce identical WOTS+C signatures — complete message binding loss. The graveyard record claims W>256 'panics or fails closed' but in release it fails open. The L*log2(W)>128 bounds panic claim is also wrong for W=512 (only 1 byte read). The null result is incorrect; this is a real defect for custom W>256 sets. | kimi-k3.1-pro: At f597f7990635e626f0d550fd2ef45decfc6fb2c6, this custom-W case is expressly in scope (tasks/TASK-028674.md:37-41), and public Params has no W validator (src/constants.rs:40-62). For W=512,L=64,SWN=140 (shipped L values at src/constants.rs:204-216), base_w reloads only at bits==0 (src/wots_c.rs:35-50). After its sole load, bits=8-9k for k=1..64, never zero; ordinary release shift-count masking therefore consumes only digest byte 0. CKB-only overflow-checks=true (benchmark/ckb/Cargo.toml:12-13) does not protect root native/WASM release builds. Grind and verifier both accept digit sum 140 (src/wots_c.rs:166-170,287-297), and signing/recovery use those digits (src/wots_c.rs:357-370,418-440). My clean-room SHA-256 model reproduced r=4c7f3d485fc7e5389ddbed5aa49f9b7c9a8151737d708d875417685fe726ff2c, ctr=175, and grind outputs 24ce46386f26b5e3a618520f733d698a and 24d363047cfc20f45b54c10bae389db7 for the stated m1/m2; both yield the identical 64-digit vector summing 140. Thus m2 follows identical WOTS/UXMSS recovery (src/uxmss.

## Supporting evidence

Pinned code: src/wots_c.rs:35-52 (reload only when bits==0; negative shift), :136-170 and :269-299 (grind and verify use the same truncated digits), :340-373 and :405-440 (signing/verification chain steps), src/constants.rs:204-216 (SHRINCS_L L=64, SWN=140). Counterexample: custom W=512,L=64,SWN=140, other constants as SHRINCS_L. Release bits=8-9k never equals 0, so only digest byte 0 is read; a clean-room model of the pinned loop gives digit sum 140 for byte 0=36. With pk_seed=000102030405060708090a0b0c0d0e0f, pk_root=101112131415161718191a1b1c1d1e1f, sk_prf=202122232425262728292a2b2c2d2e2f, q=1, m1=b'W=512 custom message one', the pinned PRF/H_msg/H_grind layout gives r=4c7f3d485fc7e5389ddbed5aa49f9b7c9a8151737d708d875417685fe726ff2c and ctr=175, with grind output 24ce46386f26b5e3a618520f733d698a. m2=b'W=512 forged message two'+00000069 under the same r,ctr gives grind output 24d363047cfc20f45b54c10bae389db7; both start 0x24, so all digits, WOTS chain values and the recovered UXMSS root are identical. verify_stateful(m2, sig, pk) therefore accepts a message that was never signed.
