---
id: FND-065286
type: finding
title: Signature cache eviction permits re-verification of valid signatures after policy rejection
summary: A policy-failing transaction caches valid signatures but not the full script. Bounded cache eviction can remove these entries, causing a witness-only retry to re-verify expensive signatures, contradicting the graveyard's 're-verifies nothing' claim.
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
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 1386-1390
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L1386-L1390
- pin: PIN-R1-net-node
  path: src/validation.cpp
  blob: eba2764918c84faf84d79da5546a1df8e25420a5
  lines: 2086-2140
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/validation.cpp#L2086-L2140
- pin: PIN-R1-net-node
  path: src/script/sigcache.cpp
  blob: 6319a2b97e14b7704b5197384759b321e2e286c3
  lines: 102-130
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/script/sigcache.cpp#L102-L130
links:
- type: about
  target: COD-net-node-p2mr-mempool-flags
- type: about
  target: PIN-R1-net-node
- type: about
  target: COD-net-node-p2mr-checksignature
- type: about
  target: SPC-net-node-p2mr-limits
- type: cites
  target: GRV-001951
finding_type: sec
claim: The bounded CuckooCache used for signature verification can evict entries via its insert() method. A transaction that fails policy checks will have its valid signatures cached but no script-execution cache entry. If those cached signatures are later evicted, a witness-only retry (same sighashes, new wtxid) will cause full re-verification of those signatures.
targets:
- COD-net-node-p2mr-mempool-flags
- PIN-R1-net-node
- COD-net-node-p2mr-checksignature
- SPC-net-node-p2mr-limits
claimed_severity: medium
severity_argument: This is a medium-severity defect because it constitutes a measurable loss of security margin (the caching guarantee) and creates a plausible denial-of-service vector where an adversary can force repeated expensive signature verifications by churning the cache, contrary to the spec's implied caching behavior.
assumptions:
- The signature cache operates at its default bounded size (16 MiB).
- An adversary can generate enough valid signatures to cause cache churn.
evidence: Code review shows policy checks run with cacheSigStore=true and cacheFullScriptStore=false, caching signatures but not full scripts on failure. The signature cache is a bounded CuckooCache where insert() can evict prior entries. GRV-001819 provides empirical measurements showing cache churn causing warm-to-cold probe cost increases after 49152 rejected spends.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-001951 via promoted misalignment MIS-000115. Overturns GRV-001951. Related to GRV-001819's cache measurement but constitutes a distinct defect.
task: TASK-908123
lease: LSE-037695
misalignment_origin:
  misalignment_id: MIS-000115
  graveyard_id: GRV-001951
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
  false_claim: GRV-001951 falsely claimed a witness-only retry 're-verifies nothing' because it assumed cached signatures would remain present, ignoring the bounded nature of the cache and the possibility of eviction.
---

## What the text says

In `src/validation.cpp` (lines 1386-1390), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed a witness-only retry 're-verifies nothing' because it assumed cached signatures would remain present, ignoring the bounded nature of the cache and the possibility of eviction.

## The issue

The bounded CuckooCache used for signature verification can evict entries via its insert() method. A transaction that fails policy checks will have its valid signatures cached but no script-execution cache entry. If those cached signatures are later evicted, a witness-only retry (same sighashes, new wtxid) will cause full re-verification of those signatures.

## Does it matter

This is a medium-severity defect because it constitutes a measurable loss of security margin (the caching guarantee) and creates a plausible denial-of-service vector where an adversary can force repeated expensive signature verifications by churning the cache, contrary to the spec's implied caching behavior.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-001951`
- **Misalignment ID:** `MIS-000115`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-001951 falsely claimed a witness-only retry 're-verifies nothing' because it assumed cached signatures would remain present, ignoring the bounded nature of the cache and the possibility of eviction.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

Narrow the null result: valid signature facts are cached soundly, but only while their bounded-cache entries survive. The claims that witness-only retries always avoid earlier signature verification and that a new sighash is necessary are unsupported; cache eviction and ordinary repeated script/sighash processing must be included in the residual-cost analysis.

Independent confirmations: nemotron-3-ultra: The graveyard record claims a witness-only retry 're-verifies nothing' because earlier valid signatures hit the flag-free signature cache. This is false: cuckoocache.h:390-446 shows insert() can evict prior entries (insert(x); contains(x,false) not guaranteed true). GRV-001819:117-132 measured this—49,152 rejected spends evicted 16,384 slots, returning probes from 33 ms (warm) to 89 ms (cold). validation.cpp:1147 runs PolicyScriptChecks with cacheSigStore=true, cacheFullScriptStore=false, so valid parts of rejected transactions populate the signature cache. validation.cpp:2087-2093 checks the script-execution cache first, but a policy failure never writes it (line 2136 requires cacheFullScriptStore && !pvChecks). Thus after eviction, a witness-only retry (new wtxid, same sighashes) misses the script-execution cache and re-verifies the earlier P-521/SHRINCS signatures. The record's cost analysis omits this eviction path; the first reviewer's narrowing is correct. | glm-5.3: Confirmed at PIN-R1-net-node (blob eba27649). The shared trace reproduces: policy passes cacheSigStore=true/cacheFullScriptStore=false (validation.cpp:1147), stops at the first failing input (2109-2134), writes the full-script cache only after full success (2136-2140), keyed on wtxid+flags (2087-2089); consensus is skipped on policy failure (1386-1390); the sigcache stores only verified facts, keyed key/msg/sig with no flags (sigcache.cpp:46-75, 89-130). But it is a bounded CuckooCache (sigcache.cpp:21-44; default 16 MiB = 524288 slots, sigcache.h:29-31, chainstatemanager_args.cpp:70-78) whose insert may evict entries (cuckoocache.h:384-397). The sighash never commits to other inputs' witnesses (interpreter.cpp:1598-1695), so a witness-only retry preserves inputs 1..N-1's cache keys yet misses after churn, with no script-cache entry (policy failure never wrote one; new wtxid anyway). GRV-001819.md:117-132, merged at the same pin/blobs, measured exactly this warm-to-cold eviction with 4915

## Supporting evidence

PIN-R1-net-node src/validation.cpp:1130-1154,1386-1390,2087-2140; src/script/sigcache.cpp:112-129; src/cuckoocache.h:390-446. Witness sequence: submit A with a valid P-521 first input and policy-failing final input, warming the first signature but no full-script entry. Insert enough other valid signatures (including via later-failing rejected transactions) to evict A's entry. Mutate only A's final failing signature, preserving its body and all earlier sighashes. A has a new wtxid, no script-cache entry, and its first P-521 verification runs again. Existing merged corroboration is /work/repo/graveyard/GRV-001819.md:117-132, whose probes returned from warm to cold cost after 49152 rejected spends churned 16384 slots.
