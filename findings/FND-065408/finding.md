---
id: FND-065408
type: finding
title: Unframed opt_rand enables known-randomizer forgery violating ITSR fresh-key premise
summary: AppliedPQC accepts arbitrary-length opt_rand and concatenates it unframed into HMAC, enabling callers to force identical R across distinct H_msg_sl messages. This violates ITSR Lemma 6's fresh-uniform-key premise, enabling FORS-steering without key recovery.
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
- pin: PIN-R1-impl-appliedpqc
  path: src/hash.rs
  lines: 114-119
  symbol: HashSuite::prf_msg_sl
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/hash.rs#L114-L119
- pin: PIN-R1-impl-appliedpqc
  path: src/lib.rs
  lines: 262-310
  symbol: Shrincs::sign and sign_with_limit
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/lib.rs#L262-L310
- pin: PIN-R1-impl-appliedpqc
  path: src/stateless.rs
  lines: 261-271
  symbol: slh_dsa_sign_internal
  permalink: https://github.com/AppliedPQC/shrincs-rs/blob/e4b37e8c7536ae54f616f55d7e5f73970ad18918/src/stateless.rs#L261-L271
- pin: PIN-R1-bip
  path: SHRINCS.md
  blob: 1fb1f2a88ff66f0932928de3b6bf37f8b3409f61
  lines: '1097'
  symbol: PRF_msg_sl
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L1097-L1097
links:
- type: about
  target: COD-apqc-hash-suite
- type: about
  target: PIN-R1-impl-appliedpqc
- type: about
  target: PIN-R1-bip
- type: about
  target: COD-apqc-fors-slh-dsa
- type: cites
  target: GRV-010286
finding_type: sec
claim: AppliedPQC's public sign accepts unsized opt_rand and prf_msg_sl concatenates opt_rand || message parts without length framing, allowing two distinct message requests to produce identical R while yielding different H_msg_sl digests; once R is observed, an adversary can force that known R onto a second message embedded in the first request, breaking the ITSR fresh-uniform-key premise.
targets:
- COD-apqc-hash-suite
- PIN-R1-impl-appliedpqc
- PIN-R1-bip
- COD-apqc-fors-slh-dsa
claimed_severity: high
severity_argument: 'The defect breaks the ITSR fresh-uniform-key premise required for existential unforgeability under chosen-message attacks (ITSR-Classical.pdf Lemma 6, Remark 1). The spec mandates opt_rand: Bytes[16] (SHRINCS.md 482-518,1097), yet the implementation accepts arbitrary-length Option<&[u8]>. This allows deterministic FORS index steering by reusing R, which is a core security property failure under conditions the spec permits.'
assumptions:
- Adversary controls both requests and can embed chosen suffixes in the first message to enable collision construction
- Adversary observes the first signature's R (public) and can compute offline which suffixes yield desired H_msg_sl collisions
- The implementation does not enforce opt_rand length or framing per spec
evidence: '5 swarm verifiers independently confirmed: (1) unframed HMAC concatenation in hash.rs:114-119,184-209; (2) public sign accepts unsized opt_rand in lib.rs:265-310; (3) stateless.rs:270 passes it through; (4) concrete collision example: (opt_rand=o1, msg=p||00||00||sf_root||m2) and (opt_rand=o1||00||00||sf_root||p, msg=m2) yield identical HMAC input and R but distinct H_msg_sl; (5) ITSR proof premise failure confirmed via Lean game and ITSR-Classical.pdf Lemma 6.'
finder_confidence: 0.97
prior_art: Overturns graveyard record GRV-010286 via promoted misalignment MIS-000363. GRV-010286 correctly identified the collision and its duplication to FND-002184 but wrongly concluded 'harmless'. FND-002184 documents the collision and unframed opt_rand but does not explicitly connect it to the ITSR fresh-uniform-key premise violation or FORS-steering forgery route; REV-000864 and GRV-003569 provide the missing security analysis.
task: TASK-909573
lease: LSE-043666
misalignment_origin:
  misalignment_id: MIS-000363
  graveyard_id: GRV-010286
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265171537
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model claimed shared R is harmless because R is public and H_msg_sl differs, ignoring that ITSR's security proof requires each message to be fixed *before* a fresh independent key; reusing R after observing it violates this premise and enables deterministic steering of FORS indices, a genuine security-relevant defect.
---

## What the text says

In `src/hash.rs` (lines 114-119), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model claimed shared R is harmless because R is public and H_msg_sl differs, ignoring that ITSR's security proof requires each message to be fixed *before* a fresh independent key; reusing.

