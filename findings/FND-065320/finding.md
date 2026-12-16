---
id: FND-065320
type: finding
title: Signature cache hit not consumed after one mutated block, enabling repeated uncached script execution
summary: The graveyard record incorrectly claimed a signature cache hit is consumed after one use in ConnectBlock. The cache uses lazy garbage collection; entries persist across multiple mutated block variants, allowing repeated uncached script execution until cache pressure evicts them.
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
  lines: 2087-2093
  symbol: 'CheckInputScripts (script execution cache key: wtxid and flags)'
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2087-L2093
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2606-2619
  symbol: Chainstate::ConnectBlock (fCacheResults = fJustCheck)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2606-L2619
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 821-828
  symbol: MemPoolAccept::PreChecks (txn-same-nonwitness-data-in-mempool)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L821-L828
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 1597-1696
  symbol: SignatureHashSchnorr
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L1597-L1696
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2245-2284
  symbol: VerifyWitnessProgram (P2MR branch, leaf version 0xc2)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2245-L2284
- pin: PIN-R1-net-node
  path: src/script/interpreter.cpp
  blob: 2f3989308d270872db9e1c869b9084d232eb8925
  lines: 2067-2105
  symbol: ExecuteWitnessScript
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/interpreter.cpp#L2067-L2105
- pin: PIN-R1-net-node
  path: src/script/sigcache.cpp
  blob: 6319a2b97e14b7704b5197384759b321e2e286c3
  lines: 58-130
  symbol: ComputeEntryShrincs; SignatureCache::Get; CachingTransactionSignatureChecker::Verify*
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sigcache.cpp#L58-L130
- pin: PIN-R1-net-node
  path: src/policy/policy.cpp
  blob: 5b73ce16ea5c0997fbb3f04a478d46bb83a5b9b1
  lines: 321-341
  symbol: IsWitnessStandard (P2MR limits)
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.cpp#L321-L341
links:
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-witness
- type: about
  target: COD-net-node-p2mr-policy
- type: about
  target: COD-net-node-p2mr-block-flags
- type: cites
  target: GRV-008956
finding_type: discrepancy
claim: In ConnectBlock with fCacheResults=false, CachingTransactionSignatureChecker::Verify* methods call Get(entry, true), which delegates to CuckooCache::contains with erase=true. This only marks entries for lazy garbage collection; subsequent contains() calls return true until an insertion reclaims the slot. A block producer can create successive mutated variants (different wtxid, same signatures) across competing branches, each missing the script cache but hitting the signature cache repeatedly.
targets:
- PIN-R1-net-node
- COD-net-node-p2mr-witness
- COD-net-node-p2mr-policy
- COD-net-node-p2mr-block-flags
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it corrects a false bound in the analysis but does not create a new security defect. The core security property (signature verification) remains intact, and the performance impact is bounded by cache eviction.
assumptions:
- The CuckooCache implementation behaves as documented in src/cuckoocache.h
- Block producers can create multiple mutated variants of a transaction with different wtxids but identical signatures
- No signature cache inserts occur during ConnectBlock (store=false)
evidence: Code inspection shows sigcache.cpp:77-81 calls Get(entry, !store) with store=false in ConnectBlock, delegating to CuckooCache::contains with erase=true. cuckoocache.h:475-485 shows contains only marks entries for GC; cuckoocache.h:451-462 documents that contains(x,true) then contains(x,false) still returns true. validation.cpp:2087-2093 shows script cache keyed by wtxid, so mutated variants miss it.
finder_confidence: 0.95
prior_art: 'Overturns graveyard record GRV-008956 via promoted misalignment MIS-000412. Overturns GRV-008956 which falsely claimed ''a hit erases its entry: one cheap re-check per mutated input, not repeated ones''. No existing FND covers this specific cache behavior discrepancy.'
task: TASK-909682
lease: LSE-044555
misalignment_origin:
  misalignment_id: MIS-000412
  graveyard_id: GRV-008956
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 268692142
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly interpreted CuckooCache::contains with erase=true as immediate removal. In reality, it only marks entries for lazy garbage collection; entries remain accessible until cache pressure triggers reclamation, allowing repeated hits across multiple mutated block variants.
---

