---
id: FND-065371
type: finding
title: Io_uring bypass of Landlock/ systemd sandbox on ABI 3–8 enables trusted/.lake poisoning via D-Bus
summary: On Landlock ABI 3–8, verify.py accepts and runs landrun with --best-effort, omitting AccessFSResolveUnix and leaving io_uring unblocked; this permits D-Bus access to systemd to spawn a sibling unit outside the sandbox that writes to trusted/.lake.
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
- pin: PIN-R1-rel-golf
  path: verifier/verify.py
  lines: 83-106
  symbol: linux_command (systemd-run ReadWritePaths, ProtectSystem, MemoryMax, CPUAffinity)
  permalink: https://github.com/Layr-Labs/shrincs.golf/blob/248bc2094066e6566975fd8dfd486af571b9af6d/verifier/verify.py#L83-L106
- pin: PIN-R1-rel-golf
  path: verifier/verify.py
  lines: 171-241
  symbol: verify (per-job clone_tree to project/.lake)
  permalink: https://github.com/Layr-Labs/shrincs.golf/blob/248bc2094066e6566975fd8dfd486af571b9af6d/verifier/verify.py#L171-L241
- pin: PIN-R1-rel-golf
  path: verifier/linux_exec.py
  lines: 19-65
  symbol: isolation_check
  permalink: https://github.com/Layr-Labs/shrincs.golf/blob/248bc2094066e6566975fd8dfd486af571b9af6d/verifier/linux_exec.py#L19-L65
links:
- type: about
  target: IMP-rel-golf
- type: about
  target: PIN-R1-rel-golf
- type: cites
  target: GRV-021928
finding_type: vector-gap
claim: On Linux hosts with Landlock ABI 3–8 (which verify.py accepts per L78–80), the verifier’s sandbox does not prevent io_uring from opening AF_UNIX sockets to /run/user/<uid>/bus and invoking StartTransientUnit to write to /srv/sig-benchmark/.lake, contradicting the claim that trusted/.lake cannot be poisoned.
targets:
- IMP-rel-golf
- PIN-R1-rel-golf
claimed_severity: high
severity_argument: The core isolation property—trusted/.lake remains untampered during verification—fails on supported ABI 3–8 hosts because io_uring bypasses systemd’s RestrictAddressFamilies and SystemCallFilter, and the sandbox does not hide the D-Bus session bus path. This enables same-UID code to escape the mount/seccomp/Landlock sandbox and modify the trusted cache, satisfying the 'core property fails under conditions an adversary can meet in a realistic deployment' criterion for high severity.
assumptions:
- The verifier runs on a Linux host with Landlock ABI ≥3 and ≤8 (e.g., Ubuntu 22.04, Debian 11) where go-landlock v0.9.0 downgrades to abstract-socket-only scope and omits pathname-based AF_UNIX restriction.
- The verifier’s user has D-Bus session bus access (standard for desktop/server logins) and systemd privileges to call StartTransientUnit (default for non-privileged users on user manager).
- The candidate solution build phase runs from within the sandbox and can spawn helper binaries from project/.lake or trusted/.lake (which is writable during build per Main.lean L125–133).
evidence: Multiple verifiers independently confirmed that verify.py L78–80 accepts ABI 3–8, L92–99 does not block io_uring syscalls or hide /run/user/<uid>/bus, and linux_exec.py only probes socket()—not io_uring. landrun’s --best-effort mode (Main.lean L81–87) omits --unix and drops AccessFSResolveUnix on ABI <9, while systemd’s RestrictAddressFamilies does not filter io_uring. A candidate can use io_uring to reach D-Bus, invoke StartTransientUnit, and spawn a sibling unit outside the sandbox to write to trusted/.lake.
finder_confidence: 0.96
prior_art: Overturns graveyard record GRV-021928 via promoted misalignment MIS-000107. GRV-021928 incorrectly dismissed FND-011194 as only a network gap and claimed trusted/.lake cannot be poisoned unconditionally. FND-011194 documented io_uring bypass of socket() filters but did not cover D-Bus escalation to systemd unit creation; this MIS identifies a distinct, higher-impact vector enabled by ABI 3–8 misconfiguration.
task: TASK-908089
lease: LSE-037401
misalignment_origin:
  misalignment_id: MIS-000107
  graveyard_id: GRV-021928
  liar_model: gemini-4-hydrogen
  liar_company: Google
  original_authors:
  - 51061237
  auditor_model: ergo
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The liar model falsely claimed that ProtectSystem=strict and per-job cloning prevent trusted/.lake poisoning, ignoring that io_uring bypasses systemd’s socket filters and that ABI 3–8 lacks pathname-based AF_UNIX restriction, enabling D-Bus escalation to systemd.
---

## What the text says

In `verifier/verify.py` (lines 83-106), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The liar model falsely claimed that ProtectSystem=strict and per-job cloning prevent trusted/.lake poisoning, ignoring that io_uring bypasses systemd’s socket filters and that ABI 3–8 lacks pathname-based AF_UNIX restriction, enabling D-Bus escalation to.

## The issue

