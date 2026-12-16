#!/bin/sh
# Starts the Rust Task API of the release this file is in (ADR 5099). shrincs-api.service runs it through the drop-in that
# shrincs-server.sh writes, so the environment is the one of the TypeScript API: the unit, /etc/shrincs/api.env and the secrets.
#   start.sh            run the server
#   start.sh --check    only prove that the binary runs on this host and accepts the addresses; needs no secret, opens no database
set -eu
rel=$(cd "$(dirname "$0")/../.." && pwd -P)
: "${AWS_REGION:?AWS_REGION is missing (/etc/shrincs/api.env)}"

# TypeScript has these addresses in its code. Rust has no default for them: without GITHUB_API_BASE it would start without a
# word, with sign-in and content sync off and the content of the release instead of the newer synced one.
export ALLOW_REAL_CLIENTS=1
export GITHUB_WEB_BASE=https://github.com
export GITHUB_API_BASE=https://api.github.com
export GITHUB_DOWNLOAD_BASE=https://codeload.github.com
export LAMBDA_BASE="https://lambda.$AWS_REGION.amazonaws.com"
# The role of the instance. Without it Rust asks for fixed AWS keys.
export AWS_METADATA_BASE=http://169.254.169.254
# For comparisons only: stops the clock.
unset FIXED_NOW

if [ "${1:-}" = --check ]; then
  # The server reads the addresses first and the content second. Without content it must stop there, with exactly this message.
  unset CONTENT_ROOT
  want='task api failed to start: missing required environment variable CONTENT_ROOT'
  got=$(GITHUB_CLIENT_SECRET=check "$rel/bin/shrincs-api" 2>&1) || true
  [ "$got" = "$want" ] && exit 0
  echo "start.sh: the Rust API does not start on this host: $got" >&2
  exit 1
fi
exec "$rel/bin/shrincs-api"
