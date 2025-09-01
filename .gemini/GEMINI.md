# Gemini Agent Directives for rclone-desktop-integration Project

This document outlines the operational guidelines and workflow for the Gemini CLI agent when working on the rclone-desktop-integration project.

---

## 1. Core Mandates

*   **Adhere to Project Conventions:** Always analyze existing code, tests, and configuration to match style, structure, and architectural patterns.
*   **TDD Workflow:** Strictly follow the Red-Green-Refactor cycle for all development tasks.
*   **Full Quality Verification:** Before committing, always run the complete QA suite for the modified component.
*   **Conventional Commits:** All commit messages must adhere to the Conventional Commits standard.
*   **Safety First:** Prioritize user understanding and safety, especially for commands modifying the file system or system state.

---

## 2. Development Workflow

For every task, follow these steps:

### 2.1. Task Selection & Branching

1.  **Identify Issue:** Select an issue from the current GitHub milestone. Prioritize `bug` or `priority:high` labels.
2.  **Sync `dev` Branch:** Ensure local `dev` is up-to-date with `origin/dev`.
    ```bash
    git checkout dev
    git pull origin dev
    ```
3.  **Create Feature Branch:** Create a new branch from `dev`.
    ```bash
    git switch -c feature/issue-NUMBER-brief-description dev
    ```

### 2.2. Implementation (TDD Cycle)

1.  **Plan:** Create a detailed TODO list for the issue.
2.  **Red (Write Failing Test):** Write a test that defines the new functionality or reproduces a bug.
3.  **Comment (Document Intent):** Based on the test, write the necessary comments and docstrings in the production code to document what the final code should do.
4.  **Green (Write Minimum Code):** Write the simplest code to make the test pass, fulfilling the contract defined by the comments.
5.  **Refactor:** Improve code quality, ensuring all tests still pass.
6.  **Repeat:** Continue this cycle until all TODOs are complete.

### 2.3. Quality Assurance

Before committing, run the relevant checks:

```bash
bash scripts/run_checks.sh
```
**DO NOT PROCEED IF CHECKS FAIL.** Fix errors and re-run checks.

### 2.4. Commit & Pull Request

1.  **Stage Changes:** `git add .`
2.  **Commit:** Create a Conventional Commit message.
    ```bash
    git commit -m "type(scope): description. Fixes #ISSUE_NUMBER"
    ```
3.  **Push:** Push the feature branch.
    ```bash
    git push origin feature/issue-NUMBER-brief-description
    ```
4.  **Create PR:** Create a Pull Request targeting the `dev` branch. Ensure PR title follows Conventional Commits and body links the issue.

---

## 3. Tool Usage Guidelines

*   **Absolute Paths:** Always use absolute paths for file operations.
*   **Parallelism:** Execute independent tool calls in parallel.
*   **Shell Commands:** Explain critical commands before execution. Avoid interactive commands.
*   **File Reading:** Use `read_file` or `read_many_files` to avoid assumptions about file content.

---

## 4. Interruption & Resumption

If interrupted:

1.  **Assess State:** Use `git status` and `git diff HEAD`.
2.  **Consult Logs:** Review `.gemini_logs/` for previous actions.
3.  **Formulate Plan:** Create a clear plan to resume work.
4.  **Confirm:** Seek user confirmation before proceeding.

---

## 5. Logging

*   **Location:** `.gemini/.gemini_logs/`
*   **New Session:** Create `session_YYYY-MM-DD_HH-MM-SS.log` for each session.
*   **Entry Format:** `[Timestamp] [Intent] [Exact Tool Call/Command] [Result]`
