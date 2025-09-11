## Summary for GitHub PR Page

This PR fixes the CI/CD pipeline which was failing due to pycairo 1.28.0 build issues with Python 3.13 in the GitHub Actions environment.

### Problem
The CI/CD pipeline was failing with the following error:
```
Run-time dependency python found: NO (tried pkgconfig, pkgconfig and sysconfig)
../cairo/meson.build:51:15: ERROR: Python dependency not found
```
This occurred during the installation of pycairo when meson tried to find the Python dependency but failed.

### Solution
1. Changed the Python version in the CI workflow from 3.13 to 3.12, which is fully compatible with pycairo 1.28.0
2. Fixed merge conflicts between the PR branch and the dev branch
3. Restored missing Poetry installation, dependency installation, and test execution steps
4. Ensured proper use of Python 3.12 development headers (`python3.12-dev`) instead of generic ones (`python3-dev`)
5. Added typos configuration to prevent false positives in package names

### Testing
All checks pass locally with Python 3.12 and in the CI environment.

Fixes #36
