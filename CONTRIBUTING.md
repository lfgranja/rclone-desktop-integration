

```markdown
# Contributing to Rclone VFS Native Integration

First off, thank you for considering contributing. It's people like you that make open source such a great community.

## How Can I Contribute?

### Reporting Bugs

- Ensure the bug was not already reported by searching on GitHub under [Issues](https://github.com/lfgranja/rclone-desktop-integration/issues).
- If you're unable to find an open issue addressing the problem, [open a new one](https://github.com/lfgranja/rclone-desktop-integration/issues/new). Be sure to include a **title and clear description**, as much relevant information as possible, and a **code sample or an executable test case** demonstrating the expected behavior that is not occurring.

### Suggesting Enhancements

- Open a new issue to discuss your enhancement. Please provide a clear description of the feature, why it's needed, and how you envision it working.

### Pull Requests

1.  Fork the repository.
2.  Create a feature branch from the `dev` branch (`git checkout -b feat/amazing-feature dev`).
3.  Make your changes.
4.  Ensure your code adheres to our style guidelines (e.g., run a linter/formatter).
5.  Commit your changes (`git commit -m 'feat: Add some amazing feature'`).
6.  Push to the branch (`git push origin feat/amazing-feature`).
7.  Open a pull request against the `dev` branch.
<<<<<<< HEAD

## Development Environment Setup

### GTK Dependencies for GUI Development

If you're working on the GUI components, you'll need to install the required GTK system dependencies:

For Ubuntu/Debian systems:
```bash
sudo apt-get update
sudo apt-get install -y libgirepository1.0-dev gcc libcairo2-dev pkg-config python3-dev git1.2-gtk-4.0 libglib2.0-dev
```

After installing these system dependencies, you can proceed with the standard Poetry installation:
```bash
poetry install
```

For more detailed information about GTK dependencies, see the documentation at `.qwen/gtk_dependencies.md`.
=======
>>>>>>> origin/main
