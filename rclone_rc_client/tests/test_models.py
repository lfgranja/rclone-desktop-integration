"""Test cases for the data models."""

from rclone_rc_client.models import (
    CoreStats,
    FileInfo,
    ListOperationsResponse,
    RcloneVersion,
    TransferStats,
    VfsDirStatus,
    VfsFileStatus,
)


class TestVfsDirStatus:
    """Tests for the VfsDirStatus model."""

    def test_from_dict(self) -> None:
        """Test creating VfsDirStatus from dictionary."""
        # Arrange
        data = {
            "Name": "test_dir",
            "Size": 1024,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": True,
        }

        # Act
        result = VfsDirStatus.from_dict(data)

        # Assert
        assert result.name == "test_dir"
        assert result.size == 1024
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.is_dir is True


class TestVfsFileStatus:
    """Tests for the VfsFileStatus model."""

    def test_from_dict_with_mimetype(self) -> None:
        """Test creating VfsFileStatus from dictionary with MIME type."""
        # Arrange
        data = {
            "Name": "test_file.txt",
            "Size": 512,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": False,
            "MimeType": "text/plain",
        }

        # Act
        result = VfsFileStatus.from_dict(data)

        # Assert
        assert result.name == "test_file.txt"
        assert result.size == 512
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.is_dir is False
        assert result.mime_type == "text/plain"

    def test_from_dict_without_mimetype(self) -> None:
        """Test creating VfsFileStatus from dictionary without MIME type."""
        # Arrange
        data = {
            "Name": "test_file.txt",
            "Size": 512,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": False,
        }

        # Act
        result = VfsFileStatus.from_dict(data)

        # Assert
        assert result.name == "test_file.txt"
        assert result.size == 512
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.is_dir is False
        assert result.mime_type is None


class TestRcloneVersion:
    """Tests for the RcloneVersion model."""

    def test_from_dict(self) -> None:
        """Test creating RcloneVersion from dictionary."""
        # Arrange
        data = {
            "version": "v1.67.0",
            "arch": "amd64",
            "os": "linux",
        }

        # Act
        result = RcloneVersion.from_dict(data)

        # Assert
        assert result.version == "v1.67.0"
        assert result.arch == "amd64"
        assert result.os == "linux"


class TestFileInfo:
    """Tests for the FileInfo model."""

    def test_from_dict_with_all_fields(self) -> None:
        """Test creating FileInfo from dictionary with all fields."""
        # Arrange
        data = {
            "Path": "dir/file.txt",
            "Name": "file.txt",
            "Size": 1024,
            "MimeType": "text/plain",
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": False,
            "Hashes": {"md5": "d41d8cd98f00b204e9800998ecf8427e", "sha1": "da39a3ee5e6b4b0d3255bfef95601890afd80709"},
            "ID": "12345",
            "Metadata": {"key": "value"},
        }

        # Act
        result = FileInfo.from_dict(data)

        # Assert
        assert result.path == "dir/file.txt"
        assert result.name == "file.txt"
        assert result.size == 1024
        assert result.mime_type == "text/plain"
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.is_dir is False
        assert result.hashes == {
            "md5": "d41d8cd98f00b204e9800998ecf8427e",
            "sha1": "da39a3ee5e6b4b0d3255bfef95601890afd80709",
        }
        assert result.id == "12345"
        assert result.metadata == {"key": "value"}

    def test_from_dict_with_optional_fields_none(self) -> None:
        """Test creating FileInfo from dictionary with optional fields as None."""
        # Arrange
        data = {
            "Path": "dir/file.txt",
            "Name": "file.txt",
            "Size": 1024,
            "MimeType": None,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": False,
            "Hashes": None,
            "ID": None,
            "Metadata": None,
        }

        # Act
        result = FileInfo.from_dict(data)

        # Assert
        assert result.path == "dir/file.txt"
        assert result.name == "file.txt"
        assert result.size == 1024
        assert result.mime_type is None
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.is_dir is False
        assert result.hashes is None
        assert result.id is None
        assert result.metadata is None

    def test_from_dict_without_optional_fields(self) -> None:
        """Test creating FileInfo from dictionary without optional fields."""
        # Arrange
        data = {
            "Path": "dir/file.txt",
            "Name": "file.txt",
            "Size": 1024,
            "MimeType": "text/plain",
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": False,
        }

        # Act
        result = FileInfo.from_dict(data)

        # Assert
        assert result.path == "dir/file.txt"
        assert result.name == "file.txt"
        assert result.size == 1024
        assert result.mime_type == "text/plain"
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.is_dir is False
        assert result.hashes is None
        assert result.id is None
        assert result.metadata is None


class TestListOperationsResponse:
    """Tests for the ListOperationsResponse model."""

    def test_from_dict_with_files(self) -> None:
        """Test creating ListOperationsResponse from dictionary with files."""
        # Arrange
        data = {
            "list": [
                {
                    "Path": "file1.txt",
                    "Name": "file1.txt",
                    "Size": 1024,
                    "MimeType": "text/plain",
                    "ModTime": "2023-01-01T00:00:00Z",
                    "IsDir": False,
                },
                {
                    "Path": "dir1",
                    "Name": "dir1",
                    "Size": 0,
                    "MimeType": "inode/directory",
                    "ModTime": "2023-01-01T00:00:00Z",
                    "IsDir": True,
                },
            ]
        }

        # Act
        result = ListOperationsResponse.from_dict(data)

        # Assert
        assert len(result.list) == 2
        assert result.list[0].name == "file1.txt"
        assert result.list[0].is_dir is False
        assert result.list[1].name == "dir1"
        assert result.list[1].is_dir is True

    def test_from_dict_empty_list(self) -> None:
        """Test creating ListOperationsResponse from dictionary with empty list."""
        # Arrange
        data: dict[str, list[FileInfo]] = {"list": []}

        # Act
        result = ListOperationsResponse.from_dict(data)

        # Assert
        assert len(result.list) == 0

    def test_from_dict_without_list_key(self) -> None:
        """Test creating ListOperationsResponse from dictionary without list key."""
        # Arrange
        data: dict[str, list[FileInfo]] = {}

        # Act
        result = ListOperationsResponse.from_dict(data)

        # Assert
        assert len(result.list) == 0


