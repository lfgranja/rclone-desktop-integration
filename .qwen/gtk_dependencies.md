# GTK Dependencies for GUI Development and Testing

This document outlines the system dependencies required to develop and test the GUI components of the rclone-desktop-integration project.

## Required System Dependencies

For Ubuntu/Debian systems, install the following packages:

```bash
sudo apt-get update
sudo apt-get install -y libgirepository1.0-dev gcc libcairo2-dev pkg-config python3-dev git1.2-gtk-4.0 libglib2.0-dev
```

## CI Environment

The CI environment (GitHub Actions) is configured to automatically install these dependencies in the workflow file at `.github/workflows/ci.yml`.

## Development Environment

When setting up a local development environment, make sure to install these system dependencies before running `poetry install`.

## Testing

The GUI tests require these system dependencies to be present. Some tests may fail if the GTK libraries are not properly installed, particularly those that involve mocking GTK components.

## Troubleshooting

If you encounter issues with PyGObject installation, ensure that all the required system dependencies are installed and try running `poetry install` again.
