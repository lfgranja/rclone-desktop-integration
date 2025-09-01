# Rclone VFS Native Library

This library provides the core logic for the rclone desktop integration, enabling seamless interaction with rclone VFS mounts. It is designed to be a standalone Python library that can be easily integrated into various desktop environments and applications.

## Features

The `RcloneMount` class offers the following functionalities:

*   **Connect to Rclone Remote Control:** Establish a connection to a running rclone VFS mount's remote control interface.
*   **Get File Status:** Retrieve a list of files and their current status (e.g., cached, not cached) from the mounted remote.
*   **Trigger File Download:** Initiate the download of a specific file from the rclone remote to the local VFS cache.
*   **Free Up Space:** Trigger the "free up space" action for a file, removing it from the local VFS cache.

## Installation

To install the library and its dependencies, navigate to the `rclone-vfs-native-library` directory and use Poetry:

```bash
cd rclone-vfs-native-library
poetry install
```

## Usage

### Initializing `RcloneMount`

First, import the `RcloneMount` class and initialize it with the address of your rclone remote control.

```python
from rclone_vfs_native_library.rclone_mount import RcloneMount

# Assuming rclone is running with --rc-addr localhost:5572
mount = RcloneMount(rc_addr="localhost:5572")

# If authentication is enabled (e.g., --rc-user user --rc-pass pass)
# mount = RcloneMount(rc_addr="localhost:5572", rc_user="user", rc_pass="pass")
```

### Connecting to Rclone Remote Control

```python
if mount.connect_rc():
    print("Successfully connected to rclone remote control.")
else:
    print("Failed to connect to rclone remote control. Ensure rclone is running with --rc-addr.")
```

### Getting File Status

```python
file_list = mount.get_file_status()
if file_list:
    print("Files and their status:")
    for file_info in file_list:
        print(f"- {file_info.get('Path')}: Size={file_info.get('Size')}, MimeType={file_info.get('MimeType')}")
else:
    print("No files found or failed to retrieve file status.")
```

### Triggering File Download

```python
file_to_download = "path/to/your/file.txt"
if mount.download_file(file_to_download):
    print(f"Successfully triggered download for {file_to_download}.")
else:
    print(f"Failed to trigger download for {file_to_download}.")
```

### Freeing Up Space

```python
file_to_free = "path/to/your/large_file.zip"
if mount.free_up_space(file_to_free):
    print(f"Successfully triggered free up space for {file_to_free}.")
else:
    print(f"Failed to trigger free up space for {file_to_free}.")
```

## Testing

To run the unit tests and check code coverage, navigate to the `rclone-vfs-native-library` directory and use Poetry:

```bash
cd rclone-vfs-native-library
poetry run pytest --cov=rclone_vfs_native_library --cov-report=term-missing
```

## Dependencies

*   Python 3.9+
*   `requests` (for potential future HTTP interactions, currently not directly used by `RcloneMount` but listed in `pyproject.toml`)
*   `pytest` (dev dependency for testing)
*   `pytest-mock` (dev dependency for testing)
*   `pytest-cov` (dev dependency for test coverage)
