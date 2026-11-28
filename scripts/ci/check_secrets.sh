#!/bin/sh
# Thin POSIX wrapper: run the deterministic secrets-hygiene gate from the repo root.
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$repo_root"
exec python3 scripts/ci/check_secrets_hygiene.py "$@"
