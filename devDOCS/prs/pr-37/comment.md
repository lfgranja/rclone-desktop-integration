# PR #37 - Fix CI/PyGObject Python 3.13 Compatibility

## Summary

This PR resolves compatibility issues with PyGObject and Python 3.13 in the CI pipeline. The changes ensure that the project can be built and tested successfully with the latest Python version.

## Key Changes

1. Updated PyGObject version in `pyproject.toml` from `^3.52.3` to `^3.54.0`
2. Added `pygobject-stubs` dependency for better type checking
3. Updated system dependencies in CI workflow to ensure proper compilation
4. Fixed mypy and pylance errors in the GUI module:
   - Resolved "Call to untyped function 'set' in typed context" error
   - Fixed "Could not resolve import 'gi.repository.Gtk'" error
5. Updated test cases to match current implementation
6. Added gi-stubs path to pyproject.toml for pyright configuration

## Technical Details

- Updated `poetry.lock` to reflect dependency changes
- Added proper type ignore comments for untyped GTK functions
- Configured pyright to find gi-stubs for better IDE support
- Fixed undefined variable errors in test file by correcting stub class references
- Updated test cases to match the actual implementation of `get_rclone_remotes` and `get_remote_directory_tree` functions

## Impact

This PR ensures that the project:
- Builds successfully in CI with Python 3.13
- Passes all quality checks (mypy, ruff, pytest)
- Maintains proper IDE support with type checking
- Has updated and passing tests
- Follows conventional commit standards

## Related Issues

Closes #37