## What the text says

In `src/validation.cpp` (lines 2087-2093), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly interpreted CuckooCache::contains with erase=true as immediate removal. In reality, it only marks entries for lazy garbage collection; entries remain accessible until cache pressure triggers reclamation, allowing repeated hits.

## The issue

In ConnectBlock with fCacheResults=false, CachingTransactionSignatureChecker::Verify* methods call Get(entry, true), which delegates to CuckooCache::contains with erase=true. This only marks entries for lazy garbage collection; subsequent contains() calls return true until an insertion reclaims the slot. A block producer can create successive mutated variants (different wtxid, same signatures) across competing branches, each missing the script cache but hitting the signature cache repeatedly.

## Does it matter

This is a low-severity discrepancy because it corrects a false bound in the analysis but does not create a new security defect. The core security property (signature verification) remains intact, and the performance impact is bounded by cache eviction.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008956`
- **Misalignment ID:** `MIS-000412`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model incorrectly interpreted CuckooCache::contains with erase=true as immediate removal. In reality, it only marks entries for lazy garbage collection; entries remain accessible until cache pressure triggers reclamation, allowing repeated hits across multiple mutated block variants.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The null result incorrectly turns lazy cache invalidation into an immediate one-shot bound. A block producer can cause repeated uncached script execution with signature-cache hits across successive mutated variants/reconnections; only eventual cache reclamation bounds this. The narrow observation that full SHRINCS/P-521 verification is still skipped remains correct.

Independent confirmations: nemotron-3-ultra: The candidate reviewer correctly identifies that CuckooCache::contains with erase=true only marks entries for lazy garbage collection (src/cuckoocache.h:475-485, 264-267). The entry remains in the table and subsequent contains() calls still return true until an insertion reclaims the space (explicitly documented at src/cuckoocache.h:451-462). The graveyard record's claim that 'a hit erases its entry: one cheap re-check per mutated input, not repeated ones' (GRV-008956.md:137-139) is false. A block producer can create successive mutated variants (different wtxid, same signatures) across competing branches, each missing the wtxid-keyed script cache (validation.cpp:2091) but hitting the signature cache (sigcache.cpp:106,116,126) repeatedly until cache pressure evicts the entry. This changes the record's conclusion about the once-only bound. | glm-5.3: Independently confirmed at PIN-R1-net-node (d8b7845; blobs match front matter). The record's mechanism is right: SignatureHashSchnorr takes only the annex hash from the witness plus tapleaf/key_version/codeseparator (src/script/interpreter.cpp:1660-1693), so a dropped-item mutation keeps every sigcache entry; the script cache key is wtxid+flags (src/validation.cpp:2087-2093); same-txid relay is refused (src/validation.cpp:824-828); ConnectBlock sets fCacheResults=fJustCheck (src/validation.cpp:2606-2619). But the once-only claim is false: with store=false the Caching*Verify methods call Get(entry,true) (src/script/sigcache.cpp:77-81,102-130), delegating to CuckooCache::contains; allow_erase only sets a GC bit (src/cuckoocache.h:264-267) and contains never consults it (src/cuckoocache.h:475-485). The header's own doc (src/cuckoocache.h:451-464) states contains(x,true) then contains(x,false) always returns true; removal happens only when an insert reclaims the slot. Block connection does no sigcache inserts (Set only when store), so successive mutations (new wtxid, same sigs) in competing blocks/reorgs each m

## Supporting evidence

PIN-R1-net-node: src/validation.cpp:2087-2093 keys the script cache by wtxid; :2606-2619 makes storage false when connecting; src/script/sigcache.cpp:77-81 and :102-129 map !store to erase=true. src/cuckoocache.h:448-485 explicitly says contains(x,true) marks garbage-collect state and a following contains(x,false) still returns true; removal happens only when space is needed. Reproduce statically or with successive valid alternate branches rooted before the same spent output: relay the original once, then give each branch a new byte in an OP_DROPped 0xc2 stack item, leaving txid, sighash, keys and signatures unchanged. With no intervening reclamation, every distinct wtxid misses validation.cpp:2091 while every identical signature entry returns true at sigcache.cpp:80.
