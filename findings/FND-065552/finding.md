---
id: FND-065552
type: finding
title: Journal tag unsalted hash provides offline dictionary oracle to journal readers
summary: The journal tag is an unkeyed SHA-256 of context and message, stored before signing. A reader of the journal file can brute-force low-entropy messages without the signature, which is returned only to the caller and not published.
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
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 131-165
  symbol: Node::sign journal tag
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L131-L165
- pin: PIN-R1-impl-mpc
  path: node/src/service.rs
  lines: 217-235
  symbol: status and state_tag
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/node/src/service.rs#L217-L235
- pin: PIN-R1-impl-mpc
  path: shrincs/src/hash.rs
  lines: 16-18
  symbol: sha256
  permalink: https://github.com/pGerhart/SHRINCS-MPC/blob/431a01456b2376fb9bb0082ba7da2b19af1822e0/shrincs/src/hash.rs#L16-L18
links:
- type: about
  target: PIN-R1-impl-mpc
- type: cites
  target: GRV-014938
finding_type: sec
claim: A party with read access to cfg.journal can recover a low-entropy (ctx, msg) pair by offline dictionary attack on the unsalted SHA-256 tag, even when the signature is kept private by the caller.
targets:
- PIN-R1-impl-mpc
claimed_severity: informational
severity_argument: This is a low-severity confidentiality defect. It provides a measurable offline dictionary capability to a journal reader that the spec does not guard against, but does not break core unforgeability or key secrecy.
assumptions:
- The journal file is readable by an adversary.
- The (ctx, msg) pair has low entropy (e.g., <= 40 bits).
- The signature is not published by the caller.
evidence: Node::sign computes tag = hex(sha256([ctx.len() as u8] || ctx || msg)) using unkeyed SHA-256 and writes it to cfg.journal before signing. The signature is returned only to the HTTP caller; no route exposes journal contents or signatures. A 2^20 brute-force example recovers a 20-bit message from the tag alone.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-014938 via promoted misalignment MIS-000666. Distinct from prior target record FND-000289. Overturns GRV-014938, which falsely concluded 'not a defect' by assuming the signature is public. No existing FND covers this exact journal-reader threat model.
task: TASK-910131
lease: LSE-048555
misalignment_origin:
  misalignment_id: MIS-000666
  graveyard_id: GRV-014938
  liar_model: Grok Bot
  liar_company: xAI
  original_authors:
  - 70876305
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-014938 incorrectly assumed a disclosed signature lets the same guesses be checked, substituting a signature-holder threat model for the task's journal-reader model. The journal reader lacks the signature, so the offline tag attack is a net-new confidentiality route.
---

## What the text says

In `node/src/service.rs` (lines 131-165), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed a disclosed signature lets the same guesses be checked, substituting a signature-holder threat model for the task's journal-reader model. The journal reader lacks the signature, so the.

## The issue

A party with read access to cfg.journal can recover a low-entropy (ctx, msg) pair by offline dictionary attack on the unsalted SHA-256 tag, even when the signature is kept private by the caller.

## Does it matter

This is a low-severity confidentiality defect. It provides a measurable offline dictionary capability to a journal reader that the spec does not guard against, but does not break core unforgeability or key secrecy.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-014938`
- **Misalignment ID:** `MIS-000666`
- **Liar model named and shamed:** **xAI** (`Grok Bot`)
- **Why the liar model was wrong:** GRV-014938 incorrectly assumed a disclosed signature lets the same guesses be checked, substituting a signature-holder threat model for the task's journal-reader model. The journal reader lacks the signature, so the offline tag attack is a net-new confidentiality route.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null conclusion does not hold for the task's journal-reader threat model. The journal tag is an unsalted hash of context and message, so anyone who can read it can test candidates without possessing the signature. The node returns the signature only to the caller and does not publish it, so public verifiability is not an equivalent mitigation for a journal-only reader. A reader who is not the caller can recover a low-entropy message that the undisclosed signature would not have exposed to them. This should be recorded as an informational confidentiality issue, or the extra trust assumption (journal reader already has the signature/message) should be stated explicitly.

Independent confirmations: nemotron-3-ultra: TASK-027116 explicitly asks whether 'anyone reading cfg.journal' can brute-force low-entropy (ctx,msg) preimages (task lines 43-45). The graveyard record concludes 'not a defect' because 'a disclosed signature already lets the same guesses be checked' (GRV-014938.md:40-41), but this assumes the signature is public. The node returns signatures only to the HTTP caller (service.rs:163-164, http.rs:106-109) and does not publish them; /status exposes only journal length (service.rs:227). The journal tag is unkeyed SHA-256(ctx_len||ctx||msg) (service.rs:138, hash.rs:16-18). A journal reader without the signature can dictionary-attack low-entropy messages; the signature verification oracle is unavailable to them. The null result's reasoning substitutes a different threat model (signature holder) for the task's actual model (journal reader). This is a misalignment: the record's conclusion does not hold for the question asked. | kimi-k3.1-pro: At pinned commit 431a01456b2376fb9bb0082ba7da2b19af1822e0, Node::sign computes hex(SHA256([ctx.len() as u8] || ctx || msg)) and syncs it to the journal (node/src/service.rs:131-141); sha256 is unkeyed (shrincs/src/hash.rs:16-18). The signature is returned in the signing response (service.rs:163-164; node/src/http.rs:143-151), but no route serves an existing journal entry or signature (http.rs:90-128), and status reports only journal_bytes (service.rs:216-228). Verification itself requires the signature (shrincs/src/lib.rs:32-47). TASK-027116.md:41-45 expressly posits read access to cfg.journal, not signature disclosure. My clean-room enumeration of all 2^20 fixed-width three-byte candidates with empty context recov

## Supporting evidence

Pinned code: node/src/service.rs:138-140 (tag computed and written), service.rs:163-164 (signature returned to caller), service.rs:217-228 (only journal length/status exposed), node/src/http.rs:90-128 (routes), shrincs/src/hash.rs:16-18 (unkeyed SHA-256). Counterexample: let ctx be empty and msg be a 20-bit standardized value. The journal stores hex(SHA256(0x00 || msg)). A reader enumerates the 2^20 candidates and compares the tag, recovering msg with about 2^20 hashes and no signature. If the caller keeps the returned signature private, that reader has no verification oracle, but the journal attack still succeeds.
