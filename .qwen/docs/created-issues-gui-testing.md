# Future Issues - GUI Testing Improvements

This document outlines issues that should be created to track the future work for GUI testing improvements.

## Medium-term Issues

### Issue 1: Refactor GUI to MVP Pattern
**Title**: Refactor RcloneSettingsWindow to use Model-View-Presenter pattern
**Description**: Refactor the GUI components to use the Model-View-Presenter (MVP) pattern to separate business logic from UI concerns, making the code more testable and maintainable.

**Tasks**:
- Refactor `RcloneSettingsWindow` to MVP pattern
- Extract business logic into presenter classes
- Create model classes for data handling
- Update existing tests to work with new architecture

**Labels**: enhancement, testing, gui, architecture
**Assignees**: 
**Milestone**: v0.2.0

### Issue 2: Enhance GUI Test Coverage with Xvfb
**Title**: Expand integration tests for GUI components using Xvfb
**Description**: Create comprehensive integration tests for GUI workflows using Xvfb to test actual GUI behavior in a virtual display environment.

**Tasks**:
- Create integration tests for remote selection workflow
- Create integration tests for directory tree interactions
- Create integration tests for checkbox toggling
- Set up test data fixtures for consistent testing

**Labels**: testing, gui, ci
**Assignees**: 
**Milestone**: v0.2.0

## Long-term Issues

### Issue 3: Integrate Specialized GUI Testing Framework
**Title**: Integrate Dogtail or LDTP for robust GUI testing
**Description**: Integrate a specialized GUI testing framework like Dogtail or LDTP for more reliable and comprehensive GUI testing.

**Tasks**:
- Evaluate Dogtail vs LDTP for project needs
- Set up chosen framework in development environment
- Create sample tests with the framework
- Migrate existing integration tests to new framework
- Update CI configuration to support new framework

**Labels**: testing, gui, ci, enhancement
**Assignees**: 
**Milestone**: v0.3.0

### Issue 4: Implement BDD for GUI Testing
**Title**: Implement Behavior-Driven Development for GUI testing
**Description**: Implement BDD approach for GUI testing using tools like Behave to write tests in natural language and improve collaboration.

**Tasks**:
- Set up Behave testing framework
- Define feature files for GUI workflows
- Implement step definitions for GUI interactions
- Integrate BDD tests into CI pipeline

**Labels**: testing, gui, enhancement
**Assignees**: 
**Milestone**: v0.3.0

### Issue 5: Container-Based Testing Environment
**Title**: Create containerized testing environment for GUI components
**Description**: Create isolated Docker containers for consistent GUI testing environments across development and CI.

**Tasks**:
- Create Docker image with all necessary GUI dependencies
- Set up containerized testing in CI pipeline
- Document container-based development workflow
- Create development scripts for containerized testing

**Labels**: testing, ci, devops, enhancement
**Assignees**: 
**Milestone**: v0.3.0