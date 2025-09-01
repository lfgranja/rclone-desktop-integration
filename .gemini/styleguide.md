# rclone-desktop-integration Code Style Guide (for AI Agent Consumption)

This document provides actionable style guidelines for the Gemini agent when generating or modifying code within the rclone-desktop-integration project.

---

## 1. General Principles

*   **Consistency:** Match the style of surrounding code.
*   **Readability:** Prioritize clear, unambiguous code.
*   **Idiomatic:** Use language-specific and framework-specific idioms.

---

## 2. Language-Specific Guidelines

### 2.1. Python

*   **Linting/Formatting Tool:** Use `ruff`.
    *   **Lint Command:** `poetry run ruff check .`
    *   **Format Command:** `poetry run ruff format .`
*   **Type Checking Tool:** Use `mypy`.
    *   **Command:** `poetry run mypy .`
*   **Naming Conventions:**
    *   Variables, functions, modules: `snake_case`
    *   Classes: `PascalCase`
    *   Constants: `SCREAMING_SNAKE_CASE`
*   **Docstrings:** Use Google-style docstrings for all public modules, classes, and functions (enforced by `pydocstyle` via `ruff`).
*   **Imports:** Group and alphabetize imports (standard library, third-party, local). `ruff` handles this automatically.
*   **Error Handling:** Use specific `try-except` blocks. Avoid bare `except`.

---

## 3. Commit Message Guidelines

*   **Format:** `type(scope): description`
    *   **Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
    *   **Scope (optional):** `nemo`, `nautilus`, `dolphin`, `vfs`, `ci`, etc.
    *   **Description:** Concise, imperative, lowercase first letter, no period.
*   **Body (optional):** Explain *why* the change was made.
*   **Footer (optional):** Reference issues (e.g., `Fixes #123`).
