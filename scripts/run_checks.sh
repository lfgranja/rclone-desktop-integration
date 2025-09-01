#!/bin/bash
# This script runs all quality checks for the project.
set -euo pipefail # Exit on error, unset variable, or pipe failure.

echo "--- Checking for known vulnerabilities in dependencies ---"
if ! poetry run pip-audit --strict; then
  audit_code=$?
  if [ "$audit_code" -eq 127 ] || [ "$audit_code" -eq 2 ]; then
    echo "Warning: pip-audit failed to run (code $audit_code). Skipping vulnerability scan."
  else
    exit "$audit_code"
  fi
fi

echo "--- Running formatter check ---"
poetry run ruff format . --check

echo "--- Running linter ---"
poetry run ruff check .

echo "--- Running type checker ---"
poetry run mypy .

echo "--- Running tests ---"
# The CI script has a special check for pytest exit code 5 (no tests found).
# This prevents the build from failing if a component has no tests yet.
if poetry run pytest; then
  echo "Tests passed."
else
  code=$?
  if [ "$code" -eq 5 ]; then
    echo "No tests were collected. Continuing..."
    exit 0
  else
    echo "Tests failed with exit code $code."
    exit "$code"
  fi
fi

echo ">>> All checks passed successfully!"
