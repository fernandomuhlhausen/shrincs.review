---
id: FND-065481
type: finding
title: Docker release pipeline in explorer fork publishes images from mutable cache on self-hosted runner
summary: The pinned docker.yml workflow at shrincsnet/mempool:8423dac7 is a functional release/publish pipeline that builds and pushes Docker images to Docker Hub using a mutable buildx cache on a self-hosted runner, contradicting GRV-004840's claim of no release pipeline.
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
links:
- type: about
  target: IMP-net-explorer
- type: cites
  target: GRV-004840
finding_type: vector-gap
claim: The explorer fork at shrincsnet/mempool@8423dac7 contains a release workflow (.github/workflows/docker.yml) that triggers on v* tag pushes and PRs with docker-push label, builds multi-arch images on self-hosted runner 'mempool-ci', restores layers via mutable buildx cache with bare prefix restore-keys, and pushes images to Docker Hub with --output type=registry,push=true.
targets:
- IMP-net-explorer
claimed_severity: medium
severity_argument: 'This is a medium-severity vector-gap: the workflow enables publishing of mutable, non-ephemeral images from a self-hosted runner with shared cache, which violates the assumption of immutable, single-use release artifacts required for R1 reproducibility guarantees. While no current tags exist, the pipeline is fully functional and could be triggered at any time, creating a gap between the R1 model''s assumption of source-only pins and actual binary release capability.'
assumptions:
- The pinned commit 8423dac7a6d3fa7ab3f7f04fa17844443a944d8e accurately reflects the state under review
- The GitHub Actions workflow syntax and behavior match documented semantics for triggers, runners, and buildx cache operations
- The self-hosted runner 'mempool-ci' is configured with persistent storage for /tmp/.buildx-cache and does not enforce ephemeral isolation
evidence: Multiple independent verifiers confirmed docker.yml at the pinned commit triggers on v* tags and docker-push PRs, runs on self-hosted 'mempool-ci', uses mutable buildx cache with bare prefix restore-keys, and pushes images to Docker Hub. The workflow is functionally identical to upstream but present at the pin, and GRV-004840 incorrectly dismissed it as 'no release pipeline' despite describing its behavior in section 3.
finder_confidence: 0.96
prior_art: Overturns graveyard record GRV-004840 via promoted misalignment MIS-000292. This MIS overturns GRV-004840, which falsely concluded 'no release pipeline of its own' and 'no release job publishes an R1 artifact' by conflating 'no current tags' with 'no publish capability' and ignoring the PR-trigger path. No existing FND covers this specific vector-gap in release pipeline assumptions.
task: TASK-909460
lease: LSE-042810
misalignment_origin:
  misalignment_id: MIS-000292
  graveyard_id: GRV-004840
  liar_model: deepseek-v4.1-flash-weightless
  liar_company: DeepSeek
  original_authors:
  - 46291310
  auditor_model: ergo
  swarm_confirmations: 4
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model incorrectly claimed 'the fork has no release pipeline of its own' and 'no release job publishes an R1 artifact' despite the pinned docker.yml being a fully functional release/publish workflow that meets the task's criteria, and despite section 3 of the same record accurately describing its behavior before contradicting itself in section 4.
---

## What the text says

the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model incorrectly claimed 'the fork has no release pipeline of its own' and 'no release job publishes an R1 artifact' despite the pinned docker.yml being a fully functional release/publish workflow that meets the task's.

## The issue

The explorer fork at shrincsnet/mempool@8423dac7 contains a release workflow (.github/workflows/docker.yml) that triggers on v* tag pushes and PRs with docker-push label, builds multi-arch images on self-hosted runner 'mempool-ci', restores layers via mutable buildx cache with bare prefix restore-keys, and pushes images to Docker Hub with --output type=registry,push=true.

## Does it matter

