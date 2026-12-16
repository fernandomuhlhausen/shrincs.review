# infra/

The OpenTofu infrastructure for shrincs.review (03 §4). It lives in the monorepo (C31) and is covered by a CODEOWNERS rule that requires a maintainer.

**Status.** `tofu fmt -check -recursive infra`, and `tofu init -backend=false` + `tofu validate` for `bootstrap/`, `envs/prod/` and `envs/mail/` (every directory under `envs/` is picked up), pass with OpenTofu 1.13.11 and the pinned providers; `infra/tests/policy/tofu.test.ts` runs them in `bun run check` whenever `tofu` is on PATH. Nothing has been planned or applied: plan/apply needs AWS credentials and happens only on the admin box. Values that genuinely need the operator (account ID, amounts, a few IDs) are marked `# UNVERIFIED` in the code.

Providers (exact pins, lock files for linux_amd64 and linux_arm64 committed): `hashicorp/aws 6.75.0` (every root), `integrations/github 6.13.0` (envs/prod). OpenTofu `>= 1.13.0, < 1.14.0`.

## What runs where

| Where | What | Code |
|---|---|---|
| Admin box (default VPC, existing) | `tofu plan` and `apply` by hand. **No project workloads** (C4) | — |
| Main VPC `10.42.0.0/16`, public subnet | Egress proxy `t4g.nano` (squid, per-source allow-lists). The only internet path for private hosts; there is no NAT gateway | `modules/egress-proxy` |
| Main VPC, private API subnet | API host `t4g.xlarge`, **no public IP, no public ingress**. CloudFront reaches it through a VPC origin over HTTP on port 8080. S3/DynamoDB through gateway endpoints, everything else through the proxy | `modules/web-host` |
| Main VPC, private orchestrator subnet | Orchestrator Lambda (`enable_orchestrator`), egress only through the proxy | `modules/orchestrator` |
| Main VPC, private train subnet `10.42.11.0/24` | Merge-train host `m9g.large` (`enable_merge_train`, ADR 5098), **no public IP, no ingress**; egress through the proxy's train source and the S3/DynamoDB endpoints; GitHub tokens only from `broker-train` | `modules/merge-train`, `train-host/` |
| Outside the VPC | `auto-reviewer` Lambda (`enable_auto_reviewer`, ADR 0035): Bedrock profile only, HMAC secret only, API host invoke grant, ALERT alarms | `modules/auto-reviewer` |
| Runner VPC `10.43.0.0/16` (no IGW, NAT or peering; S3 endpoint and DNS Firewall only) | One job VM per job and one checker VM per verdict (`enable_runner_fleet`) | `modules/network`, `modules/runner-fleet` |
| Lambdas outside the VPC | webhook-ingest, hygiene, merge-queue, reconciler, sweeper, brokers (one per caller), site-deployer; with the fleet: dispatcher, result-collector, reaper | `modules/github-app-broker`, `modules/web-host`, `modules/runner-fleet` |
| CloudFront + ACM + S3 | Site distribution for `site_hostnames` (+ apex and `www` at launch) and the artifacts distribution. Certificates only from ACM; CAA allows only `amazon.com` | `modules/web-host`, `modules/dns` |
| Account-wide (phase 0) | State bucket, CloudTrail (compliance Object Lock), the $3,000/month account budget (alerts only, at $500/$1,000/$2,000/$3,000; ADR 5080), EBS/IMDS defaults, GuardDuty, IAM Access Analyzer, phase-1 admin-box policy | `bootstrap/` |
| Account-wide | Alarms, SNS, Bedrock budget (`llm_monthly_cap_usd`, alerts only), control-plane change alerts | `modules/observability` |
| SES inbound mail (own state `mail/terraform.tfstate`) | The operator-created receipt rule set, mail bucket and inbound topic (imported), and the `mail-forwarder` Lambda, which re-sends each message to the owner as readable mail. No Route 53 mail record is managed anywhere (ADRs 5081–5083) | `envs/mail`, runbook `docs/runbooks/mail.md` |
| GitHub (`enable_github`, by hand) | Rulesets M/B1/B2/T1 and labels, applied with the offline admin App | `modules/github` |

