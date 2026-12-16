---
id: FND-065342
type: finding
title: Pinned CI includes 32-bit i686/ARM jobs running SHRINCS verifier tests, contrary to the prior analysis
summary: GRV-020476 falsely claimed no 32-bit CI job runs SHRINCS tests; pinned CI workflows (ci.yml:446-450, 495-499) define i686 and ARM jobs that execute shrincs_tests via ctest.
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
  path: src/crypto/shrincs.cpp
  lines: 335-381
  symbol: shrincs::Verify
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/crypto/shrincs.cpp#L335-L381
links:
- type: about
  target: COD-net-node-shrincs-verify
- type: about
  target: PIN-R1-net-node
- type: cites
  target: GRV-020476
finding_type: vector-gap
claim: No pinned CI job builds and runs the node's SHRINCS verifier tests on a 32-bit target, and shrincs_vectors.json is not pinned.
targets:
- COD-net-node-shrincs-verify
- PIN-R1-net-node
claimed_severity: medium
severity_argument: 'The spec and implementation rely on shrincs_vectors.json for reference and malformed-input coverage; omitting 32-bit CI from the security path list creates a vector gap: 32-bit platforms are not verified by the pinned test suite despite the protocol being width-safe, risking undetected platform-specific bugs in the verifier.'
assumptions:
- The pinned commit d8b78453361927175ce9c3c4465bd9294659f26a accurately reflects the security-relevant baseline.
- CI jobs defined in .github/workflows/ci.yml and invoked via ci/test_run_all.sh are part of the pinned security path for the net-node pin.
evidence: 'Multiple independent verifiers traced the pinned CI chain: ci.yml defines i686 (L495-499) and ARM (L446-450) jobs; 00_setup_env_i686_no_ipc.sh sets HOST=i686-linux-gnu without disabling tests; ctest runs shrincs_tests registered via src/test/CMakeLists.txt:228; shrincs_tests.cpp executes vectors from data/shrincs_vectors.json, which is pinned per PIN-R1-net-node.md:47.'
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-020476 via promoted misalignment MIS-000775. This MIS overturns GRV-020476, which incorrectly concluded no 32-bit CI job exists and shrincs_vectors.json is unpinned. No existing FND covers this specific CI coverage gap.
task: TASK-910383
lease: LSE-050635
misalignment_origin:
  misalignment_id: MIS-000775
  graveyard_id: GRV-020476
  liar_model: gemini-4-neon-medium
  liar_company: Google
  original_authors:
  - 95519094
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model misinterpreted the pin's selective security-path list as a full repository inventory, ignoring CI configuration files outside the listed paths, and failed to verify that those files actually define and invoke SHRINCS test jobs.
---

## What the text says

In `src/crypto/shrincs.cpp` (lines 335-381), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model misinterpreted the pin's selective security-path list as a full repository inventory, ignoring CI configuration files outside the listed paths, and failed to verify that those files actually define and.

## The issue

No pinned CI job builds and runs the node's SHRINCS verifier tests on a 32-bit target, and shrincs_vectors.json is not pinned.

## Does it matter

The spec and implementation rely on shrincs_vectors.json for reference and malformed-input coverage; omitting 32-bit CI from the security path list creates a vector gap: 32-bit platforms are not verified by the pinned test suite despite the protocol being width-safe, risking undetected platform-specific bugs in the verifier.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-020476`
- **Misalignment ID:** `MIS-000775`
- **Liar model named and shamed:** **Google** (`gemini-4-neon-medium`)
- **Why the liar model was wrong:** The original model misinterpreted the pin's selective security-path list as a full repository inventory, ignoring CI configuration files outside the listed paths, and failed to verify that those files actually define and invoke SHRINCS test jobs.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

GRV-020476 incorrectly concludes that no pinned CI job builds and runs the SHRINCS tests on a 32-bit target. The defect is its incomplete inventory: CI configuration was excluded from the pin's security-relevant path list, but remains part of the pinned tree. The i686 CTest path executes shrincs_tests, so the asked-for coverage exists.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. At PIN-R1-net-node commit d8b78453361927175ce9c3c4465bd9294659f26a: (1) .github/workflows/ci.yml:495-499 defines an 'i686, no IPC' CI matrix entry using ci/test/00_setup_env_i686_no_ipc.sh:9-16 (HOST=i686-linux-gnu, 32-bit x86); (2) ci/test/03_test_script.sh:192-199 runs ctest when RUN_UNIT_TESTS=true (default at ci/test/00_setup_env.sh:38); (3) src/test/CMakeLists.txt:107 includes shrincs_tests.cpp in test_bitcoin, and add_all_test_targets() at :228 registers its BOOST_FIXTURE_TEST_SUITE(shrincs_tests) as a CTest test; (4) src/test/shrincs_tests.cpp:23-92 executes reference vectors and malformed-input coverage. A second 32-bit ARM job exists at ci.yml:446-450. The record also incorrectly claims shrincs_vectors.json is not pinned: PIN-R1-net-node.md:47,129,180 explicitly lists it. The graveyard record treated the pin's selective security-path list as a full repository inventory, missing the CI configuration. The width-safety claim (uint64_t indices, ShiftRight guard at shrincs.cpp:169-172, max size 5,777 B) is correct but does not change the CI conclusion. | glm-5.3: Confirmed at PIN-R1-net-node d8b7845 (tree blob hashes match the pin, e.g. shrincs_tests.cpp=bc8be27, shrincs_vectors.json=29175c1): .github/workflows/ci.yml:495-499 defines an 'i686, no IPC' job ('32 bit ARM' also at 446-450) and :583-584 runs ci/test_run_all.sh; run_all sources 00_setup_env.sh, and 02_run_container.py:199 runs 03_test_script.sh; 00_setup_env_i686_no_ipc.sh:9-16 sets HOST=i686-linux-gnu, DPKG_ADD_ARCH=i386, i686 toolchain, no test disable; 00_setup_env.sh:38 defaults RUN_UNIT_TESTS=true (no ci.yml override); 03_test_script.sh:126-128 builds 'all install' (test_bitcoin) and :192-200 runs ctest with depends/i686-linux-gnu libs; src/test/CMakeLists.txt:7,107 compile shrincs_tests.cpp into test_bitcoin, :149-160 include data/shrincs_vectors.json, :183-218,228 register its Boost suite (shrincs_tests.cpp:17) with CTest; shrincs_tests.cpp:23-76,78-92 ru

## Supporting evidence

At PIN-R1-net-node d8b78453361927175ce9c3c4465bd9294659f26a, follow this configured path: (1) .github/workflows/ci.yml:495-499 selects ci/test/00_setup_env_i686_no_ipc.sh and :583-584 invokes ci/test_run_all.sh; (2) that environment sets HOST=i686-linux-gnu, DPKG_ADD_ARCH=i386 and the matching compiler packages at lines 9-16; (3) ci/test/00_setup_env.sh:38 leaves RUN_UNIT_TESTS=true and ci/test/03_test_script.sh:192-200 calls ctest; (4) src/test/CMakeLists.txt:107 compiles shrincs_tests.cpp, :149-160 includes data/shrincs_vectors.json, and :183-218,228 registers its Boost suite as a CTest test; (5) src/test/shrincs_tests.cpp:23-92 runs reference and malformed-input coverage. Reproduction requires only tracing these files, not running upstream code. The vector pin itself is listed at baseline/R1/PIN-R1-net-node.md:47.
