#!/bin/sh
# Classifies a changed-file list into the CI scope (CI repaving, phase A1).
#
# Usage:
#   classify_changes.sh <file-with-paths>   (one path per line; "-" = stdin)
#   classify_changes.sh --self-test
#
# Prints exactly one word: "full" or "docs-only".
#
# Rules: a shared file (lockfiles, gate, workflows, toolchain/policy, CI
# scripts) or any file outside the docs allowlist forces "full". The allowlist
# is intentionally small: docs-only must mean that nothing executable,
# packaged or gated can change. This script only classifies; no job is
# skipped by it yet.
set -eu

# Paths that always force the complete gate, even inside docs-like dirs.
is_shared() {
    case "$1" in
        Cargo.toml | Cargo.lock | rust-toolchain.toml | clippy.toml | deny.toml | verify.sh)
            return 0 ;;
        package.json | package-lock.json | apps/desktop/package.json | apps/desktop/package-lock.json)
            return 0 ;;
        apps/desktop/src-tauri/Cargo.toml | apps/desktop/src-tauri/Cargo.lock \
            | apps/desktop/src-tauri/tauri.conf.json | apps/desktop/src-tauri/build.rs)
            return 0 ;;
        .github/workflows/* | scripts/ci/*)
            return 0 ;;
        *)
            return 1 ;;
    esac
}

is_docs() {
    case "$1" in
        .specify/* | docs/* | specs/* | *.md | LICENSE | README.md)
            return 0 ;;
        *)
            return 1 ;;
    esac
}

classify() {
    while IFS= read -r file; do
        [ -z "$file" ] && continue
        if is_shared "$file" || ! is_docs "$file"; then
            echo "full"
            return 0
        fi
    done
    echo "docs-only"
}

self_test() {
    failures=0
    check() {
        expected=$1
        input=$2
        observed=$(printf '%s' "$input" | classify)
        if [ "$observed" != "$expected" ]; then
            echo "FAIL expected=$expected observed=$observed input=$(printf '%s' "$input" | tr '\n' ' ')"
            failures=$((failures + 1))
        else
            echo "PASS $expected ($(printf '%s' "$input" | tr '\n' ' '))"
        fi
    }
    check docs-only '.specify/assessments/x/decide.md
specs/001-x/spec.md
docs/notes.md
'
    check full 'libs/domain/src/lib.rs
'
    check full '.github/workflows/ci.yml
'
    check full 'scripts/ci/regression_runs.sh
'
    check full 'Cargo.lock
'
    check full 'apps/desktop/src/lib/App.svelte
'
    check docs-only ''
    if [ "$failures" -ne 0 ]; then
        echo "SELF-TEST: FAIL ($failures)"
        return 1
    fi
    echo "SELF-TEST: PASS"
}

if [ "${1:-}" = "--self-test" ]; then
    self_test
    exit $?
fi

if [ "${1:-}" = "-" ] || [ -z "${1:-}" ]; then
    classify
else
    classify <"$1"
fi
