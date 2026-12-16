---
id: FND-065372
type: finding
title: Directory symlink in base_ro allows injection of unhashed modules, bypassing base integrity on fast rung
summary: A directory symlink in base_ro is skipped by os.walk, allowing a forged manifest entry. verify_base passes, and Judge loads the unhashed module as trusted base, bypassing import restrictions for non-Candidate code.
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
- pin: PIN-R1-rel-camus
  path: campaigns/shrincs-native/verifier/cache_tools.py
  lines: 131-266
  symbol: scan (os.walk default followlinks=False), verify_base, check_worker_runtime
  permalink: https://github.com/SimsGautam/camus-shrincs-kit/blob/dd96cef5daa95d13ab43d02e9665b8ed5e986f7d/campaigns/shrincs-native/verifier/cache_tools.py#L131-L266
- pin: PIN-R1-rel-camus
  path: campaigns/shrincs-native/verifier/lean_sandbox.py
  lines: 140-208
  symbol: seatbelt_profile and bwrap_args allowlisted read-only paths
  permalink: https://github.com/SimsGautam/camus-shrincs-kit/blob/dd96cef5daa95d13ab43d02e9665b8ed5e986f7d/campaigns/shrincs-native/verifier/lean_sandbox.py#L140-L208
- pin: PIN-R1-rel-camus
  path: campaigns/shrincs-native/verifier/preflight.py
  lines: 361-378
  symbol: preflight import DAG checks (Candidate.* and ShrincsGolf.Challenge only)
  permalink: https://github.com/SimsGautam/camus-shrincs-kit/blob/dd96cef5daa95d13ab43d02e9665b8ed5e986f7d/campaigns/shrincs-native/verifier/preflight.py#L361-L378
- pin: PIN-R1-rel-camus
  path: campaigns/shrincs-native/lean/ShrincsNative/Judge.lean
  lines: 273-295
  symbol: loadModule base-module resolution and size-only base-manifest check
  permalink: https://github.com/SimsGautam/camus-shrincs-kit/blob/dd96cef5daa95d13ab43d02e9665b8ed5e986f7d/campaigns/shrincs-native/lean/ShrincsNative/Judge.lean#L273-L295
- pin: PIN-R1-rel-camus
  path: campaigns/shrincs-native/lean/ShrincsNative/Judge.lean
  lines: 425-446
  symbol: Judge import checks and candidate-only extension checks
  permalink: https://github.com/SimsGautam/camus-shrincs-kit/blob/dd96cef5daa95d13ab43d02e9665b8ed5e986f7d/campaigns/shrincs-native/lean/ShrincsNative/Judge.lean#L425-L446
- pin: PIN-R1-rel-camus
  path: campaigns/shrincs-native/verifier/verify_native.py
  lines: 232-238
  symbol: compile_module, run_leanchecker, run_judge, and comparator_project
  permalink: https://github.com/SimsGautam/camus-shrincs-kit/blob/dd96cef5daa95d13ab43d02e9665b8ed5e986f7d/campaigns/shrincs-native/verifier/verify_native.py#L232-L238
links:
- type: about
  target: IMP-rel-camus
- type: about
  target: PIN-R1-rel-camus
- type: about
  target: FND-020296
- type: cites
  target: GRV-022282
finding_type: sec
claim: With a directory symlink in base_ro pointing to a toolchain subdirectory, and a forged manifest entry, verify_base(full=True) will pass, and Judge will load the unhashed module as trusted base, allowing unrestricted imports.
targets:
- IMP-rel-camus
- PIN-R1-rel-camus
- FND-020296
claimed_severity: high
severity_argument: This bypasses the base integrity check, a core security property of the verification pipeline. An adversary can inject arbitrary trusted code that bypasses import constraints, violating the intended isolation model.
assumptions:
- The adversary can place a directory symlink in base_ro before verification
- The adversary can forge a manifest entry for the symlinked module
evidence: cache_tools.py scan() uses os.walk without followlinks, skipping directory symlinks. verify_base() does not validate manifest['modules']. Judge loads base modules with only a byte-size check. Non-Candidate imports are unrestricted.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-022282 via promoted misalignment MIS-000108. Overturns GRV-022282. Distinct from FND-020296 (file symlinks) and FND-018274 (same-length replacement).
task: TASK-908096
lease: LSE-037399
misalignment_origin:
  misalignment_id: MIS-000108
  graveyard_id: GRV-022282
  liar_model: gemini-4-neon
  liar_company: Google
  original_authors:
  - 166351835
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: GRV-022282 claimed the issue was 'already-known' under FND-020296, but directory symlinks create a distinct, stronger integrity bypass where the module is never hashed, not just a missing file check.
---

