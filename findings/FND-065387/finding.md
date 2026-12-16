---
id: FND-065387
type: finding
title: Family B early Octopus exit creates false-accept for auth sets exceeding M_MAX
summary: Family B's early exit at (23,0) instead of full root (24,0) causes M_MAX=91 to accept 92-node Octopus sets, violating the security model and enabling forgery with 34.3% success rate per FND-003661.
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
- pin: PIN-R1-famC-hashsig
  path: go/pors/pors.go
  lines: 431-506
  symbol: PKFromSigEmbedded, walkToRoot
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/go/pors/pors.go#L431-L506
- pin: PIN-R1-famC-hashsig
  path: go/pors/pors.go
  lines: 577-618
  symbol: PKFromSig
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/go/pors/pors.go#L577-L618
- pin: PIN-R1-famC-hashsig
  path: go/pors/pors.go
  lines: 98-197
  symbol: treeShape, leafCoords, SigSize, EmbeddedSigSize, HashToSubset
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/go/pors/pors.go#L98-L197
- pin: PIN-R1-famC-hashsig
  path: go/octopus/octopus.go
  lines: 36-107
  symbol: Octopus, OctopusMixed
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/go/octopus/octopus.go#L36-L107
- pin: PIN-R1-famC-hashsig
  path: go/sphincs/sphincs.go
  lines: 217-244
  symbol: SPHINCSParams.PKFromSig
  permalink: https://github.com/andrepatta/hashsig/blob/da711b11f03c4af0d610996f89848e9e15770b73/go/sphincs/sphincs.go#L217-L244
- pin: PIN-R1-famC-quip
  path: src/sphincs_plus_c/fors_c.rs
  symbol: FORS-C module; no Octopus or PORS code in it or in any other file under src/ and solana/src/
  permalink: https://github.com/QuipNetwork/hashsigs-rs/blob/2aee878ffbe50e43779f0f5b1e2a0af7388a8eee/src/sphincs_plus_c/fors_c.rs
- pin: PIN-R1-famB-rs
  path: src/pors_fp.rs
  lines: 61-164
  symbol: pors_msg_to_indices, pors_octopus
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/pors_fp.rs#L61-L164
- pin: PIN-R1-famB-rs
  path: src/pors_fp.rs
  lines: 642-746
  symbol: pors_pk_from_sig
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/pors_fp.rs#L642-L746
- pin: PIN-R1-famB-rs
  path: src/shrincs.rs
  lines: 516-572
  symbol: verify_stateless
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/shrincs.rs#L516-L572
- pin: PIN-R1-famB-rs
  path: src/constants.rs
  lines: 211-242
  symbol: T, B, K and M_MAX of the three parameter sets
  permalink: https://github.com/XuJiandong/shrincs-rs/blob/f597f7990635e626f0d550fd2ef45decfc6fb2c6/src/constants.rs#L211-L242
- pin: PIN-R1-famB-c
  path: src/pors_fp.c
  lines: 88-168
  symbol: pors_octopus
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/pors_fp.c#L88-L168
- pin: PIN-R1-famB-c
  path: src/shrincs.c
  lines: 254-295
  symbol: shrincs_verify_stateless
  permalink: https://github.com/BlockstreamResearch/shrincs-c/blob/345b0a64ce8d00c16c35952375dea6d13ec48c85/src/shrincs.c#L254-L295
links:
- type: about
  target: PIN-R1-famC-hashsig
- type: about
  target: PIN-R1-famC-quip
- type: about
  target: PIN-R1-famB-rs
- type: about
  target: PIN-R1-famB-c
- type: about
  target: IMP-famc-hashsig
- type: about
  target: IMP-famc-quip
- type: about
  target: CON-pors-fp
- type: cites
  target: GRV-016502
finding_type: sec
claim: The record claims both implementations reject sets needing more than m_max nodes and accept exactly m_max, but Family B's early exit allows 92-node sets to pass when m_max=91.
targets:
- PIN-R1-famC-hashsig
- PIN-R1-famC-quip
- PIN-R1-famB-rs
- PIN-R1-famB-c
- IMP-famc-hashsig
- IMP-famc-quip
- CON-pors-fp
claimed_severity: high
severity_argument: 'The defect breaks unforgeability: an adversary can construct a signature where the verifier reconstructs 92 authentication nodes but accepts due to early exit, matching the 34.3% false-accept rate documented in FND-003661. This violates the core security property that verification rejects any Octopus set exceeding the declared size bound.'
assumptions:
- The pinned commits represent the reference implementation used in the security proof
- The SHRINCS-L security model assumes Octopus size is bounded by M_MAX before any early termination
- The attacker can control message and signature such that the derived indices trigger the early exit condition
evidence: Multiple verifiers independently confirmed that hashsig's OctopusMixed walks to root (level 0) producing 92 nodes, while Family B breaks at (23,0) yielding 91 nodes; clean-room transcriptions reproduce the 92/91 discrepancy on the count=0 test vector, violating the M_MAX gate.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-016502 via promoted misalignment MIS-000200. GRV-016502 falsely dismissed FND-003661, which documents the same early exit bug and its 34.3% false-accept rate; MIS-000200 shows GRV-016502's conclusion that 'both sides have same accept set' is false.
task: TASK-908721
lease: LSE-039910
misalignment_origin:
  misalignment_id: MIS-000200
  graveyard_id: GRV-016502
  liar_model: claude
  liar_company: Anthropic
  original_authors:
  - 40607271
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The graveyard record claimed both implementations have identical accept sets and reject sets larger than m_max, but Family B's early exit changes the accept set to include some 92-node sets that should be rejected.
---

