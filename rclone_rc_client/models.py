"""Data models for Rclone RC API responses."""

from dataclasses import dataclass
from typing import Any, Optional


@dataclass
class FileInfo:
    """Model for individual file or directory information in operations/list response."""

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
    """Model for operations/list API response."""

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
    """Model for VFS directory status information."""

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
    """Model for VFS file status information."""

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
    """Model for Rclone version information."""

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
    """Model for individual transfer statistics."""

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
    """Model for core/stats API response."""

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
    """Model for vfs/pin API response."""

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
    """Model for vfs/evict API response."""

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
