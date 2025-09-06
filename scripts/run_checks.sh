#!/bin/bash
# This script runs all quality checks for the project.
set -euo pipefail # Exit on error, unset variable, or pipe failure.

SKIP_MYPY=false
if [[ "$*" == *"--skip-mypy"* ]]; then
  SKIP_MYPY=true
fi

# --- Run checks for the main project ---
echo "--- Checking main project dependencies for vulnerabilities ---"
poetry run pyscan

echo "--- Running formatter check (root) ---"
poetry run ruff format . --check

echo "--- Running linter (root) ---"
poetry run ruff check .

if [ "$SKIP_MYPY" = false ]; then
  echo "--- Running type checker (root) ---"
<<<<<<< HEAD
  poetry run mypy rclone-vfs-native-library rclone_rc_client gui
=======
  poetry run mypy .
>>>>>>> origin/main
else
  echo "--- Skipping type checker (root) as --skip-mypy was provided ---"
fi

echo "--- Running tests (root) ---"
VENV_PATH=$(poetry env info -p)
source "$VENV_PATH/bin/activate"
poetry run pytest || ([ $? -eq 5 ] && echo "No tests found in root. Continuing..." || exit 1)


# --- Run checks for the rclone-vfs-native-library component ---
echo "--- Setting up and checking rclone-vfs-native-library ---"
pushd rclone-vfs-native-library > /dev/null

  echo "--- Installing dependencies for rclone-vfs-native-library ---"
  poetry install

  echo "--- Running tests for rclone-vfs-native-library ---"
  VENV_PATH=$(poetry env info -p)
  source "$VENV_PATH/bin/activate"
  poetry run pytest || ([ $? -eq 5 ] && echo "No tests found in rclone-vfs-native-library. Continuing..." || exit 1)

popd > /dev/null


<<<<<<< HEAD
# --- Run checks for the GUI component ---
echo "--- Setting up and checking GUI component ---"
pushd gui > /dev/null

  echo "--- Running unit tests for GUI component ---"
  VENV_PATH=$(poetry env info -p)
  source "$VENV_PATH/bin/activate"
  poetry run pytest test_main.py || ([ $? -eq 5 ] && echo "No unit tests found in GUI component. Continuing..." || exit 1)

  echo "--- Running integration tests for GUI component ---"
  # Run integration tests with timeout to prevent hanging
  timeout 30 poetry run pytest test_integration.py || ([ $? -eq 5 ] && echo "No integration tests found in GUI component. Continuing..." || exit 1)

popd > /dev/null

=======
>>>>>>> origin/main
echo ">>> All checks passed successfully!"
echo ">>> Checks script finished."
