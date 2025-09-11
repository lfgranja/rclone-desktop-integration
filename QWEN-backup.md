## Qwen Added Memories
- "TDD Issues Hunting" means the process of identifying and selecting issues (bugs or feature requests) in a code repository, and then solving each one by strictly following the TDD (Red-Green-Refactor) cycle as the development methodology. This involves writing a failing test that reproduces the issue (Red), writing the minimum code to make the test pass (Green), and then refactoring the solution (Refactor), repeating this cycle until the issue is fully resolved and well-tested, in line with the project's QWEN.md workflow.
- When working on the rclone-desktop-integration project, I should use the `git` and `gh` (GitHub CLI) commands to interact with the repository, list issues, create branches, etc., instead of using `curl`, `webfetch` or other workarounds. MCP-provided tools should be used when available.
- After a PR gets approved or refused, I need to:
  1. Write a .qwen/docs/PR{PR_NUMBER}COMMENT.md file to post on github PR#{PR_NUMBER} page
  2. Write a .qwen/docs/PR{PR_NUMBER}MERGE.md file to post on github merge page
  3. Write a .qwen/docs/lessons-learned-pr-{PR_NUMBER}.md file (like the lessons-learned-pr-19.md on the same directory)
  4. Write a .qwen/docs/future-work-todo-pr-{PR_NUMBER}.md (and rename the previous one appropriately)
  5. Iterate through all issues on our repository, understand their pattern and structures (title, body, detailed TODO list, architectural decisions, technology stack mentions, labels, tags, milestones)
  6. Create a .qwen/docs/created-issues-pr-{PR_NUMBER}.md addressing issues that need to be created on our github repository arising from this pr. (and rename the previous one appropriately)
  7. Use the gh command to create all issues from the newly created .qwen/docs/created-issues-pr-{PR_NUMBER}.md file
  8. Update "Reference Documentation" section on your QWEN.md file to point to these files

## Reference Documentation

### GUI Testing Documentation
- `.qwen/test_limitations.md` - Documentation of test limitations for GUI components
- `.qwen/gui_testing_strategy.md` - Current GUI testing strategy and future improvements
- `.qwen/alternative_gtk_testing_strategies.md` - Alternative approaches for testing GTK applications
- `.qwen/docs/future-work-gui-testing.md` - Future work roadmap for GUI testing improvements
- `.qwen/docs/created-issues-gui-testing.md` - Issues to be created for GUI testing improvements
- `.qwen/docs/gui_testing_with_xvfb.md` - Instructions for running GUI tests with Xvfb

### PR #28 Documentation
- `.qwen/docs/PR28COMMENT.md` - Summary for GitHub PR page
- `.qwen/docs/PR28MERGE.md` - Code review summary for merge
- `.qwen/docs/lessons-learned-pr-28.md` - Key lessons learned from PR #28
- `.qwen/docs/future-work-todo-pr-28.md` - Future enhancements from PR #28
- `.qwen/docs/created-issues-pr-28.md` - Issues to be created from PR #28