The decisions behind this layout: ADR 5001 (private API host and boot), 5002 (egress proxy allow-lists), 5003 (hostnames and the launch switch), 5004 (Lambda packaging and feature switches), in `/docs/adr`.

## Switches and hostnames (`envs/prod/variables.tf`)

| Variable | Default | Effect |
|---|---|---|
| `site_hostnames` | `["staging.shrincs.review"]` | Names on the site distribution; the first is canonical (`SITE_ORIGIN`, `TASK_API_BASE`) |
| `artifacts_hostname` | `artifacts.shrincs.review` | Cookie-less job-log host |
| `launch` | `false` | `false`: no record at the apex or `www` is created or changed. `true`: apex alias, `www` CNAME (redirected to the apex by a CloudFront Function), apex CAA and `_dmarc`. The apex MX (SES inbound), the DKIM CNAMEs and the SPF TXT are never touched (ADR 5081) |
| `enable_prelaunch_brokers` | `true` | `broker-webhost` and `broker-deployer` (`contents:read` on the private repo) exist |
| `enable_runner_fleet`, `enable_orchestrator`, `enable_github`, `enable_auto_reviewer` | `false` | The first deploy omits these modules |
| `enable_merge_train`, `merge_train_mode` | `false`, `dry-run` | ADR 5098. Needs `train_app_id`/`train_installation_id` (the `shrincs-review-train` App) in both modes; `live` is the owner's go, and the Ruleset M bypass is a separate owner step |

See `envs/prod/staging.tfvars.example` and `envs/prod/launch.tfvars.example`.

## First test deploy from the admin box (staging only)

1. Open a fresh Identity Center session with MFA (`aws sso login`). The admin box's instance role is read-only after phase 0 (Q-I14). Don't run any coding agent in this shell.
2. **Bootstrap**, once:
   ```
   cd infra/bootstrap
   tofu init
   tofu plan -out bootstrap.plan   # alert_email defaults to ops+alerts@shrincs.review
   tofu apply bootstrap.plan
   ```
   Then uncomment the backend in `bootstrap/versions.tf` and run `tofu init -migrate-state`. Confirm the GuardDuty detector and the analyzer exist.
3. **Register the GitHub Apps first** (owner actions 5 and 6; the webhook can stay inactive until step 7) and put `bot_app_id`/`bot_installation_id` in the tfvars: a precondition stops the plan while an enabled broker has no App ID. Then **build the Lambda zips** into repo-root `dist/lambda/<name>.zip` (`webhook-ingest`, `hygiene`, `broker`, `merge-queue`, `reconciler`, `sweeper`, `site-deployer`; plus `dispatcher`, `result-collector`, `reaper`, `orchestrator`, `auto-reviewer` when those switches are on). Each function's environment is exactly its `REQUIRED_ENV` (`tests/policy/lambda-env.test.ts`). `lambda_dist_dir` overrides the path. A `check` block warns at plan time when a zip is missing.
4. **Create the artifacts bucket and upload the API host release.** The bucket is created by the first apply, so run a targeted apply first:
   ```
   cd infra/envs/prod
   cp staging.tfvars.example staging.tfvars   # fill alert_email, api_release_version, api_release_sha256, ...
   tofu init
   tofu apply -var-file=staging.tfvars -target=module.web_host.aws_s3_bucket.artifacts
   aws s3 cp dist/api-host/api-host-<version>.tar.gz s3://shrincs-review-artifacts-<account>/releases/api-host/<version>.tar.gz
   ```
