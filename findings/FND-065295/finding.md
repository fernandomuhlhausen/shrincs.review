---
id: FND-065295
type: finding
title: Indicator-changing reframe passes length checks, exposing counter to adversarial input before authentication
summary: A SHRINCS signature with a 16-byte front deletion can change its depth indicator to another valid depth, passing exact length checks and reaching the WOTS+C counter read and H_grind before failing at the constant-sum check.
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
pins:
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 3246-3340
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L3246-L3340
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 1804-1843
  symbol: wots_c_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1804-L1843
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 2455-2509
  symbol: fxmss_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L2455-L2509
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: 556-558
  symbol: fixed-width big-endian integer encoding
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L556-L558
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 1884-1975
  symbol: shrincs_verify
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L1884-L1975
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 961-990
  symbol: wots_c_pubkey_from_sig
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L961-L990
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2242-2283
  symbol: VerifyWitnessProgram (P2MR branch)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2242-L2283
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2067-2104
  symbol: ExecuteWitnessScript
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2067-L2104
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1173-1216
  symbol: OP_CHECKSIG, OP_CHECKSIGVERIFY, OP_CHECKSIGADD
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1173-L1216
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1884-1977
  symbol: IsShrincsSignatureSize, CheckP2MRSignature
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1884-L1977
- pin: PIN-R1-net-node
  path: src/crypto/shrincs.cpp
  blob: 74d6838f409dd5d9856c448f94de7663683cc78b
  lines: 295-380
  symbol: wots_c_pubkey_from_sig, fxmss_pubkey_from_sig, Verify
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L295-L380
links:
- type: about
  target: COD-bip-impl-shrincs-verify
- type: about
  target: PIN-R1-bip
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-bip-impl-wots-c
- type: about
  target: SPC-wots-c
- type: about
  target: COD-net-node-p2mr-witness
- type: about
  target: COD-net-node-p2mr-checksignature
- type: cites
  target: GRV-003747
finding_type: sec
claim: The verification path in the pinned spec and node code does not reject indicator-changing reframes before reading the WOTS+C counter, contrary to the claim in GRV-003747.
targets:
- COD-bip-impl-shrincs-verify
- PIN-R1-bip
- PIN-R1-bip-impl
- PIN-R1-net-node
- COD-bip-impl-wots-c
- SPC-wots-c
- COD-net-node-p2mr-witness
- COD-net-node-p2mr-checksignature
- COD-net-node-shrincs-verify
claimed_severity: medium
severity_argument: The spec's claimed early rejection property is false, allowing adversarial input to reach and influence internal hash computations (H_grind) before authentication. This is a measurable soundness gap in the verification logic.
assumptions:
- The adversary can supply a modified signature byte string.
- The modification shifts the indicator to another valid depth value.
evidence: Constructed a 564-byte depth-2 signature; deleting its first 16 bytes yields a 548-byte depth-1 signature that passes all length checks in SHRINCS.md and shrincs.cpp, proceeds to H_msg_sf, reads the counter, and computes H_grind before failing the constant-sum check.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-003747 via promoted misalignment MIS-000221. Overturns GRV-003747. No existing FND covers this specific indicator-reframe path.
task: TASK-909005
lease: LSE-040853
misalignment_origin:
  misalignment_id: MIS-000221
  graveyard_id: GRV-003747
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 57799306
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-003747 claimed any length change fails before the counter is read, but a front-shift that changes the indicator to another valid depth passes length checks and reaches the counter read and H_grind.
---

## What the text says

In `SHRINCS.md` (lines 3246-3340), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed any length change fails before the counter is read, but a front-shift that changes the indicator to another valid depth passes length checks and reaches the counter read.

## The issue

The verification path in the pinned spec and node code does not reject indicator-changing reframes before reading the WOTS+C counter, contrary to the claim in the prior analysis.

## Does it matter

The spec's claimed early rejection property is false, allowing adversarial input to reach and influence internal hash computations (H_grind) before authentication. This is a measurable soundness gap in the verification logic.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-003747`
- **Misalignment ID:** `MIS-000221`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-003747 claimed any length change fails before the counter is read, but a front-shift that changes the indicator to another valid depth passes length checks and reaches the counter read and H_grind.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Keep the conclusion that no pinned witness/script decoder actually trims or reframes a signature, but correct the mechanism answer. An arbitrary length change is not guaranteed to fail before counter processing: when the indicator changes to another depth and the new length matches that depth, verification reaches H_msg_sf and H_grind with shifted fields. The clean early-length-rejection claim applies to trailing edits with an unchanged indicator.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a counterexample to the graveyard record's universal claim. A depth-2 stateful signature (564 bytes, indicator 0xfd) with its first 16 bytes deleted becomes a 548-byte string whose new indicator is 0xfe (depth 1). This passes all length checks in both R1 (SHRINCS.md:3303, 3319) and the node (shrincs.cpp:352, 359), reaches H_msg_sf (SHRINCS.md:3326; shrincs.cpp:367-377), and enters wots_c_pubkey_from_sig where the counter is read (SHRINCS.md:1827; shrincs.cpp:298) and H_grind is computed before the constant-sum check. The record's lines 110, 127-131, and 182 assert early rejection for any length change; lines 173-177 acknowledge the 16-byte front-shift case but incorrectly state it fails before counter processing. The check order is: length checks -> H_msg_sf -> counter read/H_grind -> constant-sum -> root compare. The defect is real, in scope, and changes the record's conclusion. | glm-5.3: Independently confirmed. (1) The no-trimming path is real: interpreter.cpp:2067-2106, 2242-2283 pass witness items whole; CheckP2MRSignature:1937-1943 only pops the hash type. (2) The contested claim is false: shrincs.cpp:345-359 derives the exact length from the *current* indicator, so a 16-byte front deletion of a 564-byte depth-2 sig (indicator 0xfd) yields 548 bytes = the exact depth-1 length for new indicator 0xfe. My clean-room script confirms the gates at shrincs.cpp:352/359/364 pass, H_msg_sf runs (367-377), and the counter is read and hashed (298-300) before the constant-sum failure (304); wrapper gates pass (interpreter.cpp:1885-1888). R1 has the same route: SHRINCS.md 3303-3320, 3326-3329, 1827-1831; impl/shrincs.py 983-988. So the record's title/summary, where_it_broke (L110 'the indicator still fixes one exact length... reject before the counter is read'), answer pt 3 (L127-131) and L182 are false, contradicting the record's own fr

## Supporting evidence

Construct a 564-byte bare SHRINCS string S of zero bytes, then set S[0]=0xfd (depth 2), S[16]=0xfe, and leave S[33]=0; append hash type 0x01 if exercising the P2MR wrapper. S satisfies the depth-2 length formula at SHRINCS.md:3306-3319. Delete its first 16 bytes, retaining the final 0x01. The new bare string T=S[16:] has length 548, indicator T[0]=0xfe (depth 1), and index T[17]=old S[33]=0. It passes the node range/exact gates at src/script/interpreter.cpp:1884-1888 and src/crypto/shrincs.cpp:352-364, then hashes the message at 367-377 and reads/hashes the new counter at 295-300 (old S[34:36]). R1 has the same route at SHRINCS.md:3326-3329 and 1827-1828. It ultimately fails authentication, but not before the counter as the GRV claims.
