#!/bin/sh
# Deterministic SDD document gates, shared by verify.sh and the docs-only CI
# path. Keep the list here only: a gate added in one path must reach both.
set -eu

python3 scripts/ci/check_sdd_completeness.py --root .
python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md
python3 scripts/ci/check_task_id_uniqueness.py --root .
python3 scripts/ci/check_converge_append_only.py --root .
