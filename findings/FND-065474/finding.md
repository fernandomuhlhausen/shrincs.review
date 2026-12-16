---
id: FND-065474
type: finding
title: Shrincs-rs no_std build lacks stateful signing capability, contrary to spec/graveyard claim
summary: The shrincs-rs crate with default-features=false (no_std) compiles out all stateful signing functions, leaving only verification. The graveyard record falsely claimed the deterministic R signing code was present and identical in no_std builds.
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
- pin: PIN-R1-famB-ledger
  path: shrincs/wots_c.c
  lines: 195-215
  symbol: 'wots_sign: uint8_t opt_rand[N]; memcpy(opt_rand, pk_seed, N); prf_msg(...)'
  permalink: https://github.com/DmitriiKJ/ledger_shrincs/blob/197c36ef63aa069c190b3345f74308d382dd31cd/shrincs/wots_c.c#L195-L215
- pin: PIN-R1-famB-rs
  path: src/wots_c.rs
  lines: 315-335
  symbol: 'wots_sign: let opt_rand = pk_seed; prf_msg(...)'
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/wots_c.rs#L315-L335
links:
- type: about
  target: PIN-R1-famB-ledger
- type: about
  target: PIN-R1-famB-rs
- type: about
  target: FND-015045
- type: cites
  target: GRV-015989
finding_type: discrepancy
claim: 'The graveyard record GRV-015989 claims ''This code is the same with or without std'' for shrincs-rs wots_sign, but with default-features=false, the entire wots_sign function and all other signing functions are gated behind #[cfg(feature="std")] and are absent, leaving no stateful signing path.'
targets:
- PIN-R1-famB-ledger
- PIN-R1-famB-rs
- FND-015045
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it misrepresents the crate's build configuration and capability, but does not affect the core security property of the protocol itself. The spec/implementation mismatch is confined to a non-default build flag.
assumptions:
- The analysis is based on the pinned commit f597f799 of shrincs-rs.
- The 'std' feature is disabled (default-features=false).
evidence: Code inspection shows wots_sign, sign_stateful, and all other signing functions in shrincs-rs are conditionally compiled only with the 'std' feature enabled. With default-features=false, only verification functions remain.
finder_confidence: 0.99
prior_art: Overturns graveyard record GRV-015989 via promoted misalignment MIS-000228. Overturns GRV-015989. Separate from FND-015045 (Ledger leaf reuse).
task: TASK-909113
lease: LSE-041174
misalignment_origin:
  misalignment_id: MIS-000228
  graveyard_id: GRV-015989
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 3104223
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: 'GRV-015989 falsely claimed the deterministic R signing code in shrincs-rs was present and identical in no_std builds. It was wrong because the code is entirely absent in no_std builds due to #[cfg(feature="std")] gates.'
---

## What the text says

In `shrincs/wots_c.c` (lines 195-215), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis falsely claimed the deterministic R signing code in shrincs-rs was present and identical in no_std builds. It was wrong because the code is entirely absent in no_std builds due.

## The issue

The Prior graveyard analysis claims 'This code is the same with or without std' for shrincs-rs wots_sign, but with default-features=false, the entire wots_sign function and all other signing functions are gated behind #[cfg(feature="std")] and are absent, leaving no stateful signing path.

## Does it matter

This is a low-severity discrepancy because it misrepresents the crate's build configuration and capability, but does not affect the core security property of the protocol itself. The spec/implementation mismatch is confined to a non-default build flag.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-015989`
- **Misalignment ID:** `MIS-000228`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** GRV-015989 falsely claimed the deterministic R signing code in shrincs-rs was present and identical in no_std builds. It was wrong because the code is entirely absent in no_std builds due to #[cfg(feature="std")] gates.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

Correct the no_std branch of the record: deterministic R is used by std-enabled shrincs-rs signing and by the Ledger C signer, but upstream shrincs-rs without std supports verification only. The defect is the graveyard's false capability/build-configuration claim, which makes its answer wrong for one of the two explicitly scoped environments; it is not a newly alleged cryptography defect. The existing Ledger q=1 leaf-reuse conclusion remains independently valid.

Independent confirmations: nemotron-3-ultra: Independently confirmed misalignment. ledger_shrincs C code at shrincs/wots_c.c:201-205 does use opt_rand=pk_seed (deterministic R). However, shrincs-rs wots_sign (src/wots_c.rs:305-335) and its prf_msg import (src/wots_c.rs:15-16) are gated behind #[cfg(feature="std")]; sign_stateful is re-exported only under std (src/lib.rs:68-72); Cargo.toml:14-15 makes std the default feature. With default-features=false, no stateful signing code exists in shrincs-rs — only verification (wots_digest at wots_c.rs:269-299, wots_pk_from_sig at :377-449). The record's claim "this code is the same with or without std" (GRV-015989.md:60) is false for the no_std environment. Ledger q=1 leaf-reuse (FND-015045) remains valid separately. | glm-5.3: Confirmed at pinned f597f799 (shrincs-rs) and 197c36ef (ledger). The record claims wots_sign's opt_rand=pk_seed code 'is the same with or without std' and answers the task's no_std question 'R is deterministic in both'. False: wots_sign is #[cfg(feature="std")] (src/wots_c.rs:305-306; opt_rand=pk_seed at :321), prf_msg's import is std-gated (:15-16), sign_stateful is std-gated (src/shrincs.rs:185-186), and every other signing item (key_gen, sign_stateless*, xmss_sign*, uxmss_sign, wots_pk_gen) is std-gated; lib.rs re-exports signing only under std (src/lib.rs:68-72) while verify is unconditional (:73), and Cargo.toml:13-15 sets default=["std"]. No alternative no_std signing definition exists; wasm features pull in std. no_std verification reads R from the signature instead (wots_pk_from_sig, src/wots_c.rs:381-419). prf_msg itself is ungated (hash.rs:130) but nothing computes signing R without std. So no_std shrincs-rs has no stateful-signing path at all: the record's answer is wrong for one of its two explicitly scoped environments (TASK-028812 names 'shrincs-rs without std'). The reviewer's concessions also reproduce: ledger

## Supporting evidence

Pinned f597f799: Cargo.toml:13-23 defines std as default and all signing runtime features depend on it. src/lib.rs:6-13,39-47 states verification is no_std but signing requires std; :68-73 gates signing re-exports. src/wots_c.rs:15-17 gates prf_msg's import, :84-86 gates wots_pk_gen, and :301-335 gates wots_sign, including opt_rand=pk_seed. src/shrincs.rs:181-220 likewise gates sign_stateful. With the concrete feature set default-features=false/std absent, every one of those signing items is compiled out; no alternative sign_stateful/wots_sign definition exists. The no_std path at src/wots_c.rs:266-299 and :377-419 validates a supplied counter and consumes signature R during verification instead. For contrast, pinned Ledger 197c36ef shrincs/wots_c.c:201-205 really does deterministically derive R during C signing.
