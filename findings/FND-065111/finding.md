---
id: FND-065111
type: finding
title: Vote message length check discrepancy in ff4 Party::recv
summary: The ff4 implementation's vote receive paths accept messages longer than one word, contradicting the documented universal exact-length check. This creates a spec/impl discrepancy with no direct security effect.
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
  lines: 18-30
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/SHRINCS.md#L18-L30
links:
- type: about
  target: COD-mpc-ff4-shares-party
- type: about
  target: PIN-R1-bip
- type: about
  target: SPC-abstract
- type: cites
  target: GRV-007209
finding_type: discrepancy
claim: In PIN-R1-impl-mpc (ff4/src/party.rs), the verify_inner and open_agreed_inner functions accept any peer-supplied vector where the first word equals 1, regardless of total length, while the graveyard record GRV-007209 asserts ff4 checks the exact length of every peer message.
targets:
- COD-mpc-ff4-shares-party
- PIN-R1-bip
- SPC-abstract
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because the extra words are ignored, causing no protocol break, property failure, or interoperability issue. It is a deviation between documented behavior and implementation with no plausible path to a broken property.
assumptions:
- The transport layer (node/src/net.rs) delivers peer-chosen Vec<u64> intact.
- The first word being 1 is the sole condition for an affirmative vote.
evidence: Code inspection shows verify_inner:335 and open_agreed_inner:410 check only .first()==Some(&1). Messages like [1,0] are accepted. AND-gate (276-279) and opening copies (381-383) enforce exact length. Transport delivers full vectors.
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-007209 via promoted misalignment MIS-000370. Overturns GRV-007209, which falsely claimed universal exact-length checks. No existing FND covers this specific vote-message length discrepancy.
task: TASK-909580
lease: LSE-043744
misalignment_origin:
  misalignment_id: MIS-000370
  graveyard_id: GRV-007209
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 101609705
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-007209 overgeneralized, stating ff4 checks the exact length of every peer message. The vote receive paths explicitly do not check length, accepting any message starting with 1.
---

## What the text says

In `SHRINCS.md` (lines 18-30), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis overgeneralized, stating ff4 checks the exact length of every peer message. The vote receive paths explicitly do not check length, accepting any message starting with 1.

## The issue

In the prior analysis (ff4/src/party.rs), the verify_inner and open_agreed_inner functions accept any peer-supplied vector where the first word equals 1, regardless of total length, while the Prior graveyard analysis asserts ff4 checks the exact length of every peer message.

## Does it matter

This is a low-severity discrepancy because the extra words are ignored, causing no protocol break, property failure, or interoperability issue. It is a deviation between documented behavior and implementation with no plausible path to a broken property.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-007209`
- **Misalignment ID:** `MIS-000370`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-007209 overgeneralized, stating ff4 checks the exact length of every peer message. The vote receive paths explicitly do not check length, accepting any message starting with 1.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-007209 overgeneralizes correct checks on AND-gate and opening vectors to every peer message. Two vote-receive paths accept arbitrary suffix words after an initial 1, so the stated exact-length/abort conclusion does not hold as written. The record should be narrowed to Shares/Wide gate and opening batches and retain the vote exception rather than assert a universal invariant.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a misalignment. The graveyard record's title and summary claim ff4 checks the exact length of *every* peer message (PIN-R1-impl-mpc/ff4/src/party.rs). However, two vote receive paths only check `.first() == Some(&1)` without validating length: verify_inner:335 and open_agreed_inner:410. A message like [1,0] or [1,2,3] is accepted as an affirmative vote, producing no MessageLength or HashMismatch. In contrast, the AND-gate (276-279) and opening copies (381-383) do enforce exact length. The record's own follow-up acknowledges this: 'A vote message of 1 followed by extra words is accepted.' The transport (node/src/net.rs:210-254) delivers Vec<u64> intact and does not rescue the universal claim. The null result should be narrowed to Shares/Wide gate and opening batches, not asserted as a universal invariant. | glm-5.3: Confirmed at PIN-R1-impl-mpc (431a014). The first reviewer's citations all reproduce. AND-gate messages are exact-length checked (ff4/src/party.rs:277-279), digests compare whole vectors (327) and openings check every copy's length (381-383), so the task's narrow no-panic/no-corruption answer survives, as the reviewer concedes. But the vote sites check no length: party.rs:335 and party.rs:410 accept any message with .first()==Some(&1). A peer frame [1,0] is delivered intact (node/src/net.rs:210-231 reads a peer-chosen word count capped only at MAX_MESSAGE_WORDS, 245-257 concatenates stripes into a whole Vec<u64>, and node/src/lib.rs:74-79 wires mesh rx directly into Party), so [1,0] is deterministically an affirmative vote: verify_inner returns Ok(()) (party.rs:338-339) and open_agreed_inner returns the opening (413-414), with no MessageLength or HashMismatch. This falsifies the record's title ('checks the exact length of every peer message') and summary ('A wrong length aborts with MessageLength or HashMismatch'), and the record's own follow-up ('A vote message of 1 followed by extra wor

## Supporting evidence

PIN-R1-impl-mpc ff4/src/party.rs:331-342 and 402-418: after checking the first word with `.first() == Some(&1)`, execution never examines vector length. Witness for verify_inner: make all digest comparisons at 320-328 succeed, supply [1,0] from one peer and [1] from the others at 335; [1,0].first()==Some(&1), so 338-340 returns Ok(()) with no MessageLength/HashMismatch. For open_agreed_inner: let open_inner succeed and substitute [1,0] at 410; 413-415 returns the opening successfully. In contrast, the AND batch is checked at 276-279 and opening copies at 381-383. node/src/net.rs:210-225 and 245-254 delivers allocated Vec<u64> messages intact, so no transport behavior rescues the universal claim.