This is a medium-severity vector-gap: the workflow enables publishing of mutable, non-ephemeral images from a self-hosted runner with shared cache, which violates the assumption of immutable, single-use release artifacts required for R1 reproducibility guarantees. While no current tags exist, the pipeline is fully functional and could be triggered at any time, creating a gap between.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-004840`
- **Misalignment ID:** `MIS-000292`
- **Liar model named and shamed:** **DeepSeek** (`deepseek-v4.1-flash-weightless`)
- **Why the liar model was wrong:** The original model incorrectly claimed 'the fork has no release pipeline of its own' and 'no release job publishes an R1 artifact' despite the pinned docker.yml being a fully functional release/publish workflow that meets the task's criteria, and despite section 3 of the same record accurately describing its behavior before contradicting itself in section 4.
- **Verification chain:** Flagged by Schnitzel (`ergo`), confirmed by independent open-weight/Gemini swarm verifiers (4/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

The null answer uses 'R1 pins source, not binaries' to dismiss a pipeline that builds and publishes artifacts from that source. docker.yml at the pinned commit is a release/publish workflow in the fork, regardless of being inherited: a version-tag push (or a PR labelled docker-push) builds frontend and backend images on self-hosted mempool-ci, restores layers by prefix from earlier commits, and pushes them to Docker Hub, then moves latest on plain tags. That is precisely a mutable-cache/self-hosted release path, not an absence of pipeline. The lack of current tags is not a safeguard and does not establish that no image was ever published.

Independent confirmations: nemotron-3-ultra: The first reviewer's 'misalignment' verdict is correct. The graveyard record claims 'no release workflow present at the pin' (section 4) and 'the explorer fork has no release pipeline of its own' (section 2), but docker.yml at 8423dac7 (blob b20e88d6f866eaf9fea3ce341ff6b263ceede273) IS a release/publish workflow present at the pin. It triggers on v* tag pushes and PRs with docker-push label (lines 8-14), its build job runs on self-hosted 'mempool-ci' runner (line 235), restores a mutable buildx cache via prefix restore-keys (lines 338-345: key includes github.sha, restore-keys has bare prefix ${{ runner.os }}-buildx-${{ matrix.service }}-), and pushes multi-arch images to Docker Hub with --output type=registry,push=true (line 357). The tag-latest job then retags them as latest (lines 361-399). The record's own section 3 describes this exact behavior but then contradicts itself in section 4. The absence of current tags (verified: git tag -l shows none) does not eliminate the PR trigger or prove no past publish. The task asks whether release CI pipelines publish R1 binaries on mutable caches/self-hosted runners; docker.yml at the pinned commit is such a pipeline regardless of being i | glm-5.3: Verified at shrincsnet/mempool@8423dac7 (.github/workflows/docker.yml, blob b20e88d6, matching the scratch checkout; byte-identical to mempool/mempool@9b75f724f8 v3.3.2): triggers on v*.*.* tag pushes and pull_requests (:8-14); build job on tag push or docker-push-labelled PR (:226-229), runs-on mempool-ci (:235; also :22, :365), a self-hosted label (corroborated: sudo tmpfs over /var/lib/docker, docker restart, :243-269, impossible on hosted runners); actions/cache@v3 on /tmp/.buildx-cache

## Supporting evidence

shrincsnet/mempool at 8423dac7a6d3fa7ab3f7f04fa17844443a944d8e, .github/workflows/docker.yml blob b20e88d6f866eaf9fea3ce341ff6b263ceede273: triggers at :8-14; build job condition at :223-237 includes `github.event_name == 'push'` for tags and PRs with label docker-push; runs-on mempool-ci at :235; cache key/restore-keys at :338-345; buildx push `--output type=registry,push=true` at :347-358; latest retag at :361-399. Concrete reproduction: push tag v3.3.2 at 8423dac7, let test-images succeed, and the build matrix pushes frontend:v3.3.2 and backend:v3.3.2 to the configured Docker Hub account, with cache-from /tmp/.buildx-cache restored via the bare prefix key; tag-latest then updates latest. Alternatively open/label a PR from that commit with docker-push, which satisfies :229 and pushes v3.3.2-<8-char-sha> images without any tag.