5. **Plan and apply**:
   ```
   tofu plan -var-file=staging.tfvars -out prod.plan
   ```
   Check in the plan that no `aws_route53_record` touches `shrincs.review.` or `www.shrincs.review.` (only `staging`, `artifacts` and ACM validation names). Paste the plan into the infra PR; apply it only after approval: `tofu apply prod.plan`.
6. **VPC-origin security group.** AWS creates `CloudFront-VPCOrigins-Service-SG` in the main VPC with the VPC origin. Look it up (`aws ec2 describe-security-groups --filters Name=group-name,Values=CloudFront-VPCOrigins-Service-SG`), set `vpc_origin_service_sg_id` in `staging.tfvars`, plan and apply again.
7. **Fill the secret containers** from the admin box (`tofu output secret_containers`), never through state: `aws secretsmanager put-secret-value --secret-id <arn> --secret-string file:///dev/shm/<file>`. At minimum `internal-hmac`, `api-host/*`, `github-webhook-secret`. Then restart the API service over SSM. Set the bot App's webhook URL (`aws lambda get-function-url-config`) and activate it.
8. **Verify** (phase 1 exit): `https://staging.shrincs.review/healthz` over CloudFront with a valid ACM certificate; SSM Session Manager works on both hosts; the API host role is denied `ec2:*`/`sqs:*`/`kms:*`; from the API host, `curl -x $HTTPS_PROXY https://github.com` works and `https://example.com` gets 403; restore of a Litestream backup and a snapshot is tested.

**Upgrades.** A new API release: upload the tarball, then run `sudo /usr/local/sbin/shrincs-install-release <version> <sha256>` through SSM Run Command (and update the two variables). At launch `api.env` is edited in place over SSM (`docs/runbooks/launch.md` step 12a). `tofu apply -var-file=... -replace=module.web_host.aws_instance.api` is only for rebuilds; the new host restores its database from the Litestream replica automatically in `install.sh` (`docs/runbooks/restore.md`). Setting `enable_prelaunch_brokers = false` changes the proxy allow-list, which rebuilds the egress proxy (`user_data_replace_on_change`): a short egress outage for the private hosts. A release can also carry the Rust Task API; it still starts on TypeScript (`docs/runbooks/rust-api-switch.md`, ADR 5099).

**Launch (phase 3).** Use `launch.tfvars.example` (`launch = true`, apex first in `site_hostnames`), plan, review that the only apex changes are the A/AAAA alias, CAA, `_dmarc` and the `www` CNAME (no MX: inbound mail must keep working), apply, then update `SITE_ORIGIN`/`API_BASE` in `/etc/shrincs/api.env` in place over SSM (`docs/runbooks/launch.md` step 12a). Rollback: set `launch = false`, apply, then UPSERT the three Squarespace records from `docs/runbooks/cutover.md`.

**GitHub rulesets.** Set `enable_github = true` with `bot_app_id`, `orchestrator_app_id`, `github_admin_app_id`, `github_admin_installation_id` and `github_admin_app_pem_file=/dev/shm/<key>` for that one session.

Secrets are created as **empty containers**; their values never enter state. The repository slug is configuration (`content_repo`, `platform_repo`, default `shrincsnet/shrincs.review`; ADR 0001).

## Owner actions the code does NOT do (03 §5.1)

