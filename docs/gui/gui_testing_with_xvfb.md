# Running GUI Tests with Xvfb

This document explains how to run GUI tests with Xvfb (X Virtual Framebuffer) for local development and testing.

## Prerequisites

Install Xvfb and GTK dependencies:

```bash
# Ubuntu/Debian
sudo apt-get update
sudo apt-get install -y xvfb libgirepository1.0-dev gcc libcairo2-dev pkg-config python3-dev gir1.2-gtk-4.0 libglib2.0-dev
```

## Running Tests with Xvfb

### Method 1: Using xvfb-run (Recommended)

```bash
# Run all tests with Xvfb
xvfb-run -a poetry run pytest gui/

# Run specific test files
xvfb-run -a poetry run pytest gui/test_integration.py
```

### Method 2: Manual Xvfb Setup

```bash
# Start Xvfb
Xvfb :99 -screen 0 1024x768x24 &
export DISPLAY=:99

# Run tests
poetry run pytest gui/

# Clean up (when finished)
killall Xvfb
```

## Troubleshooting

### ImportError: No module named 'gi'

Ensure you have installed the GTK Python bindings:

```bash
sudo apt-get install python3-gi python3-gi-cairo
```

### Permission Denied

If you encounter permission issues, try running with sudo or check your display permissions:

```bash
xhost +SI:localuser:$USER
```

### Tests Hanging

If tests hang indefinitely, use timeout:

```bash
timeout 30 xvfb-run -a poetry run pytest gui/
```

## CI Integration

The CI environment is automatically configured to run tests with Xvfb. See `.github/workflows/ci.yml` for details.

## Best Practices

1. Always use timeout when running GUI tests to prevent hanging
2. Use xvfb-run -a to automatically select an available display
3. Run integration tests separately from unit tests
4. Keep integration tests lightweight and focused
