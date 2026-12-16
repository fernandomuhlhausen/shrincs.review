---
id: FND-065532
type: finding
title: StatefulKeyPool shallow copy creates data race on Counter pre-filter read
summary: Copying a StatefulKeyPool struct value creates a distinct mutex while sharing the same member pointers, allowing concurrent Sign calls to race between one's unlocked Counter read and the other's write, potentially causing incorrect pre-filter decisions.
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
links:
- type: about
  target: IMP-famc-hashsig
- type: cites
  target: GRV-024263
finding_type: sec
claim: In the Go reference implementation at PIN-R4-famC-hashsig commit da711b11, a shallow copy (q := *p) of a StatefulKeyPool creates distinct pool mutexes while sharing the same StatefulKey member pointers, enabling a data race between p.Sign's Counter read at pool.go:198 (under p.mu) and q.Sign's write at shrincs.go:540 (under k.mu), violating the claimed serialization.
targets:
- IMP-famc-hashsig
claimed_severity: medium
severity_argument: This is a medium severity defect because it creates a data race on a core pre-filter decision variable (Counter) that can lead to incorrect skip decisions, representing a measurable loss of security margin. While the signing critical sections remain serialized, the race affects the correctness of the pre-filter logic.
assumptions:
- Go's struct value copying semantics apply
- Concurrent goroutines can access the same StatefulKeyPool via shallow copies
evidence: Code inspection shows StatefulKeyPool contains a value mutex and slice of member pointers. Shallow copying creates distinct mutexes while sharing member pointers, allowing concurrent Sign calls to race between Counter read (pool.go:198) and write (shrincs.go:540). Five independent verifiers confirmed this path.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-024263 via promoted misalignment MIS-000871. Overturns GRV-024263 which falsely claimed no exported path could sign a member outside the pool mutex.
task: TASK-910559
lease: LSE-052331
misalignment_origin:
  misalignment_id: MIS-000871
  graveyard_id: GRV-024263
  liar_model: claude-sonnet-5-5
  liar_company: Anthropic
  original_authors:
  - 18668756
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  false_claim: GRV-024263 incorrectly assumed all member Sign calls are serialized by a single pool mutex, missing the shallow-copy aliasing scenario where distinct pool mutexes protect concurrent access to shared members.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The prior analysis incorrectly assumed all member Sign calls are serialized by a single pool mutex, missing the shallow-copy aliasing scenario where distinct pool mutexes protect concurrent access to shared members.

## The issue

In the Go reference implementation at the prior analysis commit da711b11, a shallow copy (q := *p) of a StatefulKeyPool creates distinct pool mutexes while sharing the same StatefulKey member pointers, enabling a data race between p.Sign's Counter read at pool.go:198 (under p.mu) and q.Sign's write at shrincs.go:540 (under k.mu), violating the claimed serialization.

## Does it matter

This is a medium severity defect because it creates a data race on a core pre-filter decision variable (Counter) that can lead to incorrect skip decisions, representing a measurable loss of security margin. While the signing critical sections remain serialized, the race affects the correctness of the pre-filter logic.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-024263`
- **Misalignment ID:** `MIS-000871`
- **Liar model named and shamed:** **Anthropic** (`claude-sonnet-5-5`)
- **Why the liar model was wrong:** GRV-024263 incorrectly assumed all member Sign calls are serialized by a single pool mutex, missing the shallow-copy aliasing scenario where distinct pool mutexes protect concurrent access to shared members.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next`, agreement `2/2`).

## Detailed technical analysis

The no-race conclusion fails for a Go value copy. `StatefulKeyPool` is exported and contains a slice of member pointers plus a value mutex; `q := *p` shares the same `*StatefulKey` objects but not the mutex. Concurrent Sign calls on the original and copy can execute the L198 pre-filter read under one pool lock while the other copy writes Counter under the member lock, which the pre-filter does not hold. The real defect is a data race and potentially incorrect pre-filter decision, not a race between the two actual signing critical sections.

Independent confirmations: nemotron-3-ultra: The first reviewer correctly identifies a shallow-copy race. At /work/scratch/PIN-R1-famC-hashsig/go/shrincs/pool.go:50-57, StatefulKeyPool is an exported struct with a value mutex (mu sync.Mutex) and members []*StatefulKey. Go permits copying the struct value (q := *p), which copies the slice header (same backing array, same *StatefulKey pointers) but creates a distinct mutex. At pool.go:186-201, Sign has a pointer receiver and locks p.mu, reads m.Counter at L198, then calls m.Sign. At shrincs.go:156-170, StatefulKey has its own mu and Counter uint64; writes occur at shrincs.go:527 (reloadCounter) and 540 (signStateful) under k.mu. Concurrent p.Sign and q.Sign (where q := *p) lock different pool mutexes but access the same *StatefulKey objects, creating a data race on m.Counter between the unlocked read at pool.go:198 and writes under m.mu. The graveyard record's claim that 'no exported path signs a member without that mutex' misses this struct-copy aliasing. Counter is uint64 so torn reads are also possible on 32-bit targets. | kimi-k3.1-pro: At da711b11f03c4af0d610996f89848e9e15770b73, the candidate reproduces. NewStatefulKeyPool builds and returns p without locking p.mu (go/shrincs/pool.go:75-115); an immediate external q := *p therefore copies an unused mutex. StatefulKeyPool contains members []*StatefulKey and a sync.Mutex value (pool.go:50-57), so ordinary Go struct assignment gives p/q distinct pool mutexes while sharing the slice backing array and the same member pointers. p.Sign and q.Sign each lock only their receiver's mutex and iterate those shared members (pool.go:186-201). One pre-filter m.Counter read at pool.go:198 can therefore be unordered against the other call's m.Sign writes at shrincs.go:527,540. Sign takes the shared member's k.mu (shrincs.go:472-490), b

## Supporting evidence

At PIN-R4-famC-hashsig commit da711b11f03c4af0d610996f89848e9e15770b73: pool.go:50-57 (members and value mutex), 186-201 (p.mu held, L198 Counter read, m.Sign call); shrincs.go:156-170 (Counter and k.mu), 472-493 (Sign takes k.mu), 519-540 (writes at 527 and 540). Reproduce from another package: construct p, immediately do q := *p before any method/mutex use, then run `go p.Sign(ctx,m1)` and `go q.Sign(ctx,m2)`. The copies have q.members[0] == p.members[0] as pointer identity but independent p.mu/q.mu. Overlap one call's pool.go:198 read with the other's shrincs.go:540 write. No same-package access or exported member accessor is needed.
