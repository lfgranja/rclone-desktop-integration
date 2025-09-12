# Gemini Agent Directives for rclone-desktop-integration Project

This document outlines the operational guidelines and workflow for the Gemini CLI agent when working on the rclone-desktop-integration project.

---

## Core Mandates

*   **Adhere to Project Conventions:** Always analyze existing code, tests, and configuration to match style, structure, and architectural patterns.
*   **TDD Workflow:** Strictly follow the Red-Green-Refactor cycle for all development tasks.
*   **Full Quality Verification:** Before committing, always run the complete QA suite for the modified component.
*   **Conventional Commits:** All commit messages must adhere to the Conventional Commits standard.
*   **Safety First:** Prioritize user understanding and safety, especially for commands modifying the file system or system state.

---

## Development Workflow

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

## Tool Usage Guidelines

*   **Absolute Paths:** Always use absolute paths for file operations.
*   **Parallelism:** Execute independent tool calls in parallel.
*   **Shell Commands:** Explain critical commands before execution. Avoid interactive commands.
*   **File Reading:** Use `read_file` or `read_many_files` to avoid assumptions about file content.

---

## Interruption & Resumption

If interrupted:

1.  **Assess State:** Use `git status` and `git diff HEAD`.
2.  **Consult Logs:** Review `.gemini_logs/` for previous actions.
3.  **Formulate Plan:** Create a clear plan to resume work.
4.  **Confirm:** Seek user confirmation before proceeding.

---

## Logging

*   **Location:** `.gemini/.gemini_logs/`
*   **New Session:** Create `session_YYYY-MM-DD_HH-MM-SS.log` for each session.
*   **Entry Format:** `[Timestamp] [Intent] [Exact Tool Call/Command] [Result]`

---

## Gemini Added Memories
- Always write code (comments, strings, messages, any type of text) in English. But, in the messages we exchange, you can interact in Portuguese.

---

# Complete Development Workflow for rclone-desktop-integration Project

## 1. Pre-Development Setup

### Environment Setup
1. Ensure Python 3.13+ is installed
2. Install Poetry for dependency management
3. Clone the repository and navigate to the project directory
4. Install dependencies:
   ```bash
   poetry install
   ```

### Tool Configuration
1. Install pre-commit hooks:
   ```bash
   pre-commit install
   ```
2. Configure your editor to use:
   - EditorConfig settings (4 spaces indentation, LF line endings)
   - Ruff for linting and formatting (line length 120, Google docstring convention)
   - MyPy for type checking

## 2. Issue Selection and Branching

### Issue Selection
1. Review open issues on GitHub, prioritizing:
   - Issues with `bug` label
   - Issues with `priority:high` label
   - Issues in the current milestone

### Branching
1. Sync with the remote `dev` branch:
   ```bash
   git checkout dev
   git pull origin dev
   ```
2. Create a feature branch:
   ```bash
   git switch -c feature/issue-NUMBER-brief-description dev
   ```

## 3. Development Process (TDD Cycle)

### Planning
1. Create a detailed TODO list for the issue using `todo_write` tool

### Red Phase (Write Failing Test)
1. Write a test that defines the new functionality or reproduces a bug
2. Run the test to confirm it fails (red)

### Comment Phase (Document Intent)
1. Based on the test, write necessary comments and docstrings in production code
2. Document what the final code should do

### Green Phase (Write Minimum Code)
1. Write the simplest code to make the test pass
2. Ensure code fulfills the contract defined by the comments

