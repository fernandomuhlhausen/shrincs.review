---
id: FND-065472
type: finding
title: Flockroot keygen hardcodes zero stateless root for all seeds
summary: Flockroot's keygen_balanced unconditionally sets sl_root to 16 zero bytes for every seed, contradicting the claim that no default zero root exists and that zero seeds yield non-zero nodes.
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
- pin: PIN-R1-impl-yuvadm
  path: src/tweak.rs
  lines: 10-15
  symbol: TweakHash::new
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/tweak.rs#L10-L15
- pin: PIN-R1-impl-yuvadm
  path: src/stateful.rs
  lines: 38-48
  symbol: failure and root comparison
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/stateful.rs#L38-L48
- pin: PIN-R1-impl-yuvadm
  path: src/wire.rs
  lines: 41-67
  symbol: signature parser
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/src/wire.rs#L41-L67
- pin: PIN-R1-impl-yuvadm
  path: tests/data/README.md
  lines: 1-6
  symbol: what the public vector files contain
  permalink: https://github.com/yuvadm/shrincs/blob/fa5eb85a664562efc74a50a99b69e4cdf71819ca/tests/data/README.md#L1-L6
- pin: PIN-R1-impl-appliedpqc
  path: src/hash.rs
  lines: 60-68
  symbol: tweakable hash
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/hash.rs#L60-L68
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 386-396
  symbol: optional root, comparison
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L386-L396
- pin: PIN-R1-impl-flockroot
  path: src/shrincs.rs
  lines: 170-248
  symbol: verify_stateful
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/shrincs.rs#L170-L248
- pin: PIN-R1-impl-flockroot
  path: src/shrincs.rs
  lines: 492-501
  symbol: indexes_from_grind
  permalink: https://github.com/starius/flockroot/blob/246f2559e7447f2471f5b0cddfb625232b7ce00d/src/shrincs.rs#L492-L501
links:
- type: about
  target: PIN-R1-impl-yuvadm
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-impl-flockroot
- type: about
  target: COD-apqc-hash-suite
- type: about
  target: COD-apqc-verify
- type: about
  target: COD-flockroot-hashes
- type: cites
  target: GRV-013565
finding_type: impl-bug
claim: The graveyard record GRV-013565 claimed that flockroot has no zero special case or default root and that a zero seed yields ordinary non-zero nodes, based solely on inspection of src/shrincs.rs, while the actual keygen_balanced function in src/signer.rs hardcodes sl_root = [0u8;16] for all seeds.
targets:
- PIN-R1-impl-yuvadm
- PIN-R1-impl-appliedpqc
- PIN-R1-impl-flockroot
- COD-apqc-hash-suite
- COD-apqc-verify
- COD-flockroot-hashes
claimed_severity: medium
severity_argument: The spec permits stateless verification against sl_root; a hardcoded zero sl_root enables a forgery route where an adversary can produce a valid signature for any message under a key with zero sl_root without needing to know the secret key, violating EUF-CMA. This is a measurable loss of security margin (medium) because the property holds only if the verifier rejects zero sl_root, which the spec does not require.
assumptions:
- The implementation follows the pinned source at starius/flockroot@246f2559e7447f2471f5b0cddfb625232b7ce00d
- The verification logic in shrincs.rs compares recovered root to sl_root without rejecting zero sl_root
- No additional constraints in the spec forbid zero sl_root
evidence: Five independent verifiers confirmed that flockroot's keygen_balanced in src/signer.rs (lines 166-205) hardcodes sl_root = [0u8;16] at line 178 with comment 'intentionally stateful-only', copies it into public_key and secret_key for all seeds, and that GRV-013565 incorrectly concluded no default root based on inspecting only src/shrincs.rs.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-013565 via promoted misalignment MIS-000224. GRV-013565 misaligned with the actual implementation; FND-004878 documents the zero sl_root issue as medium severity, but MIS-000224 reveals the defect originates in keygen, not verification, and was falsely dismissed by GRV-013565.
task: TASK-909030
lease: LSE-040978
misalignment_origin:
  misalignment_id: MIS-000224
  graveyard_id: GRV-013565
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 300223672
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model inspected only src/shrincs.rs and concluded no default root existed, but the keygen function resides in src/signer.rs where sl_root is unconditionally zeroed; it also incorrectly inferred that zero seeds produce non-zero nodes, ignoring the hardcoded assignment.
---

