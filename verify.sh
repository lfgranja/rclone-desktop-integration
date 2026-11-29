#!/bin/sh
set -eu

# Formatting and lint run before tests (constitution III / ADR 0001).
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings

cargo nextest run --workspace --locked

# Supply-chain checks use the pinned deny.toml policy; no license metadata is changed.
cargo deny check
cargo audit

# Deterministic document gates; each fails the run on non-zero exit.
python3 scripts/ci/check_sdd_completeness.py --root .
python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md
python3 scripts/ci/check_task_id_uniqueness.py --root .
python3 scripts/ci/check_converge_append_only.py --root .

npm --prefix apps/desktop ci
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit

bash scripts/ci/check_secrets.sh

echo "verify: PASS (partial: Playwright pending until T004)"
