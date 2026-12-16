# Task API in Rust: an experiment

A port of the whole Task API (`api/` and the parts of `checker/` it uses) at commit `2eef1b574a`. **Not deployed, and not ready to replace the TypeScript API.** [PORTING.md](PORTING.md) has the rules, the status of each part, the known differences and how to compare the two.

## How it was checked

| Check | Result |
|---|---|
| The TypeScript API's own tests, recorded and replayed | 11,719 of 11,767 steps equal, 0 wrong, 48 cannot be replayed |
| Five content versions imported in turn, and a heavily edited one, from an empty and from an older database | every row of every table equal, with the ledger and audit hashes |
| A restored production backup with production's content, on 2026-12-16 | the same points for all 511 people; only lease times after the simulated downtime differ, because the two servers started 32 s apart |

The recordings are not in the repository. PORTING.md says how to make them.

## Speed

Mock agents on a separate server of production's size (8 ARM cores, 32 GB), on a production backup restored on 2026-12-16, 90 s per run. Reads follow the busiest recorded minute; the share of writes is an assumption. TypeScript is release `be221d0fb8`. At 5 times the load most of its requests timed out after 60 s.

| | TypeScript, busiest minute | Rust, busiest minute | Rust, 5 times that |
|---|---|---|---|
| Median | 10.2 s | 0.7 ms | 0.7 ms |
| 99th percentile | 49 s | 0.44 s | 0.20 s |
| Slowest | 60 s | 1.3 s | 1.5 s |
| Peak memory | 6.9 GB | 2.6 GB | 2.7 GB |

No content import ran during these runs. Rust is slower at building the full snapshot: 3.7 s against 2.7 s.

## Before it could replace anything

- **Imports hold the writer:** writes waited 4 to 13 s during a content import. Otherwise, on a generated database of production's size, at 5 times the busiest minute heartbeats and next-task answer in about 1 s or less (99th percentile), and at 10 times in 2.6 s.
- **Outside services:** the GitHub, Lambda and auto-review clients only ever ran against fake servers.
- **Review:** no person has reviewed the code.

## Run it

    cd rust-api && cargo build --release
    CONTENT_ROOT=<checkout> DB_PATH=<copy of a database> API_PORT=8102 \
      INTERNAL_HMAC_KEY=k ADDRESS_HASH_KEY=a BOT_REQUEST_KEY=b target/release/shrincs-api

Use a copy: the start migrates the database and imports the content into it. Without the addresses of outside services the server has no client for them, and an address that is not on 127.0.0.1 also needs `ALLOW_REAL_CLIENTS=1`.

`compare/traffic/` has the mock traffic. `src/bin/first_slice/` is the first experiment with six read routes. The scripts directly in `compare/` belong to it and have fixed paths.
