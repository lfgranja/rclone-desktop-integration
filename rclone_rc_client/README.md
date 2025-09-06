# Rclone RC Client

A shared Python library for interacting with the Rclone Remote Control (RC) API.

## Features

- Asynchronous communication with the Rclone RC API using HTTPX
- Built-in caching with time-to-live (TTL) to optimize API responses
- Comprehensive error handling for various failure scenarios
- Data models for structured API responses
- Full test coverage

## Installation

```bash
poetry install
```

## Usage

```python
from rclone_rc_client import RcloneRcClient, RcloneVersion, VfsDirStatus, VfsFileStatus

# Initialize the client
client = RcloneRcClient(base_url="http://localhost:5572", cache_ttl=60)

# Get Rclone version
version: RcloneVersion = await client.get_version()
print(f"Rclone version: {version.version}")

# Get directory status
dir_status: VfsDirStatus = await client.vfs_dir_status("myremote", "mypath")
print(f"Directory: {dir_status.name}, Size: {dir_status.size}")

# Get file status
file_status: VfsFileStatus = await client.vfs_file_status("myremote", "myfile.txt")
print(f"File: {file_status.name}, MIME type: {file_status.mime_type}")

# List files and directories
result = await client.list_operations("myremote", "mypath")
for item in result.list:
    if item.is_dir:
        print(f"Directory: {item.name}")
    else:
        print(f"File: {item.name} ({item.size} bytes)")

# Pin a file or directory in the VFS cache
pin_response = await client.vfs_pin("myremote", "myfile.txt")
print(f"Pin result: {pin_response.result}")

# Evict a file or directory from the VFS cache
evict_response = await client.vfs_evict("myremote", "myfile.txt")
print(f"Evict result: {evict_response.result}")

# Clear cache
await client.clear_cache()

# Close the client
await client.close()
```

## Documentation

For detailed API documentation, see [API Documentation](docs/api.md).

## Error Handling

The library provides specific exception types for different error scenarios:

- `RcloneConnectionError`: Raised when connection to the Rclone RC API fails
- `RcloneCommandError`: Raised when an Rclone RC command fails
- `RcloneApiError`: Base exception for other Rclone API errors

```python
from rclone_rc_client import RcloneRcClient, RcloneConnectionError, RcloneCommandError

try:
    client = RcloneRcClient()
    version = await client.get_version()
except RcloneConnectionError:
    print("Failed to connect to Rclone RC API")
except RcloneCommandError:
    print("Rclone command failed")
```

## Caching

The client includes an in-memory cache with configurable TTL (time-to-live):

```python
# Cache TTL can be configured during initialization (default is 60 seconds)
client = RcloneRcClient(cache_ttl=120)  # 2 minutes TTL

# Clear cache manually if needed
await client.clear_cache()
```

## Testing

Run tests with pytest:

```bash
poetry run pytest
```
