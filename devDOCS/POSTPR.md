# Post-PR Approval Process

This document outlines the steps that should be followed after a PR has been approved to ensure proper documentation and issue tracking.

## Documentation Creation

1. Write `devDOCS/prs/pr-{PR_NUMBER}/comment.md` - Summary for GitHub PR page
2. Write `devDOCS/prs/pr-{PR_NUMBER}/merge.md` - Code review summary for merge
3. Write `devDOCS/prs/pr-{PR_NUMBER}/lessons-learned.md` - Key lessons learned
4. Write `devDOCS/prs/pr-{PR_NUMBER}/future-work.md` - Future enhancements
5. Analyze existing repository issues to understand their patterns and structures (title, body, detailed TODO list, architectural decisions, technology stack mentions, labels, tags, milestones)
6. Create `devDOCS/prs/pr-{PR_NUMBER}/created-issues.md` - New issues to be created
7. Use `gh` command to create all issues from the created-issues file
8. Update "Reference Documentation" section in `devDOCS/README.md` to point to new files

## Issue Creation Process

When creating new issues from the `created-issues.md` file:

1. Review each issue description to ensure it follows the repository's issue template
2. Assign appropriate labels based on the issue type (bug, enhancement, documentation, etc.)
3. Set milestones if applicable
4. Assign assignees if known
5. Use the `gh` CLI tool to create issues in batch:
   ```bash
   gh issue create --title "Issue Title" --body "Issue description" --label "label1,label2" --milestone "v1.0.0"
   ```

## Documentation Updates

After creating issues, update the following documentation:

1. Add links to newly created issues in the relevant sections of `devDOCS/README.md`
2. Update any related documentation that may have changed as a result of the PR
3. Ensure all file paths in documentation are correct and up-to-date

## Quality Assurance

Before finalizing the post-PR process:

1. Verify that all documentation files are properly formatted
2. Check that all links in the documentation are valid
3. Ensure that the directory structure remains consistent
4. Confirm that all created issues are properly tracked in the GitHub repository