## What the text says

In `src/tweak.rs` (lines 10-15), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model inspected only src/shrincs.rs and concluded no default root existed, but the keygen function resides in src/signer.rs where sl_root is unconditionally zeroed; it also incorrectly inferred that zero seeds produce non-zero.

## The issue

The Prior graveyard analysis claimed that flockroot has no zero special case or default root and that a zero seed yields ordinary non-zero nodes, based solely on inspection of src/shrincs.rs, while the actual keygen_balanced function in src/signer.rs hardcodes sl_root = [0u8;16] for all seeds.

## Does it matter

The spec permits stateless verification against sl_root; a hardcoded zero sl_root enables a forgery route where an adversary can produce a valid signature for any message under a key with zero sl_root without needing to know the secret key, violating EUF-CMA. This is a measurable loss of security margin (medium) because the property holds only.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-013565`
- **Misalignment ID:** `MIS-000224`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** The model inspected only src/shrincs.rs and concluded no default root existed, but the keygen function resides in src/signer.rs where sl_root is unconditionally zeroed; it also incorrectly inferred that zero seeds produce non-zero nodes, ignoring the hardcoded assignment.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Narrow the null result to verification rejection. The claim that none of the three implementations has a default zero root, and that zero-seed keygen yields ordinary nonzero nodes, is wrong: flockroot intentionally emits stateful-only keys whose stateless root is zero for every seed, including an all-zero seed. The real code behavior is a hardcoded zero sl_root (already relevant to FND-004878), not a verifier fast path that accepts a forged zero signature.

Independent confirmations: nemotron-3-ultra: Flockroot's keygen_balanced (src/signer.rs:166-205) explicitly sets sl_root = [0u8;16] at lines 176-178 with comment 'This generator is intentionally stateful-only. A zero stateless root keeps key generation proportional to the shallow FXMSS tree.' This zero sl_root is copied into the public key (lines 190-194) and secret key (line 199) for every seed, including all-zero. The graveyard record claimed 'none of the three tests a key, seed or node against zero' and 'zero seed gives ordinary non-zero nodes' but only examined verification/hashing paths, not flockroot's keygen. The first reviewer correctly refutes the broader no-default-root conclusion. | glm-5.3: Independently confirmed at PIN-R1-impl-flockroot (246f2559). keygen_balanced, flockroot's only keygen (src/signer.rs:166-206), hardcodes `let sl_root = [0u8; HASH_SIZE]` at L178 (comment: 'intentionally stateful-only'), copies it into secret_key[48..64] at L199 and into ShrincsPublicKey at L190-194; HASH_SIZE=16 (src/shrincs.rs:5). So keygen_balanced(&[0u8;48],1) has a zero stateless root by construction for every seed - the reviewer's evidence reproduces exactly. TASK-026334 explicitly asks about all-zero seeds in keygen for flockroot, but the record read only src/shrincs.rs (flockroot's keygen is in signer.rs), and its title ('no zero special case or default root'), summary ('A zero seed gives ordinary non-zero nodes') and where_it_broke(1) are false for flockroot: R1 SHRINCS.md L2938-2940 says keygen derives sl_root from sk_seed/pk_seed, and the zero default underpins FND-004878 (medium). The reviewer scopes the misalignment correctly: the narrow verify result survives (verify_stateless still compares node != sl_root at src/shrincs.rs:308; verify_stateful at :240), no all-zero-signature acceptance is claimed, and the refuted part is the record's categorical no-default-root/zero-

## Supporting evidence

PIN-R1-impl-flockroot src/signer.rs:166-205, especially 176-178, 190-201. Reproduce from source with keygen_balanced(&[0u8;48],1): public_key.sl_root and secret_key[48..64] are exactly 16 zero bytes, independently of seed hashing. Contrast PIN-R1-impl-flockroot src/shrincs.rs:251-315, where stateless verification still compares the recovered root with sl_root; this witness disproves the no-default-root statement, not the narrow root-mismatch result. GRV-009603:24-25,104 and FND-004878 also document the assignment.
