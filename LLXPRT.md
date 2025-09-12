# Rclone VFS Native Integration for Linux - Project Context

This document provides comprehensive context for understanding the Rclone VFS Native Integration project, its architecture, development workflows, and conventions.

## Project Overview

The Rclone VFS Native Integration for Linux is a sophisticated desktop integration project that aims to replicate the seamless "Files On-Demand" experience of cloud storage clients (like OneDrive on Windows) using rclone. The project provides native file manager extensions for Linux desktop environments (Nemo, Dolphin, Nautilus) and includes a standalone GUI application for configuration.

### Core Purpose

- **Real-time status icons**: Visual indicators showing file status (offline, online-only, syncing)
- **On-demand downloading**: Files are downloaded only when accessed, saving bandwidth and storage
- **Automatic space management**: Smart offloading of files to cloud storage to free up local disk space
- **Selective sync GUI**: User-friendly interface for configuring which folders to sync for each rclone remote

### Architecture

The project follows a modular architecture with clear separation of concerns:

1. **rclone-vfs-native-library**: Core Python library providing the main `RcloneMount` class for interacting with rclone VFS mounts
2. **rclone-rc-client**: Shared Python library for asynchronous communication with the Rclone Remote Control (RC) API
3. **gui**: Standalone GTK4-based GUI application for configuring remotes and sync preferences
4. **File Manager Extensions**: Native extensions for various Linux file managers (planned/under development)

### Technology Stack

- **Primary Language**: Python 3.11+
- **GUI Framework**: GTK4 with PyGObject bindings
- **Dependency Management**: Poetry (with uv support)
- **Testing**: pytest with comprehensive mocking and coverage
- **Code Quality**: ruff for linting and formatting, mypy for type checking
- **Build System**: Poetry with pyproject.toml configuration
- **Version Control**: Git with conventional commits

## Building and Running

### Environment Setup

1. **System Dependencies** (for GUI development):
   ```bash
   sudo apt-get update
   sudo apt-get install -y libgirepository1.0-dev gcc libcairo2-dev pkg-config python3-dev gir1.2-gtk-4.0 libglib2.0-dev
   ```

2. **Project Installation**:
   ```bash
   # Using uv (recommended)
   uv sync --all-extras --dev

   # Or using Poetry
   poetry install --all-extras
   ```

### Running the GUI Application

```bash
python gui/main.py
```

### Running rclone for Integration

For the file manager extensions to work, rclone must be running with the remote control flag:

```bash
rclone mount myremote: /path/to/mount --vfs-cache-mode full --rc
```

### Testing

```bash
# Run all tests
poetry run pytest

# Run tests with coverage
poetry run pytest --cov=rclone_vfs_native_library --cov-report=term-missing

# Run specific test modules
poetry run pytest tests/test_gui_validation.py
```

### Code Quality Checks

```bash
# Linting
poetry run ruff check .

# Formatting
poetry run ruff format .

# Type checking
poetry run mypy .

# Spell checking
poetry run typos
```

## Development Conventions

### Code Style and Structure

- **Line Length**: 120 characters maximum
- **String Quotes**: Double quotes preferred
- **Type Hints**: Strong typing required with mypy strict mode
- **Import Sorting**: ruff's isort with known first-party modules
- **Documentation**: Google-style docstrings with pydocstyle

### Project Structure

```
rclone-desktop-integration/
├── gui/                          # GTK4 GUI application
│   ├── main.py                   # Main GUI window and application logic
│   ├── remote_validation.py     # Remote name/path validation utilities
│   └── test_*.py                 # GUI-related tests
├── rclone_rc_client/             # RC API client library
│   ├── rclone_rc_client.py       # Main RC client implementation
│   ├── models.py                 # Data models for API responses
│   ├── cache.py                  # Caching utilities
│   └── tests/                    # RC client tests
├── rclone-vfs-native-library/    # Core VFS integration library
│   ├── rclone_mount.py           # Main RcloneMount class
│   └── tests/                    # VFS library tests
├── devDOCS/                      # Development documentation
├── docs/                         # User documentation
└── scripts/                      # Utility scripts
```

