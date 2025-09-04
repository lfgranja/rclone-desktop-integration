# Installation Guide

## Prerequisites

- Python 3.11 or higher
- An Rclone installation with Remote Control (RC) enabled
- Poetry (for development)

## Installation

### Using Poetry (Recommended for Development)

1. Clone the repository:
   ```bash
   git clone https://github.com/lfgranja/rclone-desktop-integration.git
   cd rclone-desktop-integration
   ```

2. Install dependencies:
   ```bash
   cd rclone_rc_client
   poetry install
   ```

3. Run tests to verify installation:
   ```bash
   poetry run pytest
   ```

### Using pip (For Production Use)

1. Install the package directly from PyPI:
   ```bash
   pip install rclone-rc-client
   ```

   Or install directly from the repository:
   ```bash
   pip install git+https://github.com/lfgranja/rclone-desktop-integration.git#subdirectory=rclone_rc_client
   ```

## Setting up Rclone with Remote Control

To use this library, you need to run Rclone with the Remote Control flag enabled:

```bash
rclone mount myremote: /path/to/mount --vfs-cache-mode full --rc
```

You can also specify a custom port for the RC API:
```bash
rclone mount myremote: /path/to/mount --vfs-cache-mode full --rc --rc-addr :5572
```

## Basic Usage

After installation, you can start using the library in your Python code:

```python
from rclone_rc_client import RcloneRcClient

# Initialize the client
client = RcloneRcClient()

# Get Rclone version
version = await client.get_version()
print(f"Rclone version: {version.version}")
```

See the [API Documentation](api.md) for detailed information about all available methods.
