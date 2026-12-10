#!/bin/sh
set -eu

# Formatting and lint run before tests (constitution III / ADR 0001).
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings

cargo nextest run --workspace --locked

# Supply-chain checks use the pinned deny.toml policy; no license metadata is changed.
cargo deny check
cargo audit

# Python contract tests for shell integrations (no GI runtime required).
python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py' -v

# Deterministic document gates; each fails the run on non-zero exit.
# Shared with the docs-only CI path so the two lists cannot drift.
sh scripts/ci/docs_gates.sh

npm --prefix apps/desktop ci
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit
npm --prefix apps/desktop run test:e2e

bash scripts/ci/check_secrets.sh

echo "verify: PASS"
