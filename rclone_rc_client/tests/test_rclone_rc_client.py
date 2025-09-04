"""Test cases for the RcloneRcClient class."""

from unittest.mock import AsyncMock

import httpx
import pytest
from pytest_mock import MockerFixture

from rclone_rc_client.cache import TTLCache
from rclone_rc_client.models import (
    CoreStats,
    FileInfo,
    ListOperationsResponse,
    RcloneVersion,
    VfsDirStatus,
    VfsFileStatus,
)
from rclone_rc_client.rclone_rc_client import (
    RcloneApiError,
    RcloneCommandError,
    RcloneConnectionError,
    RcloneRcClient,
)


class TestRcloneRcClient:
    """Tests for the RcloneRcClient class."""

    @pytest.mark.asyncio
    async def test_rclone_rc_client_initialization_given_base_url_when_init_then_properties_are_set(self) -> None:
        """Given a base_url, when RcloneRcClient is initialized, then properties are set."""
        # Arrange
        base_url = "http://localhost:5572"

        # Act
        client = RcloneRcClient(base_url=base_url)

        # Assert
        assert client.base_url == base_url
        assert isinstance(client.cache, TTLCache)
        await client.close()

    @pytest.mark.asyncio
    async def test_post_given_successful_request_when_called_then_returns_response_json(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when _post is called, then it returns response JSON."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {"version": "v1.67.0"}

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client._post("core/version", {})

        # Assert
        assert result == {"version": "v1.67.0"}
        mock_post.assert_called_once_with(f"{base_url}/core/version", json={})
        await client.close()

    @pytest.mark.asyncio
    async def test_post_given_cached_response_when_called_then_returns_cached_response(
        self, mocker: MockerFixture
    ) -> None:
        """Given a cached response, when _post is called, then it returns cached response."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        # Mock the cache to return a cached value
        mock_cache_get = mocker.patch.object(
            client.cache, "get", new_callable=AsyncMock, return_value={"version": "v1.67.0"}
        )
        mock_post = mocker.patch.object(client.client, "post")

        # Act
        result = await client._post("core/version", {})

        # Assert
        assert result == {"version": "v1.67.0"}
        mock_cache_get.assert_called_once_with("core/version:{}")
        # Verify that the actual HTTP call was not made
        mock_post.assert_not_called()
        await client.close()

    @pytest.mark.asyncio
    async def test_post_given_failed_request_when_called_then_raises_exception(self, mocker: MockerFixture) -> None:
        """Given a failed request, when _post is called, then it raises an exception."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        # Mock the async client's post method to raise an exception
        mock_post = mocker.patch.object(client.client, "post")
        request = httpx.Request("POST", f"{base_url}/core/version")
        mock_post.side_effect = httpx.RequestError("Connection error", request=request)

        # Act & Assert
        with pytest.raises(RcloneApiError):
            await client._post("core/version", {})
        await client.close()

    @pytest.mark.asyncio
    async def test_post_given_connection_error_when_called_then_raises_rclone_connection_error(
        self, mocker: MockerFixture
    ) -> None:
        """Given a connection error, when _post is called, then it raises RcloneConnectionError."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        # Mock the async client's post method to raise a connection error
        mock_post = mocker.patch.object(client.client, "post")
        mock_post.side_effect = httpx.ConnectError("Connection failed")

        # Act & Assert
        with pytest.raises(RcloneConnectionError):
            await client._post("core/version", {})
        await client.close()

    @pytest.mark.asyncio
    async def test_post_given_http_status_error_when_called_then_raises_rclone_command_error(
        self, mocker: MockerFixture
    ) -> None:
        """Given an HTTP status error, when _post is called, then it raises RcloneCommandError."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        # Create a mock response with error status
        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 400
        mock_response.text = "Bad Request"

        # Mock the async client's post method to raise an HTTPStatusError
        mock_post = mocker.patch.object(client.client, "post")
        request = httpx.Request("POST", f"{base_url}/core/version")
        mock_post.side_effect = httpx.HTTPStatusError("Bad Request", request=request, response=mock_response)

        # Act & Assert
        with pytest.raises(RcloneCommandError):
            await client._post("core/version", {})
        await client.close()

    @pytest.mark.asyncio
    async def test_get_version_given_successful_request_when_called_then_returns_version_info(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when get_version is called, then it returns version info."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {"version": "v1.67.0", "arch": "amd64", "os": "linux"}

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client.get_version()

        # Assert
        assert isinstance(result, RcloneVersion)
        assert result.version == "v1.67.0"
        assert result.os == "linux"
        mock_post.assert_called_once_with(f"{base_url}/core/version", json={})
        await client.close()

    @pytest.mark.asyncio
    async def test_get_stats_given_successful_request_when_called_then_returns_stats_info(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when get_stats is called, then it returns stats info."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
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

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client.get_stats()

        # Assert
        assert isinstance(result, CoreStats)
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
        mock_post.assert_called_once_with(f"{base_url}/core/stats", json={})
        await client.close()

    @pytest.mark.asyncio
    async def test_vfs_dir_status_given_successful_request_when_called_then_returns_status_info(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when vfs_dir_status is called, then it returns status info."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)
        remote = "myremote"
        path = "mypath"

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "Name": "mypath",
            "Size": 1024,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": True,
        }

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client.vfs_dir_status(remote=remote, path=path)

        # Assert
        assert isinstance(result, VfsDirStatus)
        assert result.name == "mypath"
        assert result.is_dir is True
        mock_post.assert_called_once_with(f"{base_url}/vfs/dir-status", json={"fs": remote, "remote": path})
        await client.close()

    @pytest.mark.asyncio
    async def test_vfs_file_status_given_successful_request_when_called_then_returns_status_info(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when vfs_file_status is called, then it returns status info."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)
        remote = "myremote"
        path = "myfile.txt"

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "Name": "myfile.txt",
            "Size": 1024,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": False,
            "MimeType": "text/plain",
        }

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client.vfs_file_status(remote=remote, path=path)

        # Assert
        assert isinstance(result, VfsFileStatus)
        assert result.name == "myfile.txt"
        assert result.is_dir is False
        assert result.mime_type == "text/plain"
        mock_post.assert_called_once_with(f"{base_url}/vfs/file-status", json={"fs": remote, "remote": path})
        await client.close()

    @pytest.mark.asyncio
    async def test_list_operations_given_successful_request_when_called_then_returns_operations_list(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when list_operations is called, then it returns operations list."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)
        remote = "myremote"
        path = "mypath"

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "list": [
                {
                    "Name": "file1.txt",
                    "Size": 1024,
                    "ModTime": "2023-01-01T00:00:00Z",
                    "IsDir": False,
                    "MimeType": "text/plain",
                },
                {
                    "Name": "dir1",
                    "Size": 0,
                    "ModTime": "2023-01-01T00:00:00Z",
                    "IsDir": True,
                },
            ]
        }

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client.list_operations(remote=remote, path=path)

        # Assert
        assert isinstance(result, ListOperationsResponse)
        assert len(result.list) == 2
        assert isinstance(result.list[0], FileInfo)
        assert result.list[0].name == "file1.txt"
        assert result.list[0].is_dir is False
        assert isinstance(result.list[1], FileInfo)
        assert result.list[1].name == "dir1"
        assert result.list[1].is_dir is True
        mock_post.assert_called_once_with(f"{base_url}/operations/list", json={"fs": remote, "remote": path})
        await client.close()

    @pytest.mark.asyncio
    async def test_clear_cache_given_cache_with_items_when_called_then_clears_cache(
        self, mocker: MockerFixture
    ) -> None:
        """Given cache with items, when clear_cache is called, then it clears the cache."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)

        # Mock the cache clear method
        mock_cache_clear = mocker.patch.object(client.cache, "clear", new_callable=AsyncMock)

        # Act
        await client.clear_cache()

        # Assert
        mock_cache_clear.assert_called_once()
        await client.close()