1. Approve installing OpenTofu on the admin box, and approve each `apply`.
2. Confirm the SNS and Budgets email subscriptions. The account budget is $3,000 with alerts at $500/$1,000/$2,000/$3,000, and the runner hard ceiling is $3,000 (ADR 5080). Both go to `ops+alerts@shrincs.review`, which reaches the owner through SES inbound and the mail forwarder (`docs/runbooks/mail.md`).
3. ~~Dedicated member account or org CloudTrail/SCPs from the management account.~~ **Skipped by owner decision (ADR 0012):** the management account is off-limits and everything stays in `097610387654`. Delete the unused personal reference forks.
4. Create the GitHub org `shrincsnet` on GitHub Enterprise Cloud. Require 2FA, set the base permission to Read, and create the `maintainers` team.
5. Register `shrincs-review-login` (no permissions, device flow on, callback `https://<canonical>/auth/github/callback`) and `shrincs-review-bot` (user authorization off; webhook URL from `aws lambda get-function-url-config`; webhook secret generated on the admin box). Put the IDs in the tfvars; generate the bot key and install the bot.
6. Register `shrincs-review-orchestrator` (no webhook, no `workflows` permission), generate its key, and install it.
7. Apply the org settings and rulesets (manual checklist in `modules/github/README.md`, or `enable_github`).
8. Hand the App keys to `/dev/shm` on the admin box for the KMS import (`docs/runbooks/key-rotation.md`), then confirm the downloaded files are deleted.
9. Transfer the repository to `shrincsnet/shrincs.review`.
10. At Squarespace: turn on registrar lock and hardware 2FA, confirm auto-renew, keep the registration, and cancel the website plan after cutover.
11. Enable the Bedrock model access for Claude Opus 5.5 (inference profile `us.anthropic.claude-opus-5-5`) and confirm the routed foundation-model ARNs; keep the $1,000/month combined LLM cap.
12. Alarms go to `ops+alerts@shrincs.review` and CAA `iodef` to `ops+caa@shrincs.review` (owner decision, session 3). Verify the forwarder recipient in SES, or request production access (`docs/runbooks/mail.md` step 2).
13. ~~Organization trail and SCP guardrails from the management account.~~ **Skipped by owner decision (ADR 0012).**
14. Set up an Identity Center user with MFA for apply sessions, then attach `shrincs-review-ec2-phase1` and detach `shrincs-review-ec2-admin-use1`.
15. Remove the personal `gh` token from the admin box.
16. Create the offline minisign protocol signing key (each release is then signed with `bun run sign-protocol <version>`, ADR 0017).
17. Use hardware 2FA on the owner's GitHub and registrar accounts, and give the owner's agents a fine-grained token limited to the repo.
18. Turn on transfer lock for `shrincsnet.com`.
19. Confirm the `# UNVERIFIED` values: account ID, budget amounts, the apt package versions (`squid`, `sqlite3`, `zstd`; root variables `proxy_apt_packages` and `api_apt_packages`; set from the noble-updates/noble-security arm64 indexes on 2026-12-10, re-check before plan because the archive keeps only the newest version), the API subnet AZ (`api_subnet_az`: CloudFront VPC origins are not supported in every AZ ID, so check the AZ ID first) and the Bedrock foundation-model ARNs.

Also done by hand: close 80/443 on `launch-wizard-1`, encrypt the admin box root volume, set the admin box IMDS hop limit to 1, and delete `dev.shrincs.review`.

## Layout

`bootstrap/`, `envs/prod/` (root module, `*.tfvars.example`), `modules/*` (each has a README naming the spec sections, REQs and threat IDs it implements), `images/` (bake placeholders and the API host release contract), `tests/isolation/` (in-VM checks), `tests/policy/` (vitest static checks plus `tofu fmt`/`validate`; caches under the gitignored `.tofu-cache/`), `docs/runbooks/`, and `docs/adr/` (which points to `/docs/adr`). The threat model is in [THREAT-MODEL.md](THREAT-MODEL.md).

## Spec conflicts and how they are settled

ADR 0009 lists the conflicts inside 03; the owner settled them in session 2: `t4g.medium`; private API host behind a CloudFront VPC origin (certificates only from ACM); the orchestrator is a Lambda; job VMs use `shrincs-runner-io` with a PassRole scoped to that role; the reaper calls result-collector; the dispatcher broker stays `contents:read` and the dispatcher may read the internal HMAC secret; GuardDuty and Access Analyzer in `bootstrap`; CloudFront in `web-host`; `broker-backup` disabled; a dedicated `site-deployer`.