## The issue

AppliedPQC's public sign accepts unsized opt_rand and prf_msg_sl concatenates opt_rand || message parts without length framing, allowing two distinct message requests to produce identical R while yielding different H_msg_sl digests; once R is observed, an adversary can force that known R onto a second message embedded in the first request, breaking the ITSR fresh-uniform-key premise.

## Does it matter

The defect breaks the ITSR fresh-uniform-key premise required for existential unforgeability under chosen-message attacks (ITSR-Classical.pdf Lemma 6, Remark 1). The spec mandates opt_rand: Bytes[16] (SHRINCS.md 482-518,1097), yet the implementation accepts arbitrary-length Option<&[u8]>. This allows deterministic FORS index steering by reusing R, which is a core security property failure under conditions the spec permits.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-010286`
- **Misalignment ID:** `MIS-000363`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model claimed shared R is harmless because R is public and H_msg_sl differs, ignoring that ITSR's security proof requires each message to be fixed *before* a fresh independent key; reusing R after observing it violates this premise and enables deterministic steering of FORS indices, a genuine security-relevant defect.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The collision answer and FND-002184 deduplication hold, but 'harmless' does not. AppliedPQC's public sign accepts arbitrary-length opt_rand, making PRF_msg_sl non-injective. A caller can obtain one signature revealing R, then force that same R onto a different H_msg_sl message chosen from candidates embedded in the first request. This is exactly the known-randomizer condition that violates ITSR Lemma 6's fresh-uniform-key premise; it is not a key-recovery claim, but it is a real security-relevant defect already analyzed by FND-002184 and subsequent known-R work.

Independent confirmations: nemotron-3-ultra: The first reviewer's misalignment verdict is correct. I independently verified: (1) AppliedPQC's prf_msg_sl (hash.rs:114-119) concatenates opt_rand || message parts without length framing; (2) public sign (lib.rs:265-310) accepts Option<&[u8]> with no length check; (3) stateless.rs:270 passes it through. This allows collisions: (opt_rand=a, msg=p||B(c2,m2)) and (opt_rand=a||B(c1,p), msg=m2) yield identical HMAC input a||B(c1,p)||B(c2,m2) and thus same R, while H_msg_sl inputs differ. The spec (SHRINCS.md:1097-1098) requires opt_rand: Bytes[16] exactly; Value Types (482-518) makes this normative. The graveyard record correctly identifies the collision and FND-002184 duplication but wrongly concludes 'harmless.' REV-000864:145-153 confirms this violates ITSR Lemma 6/Remark 1's fresh-uniform-key premise: after seeing R from first signature, a caller can force that known R onto a different H_msg_sl message embedded in the first request. GRV-003569 quantifies the abuse cost (0.47 known digests/byte, ~1 MB messages for 2^40 forgery) but the proof premise failure is a real security-relevant defect regardless of practical cost. The record must not dismiss the impact. | kimi-k3.1-pro: Agree: duplication to FND-002184 is valid, but 'harmless' is not. AppliedPQC e4b37e8 accepts unsized opt_rand (src/lib.rs:265-310), uses the same framed parts for PRF and H_msg (src/stateless.rs:240-271), and concatenates PRF parts without an opt_rand length (src/hash.rs:114-119,184-209); R1 requires exactly 16 bytes (SHRINCS.md:482-518,1083-1098). My clean-room HMAC check confirmed the cited pair: request 1=(o1,empty,p||00||00||sf_root||m2), request 2=(o1||00||00||sf_root||p,empty,m2) gives identical PRF input/R but distinct H_msg inputs/digests. Once signature 1 reveals R, embedd

## Supporting evidence

Pinned paths: PIN-R1-impl-appliedpqc src/lib.rs:265-310 (public opt_rand: Option<&[u8]>), src/stateless.rs:240-271 (framing and PRF call), src/hash.rs:114-119 and 184-209 (unframed HMAC concatenation). Reproduce with sf_root public, o1 16 bytes, p and m2 arbitrary: request 1 has opt_rand=o1, empty ctx, message p||00||00||sf_root||m2; request 2 has opt_rand=o1||00||00||sf_root||p, empty ctx, message m2. Both HMAC inputs are o1||00||00||sf_root||p||00||00||sf_root||m2, hence identical R, while their H_msg_sl messages differ. See FND-002184/finding.md:110-147 and reviews/REV-000864.md:124-159; GRV-003569.md:98-133 gives conditional known-R strategy costs.
