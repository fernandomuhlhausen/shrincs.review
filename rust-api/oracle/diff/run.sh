#!/bin/bash
# Runs imports.ts and imports.rs with the same arguments and compares databases and results.
#   run.sh OUT SEED ORDER FLAGS      (SEED "-" for an empty database; needs BUN, and the example `imports` built)
set -e
root=$(cd "$(dirname "$0")/../../.." && pwd)
trees=${TREES:-$HOME/.cache/shrincs-rust-oracle/trees}
mkdir -p "$1"
"$BUN" "$root/rust-api/oracle/diff/imports.ts" "$root" "$trees" "$@" > "$1/ts.out"
"$root/rust-api/target/release/examples/imports" "$trees" "$@" > "$1/rust.out"
diff "$1/ts.out" "$1/rust.out" && echo "results and random draws equal"
python3 -I "$root/rust-api/oracle/diff/imports.py" "$1"