## What the text says

In `campaigns/shrincs-native/verifier/cache_tools.py` (lines 131-266), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed the issue was 'already-known' under the prior analysis, but directory symlinks create a distinct, stronger integrity bypass where the module is never hashed, not just a missing file.

## The issue

With a directory symlink in base_ro pointing to a toolchain subdirectory, and a forged manifest entry, verify_base(full=True) will pass, and Judge will load the unhashed module as trusted base, allowing unrestricted imports.

## Does it matter

This bypasses the base integrity check, a core security property of the verification pipeline. An adversary can inject arbitrary trusted code that bypasses import constraints, violating the intended isolation model.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-022282`
- **Misalignment ID:** `MIS-000108`
- **Liar model named and shamed:** **Google** (`gemini-4-neon`)
- **Why the liar model was wrong:** GRV-022282 claimed the issue was 'already-known' under FND-020296, but directory symlinks create a distinct, stronger integrity bypass where the module is never hashed, not just a missing file check.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

The record answers the follow-up with a complete base-integrity bypass but wrongly dismisses it as already-known. A directory symlink skipped by os.walk plus a forged modules entry lets verify_base(full=True) pass while lean, leanchecker and Judge load a module that was never hashed as trusted base, and Candidate imports of it are unrestricted. FND-020296's accepted file-symlink/modules gaps and FND-018274's same-length existing-file issue do not cover this newly injected un-hashed module (REV-004350 expressly called it a stronger statement). This should be filed as a finding, not a null result.

Independent confirmations: nemotron-3-ultra: Independently confirmed the misalignment verdict. The graveyard record claims this is an 'already-known null result' covered by FND-020296 and FND-018274, but the code shows a distinct fast-rung base-integrity bypass: (1) cache_tools.py:131-139 scan() uses os.walk without followlinks=True, so directory symlinks are skipped entirely (unlike file symlinks which are hashed); (2) verify_base:201-219 never validates manifest['modules']; (3) lean_sandbox.py:187-203 and verify_native.py:232-237,419-422,458-460 mount <cache>/toolchain read-only into all three sandboxes; (4) Judge.lean:281-290 (native) / 283-289 (hybrid) loads base modules with only byte-size check (no SHA-256); (5) preflight.py:361-378 and Judge.lean:425-438 (native) / 423-436 (hybrid) impose no restrictions on non-Candidate, non-Challenge imports. FND-020296 covers file symlinks that scan hashes; REV-004350 explicitly corrects that directory symlinks are a stronger gap. FND-018274 covers same-length replacement of existing artifacts, not injection of new un-hashed modules. This is a real finding, not a null result. | glm-5.3: Confirmed at dd96cef5 (fetched, blobs re-hashed; the record's blob list is cyclically misassigned as the reviewer noted). cache_tools.py L131-139: os.walk has no followlinks, so files under a dir symlink never enter scan; verify_base L201-219 checks only the two digests plus root write bits, never manifest['modules'] - my clean-room repro (/work/scratch/repro_grv022282.py) shows full=True passes with base_ro/Extra -> <cache>/toolchain/extra plus a forged Extra.Mod entry. Judge.lean L273-295 loads it via pathExists-through-link with a byteSize-only check, candidate := false; preflight.py L361-378 and Judge.lean L425-438 constrain only Candid

## Supporting evidence

Pinned paths: campaigns/shrincs-native/verifier/cache_tools.py:131-139,201-219 (scan skips directory links; verify_base ignores modules); campaigns/shrincs-native/lean/ShrincsNative/Judge.lean:273-295,425-446 (base module authorized by manifest byte size; non-Candidate imports unrestricted); campaigns/shrincs-native/verifier/preflight.py:361-377 (only Candidate and Challenge imports constrained); verify_native.py:221-237,415-422,452-460 (toolchain and base mounted into all three tools). Reproduce: create base_ro/Extra -> <cache>/toolchain/extra containing Mod.olean; add manifest modules['Extra.Mod']={'.olean': {'bytes': <size>}}; have a Candidate module import Extra.Mod. verify_base(full=True) passes, Lean resolves it, and Judge treats it as trusted base. REV-004350 in FND-020296/reviews is the follow-up establishing that this chain was not covered.