### Commit Conventions

Follow Conventional Commits standard:

```
type(scope): description

[optional body]

[optional footer]
```

**Common types**:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes
- `refactor`: Code refactoring
- `perf`: Performance improvements
- `test`: Adding or modifying tests
- `build`: Build system changes
- `ci`: CI configuration changes
- `chore`: Maintenance tasks

**Example scopes**:
- `gui`: GUI components
- `rc`: Remote control client
- `vfs`: VFS native library
- `nemo`, `nautilus`, `dolphin`: File manager extensions
- `ci`: CI/CD components

### Branching Strategy

- **Main branch**: `main` (production-ready code)
- **Development branch**: `dev` (integration branch)
- **Feature branches**: `feature/issue-number-brief-description`
- Always branch from `dev` and create pull requests to `dev`

### Pre-commit Hooks

The project uses pre-commit hooks for code quality:

- **ruff**: Linting and formatting
- **typos**: Spell checking
- **Standard hooks**: Trailing whitespace, end-of-file-fixer, YAML/JSON/TOML validation
- **Custom hooks**: pytest-picked for running relevant tests, mypy for type checking

## Key Configuration Files

### pyproject.toml

Main project configuration including:
- Project metadata and dependencies
- Tool configurations (ruff, mypy, pytest)
- Build system settings
- Development dependencies

### .pre-commit-config.yaml

Pre-commit hooks configuration for maintaining code quality across the project.

### WORKFLOW.md

Comprehensive development workflow documentation including:
- Repository setup and branching strategy
- Issue selection and development process
- Code quality and testing procedures
- Pull request and post-approval processes

### AGENTIC.md

Agent-specific instructions and core mandates for AI-assisted development, including:
- Core development principles
- Language and style guidelines
- Security and operational rules
- Git workflow and interaction patterns

## Testing Strategy

### Test Organization

- **Unit Tests**: Focused testing of individual components and functions
- **Integration Tests**: Testing interactions between components
- **GUI Tests**: Testing GUI components and user interactions
- **Performance Tests**: Testing performance-critical functionality

### Test Tools

- **pytest**: Main testing framework
- **pytest-mock**: Mocking utilities
- **pytest-cov**: Coverage reporting
- **pytest-asyncio**: Async test support
- **pytest-picked**: Running tests related to changed files

### Test Coverage

Aim for comprehensive test coverage with particular focus on:
- Core VFS functionality
- RC API client operations
- GUI user interactions
- Error handling and edge cases

## Development Workflow

### 1. Issue Selection and Planning

1. Review open issues and prioritize based on labels and milestones
2. Create detailed TODO list using todo management tools
3. Plan implementation with test-driven approach

### 2. Development Process

1. Create feature branch from `dev`
2. Implement changes following project conventions
3. Write tests for new functionality
4. Run quality checks (linting, formatting, type checking)
5. Run tests to ensure nothing is broken

### 3. Quality Assurance

1. Run all quality checks before committing
2. Ensure tests pass and coverage is maintained
3. Follow conventional commit messages
4. Create pull request with clear description

### 4. Post-PR Process

Follow the detailed post-PR approval process documented in `devDOCS/POSTPR.md` including documentation updates and issue tracking.

## Important Notes

- **rclone Requirements**: The project requires rclone to be running with `--rc` flag for remote control functionality
- **GTK Dependencies**: GUI development requires specific system GTK4 libraries
- **Modular Design**: Each subdirectory (gui, rclone_rc_client, rclone-vfs-native-library) is a self-contained module with its own tests and configuration
- **Security**: Never commit secrets or sensitive information; use environment variables or secure configuration management
- **Performance**: Consider performance implications for VFS operations and GUI responsiveness
