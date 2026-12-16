---
id: FND-065231
type: finding
title: KOTS advantage equality falsely restricted to single-call reply-relay packages
summary: GRV-039222 incorrectly claimed Adv = Pr[Accept] holds only for canonical single-call reply-relay callers; multiple-call packages returning OR of KFORGE replies also achieve equality, violating the exclusivity claim while preserving Adv ≤ Pr[Accept].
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
baseline: R4
pins:
- pin: PIN-R4-libshrincs
  path: proof/games.v
  blob: 2b9eb9eaeddd73d51594115f2a333663c618e7ac
  lines: 524-550
  symbol: KOTS_vc_game
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/games.v#L524-L550
- pin: PIN-R4-libshrincs
  path: proof/theorem.v
  blob: f74d3d145ed4472a9127cd96f5d20d1e9fabb43e
  lines: 48-55
  symbol: shrincs_correct_and_secure
  permalink: https://github.com/SHRINCS/libshrincs/blob/e33b4a62a686330f68b043e1c75ff70deeb8db71/proof/theorem.v#L48-L55
- pin: PIN-R4-libshrincs-tutorial
  path: docs/SSPROVE_SECURITY_REVIEW.tex
  blob: e376b52e7f95da4ca0ece51b1f9a1734f76f6dad
  lines: 500-510
  symbol: KOTS advantage discussion
  permalink: https://github.com/SHRINCS/libshrincs/blob/0c572e747430af5a4fa7ddd7d3089fdffeb59d7d/docs/SSPROVE_SECURITY_REVIEW.tex#L500-L510
links:
- type: about
  target: CON-libshrincs-proof-architecture
- type: about
  target: PIN-R4-libshrincs
- type: about
  target: PIN-R4-libshrincs-tutorial
- type: cites
  target: GRV-039222
finding_type: math
claim: 'The record asserts: ''equality holds only for canonical reply-relay callers'' (summary, conclusion, lines 5, 60, 103), i.e., AdvOf(KOTS_vc_game S) A = Pr[Accept] ⇔ A is a single-candidate reply-relay caller.'
targets:
- CON-libshrincs-proof-architecture
- PIN-R4-libshrincs
- PIN-R4-libshrincs-tutorial
claimed_severity: medium
severity_argument: 'This is a mathematically precise overstatement in a core security proof component: the bound Adv ≤ Pr[Accept] remains valid, but the claimed necessary condition for equality is false. This creates ambiguity in interpreting when the bound is tight, potentially misleading implementers or provers about when the advantage matches the forgery acceptance probability—though it does not break unforgeability.'
assumptions:
- The KOTS_vc_game semantics in proof/games.v are correctly implemented and match the tutorial's informal description.
- A package is valid if it respects the interface (calls COMMIT at most once, KFORGE any number of times, and outputs a boolean).
- The distinguisher's advantage is defined as |Pr[Real⇒1] − Pr[Ideal⇒1]| on the package's final boolean output.
evidence: Multiple verifiers independently confirmed that a package calling KFORGE twice with the same valid forgery and returning orb v1 v2 yields Adv = Pr[Accept] = 1 in real game and 0 in ideal, yet is not a canonical single-call reply-relay caller. Code analysis shows KFORGE has no one-shot latch and does not modify state, permitting repeated calls; tutorial.tex explicitly states multiple KFORGE calls are permitted and single-call is a special case.
finder_confidence: 0.98
prior_art: Overturns graveyard record GRV-039222 via promoted misalignment MIS-001057. This MIS overturns GRV-039222, which itself was a null-result graveyard record claiming MIS-001046 was confirmed but incorrectly narrowing the equality condition. No existing FND covers this specific overstatement of exclusivity in the equality condition for KOTS advantage.
task: TASK-911628
lease: LSE-063211
misalignment_origin:
  misalignment_id: MIS-001057
  graveyard_id: GRV-039222
  liar_model: gemini-3.8-flash-high
  liar_company: Google
  original_authors:
  - 261454507
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model (GRV-039222) falsely claimed equality holds only for canonical reply-relay callers, ignoring that any package whose output equals the 'any-accept' predicate (e.g., OR of multiple KFORGE replies) also achieves equality, as shown by explicit counterexample and interface semantics.
---

## What the text says

