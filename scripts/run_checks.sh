#!/bin/bash
# This script runs all quality checks for the project.
set -euo pipefail # Exit on error, unset variable, or pipe failure.

echo "--- Checking for known vulnerabilities in dependencies ---"
poetry run pip-audit --strict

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
