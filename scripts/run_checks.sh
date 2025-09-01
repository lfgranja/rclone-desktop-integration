#!/bin/bash
# This script runs all quality checks for the project.
set -euo pipefail # Exit on error, unset variable, or pipe failure.

# --- Run checks for the main project ---
echo "--- Checking main project dependencies for vulnerabilities ---"
poetry run pip-audit --strict --local

echo "--- Running formatter check (root) ---"
poetry run ruff format . --check

echo "--- Running linter (root) ---"
poetry run ruff check .

echo "--- Running type checker (root) ---"
poetry run mypy .

echo "--- Running tests (root) ---"
poetry run pytest || ([ $? -eq 5 ] && echo "No tests found in root. Continuing..." || exit 1)


# --- Run checks for the rclone-vfs-native-library component ---
echo "--- Setting up and checking rclone-vfs-native-library ---"
( # Start a subshell to isolate the directory change
  cd rclone-vfs-native-library || exit 1
  echo "--- Installing dependencies for rclone-vfs-native-library ---"
  poetry install

  echo "--- Running tests for rclone-vfs-native-library ---"
  poetry run pytest || ([ $? -eq 5 ] && echo "No tests found in rclone-vfs-native-library. Continuing..." || exit 1)
) # Exit if the subshell fails


echo ">>> All checks passed successfully!"
echo ">>> Checks script finished."
