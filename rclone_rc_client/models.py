"""Data models for Rclone RC API responses.

This module defines `dataclass`-based models for parsing and representing
the JSON responses from various Rclone RC API endpoints. Each model includes
a `from_dict` class method for easy instantiation from a raw API response.
"""

from dataclasses import dataclass
from typing import Any, Optional


@dataclass
class FileInfo:
    """Represents a file or directory in an `operations/list` response.

    Attributes:
        path: The full path of the file or directory.
        name: The name of the file or directory.
        size: The size of the file in bytes.
        mime_type: The MIME type of the file.
        mod_time: The modification time of the file.
        is_dir: `True` if the item is a directory, `False` otherwise.
        hashes: A dictionary of file hashes.
        id: The ID of the file or directory.
        metadata: A dictionary of metadata.
    """

    path: str
    name: str
    size: int
    mime_type: Optional[str]
    mod_time: str
    is_dir: bool
    hashes: Optional[dict[str, str]] = None
    id: Optional[str] = None
    metadata: Optional[dict[str, Any]] = None

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "FileInfo":
        """Create a FileInfo instance from a dictionary.

        Args:
            data: Dictionary containing file or directory information.

        Returns:
            A FileInfo instance.

        """
        return cls(
            path=data.get("Path", ""),
            name=data.get("Name", ""),
            size=data.get("Size", 0),
            mime_type=data.get("MimeType"),
            mod_time=data.get("ModTime", ""),
            is_dir=data.get("IsDir", False),
            hashes=data.get("Hashes"),
            id=data.get("ID"),
            metadata=data.get("Metadata"),
        )


@dataclass
class ListOperationsResponse:
    """Represents the response from an `operations/list` API call.

    Attributes:
        list: A list of `FileInfo` objects.
    """

    list: list[FileInfo]

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "ListOperationsResponse":
        """Create a ListOperationsResponse instance from a dictionary.

        Args:
            data: Dictionary containing operations/list API response.

        Returns:
            A ListOperationsResponse instance.

        """
        raw = data.get("list", [])
        file_list = raw if isinstance(raw, list) else []
        files = [FileInfo.from_dict(item) for item in file_list if isinstance(item, dict)]
        return cls(list=files)


@dataclass
class VfsDirStatus:
    """Represents the status of a directory in the VFS cache.

    Attributes:
        name: The name of the directory.
        size: The size of the directory in bytes.
        mod_time: The modification time of the directory.
        is_dir: `True` if the item is a directory.
    """

    name: str
    size: int
    mod_time: str
    is_dir: bool

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "VfsDirStatus":
        """Create a VfsDirStatus instance from a dictionary.

        Args:
            data: Dictionary containing VFS directory status information.

        Returns:
            A VfsDirStatus instance.

        """
        return cls(
            name=data.get("Name", ""),
            size=data.get("Size", 0),
            mod_time=data.get("ModTime", ""),
            is_dir=data.get("IsDir", False),
        )


@dataclass
class VfsFileStatus:
    """Represents the status of a file in the VFS cache.

    Attributes:
        name: The name of the file.
        size: The size of the file in bytes.
        mod_time: The modification time of the file.
        is_dir: `False` if the item is a file.
        mime_type: The MIME type of the file.
    """

    name: str
    size: int
    mod_time: str
    is_dir: bool
    mime_type: Optional[str] = None

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "VfsFileStatus":
        """Create a VfsFileStatus instance from a dictionary.

        Args:
            data: Dictionary containing VFS file status information.

        Returns:
            A VfsFileStatus instance.

        """
        return cls(
            name=data.get("Name", ""),
            size=data.get("Size", 0),
            mod_time=data.get("ModTime", ""),
            is_dir=data.get("IsDir", False),
            mime_type=data.get("MimeType"),
        )


@dataclass
class RcloneVersion:
    """Represents the rclone version information.

    Attributes:
        version: The rclone version string.
        arch: The architecture rclone was compiled for.
        os: The operating system rclone was compiled for.
    """

    version: str
    arch: str
    os: str

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "RcloneVersion":
        """Create a RcloneVersion instance from a dictionary.

        Args:
            data: Dictionary containing Rclone version information.

        Returns:
            A RcloneVersion instance.

        """
        return cls(
            version=data.get("version", ""),
            arch=data.get("arch", ""),
            os=data.get("os", ""),
        )


@dataclass
class TransferStats:
    """Represents statistics for an individual file transfer.

    Attributes:
        name: The name of the file being transferred.
        size: The size of the file in bytes.
        bytes: The number of bytes transferred so far.
        checked: `True` if the file has been checked.
        mod_time: The modification time of the file.
        completed: `True` if the transfer is complete.
        group: The transfer group ID.
    """

    name: str
    size: int
    bytes: int
    checked: bool
    mod_time: str
    completed: bool
    group: Optional[str] = None

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "TransferStats":
        """Create a TransferStats instance from a dictionary.

        Args:
            data: Dictionary containing transfer statistics.

        Returns:
            A TransferStats instance.

        """
        return cls(
            name=data.get("name", ""),
            size=data.get("size", 0),
            bytes=data.get("bytes", 0),
            checked=data.get("checked", False),
            mod_time=data.get("mod_time", ""),
            completed=data.get("completed", False),
            group=data.get("group"),
        )


