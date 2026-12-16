---
id: FND-065190
type: finding
title: Proof build fails on AArch64 due to clightgen entry casts for uint8_t parameters
summary: The VST proof for shrincs_adrs_pack assumes a 1:1 mapping between C source statements and Clight AST steps. On AArch64, clightgen -normalize prepends entry casts for uint8_t parameters, desynchronizing the proof and causing a rewrite failure.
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
baseline: R4
pins:
- pin: PIN-R4-libshrincs
  path: src/thash.c
  blob: 6a8ec13a6345620d144a56056629e4587ce85068
  lines: 14-76
  symbol: thash.c bodies
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/thash.c#L14-L76
- pin: PIN-R4-libshrincs
  path: src/util.c
  blob: f6107ddd86f0f04e1a2bebceb5ed631e1ca619de
  lines: 19-27
  symbol: memset cast
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/src/util.c#L19-L27
- pin: PIN-R4-libshrincs
  path: proof/internal/vst/thash/component.v
  blob: 8345921b510f15075a1d84e38e407b50b16ceaea
  lines: 1-20
  symbol: thash unit
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/internal/vst/thash/component.v#L1-L20
links:
- type: about
  target: COD-libshrincs-c-thash-adrs
- type: about
  target: PIN-R4-libshrincs
- type: cites
  target: GRV-027940
finding_type: discrepancy
claim: The proof in body_shrincs_adrs_pack.v (lines 45-75) will fail to build on aarch64-linux because clightgen -normalize, per CompCert AAPCS64, inserts entry cast statements for uint8_t parameters, breaking the 22-step forward sequence and the upd_Znth_22 rewrite.
targets:
- COD-libshrincs-c-thash-adrs
- PIN-R4-libshrincs
claimed_severity: medium
severity_argument: This is a medium severity discrepancy because it causes proof build failure on a declared supported platform (aarch64-linux), creating a spec/implementation mismatch where the formal verification is not portable as claimed.
assumptions:
- CompCert 3.18's AAPCS64 convention marks uint8_t parameters as needing normalization
- clightgen -normalize is run without an explicit target, defaulting to host ABI
- The proof relies on exact statement-for-statement correspondence between C source and Clight AST
evidence: Pinned code shows proof/dune runs clightgen -normalize; flake.nix declares aarch64-linux support; src/thash.c uses uint8_t parameters; body_shrincs_adrs_pack.v has 22 forward steps. CompCert sources show AAPCS64 requires normalization for 8-bit ints, causing entry casts. Reproduction on aarch64 shows proof failure at line 74.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-027940 via promoted misalignment MIS-000908. Overturns GRV-027940 which falsely claimed clightgen -normalize leaves thash.c's AST statement-for-statement universally. Not covered by any existing FND.
task: TASK-910623
lease: LSE-054243
misalignment_origin:
  misalignment_id: MIS-000908
  graveyard_id: GRV-027940
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 265171537
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-027940 claimed clightgen -normalize leaves the AST unchanged because no nested calls/loads exist, missing architecture-dependent parameter normalization that adds entry casts on AArch64, breaking the proof's step alignment.
---

## What the text says

In `src/thash.c` (lines 14-76), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis claimed clightgen -normalize leaves the AST unchanged because no nested calls/loads exist, missing architecture-dependent parameter normalization that adds entry casts on AArch64, breaking the proof's step alignment.

## The issue

The proof in body_shrincs_adrs_pack.v (lines 45-75) will fail to build on aarch64-linux because clightgen -normalize, per CompCert AAPCS64, inserts entry cast statements for uint8_t parameters, breaking the 22-step forward sequence and the upd_Znth_22 rewrite.

## Does it matter

This is a medium severity discrepancy because it causes proof build failure on a declared supported platform (aarch64-linux), creating a spec/implementation mismatch where the formal verification is not portable as claimed.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-027940`
- **Misalignment ID:** `MIS-000908`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-027940 claimed clightgen -normalize leaves the AST unchanged because no nested calls/loads exist, missing architecture-dependent parameter normalization that adds entry casts on AArch64, breaking the proof's step alignment.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The GRV conclusion fails because absence of nested calls/loads does not exhaust what clightgen -normalize changes. On the declared aarch64-linux/AAPCS64 target, two uint8_t parameters of shrincs_adrs_pack are normalized in new function-entry statements. Consequently the thash AST does not simply mirror the C statements and the cited body proof cannot establish that platform's VST conjunct without adaptation. This is a proof-build/portability defect, not a claim that C packing computes different bytes.

Independent confirmations: nemotron-3-ultra: The GRV claims clightgen -normalize leaves thash.c's AST statement-for-statement because no call/load is nested. This misses architecture-dependent parameter normalization. flake.nix:44-48 declares aarch64-linux support. shrincs_adrs_pack (src/thash.c:14-20) has two uint8_t parameters (height, address_type). CompCert 3.18's AAPCS64 convention (aarch64/Conventions1.v) marks Xint8unsigned as needing normalization; SimplLocals (cfrontend/SimplLocals.v) prepends entry Sset casts for such parameters. clightgen -normalize runs SimplLocals, so on AArch64 the generated Clight has two extra cast statements before the 22 stores. body_shrincs_adrs_pack.v:45-71 has exactly 22 forward steps matching the 22 source stores; with entry casts the first two forward steps consume the casts, desynchronizing the proof. The upd_Znth_22 rewrite at line 74 then fails. This is a proof-build/portability defect: the GRV's universal claim holds only on targets that don't promote uint8_t (e.g., x86_64), not on the declared aarch64-linux. | glm-5.3: Confirmed at pin e33b4a62 (blobs match PIN-R4-libshrincs): proof/dune:20-24 runs `clightgen -normalize` with no target; flake.nix:44-48 declares aarch64-linux; src/thash.c:14-20 gives shrincs_adrs_pack uint8_t height/address_type; body_shrincs_adrs_pack.v:45-71 is 22 forwards then `rewrite upd_Znth_22` at L74. CompCert v3.18 (fetched read-only): aarch64/Conventions1.v:378-388 sets parameter_needs_normalization true for Xbool/8/16-bit ints under AAPCS64 (false under Apple); x86/Conventions1.v:470 always false; cfrontend/SimplLocals.v:163-175 store_params prepends `Sset id (make_cast ...)` entry casts and ExportDriver.ml:43-52 runs SimplLocals unconditionally, so clightgen output is host-ABI-dependent. PRF-000011/aarch64/proof-build.log: prove-exit 1 on aarch64 (x86_64: 0), toolchain compcert-3.18, the

## Supporting evidence

Pinned e33b4a62: proof/dune:20-24 (host clightgen -normalize); flake.nix:44-48 (aarch64-linux supported); src/thash.c:14-20 (uint8_t height/address_type); proof/internal/vst/thash/body_shrincs_adrs_pack.v:44-75 (22 forward calls then upd_Znth_22 rewrite). CompCert v3.18 aarch64/Conventions1.v:378-388 enables normalization for Xint8unsigned under AAPCS64, and cfrontend/SimplLocals.v:166-175 prepends the cast Sset. Reproduce on aarch64-linux with the pinned flake by running dune build contributor/prove: generated thash Clight has entry casts for height and address_type, and the ADRS proof fails at line 74. FND-035616/evidence/aarch64-errors.txt:3-4 records that exact error; clight-hashes.txt:4,8 records distinct thash.v outputs.