class TestTransferStats:
    """Tests for the TransferStats model."""

    def test_from_dict(self) -> None:
        """Test creating TransferStats from dictionary."""
        # Arrange
        data = {
            "name": "test_file.txt",
            "size": 1024,
            "bytes": 512,
            "checked": False,
            "mod_time": "2023-01-01T00:00:00Z",
            "completed": False,
            "group": "sync",
        }

        # Act
        result = TransferStats.from_dict(data)

        # Assert
        assert result.name == "test_file.txt"
        assert result.size == 1024
        assert result.bytes == 512
        assert result.checked is False
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.completed is False
        assert result.group == "sync"

    def test_from_dict_without_group(self) -> None:
        """Test creating TransferStats from dictionary without group."""
        # Arrange
        data = {
            "name": "test_file.txt",
            "size": 1024,
            "bytes": 512,
            "checked": False,
            "mod_time": "2023-01-01T00:00:00Z",
            "completed": False,
        }

        # Act
        result = TransferStats.from_dict(data)

        # Assert
        assert result.name == "test_file.txt"
        assert result.size == 1024
        assert result.bytes == 512
        assert result.checked is False
        assert result.mod_time == "2023-01-01T00:00:00Z"
        assert result.completed is False
        assert result.group is None


class TestCoreStats:
    """Tests for the CoreStats model."""

    def test_from_dict_with_transfers(self) -> None:
        """Test creating CoreStats from dictionary with transfers."""
        # Arrange
        data = {
            "bytes": 1024,
            "checkedFiles": 5,
            "deletes": 2,
            "elapsedTime": 10.5,
            "errors": 1,
            "fatalError": False,
            "renames": 3,
            "retryError": False,
            "speed": 100.0,
            "totalBytes": 2048,
            "totalChecks": 10,
            "totalTransfers": 8,
            "transferTime": 5.2,
            "transfers": [
                {
                    "name": "file1.txt",
                    "size": 1024,
                    "bytes": 512,
                    "checked": False,
                    "mod_time": "2023-01-01T00:00:00Z",
                    "completed": False,
                    "group": "sync",
                }
            ],
        }

        # Act
        result = CoreStats.from_dict(data)

        # Assert
        assert result.bytes == 1024
        assert result.checked_files == 5
        assert result.deletes == 2
        assert result.elapsed_time == 10.5
        assert result.errors == 1
        assert result.fatal_error is False
        assert result.renames == 3
        assert result.retry_error is False
        assert result.speed == 100.0
        assert result.total_bytes == 2048
        assert result.total_checks == 10
        assert result.total_transfers == 8
        assert result.transfer_time == 5.2
        assert len(result.transfers) == 1
        assert isinstance(result.transfers[0], TransferStats)
        assert result.transfers[0].name == "file1.txt"

    def test_from_dict_empty_transfers(self) -> None:
        """Test creating CoreStats from dictionary with empty transfers."""
        # Arrange
        data = {
            "bytes": 0,
            "checkedFiles": 0,
            "deletes": 0,
            "elapsedTime": 0.0,
            "errors": 0,
            "fatalError": False,
            "renames": 0,
            "retryError": False,
            "speed": 0.0,
            "totalBytes": 0,
            "totalChecks": 0,
            "totalTransfers": 0,
            "transferTime": 0.0,
            "transfers": [],
        }

        # Act
        result = CoreStats.from_dict(data)

        # Assert
        assert result.bytes == 0
        assert result.checked_files == 0
        assert result.deletes == 0
        assert result.elapsed_time == 0.0
        assert result.errors == 0
        assert result.fatal_error is False
        assert result.renames == 0
        assert result.retry_error is False
        assert result.speed == 0.0
        assert result.total_bytes == 0
        assert result.total_checks == 0
        assert result.total_transfers == 0
        assert result.transfer_time == 0.0
        assert len(result.transfers) == 0

    def test_from_dict_without_transfers_key(self) -> None:
        """Test creating CoreStats from dictionary without transfers key."""
        # Arrange
        data = {
            "bytes": 1024,
            "checkedFiles": 5,
            "deletes": 2,
            "elapsedTime": 10.5,
            "errors": 1,
            "fatalError": False,
            "renames": 3,
            "retryError": False,
            "speed": 100.0,
            "totalBytes": 2048,
            "totalChecks": 10,
            "totalTransfers": 8,
            "transferTime": 5.2,
        }

        # Act
        result = CoreStats.from_dict(data)

        # Assert
        assert result.bytes == 1024
        assert result.checked_files == 5
        assert result.deletes == 2
        assert result.elapsed_time == 10.5
        assert result.errors == 1
        assert result.fatal_error is False
        assert result.renames == 3
        assert result.retry_error is False
        assert result.speed == 100.0
        assert result.total_bytes == 2048
        assert result.total_checks == 10
        assert result.total_transfers == 8
        assert result.transfer_time == 5.2
        assert len(result.transfers) == 0
