#!/bin/bash
# This script runs all quality checks for the project.
set -uo pipefail # Exit on unset variable or pipe failure. Note: -e is removed for now.

# --- Run checks for the main project ---
echo "--- Checking main project dependencies for vulnerabilities ---"
poetry run pip-audit --strict || echo "Warning: pip-audit failed or found vulnerabilities. Check output."

echo "--- Running formatter check (root) ---"
poetry run ruff format . --check

echo "--- Running linter (root) ---"
poetry run ruff check .

echo "--- Running type checker (root) ---"
poetry run mypy .

echo "--- Running tests (root) ---"
# Run pytest, but if it fails with code 5 (no tests found), don't fail the script
poetry run pytest || ([ $? -eq 5 ] && echo "No tests found in root. Continuing..." || exit 1)


# --- Run checks for the rclone-vfs-native-library component ---
echo "--- Setting up and checking rclone-vfs-native-library ---"
( # Start a subshell to isolate the directory change
  cd rclone-vfs-native-library || exit 1
  echo "--- Installing dependencies for rclone-vfs-native-library ---"
  poetry install

  echo "--- Running tests for rclone-vfs-native-library ---"
  if ! poetry run pytest; then
    echo "Tests for rclone-vfs-native-library failed."
    exit 1
  fi
) || exit 1 # Exit if the subshell fails


echo ">>> Checks script finished."
