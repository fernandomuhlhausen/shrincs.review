#!/bin/bash
# One server, one database copy, one traffic run.   run.sh ts|rust SCALE SECONDS SYNC_AT NAME
# The database: ../reads-db.ts, then grow.ts for the size of production, then sessions.ts (again when the copy is older than 30 minutes).
# Needs BUN, WORK (base.db, tars/, results go there), TREE (content at the start), RUST_BIN. CPUs 0-7 serve, 8-11 drive.
set -u
sha() { curl -s -H 'x-forwarded-for: 10.200.0.2' "http://127.0.0.1:18181/api/v1/status/live" | python3 -I -c 'import json,re,sys; m=re.search(r"\"latest_sha\": ?\"([0-9a-f]+)", sys.stdin.read()); print(m.group(1) if m else "none")'; }
kind=$1 scale=$2 secs=$3 sync=$4 name=$5; here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../.." && pwd); w=$WORK/$name; A=$(printf '1%.0s' $(seq 40)); B=$(printf '5%.0s' $(seq 40))
rm -rf "${w:?}"; mkdir -p "$w/state"; cp "$WORK/base.db" "$w/api.db"
HEAD_SHA=$A taskset -c 8-11 "$BUN" "$here/fake-github.ts" 18180 "$WORK/tars" > "$w/github.log" 2>&1 & g=$!
export API_PORT=18181 HOST=127.0.0.1 DB_PATH=$w/api.db CONTENT_ROOT=$TREE CONTENT_STATE_DIR=$w/state CONTENT_SYNC_MIN_GAP_SECONDS=0 CONTENT_SYNC_INTERVAL_SECONDS=${INTERVAL:-15} \
   GITHUB_CLIENT_ID=mock GITHUB_CLIENT_SECRET=mock INTERNAL_HMAC_KEY=$(printf '0%.0s' $(seq 64)) ADDRESS_HASH_KEY=$(printf '0%.0s' $(seq 32)) BOT_REQUEST_KEY=$(printf '0%.0s' $(seq 32)) FAKE_GITHUB=18180 GITHUB_API_BASE=http://127.0.0.1:18180 ${RUST_ENV:-}
t=$(date +%s%N)
if [ "$kind" = ts ]; then (cd "$root" && exec taskset -c 0-7 "$BUN" --preload "$here/only-local.ts" api/src/server.ts) > "$w/server.log" 2>&1 & else (cd "$root" && exec taskset -c 0-7 "$RUST_BIN") > "$w/server.log" 2>&1 & fi
s=$!; trap 'kill $s $g 2>/dev/null' EXIT
for _ in $(seq 600); do curl -sf -o /dev/null http://127.0.0.1:18181/healthz && break; kill -0 $s 2>/dev/null || { echo "server ended"; tail -5 "$w/server.log"; exit 1; }; sleep 0.1; done
echo "$name: ready after $(( ($(date +%s%N) - t) / 1000000 )) ms"
# Let the first sync of the same content finish, and the caches fill.
for _ in $(seq 240); do grep -q tarball "$w/github.log" && [ "$(sha)" = "$A" ] && break; sleep 0.5; done; sleep 10
# Bun keeps at most 256 requests open otherwise, and those that wait in the client count as slow.
BUN_CONFIG_MAX_HTTP_REQUESTS=4000 taskset -c 8-11 "$BUN" "$here/drive.ts" 18181 "$WORK/base.db" "$scale" "$secs" "$sync" 18180 "$B" $s "$w/out.json" 2>&1
echo "content now: $(sha | cut -c1-4)..."; grep VmHWM /proc/$s/status; echo "audit chain: $(curl -s -H 'x-forwarded-for: 10.200.0.1' http://127.0.0.1:18181/api/v1/audit/verify | cut -c1-160)"
kill $s; wait $s 2>/dev/null; echo "exit $?"; grep -cE "ALERT|rror" "$w/server.log"