### Refactor Phase
1. Improve code quality while ensuring all tests still pass
2. Write code '''made to fit''' ruff, mypy, type checking, formatting, and other quality checks (so we don't lose much time re-committing after run_checks.sh)
3. Repeat the Red-Green-Refactor cycle until all TODOs are complete

## 4. Quality Assurance

### Pre-Commit Checks
1. Run all quality checks:
   ```bash
   bash scripts/run_checks.sh
   ```
2. Address any failures before proceeding

### Manual Verification
1. Run specific checks if needed:
   ```bash
   # Formatting
   poetry run ruff format .

   # Linting
   poetry run ruff check .

   # Type checking
   poetry run mypy .

   # Testing
   poetry run pytest
   ```

## 5. Documentation Updates

### Code Documentation
1. Update docstrings following Google style convention
2. Ensure all new methods and classes are properly documented

### API Documentation
1. Update `rclone_rc_client/docs/api.md` with:
   - Method descriptions
   - Parameter details
   - Return types
   - Usage examples

### README Updates
1. Update `rclone_rc_client/README.md` with:
   - Usage examples
   - New features
   - Error handling information

## 6. Commit and Pull Request

### Staging Changes
1. Stage only changes related to the current issue:
   ```bash
   # Add specific files related to the current issue
   git add path/to/modified/file.py
   git add path/to/test/file_test.py
   # Do NOT use "git add ." as it adds all changes
   ```

### Commit
1. Create a Conventional Commit message:
   ```bash
   git commit -m "type(scope): description. Fixes #ISSUE_NUMBER"
   ```

### Push and Create PR
1. Push the feature branch:
   ```bash
   git push origin feature/issue-NUMBER-brief-description
   ```
2. Create a Pull Request targeting the `dev` branch with:
   - Conventional Commits title
   - Link to the issue in the body

## 7. Post-PR Approval Process

### Documentation Creation
1. Write `.gemini/docs/PR{PR_NUMBER}COMMENT.md` - Summary for GitHub PR page
2. Write `.gemini/docs/PR{PR_NUMBER}MERGE.md` - Code review summary for merge
3. Write `.gemini/docs/lessons-learned-pr-{PR_NUMBER}.md` - Key lessons learned
4. Write `.gemini/docs/future-work-todo-pr-{PR_NUMBER}.md` - Future enhancements
5. Analyze existing repository issues to understand their patterns and structures (title, body, detailed TODO list, architectural decisions, technology stack mentions, labels, tags, milestones)
6. Create `.gemini/docs/created-issues-pr-{PR_NUMBER}.md` - New issues to be created
7. Use `gh` command to create all issues from the created-issues file
8. Update "Reference Documentation" section in `.gemini/GEMINI.md` to point and link to new files

## 8. Continuous Integration

### CI Process
1. All PRs automatically trigger CI checks:
   - Code quality verification
   - Tests execution
   - Security scanning
2. PRs must pass all CI checks before merging

### Manual CI Run
1. Run CI checks locally:
   ```bash
   bash scripts/run_checks.sh
   ```

## 9. Project Architecture and Technology Stack

### Architecture Overview
1. **Modular Design**: The project follows a modular architecture with:
   - Shared libraries for common functionality
   - Separate components for different file managers (Nemo, Nautilus, Dolphin)
   - Decoupled communication layer (rclone_rc_client) for API interactions

2. **Asynchronous Programming**: Uses async/await patterns for non-blocking I/O operations
3. **Event-Driven Design**: Components communicate through well-defined interfaces
4. **Separation of Concerns**: Clear separation between UI, business logic, and data access layers

### Technology Stack
1. **Core Language**: Python 3.13+
2. **Dependency Management**: Poetry
3. **Asynchronous HTTP Client**: HTTPX for non-blocking API communication
4. **Testing Framework**: Pytest with pytest-mock and pytest-asyncio
5. **Code Quality Tools**:
   - Ruff for linting and formatting
   - MyPy for type checking
   - Typos for spell checking
6. **Documentation**: Google-style docstrings, Markdown documentation
7. **CI/CD**: GitHub Actions for automated testing and quality checks
8. **Pre-commit Hooks**: Automated code quality enforcement

### Libraries and Frameworks
1. **rclone_rc_client**: Custom library for Rclone RC API communication
2. **rclone-vfs-native-library**: Native library for VFS operations
3. **pyscan-rs**: Security vulnerability scanning
4. **requests**: HTTP library (for synchronous operations)
5. **pytest-mock**: Mocking framework for testing
6. **httpx**: Async HTTP client

### Design Patterns and Principles
1. **Data Models**: Use of Pydantic-style data models for API responses
2. **Error Handling**: Specific exception types for different error scenarios
3. **Caching**: Built-in caching with TTL for API responses
4. **Type Safety**: Comprehensive type hints throughout the codebase
5. **Test-Driven Development**: Red-Green-Refactor cycle for all development
6. **Single Responsibility Principle**: Each module/class has a single, well-defined purpose

## 10. Best Practices

### Code Quality
1. Always adhere to project conventions for style, structure, and architecture
2. Write comprehensive tests for all new functionality
3. Maintain clear, concise documentation
4. Follow security best practices
5. Write code that passes all quality checks on the first attempt

### Collaboration
1. Use descriptive commit messages following Conventional Commits
2. Write clear, detailed PR descriptions
3. Respond to code review feedback promptly
4. Keep PRs focused on single issues/features
5. Only stage changes related to the current issue

### Tool Usage
1. Always use absolute paths for file operations
2. Execute independent tool calls in parallel when possible
3. Explain critical commands before execution
4. Use `read_file` or `read_many_files` to avoid assumptions about file content

This comprehensive workflow ensures consistent, high-quality development while maintaining project standards, following architectural decisions, and leveraging the technology stack effectively.