@dataclass
class CoreStats:
    """Represents the response from a `core/stats` API call.

    Attributes:
        bytes: The total number of bytes transferred.
        checked_files: The number of files checked.
        deletes: The number of files deleted.
        elapsed_time: The total elapsed time for transfers.
        errors: The number of errors encountered.
        fatal_error: `True` if a fatal error occurred.
        renames: The number of files renamed.
        retry_error: `True` if a retryable error occurred.
        speed: The average transfer speed in bytes per second.
        total_bytes: The total size of all files to be transferred.
        total_checks: The total number of files to be checked.
        total_transfers: The total number of files to be transferred.
        transfer_time: The total time spent transferring files.
        transfers: A list of `TransferStats` objects for ongoing transfers.
    """

    bytes: int
    checked_files: int
    deletes: int
    elapsed_time: float
    errors: int
    fatal_error: bool
    renames: int
    retry_error: bool
    speed: float
    total_bytes: int
    total_checks: int
    total_transfers: int
    transfer_time: float
    transfers: list[TransferStats]

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "CoreStats":
        """Create a CoreStats instance from a dictionary.

        Args:
            data: Dictionary containing core/stats API response.

        Returns:
            A CoreStats instance.

        """
        transfers_data = data.get("transfers", [])
        transfers = [TransferStats.from_dict(item) for item in transfers_data]

        return cls(
            bytes=data.get("bytes", 0),
            checked_files=data.get("checkedFiles", 0),
            deletes=data.get("deletes", 0),
            elapsed_time=data.get("elapsedTime", 0.0),
            errors=data.get("errors", 0),
            fatal_error=data.get("fatalError", False),
            renames=data.get("renames", 0),
            retry_error=data.get("retryError", False),
            speed=data.get("speed", 0.0),
            total_bytes=data.get("totalBytes", 0),
            total_checks=data.get("totalChecks", 0),
            total_transfers=data.get("totalTransfers", 0),
            transfer_time=data.get("transferTime", 0.0),
            transfers=transfers,
        )


@dataclass
class VfsPinResponse:
    """Represents the response from a `vfs/pin` API call.

    The structure of this response is not well-documented, so this model
    captures common fields and stores any others in `additional_data`.

    Attributes:
        result: The result of the pin operation.
        message: A message describing the result.
        path: The path that was pinned.
        pinned: `True` if the path was successfully pinned.
        additional_data: A dictionary of any other data in the response.
    """

    # Since we don't know the exact response format, we'll include common fields
    # that might be present in the response and allow for additional fields
    result: Optional[str] = None
    message: Optional[str] = None
    path: Optional[str] = None
    pinned: Optional[bool] = None
    additional_data: Optional[dict[str, Any]] = None

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "VfsPinResponse":
        """Create a VfsPinResponse instance from a dictionary.

        Args:
            data: Dictionary containing vfs/pin API response.

        Returns:
            A VfsPinResponse instance.

        """
        # Extract known fields
        result = data.get("result")
        message = data.get("message")
        path = data.get("path")
        pinned = data.get("pinned")

        # Store any additional fields that aren't explicitly defined
        additional_data = {k: v for k, v in data.items() if k not in ["result", "message", "path", "pinned"]}

        return cls(
            result=result,
            message=message,
            path=path,
            pinned=pinned,
            additional_data=additional_data if additional_data else None,
        )


@dataclass
class VfsEvictResponse:
    """Represents the response from a `vfs/evict` API call.

    The structure of this response is not well-documented, so this model
    captures common fields and stores any others in `additional_data`.

    Attributes:
        result: The result of the evict operation.
        message: A message describing the result.
        path: The path that was evicted.
        evicted: `True` if the path was successfully evicted.
        additional_data: A dictionary of any other data in the response.
    """

    # Since we don't know the exact response format, we'll include common fields
    # that might be present in the response and allow for additional fields
    result: Optional[str] = None
    message: Optional[str] = None
    path: Optional[str] = None
    evicted: Optional[bool] = None
    additional_data: Optional[dict[str, Any]] = None

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "VfsEvictResponse":
        """Create a VfsEvictResponse instance from a dictionary.

        Args:
            data: Dictionary containing vfs/evict API response.

        Returns:
            A VfsEvictResponse instance.

        """
        # Extract known fields
        result = data.get("result")
        message = data.get("message")
        path = data.get("path")
        evicted = data.get("evicted")

        # Store any additional fields that aren't explicitly defined
        additional_data = {k: v for k, v in data.items() if k not in ["result", "message", "path", "evicted"]}

        return cls(
            result=result,
            message=message,
            path=path,
            evicted=evicted,
            additional_data=additional_data if additional_data else None,
        )
