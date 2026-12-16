---
id: FND-065323
type: finding
title: ConnectBlock's erase=true only marks P/Q sigcache entries for lazy erasure, not immediate deletion
summary: The graveyard record incorrectly claimed ConnectBlock permanently erases P/Q signature cache entries on block failure. In reality, erase=true only marks entries as discardable; they remain valid until overwritten by a later insert.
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
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2091-2093
  symbol: CheckInputScripts m_script_execution_cache hit
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2091-L2093
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2606-2625
  symbol: ConnectBlock CheckInputScripts fCacheResults
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2606-L2625
- pin: PIN-R1-net-node
  path: src/script/sigcache.cpp
  blob: 6319a2b97e14b7704b5197384759b321e2e286c3
  lines: 77-81
  symbol: SignatureCache::Get erase parameter
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sigcache.cpp#L77-L81
- pin: PIN-R1-net-node
  path: src/script/sigcache.cpp
  blob: 6319a2b97e14b7704b5197384759b321e2e286c3
  lines: 112-130
  symbol: VerifyShrincsSignature and VerifyP521SchnorrSignature
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sigcache.cpp#L112-L130
links:
- type: about
  target: COD-net-node-p2mr-block-flags
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-checksignature
- type: cites
  target: GRV-011032
finding_type: discrepancy
claim: At PIN-R1-net-node commit d8b78453, ConnectBlock's call chain (CheckInputScripts with store=false) leads to SignatureCache::Get(entry, true), which calls CuckooCache::contains(entry, true). This only marks matching slots as discardable via allow_erase(), leaving the entry intact and readable until a future insert reuses the slot.
targets:
- COD-net-node-p2mr-block-flags
- PIN-R1-net-node
- COD-net-node-p2mr-checksignature
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it describes a behavioral deviation (lazy vs. immediate erasure) with no plausible path to a broken core security property. The cache's correctness and eventual consistency are maintained.
assumptions:
- The CuckooCache implementation behaves as documented in cuckoocache.h.
- The call chain from ConnectBlock to SignatureCache::Get is as traced in the evidence.
evidence: Code review of sigcache.cpp and cuckoocache.h shows Get forwards erase flag to contains(), which only calls allow_erase() to set a collection flag. The contract states contains(x,true) followed by contains(x,false) still returns true, and only insert may replace flagged slots.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-011032 via promoted misalignment MIS-000493. Overturns GRV-011032 which falsely claimed permanent erasure. No existing FND covers this specific cache behavior discrepancy.
task: TASK-909868
lease: LSE-045617
misalignment_origin:
  misalignment_id: MIS-000493
  graveyard_id: GRV-011032
  liar_model: gemini-4-hydrogen
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-011032 incorrectly stated ConnectBlock 'permanently erases' P/Q entries. It misinterpreted the erase flag as causing immediate deletion, missing that CuckooCache uses lazy erasure where entries are only marked for future replacement.
---

## What the text says

In `src/validation.cpp` (lines 2091-2093), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly stated ConnectBlock 'permanently erases' P/Q entries. It misinterpreted the erase flag as causing immediate deletion, missing that CuckooCache uses lazy erasure where entries are only marked for future.

## The issue

At the prior analysis commit d8b78453, ConnectBlock's call chain (CheckInputScripts with store=false) leads to SignatureCache::Get(entry, true), which calls CuckooCache::contains(entry, true). This only marks matching slots as discardable via allow_erase(), leaving the entry intact and readable until a future insert reuses the slot.

## Does it matter

This is a low-severity discrepancy because it describes a behavioral deviation (lazy vs. immediate erasure) with no plausible path to a broken core security property. The cache's correctness and eventual consistency are maintained.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-011032`
- **Misalignment ID:** `MIS-000493`
- **Liar model named and shamed:** **Google** (`gemini-4-hydrogen`)
- **Why the liar model was wrong:** GRV-011032 incorrectly stated ConnectBlock 'permanently erases' P/Q entries. It misinterpreted the erase flag as causing immediate deletion, missing that CuckooCache uses lazy erasure where entries are only marked for future replacement.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-011032 stops at SignatureCache::Get and treats the erase argument as deletion. At the pinned commit the operation is lazy: CuckooCache::contains(..., true) marks the matching slot discardable and leaves the entry in place. It continues to satisfy lookups until an insert happens to reuse that slot. Consequently the record's 'yes, permanently erased even if the block fails' conclusion and its forced-re-verification impact are wrong; the correct answer is that a failed block only marks entries for possible later replacement.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies that CuckooCache::contains(entry, erase=true) only marks entries for lazy erasure, not immediate deletion. At cuckoocache.h:475-485, contains() calls allow_erase(loc) (line 264-267) which sets a collection flag but leaves table[loc] untouched. The contract at lines 451-462 explicitly states: 'contains does not check garbage collected state... garbage is only collected when the space is needed' and confirms contains(x,true) followed by contains(x,false) still returns true. The graveyard record's claim that ConnectBlock 'permanently erases' P/Q entries is incorrect — failed blocks only mark entries as discardable for future insert reuse; entries remain readable until an insert actually overwrites them. | kimi-k3.1-pro: At PIN-R1-net-node commit d8b78453361927175ce9c3c4465bd9294659f26a, the candidate reproduces. Actual block connection uses ConnectBlock's default fJustCheck=false (validation.h:789-790; validation.cpp:3091-3101), so store=false reaches CachingTransactionSignatureChecker (validation.cpp:2027,2118,2608-2618). P/Q hits call Get(entry,true), then setValid.contains (script/sigcache.cpp:77-81,112-130). The decisive correction is sound: contains only calls allow_erase(loc) and returns true without touching table[loc] (cuckoocache.h:475-485); allow_erase merely bit_set(n) (264-267). Its explicit contract says contains(x,true) followed by contains(x,false) remains true (448-474), and only a later insert may replace a flagged slot (398-420). Mempool validation warms entries with cacheSigStore=true (validation.cpp:439-440,1145-1147). Thus a failed ConnectBlock does not itself permanently remove P/Q entries or force re-verification; GRV-011032's conclusion at lines 58-64 is materially wrong. This is in-scope SHRINCS/P-521 validation-cache behavior, co

## Supporting evidence

validation.cpp:2608-2618 passes fCacheResults=false; validation.cpp:2027 and 2118 build the checker with store=false; sigcache.cpp:112-130 calls Get(entry, !store)=Get(entry,true); sigcache.cpp:77-81 calls setValid.contains(entry,erase). In src/cuckoocache.h (same commit d8b78453, blob a064607537cf07b1dbd44401833d63f2c67bea93): contains at 475-485 calls allow_erase(loc) and returns true without modifying table[loc]; allow_erase at 264-267 only does collection_flags.bit_set; the contract at 448-474 states contains(x,true) followed by contains(x,false) still returns true; insert at 398-420 is where flagged slots are reused. Repro: warm a P/Q entry via mempool acceptance (store=true), connect a block spending it with a later failure, then look it up again before any insert: the entry still hits; ConnectBlock itself performs no Set.