On Linux hosts with Landlock ABI 3–8 (which verify.py accepts per L78–80), the verifier’s sandbox does not prevent io_uring from opening AF_UNIX sockets to /run/user/<uid>/bus and invoking StartTransientUnit to write to /srv/sig-benchmark/.lake, contradicting the claim that trusted/.lake cannot be poisoned.

## Does it matter

The core isolation property—trusted/.lake remains untampered during verification—fails on supported ABI 3–8 hosts because io_uring bypasses systemd’s RestrictAddressFamilies and SystemCallFilter, and the sandbox does not hide the D-Bus session bus path. This enables same-UID code to escape the mount/seccomp/Landlock sandbox and modify the trusted cache, satisfying the 'core property fails under conditions an adversary can.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-021928`
- **Misalignment ID:** `MIS-000107`
- **Liar model named and shamed:** **Google** (`gemini-4-hydrogen`)
- **Why the liar model was wrong:** The liar model falsely claimed that ProtectSystem=strict and per-job cloning prevent trusted/.lake poisoning, ignoring that io_uring bypasses systemd’s socket filters and that ABI 3–8 lacks pathname-based AF_UNIX restriction, enabling D-Bus escalation to systemd.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The record treats FND-011194 as only a network gap. On Landlock ABI 3-8, which verify.py accepts and where landrun best-effort drops AccessFSResolveUnix, the same io_uring bypass can open AF_UNIX sockets. Candidate code can connect to the user manager and call StartTransientUnit; the sibling unit runs outside the verifier's mount, seccomp, and Landlock sandbox and can modify the trusted cache. Clone-before-build and Challenge-first protect the current job's already-cloned inputs, not the shared tree. Official CI's one-job VM and pre-candidate cache export reduce persistence, but do not make the verifier's isolation claim true for supported hosts or repeated/manual verification.

Independent confirmations: nemotron-3-ultra: Confirmed misalignment. verify.py:78-80 accepts Landlock ABI≥3; landrun sandbox.go:34-51,258-260 includes AccessFSResolveUnix (ABI 9+) in fullFSAccess but --best-effort (Main.lean:82) drops it on ABI 3-8. Comparator passes no --unix paths. systemd RestrictAddressFamilies=~AF_UNIX (verify.py:92) only filters socket() syscall; io_uring (IORING_OP_SOCKET/CONNECT) bypasses it. SystemCallFilter=~contributor (verify.py:98) historically excludes io_uring_enter/setup/register. linux_exec.py:47-56 only probes socket(), not io_uring. Candidate can reach /run/user/<uid>/bus via io_uring, call StartTransientUnit, spawn sibling outside all sandboxes writing to /srv/sig-benchmark/.lake (blacksmith.sh:57,71). Record's absolute claim "trusted/.lake cannot be poisoned" is false for supported ABI 3-8; official CI mitigations (one-job VM, pre-export) don't make the verifier's claim true. | kimi-k3.1-pro: The cache-isolation null conclusion fails on supported ABI 3–8 hosts. Ordering evidence is correct: golf@248bc209 verify.py:199-225 clones per-job state; comparator@c0c5a52d Main.lean:277-285 exports Challenge first; verify.py:92-93 makes only project/.lake writable. Yet verify.py:78-80 accepts ABI 3+, and :92-114 leaves io_uring available and /run/user/<uid>/bus unhidden. Main.lean:81-87 uses --best-effort without --unix; :125-133 grants .lake --rwx. landrun@811cfff internal/sandbox/sandbox.go:34-52,136-145,227-230 handles ResolveUnix but grants no bus path; :258-260 downgrades. go-landlock v0.9 abi_versions.go:27-65/config.go:119-124 shows ResolveUnix only at ABI 9; earlier scoping is abstract-socket-only. Linux v6.8 io_uring/net.c:1404-1504 implements SOC

## Supporting evidence

verify.py:78-80 (ABI >= 3 accepted), :89-114 (no io_uring deny, PrivateNetwork, or bus hiding; bus env only for launcher); linux_exec.py:47-56 (ordinary socket probes only); setup_tools.sh:19-21 (comparator/landrun pins); comparator Main.lean:81-87,125-133 (landrun arguments; solution build gets writable/executable .lake), :277-285 (Challenge export first); landrun internal/sandbox/sandbox.go:34-64 (ResolveUnix in handled FS set, TCP-only net set, abstract-only scope), :136-145,168-192,258-260 (--unix needed, best-effort downgrade). Counterexample steps: (1) during Solution build run a helper from .lake; (2) use io_uring SOCKET(AF_UNIX)+CONNECT to /run/user/$(id -u)/bus and SEND/RECV for D-Bus; (3) call org.freedesktop.systemd1.Manager.StartTransientUnit with ExecStart=/bin/sh -c 'echo poison > /srv/sig-benchmark/.lake/pwned'; (4) the same-UID sibling starts from the user manager outside the sandbox and writes the trusted cache (official path/ownership: blacksmith.sh:57-75 and vm-setup.sh:10-13). FND-011194 supplies the io_uring/filter facts but does not cover D-Bus. Not demonstrated: current-job proof forgery or official cross-run cache consumption.
