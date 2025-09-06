# Rclone RC Client API Documentation

This document provides detailed information about the available methods in the Rclone RC Client library.

## Table of Contents
- [Initialization](#initialization)
- [Core Methods](#core-methods)
  - [get_version](#get_version)
  - [get_stats](#get_stats)
- [VFS Methods](#vfs-methods)
  - [vfs_dir_status](#vfs_dir_status)
  - [vfs_file_status](#vfs_file_status)
  - [vfs_pin](#vfs_pin)
  - [vfs_evict](#vfs_evict)
- [Operations Methods](#operations-methods)
  - [list_operations](#list_operations)
- [Cache Methods](#cache-methods)
  - [clear_cache](#clear_cache)
- [Client Management](#client-management)
  - [close](#close)

## Initialization

```python
from rclone_rc_client import RcloneRcClient

# Initialize the client with default settings
client = RcloneRcClient()

# Or with custom settings
client = RcloneRcClient(base_url="http://localhost:5572", cache_ttl=120)
```

### Parameters
- `base_url` (str): The base URL of the Rclone RC API. Defaults to "http://localhost:5572".
- `cache_ttl` (int): Time-to-live in seconds for cached API responses. Defaults to 60 seconds.

## Core Methods

### get_version

Retrieve the Rclone version information.

```python
from rclone_rc_client import RcloneRcClient, RcloneVersion

client = RcloneRcClient()
version: RcloneVersion = await client.get_version()
print(f"Rclone version: {version.version}")
```

#### Returns
- `RcloneVersion`: An object containing:
  - `version` (str): The Rclone version
  - `arch` (str): The system architecture
  - `os` (str): The operating system

### get_stats

Retrieve current transfer statistics.

```python
from rclone_rc_client import RcloneRcClient, CoreStats

client = RcloneRcClient()
stats: CoreStats = await client.get_stats()
print(f"Total bytes transferred: {stats.bytes}")
print(f"Transfer speed: {stats.speed} bytes/sec")
```

#### Returns
- `CoreStats`: An object containing:
  - `bytes` (int): Total bytes transferred
  - `checked_files` (int): Number of files checked
  - `deletes` (int): Number of files deleted
  - `elapsed_time` (float): Elapsed time in seconds
  - `errors` (int): Number of errors
  - `fatal_error` (bool): True if there was a fatal error
  - `renames` (int): Number of files renamed
  - `retry_error` (bool): True if there was a retry error
  - `speed` (float): Transfer speed in bytes/sec
  - `total_bytes` (int): Total bytes to transfer
  - `total_checks` (int): Total number of checks
  - `total_transfers` (int): Total number of transfers
  - `transfer_time` (float): Total transfer time in seconds
  - `transfers` (list[TransferStats]): List of active transfers

Each `TransferStats` object contains:
- `name` (str): Name of the file being transferred
- `size` (int): Size of the file in bytes
- `bytes` (int): Bytes transferred so far
- `checked` (bool): True if the file has been checked
- `mod_time` (str): Modification time in RFC3339 format
- `completed` (bool): True if the transfer is complete
- `group` (Optional[str]): Transfer group name

## VFS Methods

### vfs_dir_status

Get the status of a directory in a given remote path.

```python
from rclone_rc_client import RcloneRcClient, VfsDirStatus

client = RcloneRcClient()
dir_status: VfsDirStatus = await client.vfs_dir_status("myremote", "mypath")
print(f"Directory: {dir_status.name}, Size: {dir_status.size}")
```

#### Parameters
- `remote` (str): The name of the rclone remote.
- `path` (str): The path within the remote to get status for.

#### Returns
- `VfsDirStatus`: An object containing:
  - `name` (str): The name of the directory
  - `size` (int): The size in bytes
  - `mod_time` (str): The modification time in RFC3339 format
  - `is_dir` (bool): Always True for directory status

### vfs_file_status

Get the status of a file in a given remote path.

```python
from rclone_rc_client import RcloneRcClient, VfsFileStatus

client = RcloneRcClient()
file_status: VfsFileStatus = await client.vfs_file_status("myremote", "myfile.txt")
print(f"File: {file_status.name}, MIME type: {file_status.mime_type}")
```

#### Parameters
- `remote` (str): The name of the rclone remote.
- `path` (str): The path within the remote to get status for.

#### Returns
- `VfsFileStatus`: An object containing:
  - `name` (str): The name of the file
  - `size` (int): The size in bytes
  - `mod_time` (str): The modification time in RFC3339 format
  - `is_dir` (bool): Always False for file status
  - `mime_type` (Optional[str]): The MIME type of the file

### vfs_pin

Pin a file or directory in the VFS cache to prevent it from being evicted.

```python
from rclone_rc_client import RcloneRcClient, VfsPinResponse

client = RcloneRcClient()
response: VfsPinResponse = await client.vfs_pin("myremote", "myfile.txt")
print(f"Pin result: {response.result}")
```

#### Parameters
- `remote` (str): The name of the rclone remote.
- `path` (str): The path within the remote to pin.

#### Returns
- `VfsPinResponse`: An object containing the response from the Rclone RC API. The response may include:
  - `result` (Optional[str]): The result of the pin operation (e.g., "pinned")
  - `message` (Optional[str]): Additional message about the operation
  - `path` (Optional[str]): The path that was pinned
  - `pinned` (Optional[bool]): Whether the item was successfully pinned
  - `additional_data` (Optional[dict[str, Any]]): Any additional fields returned by the API

### vfs_evict

Evict a file or directory from the VFS cache.

```python
from rclone_rc_client import RcloneRcClient, VfsEvictResponse

client = RcloneRcClient()
response: VfsEvictResponse = await client.vfs_evict("myremote", "myfile.txt")
print(f"Evict result: {response.result}")
```

#### Parameters
- `remote` (str): The name of the rclone remote.
- `path` (str): The path within the remote to evict.

#### Returns
- `VfsEvictResponse`: An object containing the response from the Rclone RC API. The response may include:
  - `result` (Optional[str]): The result of the evict operation (e.g., "evicted")
  - `message` (Optional[str]): Additional message about the operation
  - `path` (Optional[str]): The path that was evicted
  - `evicted` (Optional[bool]): Whether the item was successfully evicted
  - `additional_data` (Optional[dict[str, Any]]): Any additional fields returned by the API

## Operations Methods

### list_operations

List files and directories in a given remote path.

```python
from rclone_rc_client import RcloneRcClient, ListOperationsResponse

client = RcloneRcClient()
result: ListOperationsResponse = await client.list_operations("myremote", "mypath")

for item in result.list:
    if item.is_dir:
        print(f"Directory: {item.name}")
    else:
        print(f"File: {item.name} ({item.size} bytes)")
```

#### Parameters
- `remote` (str): The name of the rclone remote.
- `path` (str): The path within the remote to list.

#### Returns
- `ListOperationsResponse`: An object containing:
  - `list` (list[FileInfo]): A list of file and directory information

Each `FileInfo` object contains:
- `path` (str): The full path of the file or directory
- `name` (str): The name of the file or directory
- `size` (int): The size in bytes
- `mime_type` (Optional[str]): The MIME type
- `mod_time` (str): The modification time in RFC3339 format
- `is_dir` (bool): True if the item is a directory
- `hashes` (Optional[dict[str, str]]): Available hashes for the file
- `id` (Optional[str]): The file ID if available
- `metadata` (Optional[dict[str, Any]]): Additional metadata

## Cache Methods

### clear_cache

Clear the API response cache.

```python
from rclone_rc_client import RcloneRcClient

client = RcloneRcClient()
await client.clear_cache()
```

#### Returns
- `None`

## Client Management

### close

Close the HTTP client to free up resources.

```python
from rclone_rc_client import RcloneRcClient

client = RcloneRcClient()
# ... use the client ...
await client.close()
```

#### Returns
- `None`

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
