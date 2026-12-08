#!/bin/sh
# Triple regression run (SC-008).
#
# Runs one command three times and requires identical, failure-free results
# each time: the nextest summary and the normalized per-test status lines.
# Opt-in by design (like the lab probes): wiring it into verify.sh would
# triple the CI time, so it is run on demand or before a release.
#
# The command is shell-evaluated (`sh -c`) and echoed; pass only commands you
# would run yourself.
#
# Usage:
#   sh scripts/ci/regression_runs.sh
#   REGRESSION_COMMAND='cargo nextest run -p rclone-infra --locked' sh scripts/ci/regression_runs.sh
set -u

RUNS=${RUNS:-3}
COMMAND=${REGRESSION_COMMAND:-"cargo nextest run --workspace --locked"}
OUT_DIR=${OUT_DIR:-}
KEEP_LOGS=${KEEP_LOGS:-0}

case "$RUNS" in
    *[!0-9]*) echo "regression: FAIL (RUNS must be a positive integer)"; exit 2 ;;
esac
if [ "$RUNS" -lt 2 ]; then
    echo "regression: FAIL (RUNS must be at least 2 to detect divergence)"
    exit 2
fi

if [ -z "$OUT_DIR" ]; then
    OUT_DIR=$(mktemp -d)
    if [ "$KEEP_LOGS" != "1" ]; then
        trap 'rm -rf "$OUT_DIR"' EXIT
    fi
fi

echo "regression: $RUNS runs of: $COMMAND"
echo "regression: logs in $OUT_DIR (KEEP_LOGS=1 keeps them)"

summary=""
per_test=""
run=0
while [ "$run" -lt "$RUNS" ]; do
    run=$((run + 1))
    log="$OUT_DIR/run-$run.log"
    if ! sh -c "$COMMAND" >"$log" 2>&1; then
        echo "regression: FAIL (run $run exited non-zero)"
        tail -20 "$log"
        exit 1
    fi
    # CI sets CARGO_TERM_COLOR=always: strip ANSI CSI escapes before parsing.
    # A literal ESC keeps this working with BSD/macOS sed too; OSC sequences
    # are not emitted by nextest and are left untouched.
    clean="$OUT_DIR/run-$run.clean.log"
    esc=$(printf '\033')
    sed -E "s/${esc}\[[0-9;?]*[A-Za-z]//g" "$log" >"$clean"
    current=$(grep -E 'Summary \[' "$clean" | tail -1 | sed -E 's/^[[:space:]]*Summary \[[^]]*\] //')
    if [ -z "$current" ]; then
        echo "regression: FAIL (run $run produced no nextest Summary line)"
        exit 1
    fi
    case "$current" in
        *failed*)
            echo "regression: FAIL (run $run reported failures: $current)"
            exit 1
            ;;
    esac
    # Per-test identity without timings/ids: catches rotated or swapped tests
    # that keep the same counts.
    # Drop timing brackets and the (done/total) completion counter, which
    # depends on parallel scheduling order.
    current_tests=$(grep -E '^[[:space:]]*(PASS|FAIL|LEAK|SKIP) ' "$clean" \
        | sed -E 's/^[[:space:]]*//; s/\[[^]]*\]//g; s/\([[:space:]]*[0-9]+\/[0-9]+\)//g; s/[[:space:]]+/ /g' \
        | sort)
    if [ -z "$per_test" ]; then
        per_test="$current_tests"
    elif [ "$per_test" != "$current_tests" ]; then
        echo "regression: FAIL (run $run ran a different test set)"
        exit 1
    fi
    if [ -z "$summary" ]; then
        summary="$current"
    elif [ "$summary" != "$current" ]; then
        echo "regression: FAIL (run $run diverged: '$current' != '$summary')"
        exit 1
    fi
    echo "regression: run $run ok ($current)"
done

echo "regression: PASS ($RUNS identical runs: $summary)"
