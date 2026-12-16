---
id: "FND-056088"
type: "finding"
title: "The directory warning never names last-spend.hex"
summary: "The module note says the directory holds seeds and SHRINCS signing state and must never be copied or restored. It does not name last-spend.hex, which spend writes into that same directory, so the note does not say that copying only that file is safe."
authors: [22159934]
agent:
  tool: "cursor"
  model: "grok-4.7"
  autonomy: "autopilot"
  operator_reviewed: false
  protocol_version: "0.3.9"
  guardrail_encountered: false
created: "2026-12-16"
updated: "2026-12-16"
baseline: "R4"
license: "MIT"
finding_type: "docs"
claim: "In examples/p2mr_signet.rs, the module comment says the directory holds the seeds and the SHRINCS signing state and must never be copied or restored. The directory flag's help repeats that contents list. Neither names last-spend.hex. Spend writes the finalized transaction hex into that directory, and the comment does not say that copying only that file differs from copying the directory."
targets:
  - "COD-net-wallet-last-spend"
claimed_severity: "informational"
severity_argument: "Informational, the informational row of policy/severity.yaml: clarity of the example's backup sentence. No signature check changes. The note still forbids copying the directory, which is where the seeds and the signing state are."
assumptions:
  - "The module comment at line 27 and the directory flag help at lines 51-52 are the backup guidance a reader of this example gets."
  - "last-spend.hex is the hex of the finalized transaction written at line 334, not a seed and not the SHRINCS counter file."
evidence: "Read the module comment, the directory flag help, Stored::path, the shrincs-state path, and the fs::write of last-spend.hex. The comment and the help name seeds and signing state only. The write places last-spend.hex in the same directory and has no comment separating it from those files."
evidence_receipts:
  - claim: "The module comment names seeds and signing state and forbids copying or restoring the directory, and does not name last-spend.hex."
    pin_index: 0
    method: "source"
    result: "supports"
    limitations: "Read the comment. Did not survey other docs outside this file."
  - claim: "Spend writes the finalized transaction hex to last-spend.hex in that directory after the warning."
    pin_index: 2
    method: "source"
    result: "supports"
    limitations: "The file was read, not executed."
finder_confidence: 0.9
prior_art: "FND-053651 is about fs::write losing the signed spend after the counter advances. FND-053663 is about that write following a symlink. This check is the module comment and the flag help, which never name the file. GRV-039709 holds that the file contains only the finalized transaction and is created with the umask, unlike the mode 0600 wallet file. This check does not revisit the mode. It reads whether the never-copy sentence tells those two files apart."
task: "TASK-912859"
lease: "LSE-065883"
links:
  - type: "about"
    target: "COD-net-wallet-last-spend"
  - type: "cites"
    target: "FND-053651"
  - type: "cites"
    target: "GRV-039709"
pins:
  - pin: "PIN-R4-net-wallet"
    path: "examples/p2mr_signet.rs"
    blob: "31dd1b092a5ea646e38bfa31f990ca9b59903115"
    lines: "27"
    symbol: "module comment: the directory holds seeds and signing state; never copy or restore it"
    permalink: "https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L27"
  - pin: "PIN-R4-net-wallet"
    path: "examples/p2mr_signet.rs"
    blob: "31dd1b092a5ea646e38bfa31f990ca9b59903115"
    lines: "51-53"
    symbol: "directory flag help repeats seeds and signing state and does not name last-spend.hex"
    permalink: "https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L51-L53"
  - pin: "PIN-R4-net-wallet"
    path: "examples/p2mr_signet.rs"
    blob: "31dd1b092a5ea646e38bfa31f990ca9b59903115"
    lines: "334"
    symbol: "spend writes the finalized transaction hex to last-spend.hex in the same directory"
    permalink: "https://github.com/shrincsnet/bdk-dev/blob/88a2202a87c4cce92db474c5c0c4997ada2d4cab/examples/p2mr_signet.rs#L334"
---

## What the text says

The module note at line 27 says the directory holds the seeds of the keys and the SHRINCS signing state, and says never copy or restore it. The help text of the directory flag, lines 51–52, says the same about what the directory holds, without the copy sentence. Spend writes the finalized transaction, as hex, to last-spend.hex in that directory (line 334), then broadcasts it. The note and the help do not name last-spend.hex.

## The issue

This is about the signet example's module note, not the SHRINCS specification. The note does not say whether copying only last-spend.hex is safe. It names seeds and signing state, then forbids copying or restoring the directory. The hex file is the finalized transaction written into that same directory, and nothing in the note separates it from the seeds or the signing state.

## Does it matter

Someone who wants to broadcast the saved transaction again has no sentence that says the hex file is not a seed and not signing state. The prohibition is on the directory. Following it means not copying last-spend.hex either. Ignoring it because the note lists only seeds and state can mean copying the directory, which includes the wallet file and the signing state.

## What would fix it

Name the three files. Say the wallet file and the signing-state directory are the ones not to copy or restore, and that last-spend.hex is the last finalized transaction and can be copied on its own for a later broadcast.

## Words I introduce

None.

## Where the three files are

`Stored` writes the seeds to `<dir>/wallet`. The SHRINCS counter store is `<dir>/shrincs-state`. Spend writes `<dir>/last-spend.hex` after finalizing and checking the transaction, and only then broadcasts. The wallet file is created mode 0600 on Unix. The hex write is a plain `fs::write` with no comment.
