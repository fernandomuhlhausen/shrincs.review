# 5099 — The Rust Task API beside the TypeScript API on the API host

Status: PROPOSED
Date: 2026-12-16
Spec references: 03 §2.3 A (API host), §2.3 G (backups); ADRs 0002, 0031, 5010, 5013, 5070

## Context
`rust-api/` is a port of the Task API that uses the same database, content directory and environment. To try it in
production, the host needs both servers, a switch that takes one restart, and a way back that needs neither a new
release nor a change to the database. Releases as they are made and installed today must not change.

## Options considered
1. A second service on a second port, with CloudFront or a proxy choosing. Two servers would write to one database. Each
   assumes it is the only writer, so this is out.
2. A setting in `api.env` that a new `install.sh` and unit read. This changes every release, and an older release with
   the setting still there would look for a program it does not have.
3. A drop-in for `shrincs-api.service`, written by a command in the releases that carry the Rust binary.

## Decision
Option 3.

- **Package.** `bun run package -- --rust-api <binary>` adds `bin/shrincs-api` and `host/rust/`, both covered by
  `SHA256SUMS`, and `rust_api_sha256` in `release.json` and the manifest. Without the option the tarball is byte for byte
  what it was. The packager refuses a binary for another machine than `bin/bun`, a checkout in which `api/` and
  `rust-api/` have different database migrations, and a binary that lacks one of them or knows more.
- **Switch.** `host/rust/shrincs-server.sh` takes `status`, `rust` or `typescript`. No drop-in means TypeScript.
  `install.sh` and the units are unchanged.
- **The choice holds for one release and its files.** The drop-in holds the version and the SHA-256 of the
  `bin/shrincs-api` and `host/rust/start.sh` that went on trial. Every start compares them, as `install.sh` can replace a
  release under the same version. On another release, or if one of the files differs, is missing or cannot be read, the
  same drop-in starts TypeScript and says so in the journal. So everything that was not on trial begins on TypeScript, and
  the operator switches again. Installing the same files again keeps the choice. This guards against a mix-up, not against
  someone with root on the host, and it does not cover `api.env` or the libraries of the system.
- **On trial first.** The checksum, the binary and the addresses are checked while TypeScript still serves. The drop-in
  then goes to `/run`, and to `/etc` only when Rust is healthy. If Rust ends or is not healthy in 120 seconds, the
  command goes back to TypeScript. It runs as a systemd unit of its own, so it finishes when the SSM session is lost. A
  reboot during the trial ends on TypeScript.
- **Configuration.** The service, its sandbox, `api.env` and the secrets stay the same. `host/rust/start.sh` adds only the
  addresses that TypeScript has in its code and Rust wants named (GitHub, Lambda, the instance metadata service), and
  `ALLOW_REAL_CLIENTS=1`.

## Consequences
- `hostctl` (secrets, snapshot, export, operator controls) stays TypeScript beside either server.
- Both servers must know the same database schema. A migration in `api/` blocks a release with the Rust API until it is
  ported. Other changes in `api/` or `checker/` are not detected: a server that is behind answers by older rules.
- After the trial nothing goes back by itself: if Rust fails later, systemd restarts Rust, and an operator switches.
- A switch costs the same downtime as a restart of the server that starts.

## Configuration: every variable, and what Rust does with it
Read the same way by both: `API_PORT` (then `PORT`), `DB_PATH` (then `DATABASE_PATH`), `SITE_ORIGIN`, `API_BASE`,
`PROTOCOL_VERSION`, `CONTENT_REPO`, `MINISIGN_PUBKEY`, `JOB_QUOTA_PER_DAY`, `ADMIN_HTTP_CONTROLS`, `CONTENT_STATE_DIR`,
`CONTENT_SYNC_INTERVAL_SECONDS`, `CONTENT_SYNC_MIN_GAP_SECONDS`, `ISSUE_FILER`, `AUTO_REVIEW` and its `_FUNCTION_NAME`,
`_MODELS`, `_MODEL` and `_MAX_IN_FLIGHT`, `HTTPS_PROXY`, `NO_PROXY`, `EXPORT_DIR`, `RELEASE_VERSION`, `RELEASE_FILE`,
`GITHUB_APP_READ_TOKEN`, and the four required secrets.

Read by neither server, only by `hostctl`, `install.sh` or Litestream: `PLATFORM_REPO`, `BACKUP_BUCKET`, `SITE_BUCKET`,
`SECRET_ARNS`, `SNAPSHOT_LOCK_DAYS`, `SECRETS_FETCH_ATTEMPTS`, `AWS_S3_US_EAST_1_REGIONAL_ENDPOINT`.

| Variable | Difference in Rust | On the host |
|---|---|---|
| `GITHUB_WEB_BASE`, `GITHUB_API_BASE`, `GITHUB_DOWNLOAD_BASE`, `LAMBDA_BASE`, `AWS_METADATA_BASE`, `ALLOW_REAL_CLIENTS` | Only in Rust. Without them the service behind each is off, some of them without an error | `start.sh` sets them |
| `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` | Needed only when `GITHUB_WEB_BASE` is set; always in TypeScript | Set |
| `AWS_REGION` | Must be set when `LAMBDA_BASE` is | Set; `start.sh` stops without it |
| `AWS_ACCESS_KEY_ID` and the like | Ignored when `AWS_METADATA_BASE` is set: always the role of the instance | Not set |
| `CONTENT_SYNC` | Also off without `GITHUB_API_BASE`; `1` without it stops the start | `start.sh` sets the address |
| `CONTENT_ROOT` | Required; TypeScript has a default | The unit sets it |
| `HOST` | 127.0.0.1 by default, not 0.0.0.0 | The unit sets 0.0.0.0 |
| `READ_WORKERS` | `0` affects only the building of snapshots, not MCP searches | Not set |
| `MAX_CONNECTIONS` | Only in Rust: 800 open connections, more wait | Not set |
| `FIXED_NOW` | Only in Rust: stops the clock | `start.sh` removes it |
| `NODE_EXTRA_CA_CERTS` | Ignored. Rust trusts the certificates of the system (`/etc/ssl/certs`), Bun its own list | Not set. The host needs `ca-certificates` |
