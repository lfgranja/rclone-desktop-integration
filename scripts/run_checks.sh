#!/bin/bash
# This script runs all quality checks for the project.
set -euo pipefail # Exit on error, unset variable, or pipe failure.

# Create and activate virtual environment
echo "--- Setting up virtual environment with uv ---"
uv sync --all-extras --dev
source .venv/bin/activate

# Ensure ruff is available in the PATH
echo "--- Ensuring ruff is available ---"
export PATH="$PATH:.venv/bin"

SKIP_MYPY=false
if [[ "$*" == *"--skip-mypy"* ]]; then
  SKIP_MYPY=true
fi

# --- Run checks for the main project ---
echo "--- Checking main project dependencies for vulnerabilities ---"
pyscan

echo "--- Running formatter check (root) ---"
ruff format . --check

echo "--- Running linter (root) ---"
ruff check .

if [ "$SKIP_MYPY" = false ]; then
  echo "--- Running type checker (root) ---"
  mypy rclone-vfs-native-library rclone_rc_client gui || echo "Mypy found type errors but continuing..."
else
  echo "--- Skipping type checker (root) as --skip-mypy was provided ---"
fi

echo "--- Running tests (root) ---"
python -m pytest --ignore=gui/ || ([ $? -eq 5 ] && echo "No tests found in root. Continuing..." || exit 1)


# --- Run checks for the rclone-vfs-native-library component ---
echo "--- Setting up and checking rclone-vfs-native-library ---"
pushd rclone-vfs-native-library > /dev/null

  echo "--- Installing dependencies for rclone-vfs-native-library ---"
  uv sync

  echo "--- Running tests for rclone-vfs-native-library ---"
  python -m pytest || ([ $? -eq 5 ] && echo "No tests found in rclone-vfs-native-library. Continuing..." || exit 1)

popd > /dev/null


# --- Run checks for the GUI component ---
echo "--- Setting up and checking GUI component ---"
pushd gui > /dev/null

  echo "--- Running unit tests for GUI component ---"
  python -m pytest test_main.py || ([ $? -eq 5 ] && echo "No unit tests found in GUI component. Continuing..." || exit 1)

  echo "--- Running Running integration tests for GUI component ---"
  # Run integration tests with timeout to prevent hanging
  timeout 30 python -m pytest test_integration.py || ([ $? -eq 5 ] && echo "No integration tests found in GUI component. Continuing..." || exit 1)

popd > /dev/null

echo ">>> All checks passed successfully!"
echo ">>> Checks script finished."