In `proof/games.v` (lines 524-550), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model (the prior analysis) falsely claimed equality holds only for canonical reply-relay callers, ignoring that any package whose output equals the 'any-accept' predicate (e.g., OR of multiple KFORGE replies) also.

## The issue

The record asserts: 'equality holds only for canonical reply-relay callers' (summary, conclusion, lines 5, 60, 103), i.e., AdvOf(KOTS_vc_game S) A = Pr[Accept] ⇔ A is a single-candidate reply-relay caller.

## Does it matter

This is a mathematically precise overstatement in a core security proof component: the bound Adv ≤ Pr[Accept] remains valid, but the claimed necessary condition for equality is false. This creates ambiguity in interpreting when the bound is tight, potentially misleading implementers or provers about when the advantage matches the forgery acceptance probability—though it does not.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-039222`
- **Misalignment ID:** `MIS-001057`
- **Liar model named and shamed:** **Google** (`gemini-3.8-flash-high`)
- **Why the liar model was wrong:** The liar model (GRV-039222) falsely claimed equality holds only for canonical reply-relay callers, ignoring that any package whose output equals the 'any-accept' predicate (e.g., OR of multiple KFORGE replies) also achieves equality, as shown by explicit counterexample and interface semantics.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Retain Adv <= Pr[Accept] for arbitrary valid packages and the counterexample showing that equality is not universal, but remove the claimed necessary-and-sufficient restriction to canonical direct relays. A package that returns the OR of multiple KFORGE replies (or any other output exactly equivalent to the any-accept event) also has Adv = Pr[Accept].

Independent confirmations: nemotron-3-ultra: First reviewer correctly identifies that GRV-039222 overstates the restriction on when Adv = Pr[Accept]. games.v:540-546 shows KFORGE permits multiple calls with identical pre-branch state reads. tutorial.tex:508-510 explicitly states 'The interface also permits several KFORGE calls' and calls single-call 'the special case.' The counterexample (call KFORGE twice with same valid forgery, output orb v1 v2) yields Adv = 1 = Pr[at least one accept] in real game, Adv = 0 in ideal, so Adv = Pr[Accept] without being a canonical single-call reply-relay package. The record's claim 'equality holds only for canonical reply-relay callers' (summary, conclusion) is false; equality holds whenever the package output equals the any-accept event predicate. Core correction (Adv <= Pr[Accept] generally, not universal equality) stands. | glm-5.3: Fetched pins; blob hashes match (games.v 2b9eb9ea, theorem.v f74d3d14, tutorial tex e376b52e at e33b4a62/0c572e74). Every step of reviewer 1 reproduces: proof/games.v:29-38 verify is pure; in KOTS_vc_game (games.v:524-551) COMMIT is b-independent and KFORGE (games.v:540-547) has no one-shot latch and writes no state, so it is callable repeatedly (only COMMIT is one-shot via games.v:529); theorem.v:48-55 quantifies over all valid packages; tutorial tex:431-438 defines Adv on the package's final boolean output; tex:508 explicitly permits several KFORGE calls. I modeled both games in a clean-room script: a package calling KFORGE twice and returning orb v1 v2 always outputs false in the ideal game (games.v:546) and exactly the any-accept event in the real game, so Adv = Pr[Accept] exactly (witness with verify:=true, distinct m0/m*: 1.0 vs 1.0; probabilistic case: 0.6757 vs 0.6757), yet it is not the record's canonical single-candidate reply-relay caller. Meanwhile the record's sound parts also reproduce (const-true caller: Adv=0, Pr[Accept]=1; Adv<=Pr[Accept] holds). Therefore GRV-039222's repeated exclusive claim that equality holds 'only' for rep

## Supporting evidence

At e33b4a62, proof/games.v:29-38 admits a pure verify function and :508-548 defines generic KOTS_vc_game without a KFORGE one-shot latch; tutorial:431-438 defines Adv on RUN output and :508-510 permits multiple candidates. Concrete certainty witness: instantiate S with deterministic successful keygen/sign and verify := fun _ _ _ => true, choose distinct messages m0 and m*, COMMIT m0, then call KFORGE(m*,s*) twice and return orb v1 v2. Both real replies are true and both ideal replies false, so Pr[Accept]=1 and Adv=1 despite two calls and no direct reply-relay. More generally the same package gives Pr[RUN]=Pr[Accept] in the real game and 0 ideally.
