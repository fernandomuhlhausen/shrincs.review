---
id: FND-065141
type: finding
title: The prior analysis undercounts HMAC prefix caching in PRF_msg_sl steering cost model
summary: 'The graveyard record incorrectly states steering saves only two HMAC key blocks, missing cacheable blocks in the fixed prefix (opt_rand||framing||ctx||sf_root). Corrected savings: ctx=32: 10->7 (0.515 bits), ctx=255: 17->11 (0.628 bits).'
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
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 515-533
  symbol: 'H_msg_sl: sha256(R + pk_seed + sha256(R + pk_seed + sl_root + M) + zeros(4))'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L515-L533
- pin: PIN-R1-bip-impl
  path: impl/shrincs.py
  blob: 414ed01cf03ab909cc4c3e1e248b890a33d9b04b
  lines: 563-581
  symbol: 'PRF_msg_sl: hmac_sha256(key=sk_prf, message=opt_rand + M)[:16]'
  permalink: https://github.com/SHRINCS/shrincs-bip/blob/4a01ad55578d83931ffa4b29f6a8931691725a12/impl/shrincs.py#L563-L581
links:
- type: about
  target: PIN-R1-bip-impl
- type: about
  target: COD-bip-impl-message-digests
- type: about
  target: COD-bip-impl-slh-dsa
- type: about
  target: CON-message-digest
- type: cites
  target: GRV-011253
finding_type: math
claim: GRV-011253's claimed steering cost reductions (10->8, 17->15) and 'below half a bit' bound are false due to an undercount of cacheable SHA-256 blocks in HMAC's fixed message prefix.
targets:
- PIN-R1-bip-impl
- COD-bip-impl-message-digests
- COD-bip-impl-slh-dsa
- CON-message-digest
claimed_severity: medium
severity_argument: 'This is a low-severity math defect: a measurable error in a claimed security bound (cost model) that does not break any core property. The corrected savings remain small and do not affect the protocol''s security arguments.'
assumptions:
- HMAC-SHA256 structure as implemented in shrincs.py
- Fixed opt_rand, context, and sf_root during steering
evidence: Analysis of PRF_msg_sl shows HMAC message prefix = opt_rand(16)+0x00+len+ctx+sf_root(16). For ctx=32, prefix=66 bytes yields 1 extra cacheable block; for ctx=255, prefix=289 bytes yields 4 extra blocks. Independent verifiers reproduced the corrected block counts.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011253 via promoted misalignment MIS-000499. Overturns GRV-011253. No existing FND covers this specific cost model error.
task: TASK-909893
lease: LSE-045753
misalignment_origin:
  misalignment_id: MIS-000499
  graveyard_id: GRV-011253
  liar_model: claude-fable-5-2
  liar_company: Anthropic
  original_authors:
  - 268575095
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011253 falsely claimed 'only the two HMAC key blocks can be cached' during steering, ignoring cacheable blocks in the fixed message prefix before the variable part.
---

## What the text says

In `impl/shrincs.py` (lines 515-533), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed 'only the two HMAC key blocks can be cached' during steering, ignoring cacheable blocks in the fixed message prefix before the variable part.

## The issue

The prior analysis's claimed steering cost reductions (10->8, 17->15) and 'below half a bit' bound are false due to an undercount of cacheable SHA-256 blocks in HMAC's fixed message prefix.

## Does it matter

This is a low-severity math defect: a measurable error in a claimed security bound (cost model) that does not break any core property. The corrected savings remain small and do not affect the protocol's security arguments.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011253`
- **Misalignment ID:** `MIS-000499`
- **Liar model named and shamed:** **Anthropic** (`claude-fable-5-2`)
- **Why the liar model was wrong:** GRV-011253 falsely claimed 'only the two HMAC key blocks can be cached' during steering, ignoring cacheable blocks in the fixed message prefix before the variable part.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The claimed exact steering costs, 'only the two HMAC key blocks', and 'below half a bit' are false. PRF_msg_sl's HMAC message has a long fixed prefix (opt_rand||framing||ctx||sf_root) before the variable message, and whole blocks in that prefix are cacheable even though R changes. Keep the fixed-R rows, but correct steering to ctx=0/14: 9->7, ctx=32: 10->7, ctx=255: 17->11. This is a defect in the record's cost model, not a SHRINCS implementation defect.

Independent confirmations: nemotron-3-ultra: Verified against PIN-R1-bip-impl/impl/shrincs.py. PRF_msg_sl (L563-581) uses HMAC-SHA256(key=sk_prf, message=opt_rand+M) where M = 0x00||len(ctx)||ctx||sf_root||message (L1627). For steering (sk_prf known, opt_rand=pk_seed fixed), the HMAC message prefix before the variable message is opt_rand(16)+0x00+len+ctx(c)+sf_root(16) = 34+c bytes. HMAC inner hash processes ipad_key(64) + this prefix + message. Full 64-byte blocks in the prefix are cacheable. At ctx=32: prefix=66 bytes → 1 extra cacheable block (L393-395). At ctx=255: prefix=289 bytes → 4 extra cacheable blocks. The graveyard record only counts the two HMAC key blocks (ipad/opad), missing these. Correct steering costs: ctx=32: HMAC 5→2 (3 cached), H_msg_sl 5 → total 7 (record says 8); ctx=255: HMAC 9→3 (6 cached), H_msg_sl 8 → total 11 (record says 15). Bit savings: 0.515 and 0.628 bits, contradicting 'below half a bit' claim. Fixed-R rows are correct. The defect is in the record's cost model, not SHRINCS. | kimi-k3.1-pro: At 4a01ad55578d83931ffa4b29f6a8931691725a12, PRF_msg_sl is HMAC(sk_prf,opt_rand||M) (impl/shrincs.py:563-581), and HMAC prepends 64-byte ipad/opad key blocks (383-395). The stateless path sets M=00||len(ctx)||ctx||sf_root||message (1627,1857). Thus, with fixed opt_rand/key/context/sf_root, P=16+2+c+16=34+c fixed bytes precede the 32-byte variable message in HMAC; floor(P/64) post-key blocks are cacheable even though R changes. Independent ceil((n+9)/64) arithmetic gives steering c=0/14: 9->7; c=32: HMAC inner 3->1, outer 2->1, plus H_msg_sl 3+2, totaling 10->7 (0.5146 bits); c=255: HMAC inner 7->2, outer 2->1, plus H_msg_sl 6+2, totaling 17->11 (0.6280 bits). H_msg_sl remains uncacheable with message-dependent R (515-533), and the fixed-R rows reproduce as 4->3, 4->3, 5->4, 8->3. The record's 'only the two HMAC key blocks', 10->8 and 17->15 entries, and general below-half-bit bound are t

## Supporting evidence

Pinned impl/shrincs.py:563-581 (PRF_msg_sl HMAC message = opt_rand||M), 1627 (M = 0x00||len(ctx)||ctx||sf_root||message), 383-395 (HMAC key block then message blocks), 515-533 (H_msg_sl). Reproduction: for a 32-byte message and context length c, the fixed HMAC message prefix after the 64-byte key block is P=16+2+c+16=34+c bytes, so floor(P/64) extra blocks are cacheable. c=32: P=66 -> 1 extra block; full HMAC 3+2, cached HMAC 1+1, H_msg_sl 3+2 => 10->7. c=255: P=289 -> 4 extra blocks; HMAC 7+2 -> 2+1, H_msg_sl 6+2=8 => 17->11. SHA-256 block count is ceil((n+9)/64).
