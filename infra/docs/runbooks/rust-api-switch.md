# Runbook: switch the Task API between TypeScript and Rust (ADR 5099)

TypeScript is the default. The Rust API uses the same database, settings and content, so a switch is one restart. Nothing
in the database is converted, in either direction. **During a switch the API does not answer**, as with any restart: it
imports the content before it listens.

## Make a release that has both
Build the binary for arm64 from the same checkout, against a glibc no newer than the host's (Ubuntu 24.04 has 2.39), and
pack it:
```sh
bun run package -- --host-only --litestream <asset> --rust-api <path to the arm64 shrincs-api>
```
Upload and install it as usual. It starts on TypeScript.

## Switch
On the host, through SSM:
```sh
sudo /opt/shrincs/current/host/rust/shrincs-server.sh status
sudo /opt/shrincs/current/host/rust/shrincs-server.sh rust
```
- `rust` first checks the files while TypeScript still serves. Then it switches and waits until `/healthz` is good three
  times in a row.
- If Rust is not healthy within 120 seconds, or ends, the command **goes back to TypeScript by itself** and says so.
  `SHRINCS_SWITCH_TIMEOUT=<seconds>` changes the limit (put it after `sudo`).
- A lost session does no harm: the switch goes on. Read its result with `journalctl -t shrincs-server`.

## Go back
```sh
sudo shrincs-server typescript
```
If that command fails, do by hand what it does:
```sh
sudo rm -f /etc/systemd/system/shrincs-api.service.d/50-rust.conf /run/systemd/system/shrincs-api.service.d/50-rust.conf
sudo systemctl daemon-reload && sudo systemctl restart shrincs-api
```

**Go back at once, look for the cause later,** if one of these happens:
- `ALERT api-` or `ALERT content-sync-failed` in the log that does not stop after one round,
- the service restarts by itself, or its memory nears the 12 GB limit,
- more answers with status 5xx than before, or sign-in, claims or pull request checks fail,
- `/api/v1/audit/verify` does not say `"ok":true`,
- points of people change without a merge that explains it,
- the Litestream log shows errors, or a restore test fails.

## Watch after a switch to Rust
1. `sudo shrincs-server status`. It must say `running: rust`. The log lines must name `https://github.com`,
   `https://api.github.com` and the Lambda address. If one is `null`, sign-in, content sync or bug reports are off: go back.
2. `journalctl -fu shrincs-api`. Rust does not write the `sqlite.read_slow` and `sqlite.write_slow` lines.
3. `curl -s localhost:8080/api/v1/audit/verify`
4. `cat /var/lib/shrincs/content/state.json` after the next merge to `main`: the commit must move.
5. `systemctl status litestream shrincs-snapshot.timer shrincs-export.timer`, and the restore test of
   `infra/host/README.md` within the first hour.

## Good to know
- **A new release starts on TypeScript,** also if it carries the Rust API. Run `rust` again. The same holds for a release that was
  packed again under the same version with another Rust binary or `start.sh`. The journal then says
  `is not installed as it was chosen: starting TypeScript`.
- **After a rollback to an older release, run `shrincs-server typescript`.** The old choice does nothing there, but it
  counts again if the same release comes back with the same files.
- A reboot keeps the choice. During a trial it ends on TypeScript.
- `shrincs-admin`, snapshots and exports work the same beside either server.
- Never start the two servers side by side on one database.
