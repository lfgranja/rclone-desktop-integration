"""Test cases for the VFS pinning and evicting functionality."""

import pytest
from pytest_mock import MockerFixture

from rclone_rc_client.models import VfsEvictResponse, VfsPinResponse
from rclone_rc_client.rclone_rc_client import (
    RcloneCommandError,
    RcloneConnectionError,
    RcloneRcClient,
)

# Constants for test cases
BASE_URL = "http://localhost:5572"
TEST_REMOTE = "myremote"
TEST_PATH = "mypath"


@pytest.fixture
def client() -> RcloneRcClient:
    """Create a RcloneRcClient instance for testing."""
    return RcloneRcClient(base_url=BASE_URL)


class TestVfsPinningEvicting:
    """Tests for the VFS pinning and evicting functionality."""

    @pytest.mark.asyncio
    async def test_vfs_pin_given_successful_request_when_called_then_returns_success(
        self, mocker: MockerFixture, client: RcloneRcClient
    ) -> None:
        """Given a successful request, when vfs_pin is called, then it returns success."""
        # Arrange
        # Mock the async client's post method to return a response
        mock_post = mocker.patch.object(client, "_post")
        mock_post.return_value = {"result": "pinned"}

        # Act
        result = await client.vfs_pin(remote=TEST_REMOTE, path=TEST_PATH)

        # Assert
        assert isinstance(result, VfsPinResponse)
        assert result.result == "pinned"
        mock_post.assert_called_once_with("vfs/pin", {"fs": TEST_REMOTE, "remote": TEST_PATH}, no_cache=True)

    @pytest.mark.asyncio
    async def test_vfs_pin_given_failed_request_when_called_then_raises_exception(
        self, mocker: MockerFixture, client: RcloneRcClient
    ) -> None:
        """Given a failed request, when vfs_pin is called, then it raises an exception."""
        # Arrange
        # Mock the _post method to raise an RcloneCommandError
        mock_post = mocker.patch.object(client, "_post")
        mock_post.side_effect = RcloneCommandError("Rclone RC command 'vfs/pin' failed with status 400: Bad Request")

        # Act & Assert
        with pytest.raises(RcloneCommandError):
            await client.vfs_pin(remote=TEST_REMOTE, path=TEST_PATH)

    @pytest.mark.asyncio
    async def test_vfs_evict_given_successful_request_when_called_then_returns_success(
        self, mocker: MockerFixture, client: RcloneRcClient
    ) -> None:
        """Given a successful request, when vfs_evict is called, then it returns success."""
        # Arrange
        # Mock the async client's post method to return a response
        mock_post = mocker.patch.object(client, "_post")
        mock_post.return_value = {"result": "evicted"}

        # Act
        result = await client.vfs_evict(remote=TEST_REMOTE, path=TEST_PATH)

        # Assert
        assert isinstance(result, VfsEvictResponse)
        assert result.result == "evicted"
        mock_post.assert_called_once_with("vfs/evict", {"fs": TEST_REMOTE, "remote": TEST_PATH}, no_cache=True)

    @pytest.mark.asyncio
    async def test_vfs_evict_given_failed_request_when_called_then_raises_exception(
        self, mocker: MockerFixture, client: RcloneRcClient
    ) -> None:
        """Given a failed request, when vfs_evict is called, then it raises an exception."""
        # Arrange
        # Mock the _post method to raise an RcloneCommandError
        mock_post = mocker.patch.object(client, "_post")
        mock_post.side_effect = RcloneCommandError("Rclone RC command 'vfs/evict' failed with status 400: Bad Request")

        # Act & Assert
        with pytest.raises(RcloneCommandError):
            await client.vfs_evict(remote=TEST_REMOTE, path=TEST_PATH)

    @pytest.mark.asyncio
    async def test_vfs_pin_given_connection_error_when_called_then_raises_connection_error(
        self, mocker: MockerFixture, client: RcloneRcClient
    ) -> None:
        """Given a connection error, when vfs_pin is called, then it raises RcloneConnectionError."""
        # Arrange
        # Mock the _post method to raise a RcloneConnectionError
        mock_post = mocker.patch.object(client, "_post")
        mock_post.side_effect = RcloneConnectionError("Failed to connect to Rclone RC API at http://localhost:5572")

        # Act & Assert
        with pytest.raises(RcloneConnectionError):
            await client.vfs_pin(remote=TEST_REMOTE, path=TEST_PATH)

    @pytest.mark.asyncio
    async def test_vfs_evict_given_connection_error_when_called_then_raises_connection_error(
        self, mocker: MockerFixture, client: RcloneRcClient
    ) -> None:
        """Given a connection error, when vfs_evict is called, then it raises RcloneConnectionError."""
        # Arrange
        # Mock the _post method to raise a RcloneConnectionError
        mock_post = mocker.patch.object(client, "_post")
        mock_post.side_effect = RcloneConnectionError("Failed to connect to Rclone RC API at http://localhost:5572")

        # Act & Assert
        with pytest.raises(RcloneConnectionError):
            await client.vfs_evict(remote=TEST_REMOTE, path=TEST_PATH)