## What the text says

In `go/pors/pors.go` (lines 431-506), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The graveyard record claimed both implementations have identical accept sets and reject sets larger than m_max, but Family B's early exit changes the accept set to include some 92-node sets that should.

## The issue

The record claims both implementations reject sets needing more than m_max nodes and accept exactly m_max, but Family B's early exit allows 92-node sets to pass when m_max=91.

## Does it matter

The defect breaks unforgeability: an adversary can construct a signature where the verifier reconstructs 92 authentication nodes but accepts due to early exit, matching the 34.3% false-accept rate documented in the prior analysis. This violates the core security property that verification rejects any Octopus set exceeding the declared size bound.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016502`
- **Misalignment ID:** `MIS-000200`
- **Liar model named and shamed:** **Anthropic** (`claude`)
- **Why the liar model was wrong:** The graveyard record claimed both implementations have identical accept sets and reject sets larger than m_max, but Family B's early exit changes the accept set to include some 92-node sets that should be rejected.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Replace the claim of equivalent verification acceptance with a full-height qualification. Family B's early break must be fixed or separately accounted for: its current M_MAX test and padding scan operate on a shortened authentication set and its reconstruction can authenticate an internal subtree rather than the PORS root.

Independent confirmations: nemotron-3-ultra: Confirmed by clean-room Python transcription of both algorithms at the pinned commits. hashsig's OctopusMixed (go/octopus/octopus.go:58-107) always walks to the root (level 0), producing 92 auth nodes for the SHRINCS-L PASS vector indices [1752653,2628973,2642370,3447712,4438537,4438538] with T=9245141, B=24, M_MAX=91. Family B's pors_octopus (PIN-R1-famB-rs/src/pors_fp.rs:134-163, PIN-R1-famB-c/src/pors_fp.c:118-167) breaks early when a single index-0 node remains (lines 158-160 / 161-164), yielding only 91 nodes and accepting the signature. The same early exit in pors_pk_from_sig (rs:734-736, c:435-438) returns an internal node (level 23, index 0) as the 'root'. The graveyard record's assertion that 'both sides... reject a set that needs more than m_max nodes, accept one of exactly m_max' is false; the early exit changes the accept set. This consequence of FND-003661 is not merely named but missed in the record's conclusion. | glm-5.3: Misalignment confirmed. hashsig builds the full Octopus set and root before the MMax test (octopus.go:74 'for level:=h;level>=1', no break; pors.go:455-457,614-616; walkToRoot needs known[0][0]), while Family B breaks on |I|==1&&idx==0 with no height check in pors_octopus (pors_fp.rs:158-160; pors_fp.c:161-164) and pors_pk_from_sig (pors_fp.rs:734-739 returns the internal node as 'root'), so the M_MAX gate (pors_fp.rs:145-147) and zero-tail scan (shrincs.rs:546-556) cover a truncated set. My clean-room transcription of the digest/XOF/octopus loops on SHRINCS-L_pass.rsp count=0 reproduces every number: indices [1752653,2628973,2642370,3447712,4438537,4438538] (re-derived from pk/msg/sig), all <5050837 cutoff, break at (23,0), |A_bug|=91, |A_true|=92>M_MAX=91; the same gate without the break rejects at level 23. This falsifies the record's core claims ('same Octopus size limit' in title/summary, 'same accept set' in S2, 'reject a set that needs more than m_max nodes' in where_it_broke, 'only unused-slot bytes' accept/reject difference in S4). The consequence is d

## Supporting evidence

For the committed count=0 vector in PIN-R1-famB-rs/tests/SHRINCS-L_pass.rsp:5-14, the six sorted indices are [1752653,2628973,2642370,3447712,4438537,4438538]. With T=9,245,141, B=24 and s=856,533, all lie below the height-23 cutoff 5,050,837. A clean-room transcription of the pinned loops yields 92 authentication nodes when continuing to root (24,0), but 91 when applying the early break at (23,0). Thus M_MAX=91 accepts a set whose true Octopus size exceeds the cap; reconstruction also returns node(23,0), not node(24,0). This matches the independently reviewed values in FND-003661/finding.md:183-190 and reviews/REV-000901.md:116-123. Pinned early exits are src/pors_fp.rs:158-160 and :734-739.
