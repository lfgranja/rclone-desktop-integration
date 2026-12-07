#!/bin/sh
# Triple regression run (SC-008).
#
# Runs one command three times and requires an identical, failure-free nextest
# summary each time. Opt-in by design (like the lab probes): wiring it into
# verify.sh would triple the CI time, so it is run on demand or before a
# release.
#
# Usage:
#   sh scripts/ci/regression_runs.sh
#   REGRESSION_COMMAND='cargo nextest run -p rclone-infra --locked' sh scripts/ci/regression_runs.sh
set -u

RUNS=${RUNS:-3}
COMMAND=${REGRESSION_COMMAND:-"cargo nextest run --workspace --locked"}
OUT_DIR=${OUT_DIR:-"$(mktemp -d)"}

case "$RUNS" in
    '' | *[!0-9]*) echo "regression: FAIL (RUNS must be a positive integer)"; exit 2 ;;
esac
if [ "$RUNS" -lt 2 ]; then
    echo "regression: FAIL (RUNS must be at least 2 to detect divergence)"
    exit 2
fi

echo "regression: $RUNS runs of: $COMMAND"
echo "regression: logs in $OUT_DIR"

summary=""
run=0
while [ "$run" -lt "$RUNS" ]; do
    run=$((run + 1))
    log="$OUT_DIR/run-$run.log"
    if ! sh -c "$COMMAND" >"$log" 2>&1; then
        echo "regression: FAIL (run $run exited non-zero)"
        tail -20 "$log"
        exit 1
    fi
    current=$(grep -E 'Summary \[' "$log" | tail -1 | sed -E 's/^[[:space:]]*Summary \[[^]]*\] //')
    case "$current" in
        *failed*)
            echo "regression: FAIL (run $run reported failures: $current)"
            exit 1
            ;;
    esac
    if [ -z "$summary" ]; then
        summary="$current"
    elif [ "$summary" != "$current" ]; then
        echo "regression: FAIL (run $run diverged: '$current' != '$summary')"
        exit 1
    fi
    echo "regression: run $run ok ($current)"
done

echo "regression: PASS ($RUNS identical runs: $summary)"
